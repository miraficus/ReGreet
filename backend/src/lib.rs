// SPDX-License-Identifier: GPL-3.0-or-later
//! Qt preview's narrow Rust C ABI. No greetd socket or real PAM calls.
#[path = "../../src/demo.rs"]
mod demo;
#[path = "../../src/sysutil.rs"]
mod discovery;

use std::ffi::{CString, c_char};
use std::time::Duration;
use serde_json::{json, Value};

/// Accept simulated credentials only; never logs or persists the input.
/// The pointer must refer to `len` readable bytes for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn regreet_demo_response(bytes: *const u8, len: usize) -> i32 {
    if bytes.is_null() || len == 0 || len > 1024 {
        return demo::DemoResponse::Rejected as i32;
    }
    let input = unsafe { std::slice::from_raw_parts(bytes, len) };
    demo::classify(std::str::from_utf8(input).ok()) as i32
}

async fn discover() -> Value {
    // Degrade independently: a missing/slow AccountsService should not hide sessions.
    let prefix = vec!["startx".to_owned(), "/usr/bin/env".to_owned()];
    let (accounts, sessions) = tokio::join!(
        tokio::time::timeout(Duration::from_secs(3), discovery::SysUtil::load_users()),
        tokio::time::timeout(Duration::from_secs(3), discovery::SysUtil::init_sessions(
            &prefix, "/usr/share/xsessions:/usr/share/wayland-sessions"
        )),
    );
    let mut users = match accounts {
        Ok(Ok((users, _))) => users.into_iter().map(|(label, id)| json!({"label": label, "id": id})).collect::<Vec<_>>(),
        _ => { eprintln!("ReGreet Qt: user discovery unavailable; manual entry remains available."); Vec::new() }
    };
    let mut sessions = match sessions {
        Ok(Ok(sessions)) => sessions.into_keys().collect::<Vec<_>>(),
        _ => { eprintln!("ReGreet Qt: session discovery unavailable; manual entry remains available."); Vec::new() }
    };
    users.sort_by(|a, b| a["label"].as_str().cmp(&b["label"].as_str()));
    sessions.sort();
    json!({"users": users, "sessions": sessions})
}

/// Owns the returned UTF-8 JSON string; caller must use regreet_free_json.
/// No real sessions or power commands are started.
#[unsafe(no_mangle)]
pub extern "C" fn regreet_discover_json() -> *mut c_char {
    std::panic::catch_unwind(|| {
        let data = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
            Ok(runtime) => runtime.block_on(discover()),
            Err(_) => json!({"users": [], "sessions": []}),
        };
        CString::new(data.to_string()).map_or(std::ptr::null_mut(), CString::into_raw)
    }).unwrap_or(std::ptr::null_mut())
}

/// Releases exactly one pointer returned by regreet_discover_json.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn regreet_free_json(ptr: *mut c_char) {
    if !ptr.is_null() {
        drop(unsafe { CString::from_raw(ptr) });
    }
}


// Only the preview's supported presentation keys cross the FFI boundary.
// Commands, environment and other login settings are deliberately ignored.
fn preview_config(input: &str) -> Option<Value> {
    let v: toml::Value = toml::from_str(input).ok()?;
    let get = |keys: &[&str]| keys.iter().try_fold(&v, |node, key| node.get(*key));
    let string = |keys: &[&str]| get(keys).and_then(toml::Value::as_str);
    let flag = |keys: &[&str], default: bool| get(keys).and_then(toml::Value::as_bool).unwrap_or(default);
    Some(json!({
        "wallpaper": string(&["background", "path"]),
        "fit": string(&["background", "fit"]).unwrap_or("Contain"),
        "font": string(&["GTK", "font_name"]),
        "greeting": string(&["appearance", "greeting_msg"]),
        "clockLocale": string(&["widget", "clock", "locale"]),
        "keyboard": flag(&["widget", "keyboard"], true),
        "extended": flag(&["widget", "power", "extended"], true),
        "confirm": flag(&["widget", "power", "confirm"], true),
        "suspend": flag(&["widget", "power", "suspend"], true),
        "hibernate": flag(&["widget", "power", "hibernate"], true),
        "hybrid": flag(&["widget", "power", "hybrid_sleep"], false),
        "firmware": flag(&["widget", "power", "firmware_setup"], false)
    }))
}

/// Parse a bounded UTF-8 TOML buffer and return supported settings as JSON.
/// Caller releases the result with regreet_free_json; null means invalid input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn regreet_config_json(bytes: *const u8, len: usize) -> *mut c_char {
    if bytes.is_null() || len > 1024 * 1024 {
        return std::ptr::null_mut();
    }
    std::panic::catch_unwind(|| {
        let input = unsafe { std::slice::from_raw_parts(bytes, len) };
        let Some(data) = std::str::from_utf8(input).ok().and_then(preview_config) else {
            return std::ptr::null_mut();
        };
        CString::new(data.to_string()).map_or(std::ptr::null_mut(), CString::into_raw)
    }).unwrap_or(std::ptr::null_mut())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn config_reads_presentation_keys_only() {
        let c = preview_config("[GTK]\nfont_name = 'JetBrains Mono 10'\n[background]\npath = '/tmp/fuji.jpg'\nfit = 'Cover'\n[commands]\nreboot = ['bad']\n[widget]\nkeyboard = false\n[widget.power]\nfirmware_setup = true\n").unwrap();
        assert_eq!(c["wallpaper"], "/tmp/fuji.jpg");
        assert_eq!(c["font"], "JetBrains Mono 10");
        assert_eq!(c["keyboard"], false);
        assert_eq!(c["firmware"], true);
        assert_eq!(c["hybrid"], false);
        assert!(c.get("commands").is_none());
        assert!(preview_config("[broken").is_none());
    }
    #[test]
    fn ffi_rejects_bad_inputs_and_only_accepts_demo_credentials() {
        let good = b"pass";
        let otp = b"0248";
        let invalid = [0xffu8];
        unsafe {
            assert_eq!(regreet_demo_response(good.as_ptr(), good.len()), 2);
            assert_eq!(regreet_demo_response(otp.as_ptr(), otp.len()), 1);
            assert_eq!(regreet_demo_response(invalid.as_ptr(), invalid.len()), 0);
            assert_eq!(regreet_demo_response(std::ptr::null(), 0), 0);
        }
    }
}

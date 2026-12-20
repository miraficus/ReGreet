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

#[cfg(test)]
mod tests {
    use super::*;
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

// SPDX-License-Identifier: GPL-3.0-or-later
//! Shared, deliberately simulated authentication responses. Never use for real PAM.
pub const DEMO_OTP: &str = "0248";
pub const DEMO_PASSWD: &str = "pass";

#[derive(Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum DemoResponse {
    Rejected = 0,
    Password = 1,
    Accepted = 2,
}

pub fn classify(input: Option<&str>) -> DemoResponse {
    match input {
        Some(DEMO_OTP) => DemoResponse::Password,
        Some(DEMO_PASSWD) => DemoResponse::Accepted,
        _ => DemoResponse::Rejected,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn demo_credentials_match_gtk_flow() {
        assert_eq!(classify(Some("0248")), DemoResponse::Password);
        assert_eq!(classify(Some("pass")), DemoResponse::Accepted);
        assert_eq!(classify(Some("wrong")), DemoResponse::Rejected);
        assert_eq!(classify(None), DemoResponse::Rejected);
        assert_eq!(classify(Some("pass\0")), DemoResponse::Rejected);
    }
}

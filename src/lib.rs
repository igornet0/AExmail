//! Async client for the Exmail mail API.
//!
//! # Example
//!
//! ```no_run
//! use aexmail::{ExmailClient, SendMailRequest};
//! # async fn ex() -> Result<(), aexmail::ExmailError> {
//! let client = ExmailClient::new()?;
//! let info = client.api_key_info("msk_live_...").await?;
//! # let _ = info;
//! # Ok(())
//! # }
//! ```

mod admin;
mod apikey;
mod auth;
mod client;
mod error;
mod mail;

pub use admin::RevokeApiKeyResponse;
pub use apikey::{
    ApiKeyInfoKey, ApiKeyInfoOwner, ApiKeyInfoResponse, ApiKeyRateLimitInfo,
};
pub use auth::{LoginRequest, LoginResponse};
pub use client::{ExmailClient, DEFAULT_BASE_URL};
pub use error::ExmailError;
pub use mail::{SendMailRequest, SendMailResponse};

#[cfg(test)]
mod model_tests {
    use super::*;

    #[test]
    fn send_mail_request_serializes() {
        let r = SendMailRequest {
            to: "a@b.c".to_string(),
            subject: "s".to_string(),
            body: "body".to_string(),
        };
        let v = serde_json::to_value(&r).unwrap();
        assert_eq!(v["to"], "a@b.c");
    }

    #[test]
    fn login_response_deserializes() {
        let s = r#"{"access_token":"jwt.here"}"#;
        let o: LoginResponse = serde_json::from_str(s).unwrap();
        assert_eq!(o.access_token, "jwt.here");
    }

    #[test]
    fn revoke_response_deserializes() {
        let s = r#"{"ok":true}"#;
        let o: RevokeApiKeyResponse = serde_json::from_str(s).unwrap();
        assert!(o.ok);
    }
}

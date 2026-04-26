use serde::{Deserialize, Serialize};

use crate::client::{Auth, ExmailClient};
use crate::error::ExmailError;

/// JSON body for `POST /mail/send`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendMailRequest {
    pub to: String,
    pub subject: String,
    pub body: String,
}

/// Response from `POST /mail/send` (JSON path).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendMailResponse {
    pub id: uuid::Uuid,
    pub status: String,
    pub detail: String,
}

impl ExmailClient {
    /// Send mail using an API key, `POST /mail/send` with `X-API-Key`.
    pub async fn send_mail(
        &self,
        api_key_secret: &str,
        req: SendMailRequest,
    ) -> Result<SendMailResponse, ExmailError> {
        if req.to.is_empty() || req.subject.is_empty() {
            return Err(ExmailError::InvalidInput(
                "SendMailRequest.to and subject must be non-empty".into(),
            ));
        }
        if api_key_secret.is_empty() {
            return Err(ExmailError::InvalidInput(
                "api_key_secret must be non-empty".into(),
            ));
        }
        self.post_json("/mail/send", Auth::ApiKey(api_key_secret), &req)
            .await
    }
}

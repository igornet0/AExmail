use serde::{Deserialize, Serialize};

use crate::client::{Auth, ExmailClient};
use crate::error::ExmailError;

/// Response from `POST /admin/api-keys/{id}/revoke` (200 JSON body).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RevokeApiKeyResponse {
    pub ok: bool,
}

impl ExmailClient {
    /// Revoke an API key (admin JWT), `POST /admin/api-keys/{id}/revoke`.
    pub async fn revoke_api_key(
        &self,
        bearer_token: &str,
        api_key_id: &str,
    ) -> Result<RevokeApiKeyResponse, ExmailError> {
        if bearer_token.is_empty() {
            return Err(ExmailError::InvalidInput(
                "bearer_token must be non-empty".into(),
            ));
        }
        if api_key_id.is_empty() {
            return Err(ExmailError::InvalidInput(
                "api_key_id must be non-empty".into(),
            ));
        }
        let path = format!("/admin/api-keys/{api_key_id}/revoke");
        self.post_json(
            &path,
            Auth::Bearer(bearer_token),
            &serde_json::json!({}),
        )
        .await
    }
}

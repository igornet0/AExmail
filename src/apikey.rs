use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::client::{Auth, ExmailClient};
use crate::error::ExmailError;

/// API key details from `GET /info` (with `X-API-Key`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKeyInfoKey {
    pub id: Uuid,
    pub name: String,
    pub prefix: String,
    pub status: String,
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub scopes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKeyInfoOwner {
    pub user_id: Uuid,
    pub email: String,
    pub role: String,
    pub blocked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKeyRateLimitInfo {
    pub per_minute_limit: u32,
    pub used_in_current_minute: u32,
    pub remaining_in_current_minute: u32,
    pub reset_after_seconds: u64,
}

/// Response from `GET /info` for API key auth.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKeyInfoResponse {
    pub key: ApiKeyInfoKey,
    pub owner: ApiKeyInfoOwner,
    pub rate_limit: ApiKeyRateLimitInfo,
}

impl ExmailClient {
    /// Get metadata and rate limit for the current API key, `GET /info`.
    pub async fn api_key_info(
        &self,
        api_key_secret: &str,
    ) -> Result<ApiKeyInfoResponse, ExmailError> {
        if api_key_secret.is_empty() {
            return Err(ExmailError::InvalidInput(
                "api_key_secret must be non-empty".into(),
            ));
        }
        self.get_json("/info", Auth::ApiKey(api_key_secret)).await
    }
}

use serde::{Deserialize, Serialize};

use crate::client::{Auth, ExmailClient};
use crate::error::ExmailError;

/// Login request body for `POST /auth/login`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

/// Response from `POST /auth/login`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    pub access_token: String,
}

impl ExmailClient {
    /// Obtain a JWT with email/password (admin or user), `POST /auth/login`.
    pub async fn login(
        &self,
        email: impl Into<String>,
        password: impl Into<String>,
    ) -> Result<LoginResponse, ExmailError> {
        let body = LoginRequest {
            email: email.into(),
            password: password.into(),
        };
        if body.email.is_empty() || body.password.is_empty() {
            return Err(ExmailError::InvalidInput(
                "email and password must be non-empty".into(),
            ));
        }
        self.post_json("/auth/login", Auth::None, &body).await
    }
}

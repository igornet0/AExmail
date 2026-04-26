use std::time::Duration;

use reqwest::header::{self, HeaderMap, HeaderValue};
use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::error::{join_url, ExmailError};

/// Default public API base (includes `/api` prefix), matching Python examples.
pub const DEFAULT_BASE_URL: &str = "https://exmail.24ai-spbconsult.ru/api";

/// Default HTTP timeout (Python examples use 30–60s).
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(60);

/// How to attach credentials to a request.
#[derive(Clone, Copy)]
pub(crate) enum Auth<'a> {
    None,
    ApiKey(&'a str),
    Bearer(&'a str),
}

/// HTTP client for the Exmail API.
#[derive(Debug, Clone)]
pub struct ExmailClient {
    pub(crate) base_url: String,
    http: reqwest::Client,
}

impl ExmailClient {
    /// New client with default API base URL and timeout (60s).
    pub fn new() -> Result<Self, ExmailError> {
        Self::from_base_url(DEFAULT_BASE_URL)
    }

    /// New client with a custom API base URL and default timeout (60s).
    pub fn from_base_url(base_url: impl Into<String>) -> Result<Self, ExmailError> {
        Self::with_base_url_and_timeout(base_url, DEFAULT_TIMEOUT)
    }

    /// New client with default API base URL and custom timeout.
    pub fn with_timeout(timeout: Duration) -> Result<Self, ExmailError> {
        Self::with_base_url_and_timeout(DEFAULT_BASE_URL, timeout)
    }

    /// New client with custom API base URL and timeout.
    pub fn with_base_url_and_timeout(
        base_url: impl Into<String>,
        timeout: Duration,
    ) -> Result<Self, ExmailError> {
        let http = reqwest::Client::builder().timeout(timeout).build()?;
        let base_url = base_url.into().trim_end_matches('/').to_string();
        Ok(Self { base_url, http })
    }

    /// Resolved API base URL (trailing slash stripped).
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    fn build_headers(
        &self,
        auth: Auth<'_>,
        for_json_post: bool,
    ) -> Result<HeaderMap, ExmailError> {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::ACCEPT,
            HeaderValue::from_static("application/json"),
        );
        match auth {
            Auth::None => {}
            Auth::ApiKey(secret) => {
                if secret.is_empty() {
                    return Err(ExmailError::InvalidInput(
                        "API key secret must be non-empty".into(),
                    ));
                }
                headers.insert(
                    "X-API-Key",
                    HeaderValue::from_str(secret)
                        .map_err(|e| ExmailError::InvalidInput(e.to_string()))?,
                );
            }
            Auth::Bearer(token) => {
                if token.is_empty() {
                    return Err(ExmailError::InvalidInput(
                        "Bearer token must be non-empty".into(),
                    ));
                }
                let value = format!("Bearer {token}");
                headers.insert(
                    header::AUTHORIZATION,
                    HeaderValue::from_str(&value)
                        .map_err(|e| ExmailError::InvalidInput(e.to_string()))?,
                );
            }
        }
        if for_json_post {
            headers.insert(
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/json"),
            );
        }
        Ok(headers)
    }

    /// GET JSON (no request body).
    pub(crate) async fn get_json<T>(
        &self,
        path: &str,
        auth: Auth<'_>,
    ) -> Result<T, ExmailError>
    where
        T: DeserializeOwned,
    {
        let url = join_url(&self.base_url, path);
        let headers = self.build_headers(auth, false)?;
        let res = self.http.get(url).headers(headers).send().await?;
        self.parse_json_response(res).await
    }

    /// POST JSON.
    pub(crate) async fn post_json<T, B>(
        &self,
        path: &str,
        auth: Auth<'_>,
        body: &B,
    ) -> Result<T, ExmailError>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        let url = join_url(&self.base_url, path);
        let headers = self.build_headers(auth, true)?;
        let res = self
            .http
            .post(url)
            .headers(headers)
            .json(body)
            .send()
            .await?;
        self.parse_json_response(res).await
    }

    async fn parse_json_response<T: DeserializeOwned>(
        &self,
        res: reqwest::Response,
    ) -> Result<T, ExmailError> {
        let status = res.status();
        let text = res.text().await?;

        if !status.is_success() {
            return Err(ExmailError::Api {
                status,
                body: text,
            });
        }

        if text.is_empty() {
            return Err(ExmailError::InvalidInput(
                "empty response body (expected JSON)".into(),
            ));
        }
        let parsed = serde_json::from_str(&text)?;
        Ok(parsed)
    }
}

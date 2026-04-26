use reqwest::StatusCode;

/// Errors returned by [`crate::ExmailClient`].
#[derive(Debug, thiserror::Error)]
pub enum ExmailError {
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("HTTP request failed: {0}")]
    Request(#[from] reqwest::Error),
    #[error("exmail API error {status}: {body}")]
    Api {
        status: StatusCode,
        body: String,
    },
    #[error("invalid JSON in API response: {0}")]
    Json(#[from] serde_json::Error),
    #[error("missing field in API response: {0}")]
    MissingField(&'static str),
}

/// Join `api_base` and `path` (path may be `/info` or `info`).
pub(crate) fn join_url(api_base: &str, path: &str) -> String {
    let base = api_base.trim_end_matches('/');
    let p = path.trim_start_matches('/');
    if p.is_empty() {
        return base.to_string();
    }
    format!("{}/{}", base, p)
}

#[cfg(test)]
mod tests {
    use super::join_url;

    #[test]
    fn join_strips_slashes() {
        assert_eq!(
            join_url("https://exmail.example.com/api/", "/info"),
            "https://exmail.example.com/api/info"
        );
    }
}

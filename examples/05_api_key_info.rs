//! Print API key info (`api-mail.py` style: GET /info).
//!
//! ```text
//! API_KEY_SECRET=... cargo run --example 05_api_key_info
//! API_BASE=... API_KEY_SECRET=... cargo run --example 05_api_key_info
//! ```

use std::env;

use aexmail::ExmailClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let key = env::var("API_KEY_SECRET").expect("API_KEY_SECRET is required");

    let client = match env::var("API_BASE") {
        Ok(base) => ExmailClient::from_base_url(base)?,
        Err(_) => ExmailClient::new()?,
    };

    let info = client.api_key_info(&key).await?;

    println!("{}", serde_json::to_string_pretty(&info)?);
    Ok(())
}

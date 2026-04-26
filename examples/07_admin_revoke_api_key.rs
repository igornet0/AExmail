//! Revoke an API key with admin JWT (`07_admin_revoke_api_key.py`).
//!
//! ```text
//! API_KEY_ID=... ADMIN_EMAIL=... ADMIN_PASSWORD=... \
//! cargo run --example 07_admin_revoke_api_key
//! ```

use std::env;

use aexmail::ExmailClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let id = env::var("API_KEY_ID").expect("API_KEY_ID is required");
    let email = env::var("ADMIN_EMAIL").expect("ADMIN_EMAIL is required");
    let password = env::var("ADMIN_PASSWORD").expect("ADMIN_PASSWORD is required");

    let client = match env::var("API_BASE") {
        Ok(base) => ExmailClient::from_base_url(base)?,
        Err(_) => ExmailClient::new()?,
    };
    let token = client.login(&email, &password).await?;
    let out = client.revoke_api_key(&token.access_token, &id).await?;
    println!("{}", serde_json::to_string_pretty(&out)?);
    Ok(())
}

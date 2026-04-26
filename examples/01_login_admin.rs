//! Admin login: obtain JWT (same flow as Python `01_login_admin.py`).
//!
//! ```text
//! API_BASE=https://exmail.24ai-spbconsult.ru/api \
//! ADMIN_EMAIL=... ADMIN_PASSWORD=... \
//! cargo run --example 01_login_admin
//! ```

use std::env;

use aexmail::ExmailClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let email = env::var("ADMIN_EMAIL").expect("ADMIN_EMAIL is required");
    let password = env::var("ADMIN_PASSWORD").expect("ADMIN_PASSWORD is required");

    let client = match env::var("API_BASE") {
        Ok(base) => ExmailClient::from_base_url(base)?,
        Err(_) => ExmailClient::new()?,
    };
    let out = client.login(&email, &password).await?;
    let pfx: String = out
        .access_token
        .chars()
        .take(20)
        .collect();
    println!("OK: JWT acquired, token_prefix={pfx}...");
    Ok(())
}

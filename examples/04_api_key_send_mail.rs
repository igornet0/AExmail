//! Send mail with API key (`04_api_key_send_mail.py`).
//!
//! ```text
//! API_BASE=... API_KEY_SECRET=... TARGET_EMAIL=... \
//! cargo run --example 04_api_key_send_mail
//! ```

use std::env;
use std::time::{SystemTime, UNIX_EPOCH};

use aexmail::{ExmailClient, SendMailRequest};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let key = env::var("API_KEY_SECRET").expect("API_KEY_SECRET is required");
    let to = env::var("TARGET_EMAIL").expect("TARGET_EMAIL is required");

    let client = match env::var("API_BASE") {
        Ok(base) => ExmailClient::from_base_url(base)?,
        Err(_) => ExmailClient::new()?,
    };
    let ts = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let subject = format!("example-api-key-send-{ts}");
    let sent = client
        .send_mail(
            &key,
            SendMailRequest {
                to,
                subject,
                body: "<p>Hello from Rust aexmail example</p>".to_string(),
            },
        )
        .await?;
    println!("{}", serde_json::to_string_pretty(&sent)?);
    Ok(())
}

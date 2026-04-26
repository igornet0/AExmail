# AExmail

Async Rust client for the Exmail HTTP API.

It provides:

- API key info (`GET /info`)
- Email sending (`POST /mail/send`)
- JWT login (`POST /auth/login`)
- Admin API key revoke (`POST /admin/api-keys/{id}/revoke`)

Default API base URL: `https://exmail.24ai-spbconsult.ru/api`

## Documentation

- English guide: [`docs/en/README.md`](docs/en/README.md)
- Russian guide: [`docs/ru/README.md`](docs/ru/README.md)

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
aexmail = { path = "../AExmail" }
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

You can also use a git dependency or crates.io once published.

## Quick Example

```rust
use aexmail::{ExmailClient, SendMailRequest};

#[tokio::main]
async fn main() -> Result<(), aexmail::ExmailError> {
    let client = ExmailClient::new()?;

    let info = client.api_key_info("msk_live_...").await?;
    println!("rate limit left: {}", info.rate_limit.remaining_in_current_minute);

    let sent = client
        .send_mail(
            "msk_live_...",
            SendMailRequest {
                to: "receiver@example.com".to_string(),
                subject: "Hello".to_string(),
                body: "<p>Hello from AExmail</p>".to_string(),
            },
        )
        .await?;

    println!("sent id: {}", sent.id);
    Ok(())
}
```

## Run Included Examples

```bash
export API_KEY_SECRET="msk_live_..."
cargo run --example 05_api_key_info

export TARGET_EMAIL="you@example.com"
cargo run --example 04_api_key_send_mail

export ADMIN_EMAIL="admin@example.com"
export ADMIN_PASSWORD="super-secret"
cargo run --example 01_login_admin

export API_KEY_ID="f47ac10b-58cc-4372-a567-0e02b2c3d479"
cargo run --example 07_admin_revoke_api_key
```

## Errors

All operations return `Result<_, ExmailError>`, including:

- `InvalidInput`
- `Request`
- `Api`
- `Json`
- `MissingField`

Full error details and handling examples are documented in:

- [`docs/en/README.md`](docs/en/README.md)
- [`docs/ru/README.md`](docs/ru/README.md)

## License

MIT OR Apache-2.0.

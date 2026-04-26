# AExmail Documentation (English)

User-friendly guide for the `aexmail` Rust crate.

## What is AExmail

`aexmail` is an async Rust client for Exmail HTTP API.  
It supports both API-key and JWT-based flows:

- Login with email/password: `POST /auth/login`
- Get API key info: `GET /info`
- Send email with API key: `POST /mail/send`
- Revoke API key with admin JWT: `POST /admin/api-keys/{id}/revoke`

Default API base URL:

`https://exmail.24ai-spbconsult.ru/api`

## Install

Add dependency:

```toml
[dependencies]
aexmail = { path = "../AExmail" }
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

If you publish to crates.io, switch to a versioned dependency.

## Quick Start

```rust
use aexmail::{ExmailClient, SendMailRequest};

#[tokio::main]
async fn main() -> Result<(), aexmail::ExmailError> {
    let client = ExmailClient::new()?;

    let info = client.api_key_info("msk_live_...").await?;
    println!("key_id: {}", info.key.id);

    let sent = client
        .send_mail(
            "msk_live_...",
            SendMailRequest {
                to: "you@example.com".to_string(),
                subject: "Hello from Rust".to_string(),
                body: "<p>Hi!</p>".to_string(),
            },
        )
        .await?;

    println!("mail id: {}", sent.id);
    Ok(())
}
```

## Client Setup

Choose the constructor that fits your environment:

- `ExmailClient::new()` - default base URL + 60s timeout
- `ExmailClient::from_base_url(base_url)` - custom base URL + 60s timeout
- `ExmailClient::with_timeout(timeout)` - default base URL + custom timeout
- `ExmailClient::with_base_url_and_timeout(base_url, timeout)` - full control

## API Methods

### 1) Login and get JWT

```rust
let login = client.login("admin@example.com", "secret").await?;
let jwt = login.access_token;
```

### 2) API key info

```rust
let info = client.api_key_info("msk_live_...").await?;
println!("remaining/min: {}", info.rate_limit.remaining_in_current_minute);
```

### 3) Send email

```rust
let sent = client
    .send_mail(
        "msk_live_...",
        aexmail::SendMailRequest {
            to: "receiver@example.com".into(),
            subject: "Subject".into(),
            body: "<p>Body</p>".into(),
        },
    )
    .await?;
println!("status: {}", sent.status);
```

### 4) Revoke API key (admin flow)

```rust
let token = client.login("admin@example.com", "secret").await?;
let out = client
    .revoke_api_key(&token.access_token, "f47ac10b-58cc-4372-a567-0e02b2c3d479")
    .await?;
println!("ok: {}", out.ok);
```

## Environment Variables for Examples

- `API_BASE` - API root (optional; default is built-in)
- `API_KEY_SECRET` - full API key secret string
- `TARGET_EMAIL` - recipient for send example
- `ADMIN_EMAIL` - admin email for login
- `ADMIN_PASSWORD` - admin password for login
- `API_KEY_ID` - UUID of key to revoke

## Run Examples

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

## Error Handling

The crate returns `ExmailError`:

- `InvalidInput` - empty/invalid arguments before request
- `Request` - HTTP/network layer failure
- `Api` - non-2xx status with response body
- `Json` - JSON parse error in API response
- `MissingField` - expected field is absent

Typical handling:

```rust
match client.api_key_info("msk_live_...").await {
    Ok(info) => println!("{:?}", info),
    Err(aexmail::ExmailError::Api { status, body }) => {
        eprintln!("API error {status}: {body}");
    }
    Err(e) => eprintln!("error: {e}"),
}
```

## Best Practices

- Keep API key and JWT secrets out of source code.
- Use environment variables or secret managers.
- Reuse one `ExmailClient` instance per app/service.
- Handle rate-limit fields from `/info` in high-load integrations.

## License

MIT OR Apache-2.0.

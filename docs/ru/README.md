# Документация AExmail (Русский)

Понятное руководство по Rust-крейту `aexmail`.

## Что такое AExmail

`aexmail` - это асинхронный Rust-клиент для Exmail HTTP API.  
Поддерживаются оба сценария авторизации:

- Логин по email/паролю: `POST /auth/login`
- Получение информации о ключе: `GET /info`
- Отправка письма по API-ключу: `POST /mail/send`
- Отзыв API-ключа по admin JWT: `POST /admin/api-keys/{id}/revoke`

Базовый URL по умолчанию:

`https://exmail.24ai-spbconsult.ru/api`

## Установка

Добавьте зависимость:

```toml
[dependencies]
aexmail = { path = "../AExmail" }
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

Если опубликуете крейт в crates.io, замените на версию.

## Быстрый старт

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

## Создание клиента

Выберите подходящий конструктор:

- `ExmailClient::new()` - базовый URL + таймаут 60 сек
- `ExmailClient::from_base_url(base_url)` - свой URL + таймаут 60 сек
- `ExmailClient::with_timeout(timeout)` - базовый URL + свой таймаут
- `ExmailClient::with_base_url_and_timeout(base_url, timeout)` - полная настройка

## Методы API

### 1) Логин и получение JWT

```rust
let login = client.login("admin@example.com", "secret").await?;
let jwt = login.access_token;
```

### 2) Информация о ключе

```rust
let info = client.api_key_info("msk_live_...").await?;
println!("remaining/min: {}", info.rate_limit.remaining_in_current_minute);
```

### 3) Отправка письма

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

### 4) Отзыв API-ключа (админский сценарий)

```rust
let token = client.login("admin@example.com", "secret").await?;
let out = client
    .revoke_api_key(&token.access_token, "f47ac10b-58cc-4372-a567-0e02b2c3d479")
    .await?;
println!("ok: {}", out.ok);
```

## Переменные окружения для примеров

- `API_BASE` - URL API (опционально; по умолчанию встроенный)
- `API_KEY_SECRET` - полный секрет API-ключа
- `TARGET_EMAIL` - получатель в примере отправки
- `ADMIN_EMAIL` - email админа для логина
- `ADMIN_PASSWORD` - пароль админа
- `API_KEY_ID` - UUID ключа для отзыва

## Запуск примеров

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

## Обработка ошибок

Крейт возвращает `ExmailError`:

- `InvalidInput` - невалидные аргументы до отправки запроса
- `Request` - ошибка HTTP/сети
- `Api` - ответ API с не-2xx статусом
- `Json` - ошибка парсинга JSON в ответе
- `MissingField` - в ответе отсутствует ожидаемое поле

Пример обработки:

```rust
match client.api_key_info("msk_live_...").await {
    Ok(info) => println!("{:?}", info),
    Err(aexmail::ExmailError::Api { status, body }) => {
        eprintln!("API error {status}: {body}");
    }
    Err(e) => eprintln!("error: {e}"),
}
```

## Рекомендации

- Не храните API-ключи и JWT в коде.
- Используйте переменные окружения или менеджер секретов.
- Переиспользуйте один экземпляр `ExmailClient` в сервисе.
- Учитывайте лимиты из `/info` при высокой нагрузке.

## Лицензия

MIT OR Apache-2.0.

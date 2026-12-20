<h1 align="center"><code>telepass</code></h1>

<p align="center">
  <strong>Verify, parse and sign Telegram Mini App launch data in Rust</strong>
</p>

<p align="center">
  <a href="https://crates.io/crates/telepass"><img src="https://img.shields.io/crates/v/telepass.svg?style=flat-square" alt="Latest version on crates.io"></a>
  <a href="https://docs.rs/telepass"><img src="https://img.shields.io/docsrs/telepass.svg?style=flat-square" alt="API documentation"></a>
  <a href="https://github.com/Timbermir/telepass/blob/HEAD/LICENSE"><img src="https://img.shields.io/crates/l/telepass.svg?style=flat-square" alt="MIT license"></a>
</p>

Pass the raw `Telegram.WebApp.initData` string to Telepass on your server. One call checks the signature and launch
time, then returns a typed `InitData` with the user, chat, and launch parameters Telegram sent.

## Choose a verifier

**Does this service already use the bot token?** If it does, HMAC is the simplest choice. If it only needs to
verify launches, use Ed25519 and keep the token out of that service.

| Where you verify launches               | Cargo feature         | What you supply       |
|-----------------------------------------|-----------------------|-----------------------|
| The backend that runs your bot          | [`hmac`](#hmac)       | Your secret bot token |
| A separate API or a third-party service | [`ed25519`](#ed25519) | Your numeric bot ID   |

Both methods check the launch time and return the same `InitData` type. HMAC verifies the `hash` using your bot
token. Ed25519 verifies the `signature` using Telegram’s public key, which Telepass includes.

Telepass 2.1 has **no default features**. [Parsing](#parse-without-verification) works out of the box.
Enable either verifier or both. The `hmac` feature also supports [signing test data](#sign-hmac-test-data).
The optional `utoipa` feature adds OpenAPI schemas.

## HMAC

Pass your [bot token](https://core.telegram.org/bots/webapps#validating-data-received-via-the-mini-app) to
`InitData::verify_hmac`. Keep the token on the server.

```toml
[dependencies]
telepass = { version = "2", features = ["hmac"] }
time = "0.3"
```

```rust
use telepass::{InitData, TelepassResult};
use time::Duration;

fn telegram_id(raw: &str, bot_token: &str) -> TelepassResult<Option<i64>> {
    let launch = InitData::verify_hmac(raw, bot_token, Duration::minutes(5))?;
    Ok(launch.user.map(|user| user.id))
}
```

## Ed25519

Read the expected bot ID from your server configuration. `InitData::verify_ed25519` uses
[Telegram’s production public key](https://core.telegram.org/bots/webapps#validating-data-for-third-party-use).

```toml
[dependencies]
telepass = { version = "2", features = ["ed25519"] }
time = "0.3"
```

```rust
use telepass::{InitData, TelepassResult};
use time::Duration;

fn telegram_id(raw: &str, bot_id: i64) -> TelepassResult<Option<i64>> {
    let launch = InitData::verify_ed25519(raw, bot_id, Duration::minutes(5))?;
    Ok(launch.user.map(|user| user.id))
}
```

## Handle the result

Both examples return the Telegram user ID when the launch includes
a [user](https://core.telegram.org/bots/webapps#webappinitdata).

| Result                        | What to do                                                         |
|-------------------------------|--------------------------------------------------------------------|
| `Ok(Some(id))`                | Look up the account linked to this Telegram ID.                    |
| `Ok(None)`                    | The launch is valid but has no user. Offer another way to sign in. |
| `Err(TelepassError::Expired)` | Ask the user to reopen the Mini App for fresh launch data.         |
| Other `Err`                   | Reject the sign-in attempt.                                        |

**Five minutes is an example.** Choose a maximum age for your app. Telepass rejects future timestamps. If a launch
should work only once, your server needs to track which launches it has accepted.

## Parse without verification

`InitData::parse_unverified` is available with no Cargo features. It decodes the query and parses Telegram's
field types, including a required `auth_date`. It preserves any supplied `hash` or `signature` without checking
either proof or the age of the launch. Use it for inspecting data. For sign-in, call a verifier on the original
query.

```rust
use telepass::{InitData, TelepassResult};

fn main() -> TelepassResult {
    let data = InitData::parse_unverified("auth_date=1700000000&start_param=007")?;
    assert_eq!(data.start_param.as_deref(), Some("007"));
    Ok(())
}
```

## Sign HMAC test data

Enable `hmac` for tests or local development. Supply a URL-encoded query with
`auth_date` and no `hash`. Telepass appends the hash to the original query. Use a dedicated test token and
only sign data you control.

```toml
[dev-dependencies]
telepass = { version = "2.1", features = ["hmac"] }
time = "0.3"
```

```rust
use telepass::{InitData, TelepassResult};
use time::{Duration, OffsetDateTime};

fn main() -> TelepassResult {
    let token = "telepass-test";
    let now = OffsetDateTime::now_utc().unix_timestamp();
    let raw = format!("auth_date={now}&query_id=0007");
    let signed = InitData::sign_hmac(&raw, token)?;
    let launch = InitData::verify_hmac(&signed, token, Duration::minutes(5))?;
    assert_eq!(launch.query_id.as_deref(), Some("0007"));
    Ok(())
}
```

Telegram holds the Ed25519 private key. A bot token can generate HMAC hashes only.

## Inside `InitData`

Need a display name, a chat, or a deep link parameter? Keep the
[`InitData`](https://docs.rs/telepass/latest/telepass/struct.InitData.html) returned by the verifier. Each verifier
populates only the proof it checked.

| Field                 | Rust type          | What it contains                                            |
|-----------------------|--------------------|-------------------------------------------------------------|
| `authentication_date` | `OffsetDateTime`   | Telegram’s `auth_date` timestamp                            |
| `can_send_after`      | `Option<Duration>` | How long the bot must wait before answering a Web App query |
| `user`                | `Option<User>`     | The person who opened the Mini App                          |
| `chat`                | `Option<Chat>`     | The chat the Mini App opened in                             |
| `start_param`         | `Option<String>`   | The launch parameter, preserving leading zeroes             |
| `hash`                | `Option<String>`   | HMAC-SHA256 digest in lowercase hex                         |
| `signature`           | `Option<String>`   | Ed25519 signature in unpadded Base64URL                     |

---

[API reference](https://docs.rs/telepass) · [Telegram Mini Apps](https://core.telegram.org/bots/webapps) · [MIT license](https://github.com/Timbermir/telepass/blob/HEAD/LICENSE)

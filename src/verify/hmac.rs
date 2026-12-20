use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use time::Duration;

use crate::{
    InitData,
    TelepassError,
    TelepassResult,
    verify::{Fields, auth_date, check_string, decode, parse}
};

fn mac(fields: &Fields, bot_token: &str) -> TelepassResult<Hmac<Sha256>> {
    if bot_token.is_empty() {
        return Err(TelepassError::SignInvalid);
    }
    let mut key = Hmac::<Sha256>::new_from_slice(b"WebAppData")?;
    key.update(bot_token.as_bytes());
    let mut mac = Hmac::<Sha256>::new_from_slice(&key.finalize().into_bytes())?;
    mac.update(check_string(fields).as_bytes());
    Ok(mac)
}

impl InitData {
    /// Appends a lowercase HMAC-SHA256 `hash` to the original URL-encoded
    /// query.
    ///
    /// Requires the `hmac` feature. Supply an unsigned `raw` query with an
    /// `auth_date` and a dedicated test `bot_token`. The timestamp is
    /// preserved, so fixtures can represent expired launches.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use telepass::InitData;
    ///
    /// let query = "auth_date=1700000000&query_id=007";
    /// let signed = InitData::sign_hmac(query, "test-token")?;
    /// assert!(signed.starts_with("auth_date=1700000000&query_id=007&hash="));
    /// # Ok::<(), telepass::TelepassError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error for an empty token, missing or invalid `auth_date`,
    /// duplicate or malformed keys, or an existing `hash`.
    pub fn sign_hmac(raw: &str, bot_token: &str) -> TelepassResult<String> {
        let fields = decode(raw)?;
        auth_date(&fields)?;
        if fields.contains_key("hash") {
            return Err(TelepassError::UnexpectedFormat);
        }
        let hash = const_hex::encode(mac(&fields, bot_token)?.finalize().into_bytes());
        Ok(format!("{raw}&hash={hash}"))
    }

    /// Verifies the raw launch query with your bot token and checks its age.
    ///
    /// Requires the `hmac` feature. Pass the original
    /// `Telegram.WebApp.initData` as `raw`. The returned launch contains
    /// the verified lowercase `hash`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use telepass::{InitData, TelepassResult, User};
    /// use time::Duration;
    ///
    /// fn launch_user(raw: &str, bot_token: &str) -> TelepassResult<Option<User>> {
    ///     let launch = InitData::verify_hmac(raw, bot_token, Duration::minutes(5))?;
    ///     Ok(launch.user)
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error for a negative `max_age`, malformed data, a missing or
    /// invalid hash, an empty token, or a missing, invalid, or future
    /// timestamp. A launch older than `max_age` returns
    /// [`TelepassError::Expired`].
    pub fn verify_hmac(raw: &str, bot_token: &str, max_age: Duration) -> TelepassResult<Self> {
        let (fields, date, hash) = parse(raw, max_age, "hash")?;
        if hash.len() != 64 {
            return Err(TelepassError::SignInvalid);
        }
        let expected = const_hex::decode_to_array::<_, 32>(&hash)?;
        mac(&fields, bot_token)?.verify_slice(&expected)?;
        Self::from_fields(fields, date, Some(hash.to_ascii_lowercase()), None)
    }
}

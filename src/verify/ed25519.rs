use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD_INDIFFERENT};
use ed25519_dalek::{Signature, VerifyingKey};
use time::Duration;

use crate::{
    InitData,
    TelepassResult,
    verify::{check_string, parse}
};

impl InitData {
    /// Verifies the raw launch query with Telegram's production public key and
    /// checks its age.
    ///
    /// Requires the `ed25519` feature. Pass the original
    /// `Telegram.WebApp.initData` as `raw` and the expected numeric
    /// `bot_id` from your configuration. The returned launch contains the
    /// verified `signature` in unpadded Base64URL.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use telepass::{InitData, TelepassResult, User};
    /// use time::Duration;
    ///
    /// fn launch_user(raw: &str, bot_id: i64) -> TelepassResult<Option<User>> {
    ///     let launch = InitData::verify_ed25519(raw, bot_id, Duration::minutes(5))?;
    ///     Ok(launch.user)
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error for a negative `max_age`, malformed data, a missing or
    /// invalid signature, or a missing, invalid, or future timestamp.
    /// A launch older than `max_age` returns [`crate::TelepassError::Expired`].
    pub fn verify_ed25519(raw: &str, bot_id: i64, max_age: Duration) -> TelepassResult<Self> {
        const PRODUCTION_KEY: &str =
            "e7bf03a2fa4602af4580703d88dda5bb59f32ed8b02a56c187fe7d34caed242d";

        let (mut fields, date, encoded) = parse(raw, max_age, "signature")?;
        fields.remove("hash");
        let signature = Signature::from_slice(&URL_SAFE_NO_PAD_INDIFFERENT.decode(&encoded)?)?;
        let key = VerifyingKey::from_bytes(&const_hex::decode_to_array(PRODUCTION_KEY)?)?;
        let message = format!("{bot_id}:WebAppData\n{}", check_string(&fields));
        key.verify_strict(message.as_bytes(), &signature)?;
        let signature = URL_SAFE_NO_PAD_INDIFFERENT.encode(signature.to_bytes());
        Self::from_fields(fields, date, None, Some(signature))
    }
}

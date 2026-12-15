use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use time::Duration;

use crate::{
    InitData,
    TelepassError,
    TelepassResult,
    verify::{check_string, parse}
};

impl InitData {
    pub fn verify_hmac(raw: &str, bot_token: &str, max_age: Duration) -> TelepassResult<Self> {
        let (fields, date, hash) = parse(raw, max_age, "hash")?;
        if bot_token.is_empty() || hash.len() != 64 {
            return Err(TelepassError::SignInvalid);
        }
        let expected = const_hex::decode_to_array::<_, 32>(&hash)?;
        let mut key = Hmac::<Sha256>::new_from_slice(b"WebAppData")?;
        key.update(bot_token.as_bytes());
        let mut mac = Hmac::<Sha256>::new_from_slice(&key.finalize().into_bytes())?;
        mac.update(check_string(&fields).as_bytes());
        mac.verify_slice(&expected)?;
        Self::from_fields(fields, date, Some(hash.to_ascii_lowercase()), None)
    }
}

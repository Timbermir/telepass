use std::num::ParseIntError;

/// The result of a Telepass operation, with [`TelepassError`] on failure.
pub type TelepassResult<T = ()> = Result<T, TelepassError>;

/// An error while decoding, signing, or verifying a launch.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum TelepassError {
    /// The query omitted `auth_date`.
    #[error("Missing auth_date")]
    AuthDateMissing,
    /// The timestamp is invalid or falls in the future during verification.
    #[error("Invalid auth_date")]
    AuthDateInvalid,
    /// The required hash or signature is empty or missing.
    #[error("Missing signature or hash")]
    SignMissing,
    /// The proof is malformed, verification failed, or the bot token is empty.
    #[error("Invalid signature")]
    SignInvalid,
    /// The query has a duplicate key, a malformed field, or a hash already
    /// present during signing.
    #[error("Invalid init data")]
    UnexpectedFormat,
    /// The launch is older than the allowed maximum age.
    #[error("Init data expired")]
    Expired,
    /// The caller supplied a negative maximum age.
    #[error("Invalid maximum age")]
    InvalidMaxAge
}

impl From<ParseIntError> for TelepassError {
    fn from(_: ParseIntError) -> Self {
        Self::AuthDateInvalid
    }
}

impl From<time::error::ComponentRange> for TelepassError {
    fn from(_: time::error::ComponentRange) -> Self {
        Self::AuthDateInvalid
    }
}

impl From<serde_json::Error> for TelepassError {
    fn from(_: serde_json::Error) -> Self {
        Self::UnexpectedFormat
    }
}

#[cfg(any(feature = "hmac", feature = "ed25519"))]
macro_rules! invalid_signature {
    ($($error:ty),+) => {
        $(impl From<$error> for TelepassError {
            fn from(_: $error) -> Self {
                Self::SignInvalid
            }
        })+
    };
}

#[cfg(any(feature = "hmac", feature = "ed25519"))]
invalid_signature!(const_hex::FromHexError);
#[cfg(feature = "hmac")]
invalid_signature!(hmac::digest::InvalidLength, hmac::digest::MacError);
#[cfg(feature = "ed25519")]
invalid_signature!(base64::DecodeError, ed25519_dalek::SignatureError);

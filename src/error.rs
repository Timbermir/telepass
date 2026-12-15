use std::num::ParseIntError;

pub type TelepassResult<T = ()> = Result<T, TelepassError>;

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum TelepassError {
    #[error("Missing auth_date")]
    AuthDateMissing,
    #[error("Invalid auth_date")]
    AuthDateInvalid,
    #[error("Missing signature or hash")]
    SignMissing,
    #[error("Invalid signature")]
    SignInvalid,
    #[error("Invalid init data")]
    UnexpectedFormat,
    #[error("Init data expired")]
    Expired,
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

macro_rules! invalid_signature {
    ($($error:ty),+) => {
        $(impl From<$error> for TelepassError {
            fn from(_: $error) -> Self {
                Self::SignInvalid
            }
        })+
    };
}

invalid_signature!(const_hex::FromHexError);
#[cfg(feature = "hmac")]
invalid_signature!(hmac::digest::InvalidLength, hmac::digest::MacError);
#[cfg(feature = "ed25519")]
invalid_signature!(base64::DecodeError, ed25519_dalek::SignatureError);

#[cfg(feature = "ed25519")]
mod ed25519;
#[cfg(feature = "hmac")]
mod hmac;

use std::collections::BTreeMap;

use serde::{Deserialize, de::DeserializeOwned};
use time::{Duration, OffsetDateTime};
use url::form_urlencoded;

use crate::{ChatType, InitData, TelepassError, TelepassResult};

type Fields = BTreeMap<String, String>;

impl InitData {
    /// Decodes the raw URL-encoded launch query without checking its age or
    /// signature.
    ///
    /// Available without Cargo features. The returned fields, including any
    /// `hash` and `signature`, are untrusted. Use this for inspection only.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use telepass::InitData;
    ///
    /// let launch = InitData::parse_unverified("auth_date=1700000000&start_param=007")?;
    /// assert_eq!(launch.start_param.as_deref(), Some("007"));
    /// # Ok::<(), telepass::TelepassError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`TelepassError::AuthDateMissing`] or
    /// [`TelepassError::AuthDateInvalid`] for a missing or invalid
    /// `auth_date`, and [`TelepassError::UnexpectedFormat`] for duplicate
    /// keys or malformed fields.
    pub fn parse_unverified(raw: &str) -> TelepassResult<Self> {
        let mut fields = decode(raw)?;
        let date = auth_date(&fields)?;
        let hash = fields.remove("hash");
        let signature = fields.remove("signature");
        Self::from_fields(fields, date, hash, signature)
    }

    fn from_fields(
        mut fields: Fields,
        authentication_date: OffsetDateTime,
        hash: Option<String>,
        signature: Option<String>
    ) -> TelepassResult<Self> {
        let can_send_after = json(fields.get("can_send_after"))?.map(Duration::seconds);
        if can_send_after.is_some_and(|delay| delay.is_negative()) {
            return Err(TelepassError::UnexpectedFormat);
        }
        Ok(Self {
            authentication_date,
            can_send_after,
            chat: json(fields.get("chat"))?,
            chat_type: fields
                .remove("chat_type")
                .map(|value| ChatType::deserialize(serde_json::Value::String(value)))
                .transpose()?,
            chat_instance: fields.remove("chat_instance"),
            hash,
            signature,
            query_id: fields.remove("query_id"),
            chat_join_request_query_id: fields.remove("chat_join_request_query_id"),
            receiver: json(fields.get("receiver"))?,
            start_param: fields.remove("start_param"),
            user: json(fields.get("user"))?
        })
    }
}

fn json<T: DeserializeOwned>(value: Option<&String>) -> TelepassResult<Option<T>> {
    Ok(value.map(|value| serde_json::from_str(value)).transpose()?)
}

fn decode(raw: &str) -> TelepassResult<Fields> {
    let mut fields = BTreeMap::new();
    for (name, value) in form_urlencoded::parse(raw.as_bytes()) {
        if name.is_empty()
            || name.contains(['\n', '='])
            || value.contains('\n')
            || fields.insert(name.into_owned(), value.into_owned()).is_some()
        {
            return Err(TelepassError::UnexpectedFormat);
        }
    }

    Ok(fields)
}

fn auth_date(fields: &Fields) -> TelepassResult<OffsetDateTime> {
    let date = fields.get("auth_date").ok_or(TelepassError::AuthDateMissing)?.parse::<i64>()?;
    if date < 0 {
        return Err(TelepassError::AuthDateInvalid);
    }
    Ok(OffsetDateTime::from_unix_timestamp(date)?)
}

#[cfg(any(feature = "hmac", feature = "ed25519"))]
fn parse(
    raw: &str,
    max_age: Duration,
    proof: &str
) -> TelepassResult<(Fields, OffsetDateTime, String)> {
    if max_age.is_negative() {
        return Err(TelepassError::InvalidMaxAge);
    }
    let mut fields = decode(raw)?;
    let proof =
        fields.remove(proof).filter(|value| !value.is_empty()).ok_or(TelepassError::SignMissing)?;
    let authentication_date = auth_date(&fields)?;
    let age = OffsetDateTime::now_utc() - authentication_date;
    if age.is_negative() {
        return Err(TelepassError::AuthDateInvalid);
    }
    if age > max_age {
        return Err(TelepassError::Expired);
    }
    Ok((fields, authentication_date, proof))
}

#[cfg(any(feature = "hmac", feature = "ed25519"))]
fn check_string(fields: &Fields) -> String {
    let mut message = String::new();
    for (name, value) in fields {
        if !message.is_empty() {
            message.push('\n');
        }
        message.push_str(name);
        message.push('=');
        message.push_str(value);
    }
    message
}

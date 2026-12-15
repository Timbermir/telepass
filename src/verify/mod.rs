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

fn json<T: DeserializeOwned>(value: Option<&String>) -> serde_json::Result<Option<T>> {
    value.map(|value| serde_json::from_str(value)).transpose()
}

fn parse(
    raw: &str,
    max_age: Duration,
    proof: &str
) -> TelepassResult<(Fields, OffsetDateTime, String)> {
    if max_age.is_negative() {
        return Err(TelepassError::InvalidMaxAge);
    }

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

    let proof =
        fields.remove(proof).filter(|value| !value.is_empty()).ok_or(TelepassError::SignMissing)?;
    let date = fields.get("auth_date").ok_or(TelepassError::AuthDateMissing)?.parse::<i64>()?;
    let authentication_date = OffsetDateTime::from_unix_timestamp(date)?;
    let age = OffsetDateTime::now_utc() - authentication_date;
    if date < 0 || age.is_negative() {
        return Err(TelepassError::AuthDateInvalid);
    }
    if age > max_age {
        return Err(TelepassError::Expired);
    }
    Ok((fields, authentication_date, proof))
}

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

#![cfg(feature = "hmac")]

use hmac::{Hmac, KeyInit, Mac};
use insta::assert_json_snapshot;
use serde_json::json;
use sha2::Sha256;
use telepass::{InitData, TelepassError};
use time::{Duration, OffsetDateTime};
use url::form_urlencoded::Serializer;

const TOKEN: &str = "telepass-test";
const MAX_AGE: Duration = Duration::minutes(5);

fn now() -> i64 {
    OffsetDateTime::now_utc().unix_timestamp()
}

fn signed(date: i64, fields: &[(&str, &str)]) -> String {
    let date = date.to_string();
    let mut query = Serializer::new(String::new());
    let mut lines = vec![format!("auth_date={date}")];
    for (name, value) in fields {
        query.append_pair(name, value);
        lines.push(format!("{name}={value}"));
    }
    lines.sort();
    let mut key = Hmac::<Sha256>::new_from_slice(b"WebAppData").unwrap();
    key.update(TOKEN.as_bytes());
    let mut mac = Hmac::<Sha256>::new_from_slice(&key.finalize().into_bytes()).unwrap();
    mac.update(lines.join("\n").as_bytes());
    query.append_pair("hash", &const_hex::encode(mac.finalize().into_bytes()));
    query.append_pair("auth_date", &date);
    query.finish()
}

#[test]
fn verifies_a_launch_and_preserves_telegram_field_types() {
    let date = now();
    let raw = signed(date, &[
        (
            "user",
            r#"{"id":5000000001,"first_name":"Анна & Ия","photo_url":"https://example.org/avatar.jpg","is_premium":true}"#
        ),
        ("start_param", "false"),
        ("query_id", "123"),
        ("chat_type", "group"),
        ("chat_instance", "00123"),
        ("chat_join_request_query_id", "0007"),
        ("receiver", r#"{"id":42,"first_name":"Alex"}"#),
        (
            "chat",
            r#"{"id":-42,"type":"group","title":"Test","photo_url":"https://example.org/group.jpg"}"#
        ),
        ("can_send_after", "10"),
        ("signature", "signed-extra-field")
    ]);
    let data = InitData::verify_hmac(&raw, TOKEN, MAX_AGE).unwrap();
    assert!(data.hash.is_some() && data.signature.is_none());
    assert_eq!(data.authentication_date.unix_timestamp(), date);
    assert_eq!(data.can_send_after, Some(Duration::seconds(10)));
    assert_eq!(
        data.user.as_ref().unwrap().avatar_url.as_ref().unwrap().host_str(),
        Some("example.org")
    );
    assert_json_snapshot!(data, { ".auth_date" => "[date]", ".hash" => "[hash]" }, @r#"
    {
      "auth_date": "[date]",
      "can_send_after": 10,
      "chat": {
        "id": -42,
        "type": "group",
        "title": "Test",
        "photo_url": "https://example.org/group.jpg"
      },
      "chat_type": "group",
      "chat_instance": "00123",
      "hash": "[hash]",
      "query_id": "123",
      "chat_join_request_query_id": "0007",
      "receiver": {
        "id": 42,
        "first_name": "Alex"
      },
      "start_param": "false",
      "user": {
        "id": 5000000001,
        "first_name": "Анна & Ия",
        "photo_url": "https://example.org/avatar.jpg",
        "is_premium": true
      }
    }
    "#);
    assert_eq!(
        InitData::verify_hmac(&raw.replace("00123", "123"), TOKEN, MAX_AGE).unwrap_err(),
        TelepassError::SignInvalid
    );
}

#[test]
fn a_valid_launch_can_omit_user_and_chat() {
    let data = InitData::verify_hmac(&signed(now(), &[]), TOKEN, MAX_AGE).unwrap();
    assert!(data.user.is_none() && data.chat.is_none() && data.can_send_after.is_none());
}

#[test]
fn rejects_invalid_dates_and_hashes() {
    assert_eq!(
        InitData::verify_hmac(&signed(now(), &[]), TOKEN, Duration::seconds(-1)).unwrap_err(),
        TelepassError::InvalidMaxAge
    );
    for (raw, expected) in [
        ("auth_date=1".into(), TelepassError::SignMissing),
        ("hash=abc".into(), TelepassError::AuthDateMissing),
        ("hash=abc&auth_date=no".into(), TelepassError::AuthDateInvalid),
        (signed(now() - 3600, &[]), TelepassError::Expired),
        (signed(now() + 3600, &[]), TelepassError::AuthDateInvalid),
        (signed(-1, &[]), TelepassError::AuthDateInvalid),
        (signed(now(), &[("can_send_after", "-1")]), TelepassError::UnexpectedFormat),
        (signed(i64::MAX, &[]), TelepassError::AuthDateInvalid),
        (
            signed(now(), &[("query_id", "one"), ("query_id", "two")]),
            TelepassError::UnexpectedFormat
        )
    ] {
        assert_eq!(InitData::verify_hmac(&raw, TOKEN, MAX_AGE).unwrap_err(), expected);
    }
    assert_eq!(
        InitData::verify_hmac(&signed(now(), &[]), "other-test-bot", MAX_AGE).unwrap_err(),
        TelepassError::SignInvalid
    );
}

#[test]
fn malformed_profile_fields_are_rejected() {
    let profile = json!({"id": 1, "first_name":"Test", "photo_url":"not a URL"});
    for user in ["{", &profile.to_string()] {
        let raw = signed(now(), &[("user", user)]);
        assert_eq!(
            InitData::verify_hmac(&raw, TOKEN, MAX_AGE).unwrap_err(),
            TelepassError::UnexpectedFormat
        );
    }
}

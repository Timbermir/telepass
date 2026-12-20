#![cfg(feature = "hmac")]

use telepass::{InitData, TelepassError};
use time::Duration;

const TOKEN: &str = "telepass-test";

#[test]
fn signs_decoded_fields_and_preserves_the_original_query() {
    let raw = concat!(
        "query_id=0007&extra=a%2Bb%3Dc&auth_date=1700000000&start_param=hello+world",
        "&user=%7B%22id%22%3A42%2C%22first_name%22%3A%22%D0%98%D1%8F%20%26%20Jo%22%7D"
    );
    let hash = "91133834a2ae45588ad47ddbdaebfa877af83e2c333d325c4b13966d8cf41a95";
    let signed = InitData::sign_hmac(raw, TOKEN).unwrap();
    assert_eq!(signed, format!("{raw}&hash={hash}"));
    let launch = InitData::verify_hmac(&signed, TOKEN, Duration::MAX).unwrap();
    assert_eq!(launch.user.unwrap().first_name, "Ия & Jo");
    assert_eq!(launch.hash.as_deref(), Some(hash));
}

#[test]
fn signing_rejects_invalid_input_and_existing_hashes() {
    for (raw, expected) in [
        ("query_id=123", TelepassError::AuthDateMissing),
        ("auth_date=abc", TelepassError::AuthDateInvalid),
        ("auth_date=1&hash=abc", TelepassError::UnexpectedFormat),
        ("auth_date=1&x=one&x=two", TelepassError::UnexpectedFormat),
        ("auth_date=1&x=a%0Ab", TelepassError::UnexpectedFormat)
    ] {
        assert_eq!(InitData::sign_hmac(raw, TOKEN).unwrap_err(), expected);
    }
    assert_eq!(InitData::sign_hmac("auth_date=1", "").unwrap_err(), TelepassError::SignInvalid);
}

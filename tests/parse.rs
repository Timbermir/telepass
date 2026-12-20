use telepass::{InitData, TelepassError};
use time::Duration;

#[test]
fn parsing_is_available_without_a_proof_or_freshness_check() {
    let data = InitData::parse_unverified(concat!(
        "auth_date=1&chat_instance=0007&can_send_after=10",
        "&user=%7B%22id%22%3A42%2C%22first_name%22%3A%22Jo+%26+Ann%22%7D"
    ))
    .unwrap();
    assert_eq!(data.authentication_date.unix_timestamp(), 1);
    assert_eq!(data.chat_instance.as_deref(), Some("0007"));
    assert_eq!(data.can_send_after, Some(Duration::seconds(10)));
    assert_eq!(data.user.unwrap().first_name, "Jo & Ann");
    assert!(data.hash.is_none() && data.signature.is_none());
}

#[test]
fn parsing_preserves_unverified_proofs_verbatim() {
    let data = InitData::parse_unverified("auth_date=1&hash=ABCD&signature=abc%3D").unwrap();
    assert_eq!(data.hash.as_deref(), Some("ABCD"));
    assert_eq!(data.signature.as_deref(), Some("abc="));
}

#[test]
fn launch_equality_uses_decoded_values() {
    let launch = InitData::parse_unverified("auth_date=1&start_param=hello+world").unwrap();
    let reordered = InitData::parse_unverified("start_param=hello%20world&auth_date=1").unwrap();
    let different = InitData::parse_unverified("auth_date=1&start_param=hello%2Bworld").unwrap();
    assert_eq!(launch, reordered);
    assert_ne!(launch, different);
}

#[test]
fn parsing_rejects_invalid_fields() {
    for (raw, expected) in [
        ("user=foo", TelepassError::AuthDateMissing),
        ("auth_date=-1", TelepassError::AuthDateInvalid),
        ("auth_date=abc", TelepassError::AuthDateInvalid),
        ("auth_date=1&auth_date=2", TelepassError::UnexpectedFormat),
        ("auth_date=1&user=%7B", TelepassError::UnexpectedFormat),
        ("auth_date=1&can_send_after=-1", TelepassError::UnexpectedFormat)
    ] {
        assert_eq!(InitData::parse_unverified(raw).unwrap_err(), expected);
    }
}

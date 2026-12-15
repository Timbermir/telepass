#![cfg(feature = "ed25519")]

use telepass::{InitData, TelepassError};
use time::Duration;

const BOT_ID: i64 = 7_342_037_359;
const LAUNCH: &str = concat!(
    "user=%7B%22id%22%3A279058397%2C%22first_name%22%3A%22Vladislav%20%2B%20-%20%3F%20%5C%2F%22%2C%22last_name%22%3A%22Kibenko%22%2C%22username%22%3A%22vdkfrost%22%2C%22language_code%22%3A%22ru%22%2C%22is_premium%22%3Atrue%2C%22allows_write_to_pm%22%3Atrue%2C%22photo_url%22%3A%22https%3A%5C%2F%5C%2Ft.me%5C%2Fi%5C%2Fuserpic%5C%2F320%5C%2F4FPEE4tmP3ATHa57u6MqTDih13LTOiMoKoLDRG4PnSA.svg%22%7D",
    "&chat_instance=8134722200314281151",
    "&chat_type=private",
    "&auth_date=1733584787",
    "&hash=2174df5b000556d044f3f020384e879c8efcab55ddea2ced4eb752e93e7080d6",
    "&signature=zL-ucjNyREiHDE8aihFwpfR9aggP2xiAo3NSpfe-p7IbCisNlDKlo7Kb6G4D0Ao2mBrSgEk4maLSdv6MLIlADQ"
);

#[test]
fn verifies_telegrams_public_example_with_either_padding() {
    let data = InitData::verify_ed25519(LAUNCH, BOT_ID, Duration::MAX).unwrap();
    assert_eq!(data.user.unwrap().id, 279_058_397);
    assert_eq!(data.authentication_date.unix_timestamp(), 1_733_584_787);
    assert!(data.hash.is_none());
    let (fields, signature) = LAUNCH.split_once("&signature=").unwrap();
    assert_eq!(data.signature.as_deref(), Some(signature));

    let (fields, _) = fields.split_once("&hash=").unwrap();
    let padded = format!("{fields}&signature={signature}%3D%3D");
    let data = InitData::verify_ed25519(&padded, BOT_ID, Duration::MAX).unwrap();
    assert_eq!(data.signature.as_deref(), Some(signature));
}

#[test]
fn rejects_wrong_bot_changed_fields_and_expired_launches() {
    assert_eq!(
        InitData::verify_ed25519(LAUNCH, BOT_ID + 1, Duration::MAX).unwrap_err(),
        TelepassError::SignInvalid
    );
    assert_eq!(
        InitData::verify_ed25519(LAUNCH, BOT_ID, Duration::minutes(5)).unwrap_err(),
        TelepassError::Expired
    );
    for raw in [LAUNCH.replace("private", "group"), format!("{LAUNCH}&extra=1")] {
        assert_eq!(
            InitData::verify_ed25519(&raw, BOT_ID, Duration::MAX).unwrap_err(),
            TelepassError::SignInvalid
        );
    }
}

#[test]
fn requires_a_valid_signature_even_when_hash_is_present() {
    let (fields, _) = LAUNCH.split_once("&signature=").unwrap();
    for (raw, expected) in [
        (fields.to_owned(), TelepassError::SignMissing),
        (format!("{fields}&signature=***"), TelepassError::SignInvalid),
        (format!("{fields}&signature=AAAA"), TelepassError::SignInvalid),
        (format!("{LAUNCH}&signature=AAAA"), TelepassError::UnexpectedFormat)
    ] {
        assert_eq!(InitData::verify_ed25519(&raw, BOT_ID, Duration::MAX).unwrap_err(), expected);
    }
}

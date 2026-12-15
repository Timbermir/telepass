mod error;
#[cfg(any(feature = "hmac", feature = "ed25519"))]
mod verify;

pub use error::{TelepassError, TelepassResult};
use serde::{Deserialize, Serialize};
use serde_with::{As, DurationSeconds, TimestampSeconds, skip_serializing_none};
use time::{Duration, OffsetDateTime};
use url::Url;

#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug, Clone)]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
pub struct InitData {
    #[serde(rename = "auth_date", with = "As::<TimestampSeconds>")]
    #[cfg_attr(feature = "utoipa", schema(value_type = i64))]
    pub authentication_date: OffsetDateTime,
    #[serde(default, with = "As::<Option<DurationSeconds<i64>>>")]
    #[cfg_attr(feature = "utoipa", schema(value_type = Option<u64>))]
    pub can_send_after: Option<Duration>,
    pub chat: Option<Chat>,
    pub chat_type: Option<ChatType>,
    pub chat_instance: Option<String>,
    pub hash: Option<String>,
    pub signature: Option<String>,
    pub query_id: Option<String>,
    pub chat_join_request_query_id: Option<String>,
    pub receiver: Option<User>,
    pub start_param: Option<String>,
    pub user: Option<User>
}

#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug, Clone)]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
pub struct User {
    pub id: i64,
    pub username: Option<String>,
    pub first_name: String,
    pub last_name: Option<String>,
    #[serde(rename = "photo_url")]
    pub avatar_url: Option<Url>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_premium: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_bot: bool,
    pub language_code: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub added_to_attachment_menu: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub allows_write_to_pm: bool
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
pub enum ChatType {
    Sender,
    Private,
    Group,
    Supergroup,
    Channel
}

#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug, Clone)]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
pub struct Chat {
    pub id: i64,
    #[serde(rename = "type")]
    pub chat_type: ChatType,
    pub title: String,
    pub username: Option<String>,
    #[serde(rename = "photo_url")]
    pub avatar_url: Option<Url>
}

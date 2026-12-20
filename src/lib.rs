#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(
    any(not(doctest), all(feature = "hmac", feature = "ed25519")),
    doc = include_str!("../README.md")
)]

mod error;
mod verify;

pub use error::{TelepassError, TelepassResult};
use serde::{Deserialize, Serialize};
use serde_with::{As, DurationSeconds, TimestampSeconds, skip_serializing_none};
use time::{Duration, OffsetDateTime};
use url::Url;
#[cfg(feature = "utoipa")]
use utoipa::ToSchema;

/// [Telegram launch data](https://core.telegram.org/bots/webapps#webappinitdata)
/// decoded from `Telegram.WebApp.initData`.
///
/// For authentication, use `verify_hmac` or `verify_ed25519`. Only the proof
/// checked by that verifier is populated. [`Self::parse_unverified`] preserves
/// both supplied proofs without authenticating them.
#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "utoipa", derive(ToSchema))]
pub struct InitData {
    /// When the Mini App opened, decoded from the Unix timestamp `auth_date`.
    #[serde(rename = "auth_date", with = "As::<TimestampSeconds>")]
    #[cfg_attr(feature = "utoipa", schema(value_type = i64))]
    pub authentication_date: OffsetDateTime,
    /// Delay in seconds before the bot can reply with `answerWebAppQuery`.
    #[serde(default, with = "As::<Option<DurationSeconds<i64>>>")]
    #[cfg_attr(feature = "utoipa", schema(value_type = Option<u64>))]
    pub can_send_after: Option<Duration>,
    /// Group, supergroup, or channel for an attachment-menu launch or a join
    /// request.
    pub chat: Option<Chat>,
    /// Kind of chat where the user opened a direct link.
    pub chat_type: Option<ChatType>,
    /// Opaque identifier for the chat where the user opened a direct link.
    /// This is distinct from [`Chat::id`].
    pub chat_instance: Option<String>,
    /// HMAC-SHA256 hash. HMAC verification returns lowercase hex.
    pub hash: Option<String>,
    /// Telegram's Ed25519 signature. Ed25519 verification returns unpadded
    /// Base64URL.
    pub signature: Option<String>,
    /// Session ID for [`answerWebAppQuery`](https://core.telegram.org/bots/api#answerwebappquery).
    pub query_id: Option<String>,
    /// Query ID for [`answerChatJoinRequestQuery`](https://core.telegram.org/bots/api#answerchatjoinrequestquery).
    pub chat_join_request_query_id: Option<String>,
    /// The other participant in a private chat when launched from the
    /// attachment menu.
    pub receiver: Option<User>,
    /// The `startapp` or `startattach` value from a launch link, including
    /// leading zeroes.
    pub start_param: Option<String>,
    /// The user who opened the Mini App.
    pub user: Option<User>
}

/// A [Telegram user or bot](https://core.telegram.org/bots/webapps#webappuser).
///
/// Boolean flags default to `false` when Telegram omits them.
#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "utoipa", derive(ToSchema))]
pub struct User {
    /// Telegram identifier of the user or bot. It can exceed 32 bits.
    pub id: i64,
    /// Public username, if the account has one.
    pub username: Option<String>,
    /// First name of the user or bot.
    pub first_name: String,
    /// Last name, if provided.
    pub last_name: Option<String>,
    /// JPEG or SVG profile picture from Telegram's `photo_url` field.
    #[serde(rename = "photo_url")]
    pub avatar_url: Option<Url>,
    /// Whether the user has Telegram Premium.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_premium: bool,
    /// Whether the account is a bot. Telegram supplies this flag only for
    /// [`InitData::receiver`].
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_bot: bool,
    /// IETF language tag for the user who launched the Mini App.
    pub language_code: Option<String>,
    /// Whether the user added the bot to the attachment menu.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub added_to_attachment_menu: bool,
    /// Whether the user allowed the bot to send them private messages.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub allows_write_to_pm: bool
}

/// The chat context of a Mini App launch.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "utoipa", derive(ToSchema))]
pub enum ChatType {
    /// A direct link opened in the user's own chat.
    Sender,
    /// A private conversation with another account.
    Private,
    /// A group chat.
    Group,
    /// A supergroup.
    Supergroup,
    /// A channel.
    Channel
}

/// A [Telegram chat](https://core.telegram.org/bots/webapps#webappchat) associated with a launch.
#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "utoipa", derive(ToSchema))]
pub struct Chat {
    /// Telegram chat identifier. It can exceed 32 bits.
    pub id: i64,
    /// The chat's `type`, one of group, supergroup, or channel.
    #[serde(rename = "type")]
    pub chat_type: ChatType,
    /// Display name of the chat.
    pub title: String,
    /// Public username of the chat, if available.
    pub username: Option<String>,
    /// JPEG or SVG chat picture from `photo_url`, available for attachment-menu
    /// launches.
    #[serde(rename = "photo_url")]
    pub avatar_url: Option<Url>
}

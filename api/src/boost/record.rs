//! Keysend boost records (Rainbrook ADR 0023 and musicindex ADR 0146).
use super::plan::BoostPart;
use crate::url::is_private_key;
use musicindex_relay_client::live_value::{LiveValuePayload, PayloadKind};
use serde::{Deserialize, Serialize};
use serde_json::json;
use url::Url;

/// The bLIP-10 record type.
pub const RECORD_TYPE: u64 = 7_629_169;
/// The app name when the app supplies empty text.
pub const DEFAULT_APP_NAME: &str = "Rainbrook";

/// The boost action (`boost` or `auto`).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoostAction {
    Boost,
    Auto,
}

/// The sender texts supplied by the app.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BoostSender {
    pub message: Option<String>,
    pub sender_name: Option<String>,
    pub app_name: String,
    /// The version of the app.
    pub app_version: Option<String>,
}

/// The source of the show of a boost (musicindex ADR 0146 R-BOOSTSONG-2 item 1).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoostShowSource {
    /// The live item that plays.
    LiveItem,
    /// The last show payload of the stream that plays.
    ShowPayload,
    /// The station that plays.
    Station,
    /// The feed of the episode that plays.
    Episode,
}

/// The show of a boost and its source (musicindex ADR 0146 R-BOOSTSONG-2).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BoostShow {
    pub title: String,
    pub source: BoostShowSource,
}

/// The feed that the record names
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BoostFeed {
    /// The feed key of the phone. A private feed has a private key.
    pub key: String,
    /// The RSS URL of the feed.
    pub url: String,
}

/// The values shared by each part and retry of one boost.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BoostContext {
    pub action: BoostAction,
    pub uuid: String,
    /// The show that plays (musicindex ADR 0146 R-BOOSTSONG-2 item 5).
    pub show: Option<BoostShow>,
    /// The index feed title of the song payload, kept by its feed GUID
    /// (musicindex ADR 0146 R-BOOSTSONG-3 item 2).
    pub song_feed_title: Option<String>,
    /// The feed that the record names. For a song, this is the feed of the song.
    pub feed: Option<BoostFeed>,
    /// The playback position in seconds. The app gives none for a live stream and for a song in an episode.
    pub position_seconds: Option<f64>,
}

/// Gives the show of a boost: the first source with a title
/// (musicindex ADR 0146 R-BOOSTSONG-2 item 1).
///
/// The app gives the `feed_title` of the live item that plays, the title of
/// the kept show payload and the name of the station that plays. A station
/// that is only selected in the list does not play.
#[must_use]
pub fn boost_show(
    live_item_title: Option<&str>,
    show_payload_title: Option<&str>,
    playing_station_name: Option<&str>,
) -> Option<BoostShow> {
    [
        (live_item_title, BoostShowSource::LiveItem),
        (show_payload_title, BoostShowSource::ShowPayload),
        (playing_station_name, BoostShowSource::Station),
    ]
    .into_iter()
    .find_map(|(title, source)| {
        title.and_then(nonblank).map(|title| BoostShow {
            title: title.into(),
            source,
        })
    })
}

/// Gives the show payload title to keep after a payload arrives
/// (musicindex ADR 0146 R-BOOSTSONG-2 item 4).
///
/// A show payload gives its title. Each other payload keeps the earlier
/// value. The app removes the value when the listener starts a different
/// stream.
#[must_use]
pub fn kept_show_title(kept: Option<&str>, payload: &LiveValuePayload) -> Option<String> {
    if payload.kind() == PayloadKind::Show {
        Some(payload.title.clone())
    } else {
        kept.map(str::to_owned)
    }
}

/// Gives `podcast` and `episode` of a record
/// (musicindex ADR 0146 R-BOOSTSONG-3 and R-BOOSTSONG-4).
fn podcast_and_episode(
    payload: &LiveValuePayload,
    context: &BoostContext,
) -> (Option<String>, String) {
    let filled = |v: Option<&str>| v.filter(|v| !v.is_empty()).map(str::to_owned);
    if payload.kind() != PayloadKind::Song {
        let station = context
            .show
            .as_ref()
            .filter(|show| show.source == BoostShowSource::Station)
            .map(|show| show.title.as_str());
        let podcast = filled(payload.podcast_name.as_deref().or(station));
        return (podcast, payload.title.clone());
    }
    let podcast = filled(payload.podcast_name.as_deref())
        .or_else(|| filled(context.song_feed_title.as_deref()));
    let song = &payload.title;
    let episode = match &context.show {
        Some(BoostShow {
            title,
            source: BoostShowSource::LiveItem | BoostShowSource::ShowPayload,
        }) => format!("{song} LIVE on {title}"),
        Some(BoostShow {
            title,
            source: BoostShowSource::Station,
        }) => format!("{song} on {title}"),
        Some(BoostShow {
            title,
            source: BoostShowSource::Episode,
        }) if nonblank(title).is_some() => {
            format!("{song} on {title}")
        }
        Some(_) | None => song.clone(),
    };
    (podcast, episode)
}

/// One TLV record with its value as hexadecimal text.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BoostTlvRecord {
    pub tlv_type: u64,
    pub value: String,
}

/// Gives `true` for a character of `CharacterSet.whitespacesAndNewlines` of
/// Foundation. That set is the Unicode `White_Space` set and U+200B.
pub(crate) fn is_space(c: char) -> bool {
    c.is_whitespace() || c == '\u{200B}'
}

/// Gives `None` for an empty text and for a text with only white space.
pub(crate) fn nonblank(text: &str) -> Option<&str> {
    (!text.chars().all(is_space)).then_some(text)
}

/// Gives the text without the white space at its start and its end, or `None` for a blank text.
pub(crate) fn trimmed(text: &str) -> Option<&str> {
    nonblank(text.trim_matches(is_space))
}

/// Reads a custom key as the iPhone `UInt64(String)` reads it. A `+` sign
/// is permitted. A `-` sign is permitted only before a zero value.
fn custom_type(key: &str) -> Option<u64> {
    match key.strip_prefix('-') {
        Some(rest) if !rest.is_empty() && rest.bytes().all(|b| b == b'0') => Some(0),
        Some(_) => None,
        None => key.parse().ok(),
    }
}

/// Gives `url`. The URL of a private feed is never in a record (musicindex ADR 0124 R-PRIVATE-3).
fn public_feed_url(feed: &BoostFeed) -> Option<&str> {
    if is_private_key(&feed.key) {
        return None;
    }
    let text = nonblank(&feed.url)?;
    let url = Url::parse(text).ok()?;
    (matches!(url.scheme(), "http" | "https")
        && url.username().is_empty()
        && url.password().is_none())
    .then_some(text)
}

/// Gives `ts`: the position in whole seconds. A live source gives none. A song in an episode
/// gives none, because the position is in the episode and the record names the song.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is finite and not negative, and the cast removes only the fraction"
)]
fn record_position(payload: &LiveValuePayload, context: &BoostContext) -> Option<u64> {
    let position = context
        .position_seconds
        .filter(|value| value.is_finite() && *value >= 0.0)?;
    match context.show.as_ref().map(|show| show.source) {
        Some(
            BoostShowSource::LiveItem | BoostShowSource::ShowPayload | BoostShowSource::Station,
        ) => None,
        Some(BoostShowSource::Episode) if payload.kind() == PayloadKind::Song => None,
        Some(BoostShowSource::Episode) | None => Some(position as u64),
    }
}

/// Gives the JSON text of one keysend boost part.
///
/// Give the amount that the listener typed as `total_sats`, also when a part stays unpaid
/// (musicindex ADR 0114 R-AMOUNT-12 item 13). `value_msat` gives the payment of this part.
#[must_use]
pub fn boost_record_json(
    part: &BoostPart,
    payload: &LiveValuePayload,
    total_sats: i64,
    sender: &BoostSender,
    context: &BoostContext,
) -> String {
    let (podcast, episode) = podcast_and_episode(payload, context);
    let mut object = json!({
        "action": context.action,
        "uuid": context.uuid.to_ascii_lowercase(),
        "app_name": nonblank(&sender.app_name).unwrap_or(DEFAULT_APP_NAME),
        "value_msat_total": total_sats.saturating_mul(1000),
        "value_msat": part.msat,
        "episode": episode,
        "event_guid": payload.event_guid,
        "block_guid": payload.block_guid,
    });
    for (key, value) in [
        ("name", part.destination.name.as_deref()),
        ("podcast", podcast.as_deref()),
        ("guid", payload.feed_guid.as_deref()),
        ("episode_guid", payload.item_guid.as_deref()),
        ("message", sender.message.as_deref().and_then(trimmed)),
        (
            "sender_name",
            sender.sender_name.as_deref().and_then(trimmed),
        ),
        (
            "app_version",
            sender.app_version.as_deref().and_then(nonblank),
        ),
        ("url", context.feed.as_ref().and_then(public_feed_url)),
    ] {
        if let Some(value) = value {
            object[key] = json!(value);
        }
    }
    if let Some(position) = record_position(payload, context) {
        object["ts"] = json!(position);
    }
    object.to_string()
}

pub(crate) fn hex(text: &str) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    text.bytes()
        .flat_map(|byte| {
            [
                char::from(DIGITS[usize::from(byte >> 4)]),
                char::from(DIGITS[usize::from(byte & 15)]),
            ]
        })
        .collect()
}

/// Gives the boost record, then the custom record when one applies.
#[must_use]
pub fn boost_tlv_records(
    part: &BoostPart,
    payload: &LiveValuePayload,
    total_sats: i64,
    sender: &BoostSender,
    context: &BoostContext,
) -> Vec<BoostTlvRecord> {
    let mut records = vec![BoostTlvRecord {
        tlv_type: RECORD_TYPE,
        value: hex(&boost_record_json(
            part, payload, total_sats, sender, context,
        )),
    }];
    if let Some(tlv_type) = part.destination.custom_key.as_deref().and_then(custom_type)
        && let Some(value) = &part.destination.custom_value
    {
        records.push(BoostTlvRecord {
            tlv_type,
            value: hex(value),
        });
    }
    records
}

#[cfg(test)]
mod tests {
    use super::*;
    use musicindex_relay_client::live_value::decode_live_value;

    fn record_inputs() -> (LiveValuePayload, BoostPart, BoostSender, BoostContext) {
        let payload = decode_live_value(br#"{"title":"Song","eventGuid":"event","blockGuid":"block","value":{"destinations":[{"type":"node","address":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","split":100}]}}"#).unwrap().unwrap();
        let part = BoostPart {
            destination: payload.destinations[0].clone(),
            msat: 1,
        };
        let sender = BoostSender {
            message: None,
            sender_name: None,
            app_name: String::new(),
            app_version: None,
        };
        let context = BoostContext {
            action: BoostAction::Boost,
            uuid: String::new(),
            show: None,
            song_feed_title: None,
            feed: None,
            position_seconds: None,
        };
        (payload, part, sender, context)
    }

    #[test]
    fn total_saturates_without_a_panic() {
        let (payload, part, sender, context) = record_inputs();
        for total in [i64::MAX, i64::MIN] {
            let records = boost_tlv_records(&part, &payload, total, &sender, &context);
            assert_eq!(records.len(), 1);
            let value: serde_json::Value = serde_json::from_str(&boost_record_json(
                &part, &payload, total, &sender, &context,
            ))
            .unwrap();
            assert_eq!(value["value_msat_total"], total.saturating_mul(1000));
        }
    }

    #[test]
    fn record_omits_nonfinite_positions() {
        let (payload, part, sender, mut context) = record_inputs();
        for position in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            context.position_seconds = Some(position);
            let value: serde_json::Value =
                serde_json::from_str(&boost_record_json(&part, &payload, 1, &sender, &context))
                    .unwrap();
            assert!(value.get("ts").is_none());
        }
    }
}

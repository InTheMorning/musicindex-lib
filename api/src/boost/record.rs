//! Keysend boost records (Rainbrook ADR 0023).
use super::plan::BoostPart;
use musicindex_relay_client::live_value::LiveValuePayload;
use serde::{Deserialize, Serialize};
use serde_json::json;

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
}

/// The values shared by each part and retry of one boost.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BoostContext {
    pub action: BoostAction,
    pub uuid: String,
    pub station_name: Option<String>,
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

/// Reads a custom key as the iPhone `UInt64(String)` reads it. A `+` sign
/// is permitted. A `-` sign is permitted only before a zero value.
fn custom_type(key: &str) -> Option<u64> {
    match key.strip_prefix('-') {
        Some(rest) if !rest.is_empty() && rest.bytes().all(|b| b == b'0') => Some(0),
        Some(_) => None,
        None => key.parse().ok(),
    }
}

/// Gives the JSON text of one keysend boost part.
#[must_use]
pub fn boost_record_json(
    part: &BoostPart,
    payload: &LiveValuePayload,
    total_sats: i64,
    sender: &BoostSender,
    context: &BoostContext,
) -> String {
    let mut object = json!({
        "action": context.action,
        "uuid": context.uuid.to_ascii_lowercase(),
        "app_name": nonblank(&sender.app_name).unwrap_or(DEFAULT_APP_NAME),
        "value_msat_total": total_sats.saturating_mul(1000),
        "value_msat": part.msat,
        "episode": payload.title,
        "event_guid": payload.event_guid,
        "block_guid": payload.block_guid,
    });
    for (key, value) in [
        ("name", part.destination.name.as_deref()),
        (
            "podcast",
            payload
                .podcast_name
                .as_deref()
                .or(context.station_name.as_deref())
                .filter(|v| !v.is_empty()),
        ),
        ("guid", payload.feed_guid.as_deref()),
        ("episode_guid", payload.item_guid.as_deref()),
        ("message", sender.message.as_deref().and_then(nonblank)),
        (
            "sender_name",
            sender.sender_name.as_deref().and_then(nonblank),
        ),
    ] {
        if let Some(value) = value {
            object[key] = json!(value);
        }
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

    #[test]
    fn total_saturates_without_a_panic() {
        let payload = decode_live_value(br#"{"title":"Song","eventGuid":"event","blockGuid":"block","value":{"destinations":[{"type":"node","address":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","split":100}]}}"#).unwrap().unwrap();
        let part = BoostPart {
            destination: payload.destinations[0].clone(),
            msat: 1,
        };
        let sender = BoostSender {
            message: None,
            sender_name: None,
            app_name: String::new(),
        };
        let context = BoostContext {
            action: BoostAction::Boost,
            uuid: String::new(),
            station_name: None,
        };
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
}

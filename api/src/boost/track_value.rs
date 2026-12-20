//! The value read of an on-demand track (Rainbrook ADR 0047).
use super::stored::{optional, text};
use crate::MediumGroup;
use crate::url::{FEED_INCLUDE, feed_path, in_group, is_private_key, track_path, url};
use musicindex_relay_client::live_value::{
    LiveValueDestination, LiveValuePayload, on_demand_payload, payable_destination,
};
use serde_json::Value;

/// The track play and its value payload.
#[derive(Clone, Debug, PartialEq)]
pub struct TrackValue {
    pub title: String,
    pub feed_guid: String,
    pub item_guid: String,
    pub feed_title: Option<String>,
    pub play_id: String,
    pub destinations: Vec<LiveValueDestination>,
    pub payload: Option<LiveValuePayload>,
}
impl TrackValue {
    /// Gives `true` when the read gives a payload.
    #[must_use]
    pub fn has_value(&self) -> bool {
        self.payload.is_some()
    }
}

/// Gives the request URL in the medium group of the record, or none for a
/// local key (musicindex ADR 0149 R-PODSEARCH-5 item 4).
#[must_use]
pub fn track_value_url(
    base: &str,
    feed_guid: &str,
    track_guid: &str,
    group: MediumGroup,
) -> Option<String> {
    if is_private_key(feed_guid) || is_private_key(track_guid) {
        return None;
    }
    Some(url(
        base,
        &in_group(group, &track_path(feed_guid, track_guid)),
        &[("include", "payment_routes".into())],
    ))
}

/// Gives the URL of the feed read of an on-demand play in the medium group of
/// the record, or none for a local key (musicindex ADR 0149 R-PODSEARCH-5
/// item 4). The play gets a value payload only when this read gives the feed.
/// The include list is the one of the Rainbrook feed read.
#[must_use]
pub fn track_value_feed_url(base: &str, feed_guid: &str, group: MediumGroup) -> Option<String> {
    if is_private_key(feed_guid) {
        return None;
    }
    Some(url(
        base,
        &in_group(group, &feed_path(feed_guid)),
        &[("include", FEED_INCLUDE.into())],
    ))
}

/// The answer of the feed read of an on-demand play.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrackValueFeed {
    /// The `data.title` text, or `None` when it is not a JSON string.
    pub title: Option<String>,
}

/// Reads the body of the feed read of [`track_value_feed_url`] (api task 057).
///
/// `None` means that the body has no `data` object. Examples are a malformed
/// or empty body, `data` as `null` or not an object, and an error body.
/// `Some` is the gate of the value payload of the play. The app also keeps its
/// HTTP status 200 check.
#[must_use]
pub fn read_track_value_feed(bytes: &[u8]) -> Option<TrackValueFeed> {
    // Swift JSONDecoder accepts a UTF-8 byte order mark before the JSON text.
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let body: Value = serde_json::from_slice(bytes).ok()?;
    let data = body.as_object()?.get("data")?.as_object()?;
    Some(TrackValueFeed {
        title: text(data, "title").map(str::to_owned),
    })
}

/// Reads the track value fields with the Swift decoder rules.
#[must_use]
pub fn read_track_value(bytes: &[u8], play_id: &str) -> Option<TrackValue> {
    // Swift JSONDecoder accepts a UTF-8 byte order mark before the JSON text.
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let body: Value = serde_json::from_slice(bytes).ok()?;
    let data = body.as_object()?.get("data")?.as_object()?;
    let title = text(data, "title")?;
    let feed_guid = text(data, "feed_guid")?;
    let item_guid = text(data, "track_guid")?;
    let feed_title = optional(data, "feed_title", Value::as_str)?;
    let routes = optional(data, "payment_routes", Value::as_array)?;
    let mut destinations = Vec::new();
    for route in routes.into_iter().flatten() {
        let route = route.as_object()?;
        let kind = text(route, "route_type")?;
        let address = text(route, "address")?;
        let name = optional(route, "recipient_name", Value::as_str)?;
        let custom_key = optional(route, "custom_key", Value::as_str)?;
        let custom_value = optional(route, "custom_value", Value::as_str)?;
        let fee = optional(route, "fee", Value::as_bool)?.unwrap_or(false);
        let split = route.get("split").and_then(Value::as_f64);
        if let Some(destination) =
            payable_destination(kind, address, name, split, fee, custom_key, custom_value)
        {
            destinations.push(destination);
        }
    }
    let payload = on_demand_payload(
        title,
        feed_guid,
        item_guid,
        feed_title,
        play_id,
        destinations.clone(),
    );
    Some(TrackValue {
        title: title.into(),
        feed_guid: feed_guid.into(),
        item_guid: item_guid.into(),
        feed_title: feed_title.map(str::to_owned),
        play_id: play_id.into(),
        destinations,
        payload,
    })
}

#[cfg(test)]
mod tests {
    use super::read_track_value;

    #[test]
    fn reads_bytes_after_a_byte_order_mark() {
        let mut bytes = b"\xEF\xBB\xBF".to_vec();
        bytes.extend_from_slice(br#"{"data":{"track_guid":"t","feed_guid":"f","title":"Title"}}"#);
        let value = read_track_value(&bytes, "play").unwrap();
        assert_eq!(value.title, "Title");
        assert!(!value.has_value());
    }
}

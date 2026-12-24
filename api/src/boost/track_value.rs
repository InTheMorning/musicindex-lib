//! The value read of an on-demand track (Rainbrook ADR 0047).
use super::stored::{optional, text};
use crate::MediumGroup;
use crate::url::{in_group, is_private_key, track_path, url};
use musicindex_feed::MediaCandidate;
use musicindex_relay_client::live_value::{
    LiveValueDestination, LiveValuePayload, on_demand_payload, payable_destination,
};
use serde::Deserialize;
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
    /// `true` when the item has a value time split with a remote item, so the
    /// episode has songs (Rainbrook ADR 0035 §The sources). `None` when the
    /// answer does not state the splits.
    pub has_songs: Option<bool>,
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
///
/// Each group asks for `source_enclosures`.
/// The podcast group also asks for `value_time_splits`, which tell whether an
/// episode has songs. That field of the node has only the splits with a remote
/// item (Stophammer ADR 0073 §4).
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
    let include = match group {
        MediumGroup::Music => "payment_routes,source_enclosures",
        MediumGroup::Podcast => "payment_routes,value_time_splits,source_enclosures",
    };
    Some(url(
        base,
        &in_group(group, &track_path(feed_guid, track_guid)),
        &[("include", include.into())],
    ))
}

/// The formats and versions of a track
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrackMedia {
    pub candidates: Vec<MediaCandidate>,
    pub versions: Vec<MediaCandidate>,
}

/// Reads the source fields of a track play answer
#[must_use]
pub fn read_track_media(bytes: &[u8]) -> Option<TrackMedia> {
    #[derive(Deserialize)]
    struct MediaFields {
        enclosure_url: Option<String>,
        enclosure_type: Option<String>,
        source_enclosures: Option<Vec<crate::generated::SourceItemEnclosureResponse>>,
    }
    #[derive(Deserialize)]
    struct Answer {
        data: MediaFields,
    }
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let answer: Answer = serde_json::from_slice(bytes).ok()?;
    let data = answer.data;
    Some(crate::feed_page::track_media(
        data.enclosure_url.as_deref(),
        data.enclosure_type.as_deref(),
        data.source_enclosures.as_deref().unwrap_or_default(),
    ))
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
    let has_songs = data
        .get("value_time_splits")
        .and_then(Value::as_array)
        .map(|splits| !splits.is_empty());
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
        has_songs,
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

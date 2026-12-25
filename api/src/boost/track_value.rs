//! The value read of an on-demand track (Rainbrook ADR 0047).
use super::stored::{optional, text};
use crate::url::{in_group, is_private_key, track_path, url};
use crate::{MediumGroup, generated::RouteResponse};
use musicindex_feed::MediaCandidate;
use musicindex_relay_client::live_value::{
    LiveValueDestination, LiveValuePayload, on_demand_payload, payable_destination,
};
use serde::Deserialize;
use serde_json::{Map, Value};

/// The recipients named by an episode split.
#[derive(Clone, Debug, PartialEq)]
pub enum EpisodeSplitTarget {
    Remote {
        feed_guid: String,
        item_guid: String,
    },
    Local {
        destinations: Vec<LiveValueDestination>,
    },
}

/// One value time split of an episode.
#[derive(Clone, Debug, PartialEq)]
pub struct EpisodeSplit {
    pub start: f64,
    pub duration: Option<f64>,
    pub percentage: f64,
    pub target: EpisodeSplitTarget,
}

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
    pub splits: Vec<EpisodeSplit>,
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
/// The podcast group also asks for remote and local value time splits
/// (Stophammer ADR 0073 §4).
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
        MediumGroup::Podcast => {
            "payment_routes,value_time_splits,local_value_time_splits,source_enclosures"
        }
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
        destinations.extend(RouteFields::read(route)?.destination());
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
        splits: episode_splits(data),
    })
}

struct RouteFields<'a> {
    kind: &'a str,
    address: &'a str,
    name: Option<&'a str>,
    split: Option<f64>,
    fee: bool,
    custom_key: Option<&'a str>,
    custom_value: Option<&'a str>,
}

impl<'a> RouteFields<'a> {
    fn read(route: &'a Value) -> Option<Self> {
        let route = route.as_object()?;
        Some(Self {
            kind: text(route, "route_type")?,
            address: text(route, "address")?,
            name: optional(route, "recipient_name", Value::as_str)?,
            split: route.get("split").and_then(Value::as_f64),
            fee: optional(route, "fee", Value::as_bool)?.unwrap_or(false),
            custom_key: optional(route, "custom_key", Value::as_str)?,
            custom_value: optional(route, "custom_value", Value::as_str)?,
        })
    }

    fn destination(self) -> Option<LiveValueDestination> {
        payable_destination(
            self.kind,
            self.address,
            self.name,
            self.split,
            self.fee,
            self.custom_key,
            self.custom_value,
        )
    }
}

#[expect(clippy::cast_precision_loss, reason = "destination shares use f64")]
pub(super) fn song_destinations(routes: &[RouteResponse]) -> Vec<LiveValueDestination> {
    routes
        .iter()
        .filter_map(|route| {
            RouteFields {
                kind: &route.route_type,
                address: &route.address,
                name: route.recipient_name.as_deref(),
                split: Some(route.split as f64),
                fee: route.fee,
                custom_key: route.custom_key.as_deref(),
                custom_value: route.custom_value.as_deref(),
            }
            .destination()
        })
        .collect()
}

fn episode_splits(data: &Map<String, Value>) -> Vec<EpisodeSplit> {
    // `position` is the number of the split in the feed. An older node gives it
    // only for a local split, so the remote splits then have the other numbers
    // in sequence (Stophammer ADR 0073 §4).
    let used: Vec<i64> = data
        .get("local_value_time_splits")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|row| row.get("position").and_then(Value::as_i64))
        .collect();
    let free: Vec<i64> = data
        .get("value_time_splits")
        .and_then(Value::as_array)
        .map(|rows| {
            (0..)
                .filter(|position| !used.contains(position))
                .take(rows.len())
                .collect()
        })
        .unwrap_or_default();
    let mut splits: Vec<_> = [
        ("value_time_splits", true),
        ("local_value_time_splits", false),
    ]
    .into_iter()
    .flat_map(|(key, remote)| {
        data.get(key)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
            .filter_map(|(index, row)| {
                let position = if remote {
                    free.get(index).copied()
                } else {
                    i64::try_from(index).ok()
                };
                episode_split(row, remote, position.unwrap_or(i64::MAX))
            })
            .collect::<Vec<_>>()
    })
    .collect();
    if let Some(block) = splits.iter().map(|(block, _, _)| *block).min() {
        splits.retain(|(index, _, _)| *index == block);
    }
    splits.sort_by(|(_, a_pos, a), (_, b_pos, b)| {
        a.start
            .partial_cmp(&b.start)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a_pos.cmp(b_pos))
    });
    splits.into_iter().map(|(_, _, split)| split).collect()
}

fn episode_split(
    row: &Value,
    remote: bool,
    default_position: i64,
) -> Option<(Option<i64>, i64, EpisodeSplit)> {
    let row = row.as_object()?;
    if let Some(kind) = row.get("value_type")
        && !kind.is_null()
        && kind.as_str() != Some("lightning")
    {
        return None;
    }
    let time = |key: &str| {
        row.get(key)
            .and_then(Value::as_f64)
            .filter(|v| v.is_finite())
    };
    let start = time("start_time").or_else(|| time("start_time_secs"))?;
    let duration = time("duration").or_else(|| time("duration_secs"));
    let percentage = time("remote_percentage").unwrap_or(100.0).clamp(0.0, 100.0);
    let target = if remote {
        EpisodeSplitTarget::Remote {
            feed_guid: text(row, "remote_feed_guid")?.into(),
            item_guid: optional(row, "remote_item_guid", Value::as_str)?
                .unwrap_or_default()
                .into(),
        }
    } else {
        let destinations = row
            .get("recipients")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(RouteFields::read)
            .filter_map(RouteFields::destination)
            .collect();
        EpisodeSplitTarget::Local { destinations }
    };
    let block = optional(row, "block_index", Value::as_i64)?;
    let position = row
        .get("position")
        .and_then(Value::as_i64)
        .unwrap_or(default_position);
    Some((
        block,
        position,
        EpisodeSplit {
            start,
            duration,
            percentage,
            target,
        },
    ))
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

//! The feed read of the play: the feed of the item that plays.
//!
//! It is for two reads of the app: the value read of an on-demand play
//! (Rainbrook ADR 0047) and the read of the track information screen. The read is in the
//! medium group of the record (musicindex ADR 0149 R-PODSEARCH-5 item 4). The
//! app decodes no part of the body (musicindex ADR 0117 R-CORE-1).
use crate::MediumGroup;
use crate::boost::stored::text;
use crate::url::{FEED_INCLUDE, feed_path, in_group, is_private_key, url};
use serde_json::{Map, Value};

/// The fields of the feed answer that the app uses.
///
/// Each field is `None` when its value is absent or has a wrong type.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayFeed {
    /// `data.title`.
    pub title: Option<String>,
    /// The `url` of the `website` row with the lowest `position` in
    /// `data.source_links`.
    pub website_url: Option<String>,
    /// The `value` of the `nostr_npub` row with the lowest `position` in
    /// `data.source_ids`.
    pub npub: Option<String>,
    /// `data.feed_url`, the RSS URL of the feed.
    pub feed_url: Option<String>,
}

/// Gives the URL of the feed read in the medium group of the record, or none
/// for a local key.
#[must_use]
pub fn play_feed_url(base: &str, feed_guid: &str, group: MediumGroup) -> Option<String> {
    if is_private_key(feed_guid) {
        return None;
    }
    Some(url(
        base,
        &in_group(group, &feed_path(feed_guid)),
        &[("include", FEED_INCLUDE.into())],
    ))
}

/// Reads the body of the feed read of [`play_feed_url`].
///
/// `None` means that the body has no `data` object. Examples are a malformed
/// or empty body, `data` as `null` or not an object, and an error body. The
/// app keeps its HTTP status 200 check. The value read gives the payload of
/// the play only when the status is 200 and the result is `Some`.
#[must_use]
pub fn read_play_feed(bytes: &[u8]) -> Option<PlayFeed> {
    // Swift JSONDecoder accepts a UTF-8 byte order mark before the JSON text.
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let body: Value = serde_json::from_slice(bytes).ok()?;
    let data = body.as_object()?.get("data")?.as_object()?;
    Some(PlayFeed {
        title: text(data, "title").map(str::to_owned),
        website_url: first_row(data, "source_links", "link_type", "website", "url"),
        npub: first_row(data, "source_ids", "scheme", "nostr_npub", "value"),
        feed_url: text(data, "feed_url").map(str::to_owned),
    })
}

/// Gives the `field` text of the row with the lowest integer `position` whose
/// `kind_key` is `kind`. A row that is not an object, has no integer
/// `position` or has another kind is skipped. Of two rows with one position,
/// the first row applies.
fn first_row(
    data: &Map<String, Value>,
    list: &str,
    kind_key: &str,
    kind: &str,
    field: &str,
) -> Option<String> {
    data.get(list)?
        .as_array()?
        .iter()
        .filter_map(Value::as_object)
        .filter(|row| row.get(kind_key).and_then(Value::as_str) == Some(kind))
        .filter_map(|row| Some((row.get("position")?.as_i64()?, row)))
        .min_by_key(|(position, _)| *position)
        .and_then(|(_, row)| text(row, field))
        .map(str::to_owned)
}

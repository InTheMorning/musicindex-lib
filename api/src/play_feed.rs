//! The feed read for the item that plays.
//!
//! The app uses this read for on-demand value, track information, and the player lines.
//! Rainbrook ADR 0047 and musicindex ADR 0173 give the rules for value and player lines.
//! The app reads the feed in the medium group of the item (musicindex ADR 0149 R-PODSEARCH-5 item 4).
//! The crate decodes the body for the app (musicindex ADR 0117 R-CORE-1).
use crate::MediumGroup;
use crate::boost::stored::text;
use crate::feed_page::release_publishers;
use crate::generated::PublisherResponse;
use crate::library::LibraryArtistRoute;
use crate::url::{FEED_INCLUDE, feed_path, in_group, is_private_key, url};
use musicindex_publisher::names::PLACEHOLDER_SOURCE;
use musicindex_publisher::release_artist::{ReleaseArtist, release_artist};
use serde::Deserialize;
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
    /// `data.feed_guid`.
    pub feed_guid: Option<String>,
    /// The artist of the release when the answer gives one artist.
    pub artist: Option<PlayFeedArtist>,
}

/// The route and names of one release artist.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayFeedArtist {
    /// The artist page to open.
    pub route: LibraryArtistRoute,
    /// The names of this artist.
    pub names: Vec<String>,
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
    let data_value = body.as_object()?.get("data")?;
    let data = data_value.as_object()?;
    Some(PlayFeed {
        title: text(data, "title").map(str::to_owned),
        website_url: first_row(data, "source_links", "link_type", "website", "url"),
        npub: first_row(data, "source_ids", "scheme", "nostr_npub", "value"),
        feed_url: text(data, "feed_url").map(str::to_owned),
        feed_guid: text(data, "feed_guid").map(str::to_owned),
        artist: read_artist(data_value),
    })
}

#[derive(Deserialize)]
struct ArtistFields<'a> {
    release_artist: Option<&'a str>,
    release_artist_source: Option<&'a str>,
    publisher: Option<Vec<PublisherResponse>>,
}

fn read_artist(data: &Value) -> Option<PlayFeedArtist> {
    if data["publisher"]
        .as_array()
        .is_some_and(|rows| rows.iter().any(|row| !row.is_object()))
    {
        return None;
    }
    let fields = ArtistFields::deserialize(data).ok()?;
    let rows = release_publishers(fields.publisher.as_deref());
    let credit = fields.release_artist;
    let source = fields.release_artist_source;
    match release_artist(credit, source, &rows) {
        ReleaseArtist::Publishers(mut guids) if guids.len() == 1 => {
            let feed_guid = guids.pop()?;
            let mut titles = rows
                .iter()
                .filter(|row| row.feed_guid == feed_guid)
                .filter_map(|row| {
                    row.remote_feed_title
                        .as_deref()
                        .filter(|title| !title.is_empty())
                });
            let title = titles.next();
            if titles.any(|other| Some(other) != title) {
                return None;
            }
            let credit =
                credit.filter(|text| !text.is_empty() && source != Some(PLACEHOLDER_SOURCE));
            let names: Vec<_> = title.into_iter().chain(credit).map(str::to_owned).collect();
            let name = names.first()?.clone();
            Some(PlayFeedArtist {
                route: LibraryArtistRoute::Publisher { feed_guid, name },
                names,
            })
        }
        ReleaseArtist::Name { key, text } => Some(PlayFeedArtist {
            route: LibraryArtistRoute::Name {
                key,
                name: text.clone(),
            },
            names: vec![text],
        }),
        ReleaseArtist::Publishers(_) | ReleaseArtist::NoArtist => None,
    }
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

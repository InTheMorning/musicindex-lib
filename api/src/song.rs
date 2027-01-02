//! Song metadata for Studio ADR 0389.

use crate::generated::{FeedResponse, SearchResponseItem, TrackSummary};
use musicindex_publisher::names::{PLACEHOLDER_SOURCE, is_placeholder_text};
use serde::Serialize;

/// Identifies a song and gives its available metadata.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Song {
    pub feed_guid: String,
    pub item_guid: String,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub duration_secs: Option<i64>,
    pub image_url: Option<String>,
    pub feed_title: Option<String>,
}

impl Song {
    /// Makes a song from a track search row with two nonblank GUIDs.
    pub fn from_search_row(row: &SearchResponseItem) -> Option<Self> {
        let feed_guid = row.feed_guid.as_deref()?;
        if row.entity_type != "track"
            || feed_guid.trim().is_empty()
            || row.entity_id.trim().is_empty()
        {
            return None;
        }
        Some(Self {
            feed_guid: feed_guid.to_owned(),
            item_guid: row.entity_id.clone(),
            title: first_text(row.title.as_deref(), None).map(str::to_owned),
            artist: artist(
                row.track_artist.as_deref(),
                row.release_artist.as_deref(),
                row.release_artist_source.as_deref(),
            )
            .map(str::to_owned),
            duration_secs: row.duration_secs.filter(|&duration| duration > 0),
            image_url: first_text(
                row.track_image_url.as_deref(),
                row.feed_image_url.as_deref(),
            )
            .map(str::to_owned),
            feed_title: first_text(row.feed_title.as_deref(), None).map(str::to_owned),
        })
    }

    /// Makes a song from a feed and a track with two nonblank GUIDs.
    pub fn from_feed_track(track: &TrackSummary, feed: &FeedResponse) -> Option<Self> {
        if feed.feed_guid.trim().is_empty() || track.track_guid.trim().is_empty() {
            return None;
        }
        Some(Self {
            feed_guid: feed.feed_guid.clone(),
            item_guid: track.track_guid.clone(),
            title: first_text(Some(&track.title), None).map(str::to_owned),
            artist: artist(
                None,
                feed.release_artist.as_deref(),
                feed.release_artist_source.as_deref(),
            )
            .map(str::to_owned),
            duration_secs: track.duration_secs.filter(|&duration| duration > 0),
            image_url: first_text(
                track.track_image_url.as_deref(),
                track.feed_image_url.as_deref(),
            )
            .or_else(|| first_text(feed.image_url.as_deref(), None))
            .map(str::to_owned),
            feed_title: first_text(Some(&feed.title), None).map(str::to_owned),
        })
    }
}

fn artist<'a>(
    track: Option<&'a str>,
    release: Option<&'a str>,
    source: Option<&str>,
) -> Option<&'a str> {
    let release = release.filter(|_| source != Some(PLACEHOLDER_SOURCE));
    first_text(track, release)
}

/// Returns the first text that is not a placeholder
///
/// The function removes whitespace from the start and end of the result.
pub fn first_text<'a>(own: Option<&'a str>, other: Option<&'a str>) -> Option<&'a str> {
    [own, other]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|text| !is_placeholder_text(text))
}

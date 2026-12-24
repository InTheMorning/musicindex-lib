//! The iPhone stored form (Rainbrook ADR 0044 item 4).

use super::new_items::{FollowRead, KnownGuids, NewItems};
use crate::MediumGroup;
use musicindex_feed::MediaCandidate;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Number, Value};
use std::collections::HashMap;

/// The offset from the Apple date epoch to the Unix epoch
pub const APPLE_EPOCH_OFFSET: i64 = 978_307_200;

/// The artist inputs of a stored release
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryArtistInputs {
    /// The stated artist.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_artist: Option<String>,
    /// The source of the stated artist.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_artist_source: Option<String>,
    /// The publisher links, in stored sequence.
    pub publishers: Vec<LibraryPublisher>,
}

/// A publisher link with the iPhone JSON keys
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryPublisher {
    /// The `publisher_feed_guid` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publisher_feed_guid: Option<String>,
    /// The `remote_feed_title` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote_feed_title: Option<String>,
    /// The `direction` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<String>,
    /// The `music_feed_guid` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub music_feed_guid: Option<String>,
    /// The `remote_release_artist` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote_release_artist: Option<String>,
    /// The `remote_release_artist_source` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote_release_artist_source: Option<String>,
    /// The `two_way_validated` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub two_way_validated: Option<bool>,
    /// The `role_agreement` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role_agreement: Option<String>,
    /// The `publisher_rel` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publisher_rel: Option<String>,
    /// The `music_rel` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub music_rel: Option<String>,
}

/// A Library track with stored dates, or Unix dates in a view
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    remote = "Self",
    rename_all = "camelCase",
    bound(deserialize = "D: Deserialize<'de>")
)]
pub struct LibraryTrack<D = i64> {
    /// The item has the explicit mark.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_explicit: bool,
    /// The group of the feed.
    #[serde(default, skip_serializing_if = "MediumGroup::is_music")]
    pub group: MediumGroup,
    /// The `feed_guid` value.
    pub feed_guid: String,
    /// The `track_guid` value.
    pub track_guid: String,
    /// The `title` value.
    pub title: String,
    /// The `artist` value.
    pub artist: String,
    /// The `artist_inputs` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artist_inputs: Option<LibraryArtistInputs>,
    /// The `release_title` value.
    pub release_title: String,
    /// The `type_word` value.
    pub type_word: String,
    /// The `release_kind` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_kind: Option<String>,
    /// The `track_count` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_count: Option<i64>,
    /// The `source` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Value>,
    /// The `medium` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub medium: Option<String>,
    /// The `podcast_guid` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub podcast_guid: Option<String>,
    /// The `value_blocks` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_blocks: Option<Value>,
    /// The `release_date` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_date: Option<D>,
    /// The publish date of the item in the feed, with the date form of `release_date`. A record from before
    /// musicindex ADR 0151 has no date (R-LIBPOD-5 item 2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pub_date: Option<D>,
    /// The `artwork_url` value.
    #[serde(rename = "artworkURL")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artwork_url: Option<String>,
    /// The `duration_seconds` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_seconds: Option<i64>,
    /// The first source URL for older app versions.
    #[serde(rename = "audioURL")]
    pub audio_url: String,
    /// The media candidates in trial sequence.
    #[serde(default)]
    pub candidates: Vec<MediaCandidate>,
    /// The versions in feed sequence.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub versions: Vec<MediaCandidate>,
    /// The `match` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#match: Option<String>,
    /// The `item_guid` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_guid: Option<String>,
    /// The `channel_value_blocks` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel_value_blocks: Option<Value>,
    /// `true` when a private item has a value time split with a remote item. A
    /// record from before 2026-12-22 and an item of the node have no value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_songs: Option<bool>,
}

impl<D: Serialize> Serialize for LibraryTrack<D> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, serializer)
    }
}

impl<'de, D: Deserialize<'de>> Deserialize<'de> for LibraryTrack<D> {
    fn deserialize<R: Deserializer<'de>>(deserializer: R) -> Result<Self, R::Error> {
        let mut item = Self::deserialize(deserializer)?;
        if item.candidates.is_empty() {
            item.candidates
                .extend(MediaCandidate::from_url(&item.audio_url));
        }
        Ok(item)
    }
}

impl<D> LibraryTrack<D> {
    /// Gives the stable GUID of the row
    #[must_use]
    pub fn id(&self) -> &str {
        &self.track_guid
    }

    /// `true` when the source is a private feed
    #[must_use]
    pub fn is_private(&self) -> bool {
        self.source
            .as_ref()
            .is_some_and(|source| source.get("privateFeed").is_some())
    }

    pub(crate) fn map_date<T>(self, convert: impl Fn(D) -> T + Copy) -> LibraryTrack<T> {
        LibraryTrack {
            is_explicit: self.is_explicit,
            group: self.group,
            feed_guid: self.feed_guid,
            track_guid: self.track_guid,
            title: self.title,
            artist: self.artist,
            artist_inputs: self.artist_inputs,
            release_title: self.release_title,
            type_word: self.type_word,
            release_kind: self.release_kind,
            track_count: self.track_count,
            source: self.source,
            medium: self.medium,
            podcast_guid: self.podcast_guid,
            value_blocks: self.value_blocks,
            release_date: self.release_date.map(convert),
            pub_date: self.pub_date.map(convert),
            artwork_url: self.artwork_url,
            duration_seconds: self.duration_seconds,
            audio_url: self.audio_url,
            candidates: self.candidates,
            versions: self.versions,
            r#match: self.r#match,
            item_guid: self.item_guid,
            channel_value_blocks: self.channel_value_blocks,
            has_songs: self.has_songs,
        }
    }
}

/// A Library release with stored dates, or Unix dates in a view
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", bound(deserialize = "D: Deserialize<'de>"))]
pub struct LibraryRelease<D = i64> {
    /// The item has the explicit mark.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_explicit: bool,
    /// The group of the feed.
    #[serde(default, skip_serializing_if = "MediumGroup::is_music")]
    pub group: MediumGroup,
    /// The `feed_guid` value.
    pub feed_guid: String,
    /// The `title` value.
    pub title: String,
    /// The `artist` value.
    pub artist: String,
    /// The `artist_inputs` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artist_inputs: Option<LibraryArtistInputs>,
    /// The `type_word` value.
    pub type_word: String,
    /// The `release_kind` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_kind: Option<String>,
    /// The `track_count` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_count: Option<i64>,
    /// The `source` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Value>,
    /// The `medium` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub medium: Option<String>,
    /// The `podcast_guid` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub podcast_guid: Option<String>,
    /// The `value_blocks` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_blocks: Option<Value>,
    /// The `release_date` value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_date: Option<D>,
    /// The `artwork_url` value.
    #[serde(rename = "artworkURL")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artwork_url: Option<String>,
    /// The `tracks` value.
    pub tracks: Vec<LibraryTrack<D>>,
}

impl<D> LibraryRelease<D> {
    /// Gives the stable GUID of the row
    #[must_use]
    pub fn id(&self) -> &str {
        &self.feed_guid
    }

    /// `true` when the source is a private feed
    #[must_use]
    pub fn is_private(&self) -> bool {
        self.source
            .as_ref()
            .is_some_and(|source| source.get("privateFeed").is_some())
    }

    pub(crate) fn map_date<T>(self, convert: impl Fn(D) -> T + Copy) -> LibraryRelease<T> {
        LibraryRelease {
            is_explicit: self.is_explicit,
            group: self.group,
            feed_guid: self.feed_guid,
            title: self.title,
            artist: self.artist,
            artist_inputs: self.artist_inputs,
            type_word: self.type_word,
            release_kind: self.release_kind,
            track_count: self.track_count,
            source: self.source,
            medium: self.medium,
            podcast_guid: self.podcast_guid,
            value_blocks: self.value_blocks,
            release_date: self.release_date.map(convert),
            artwork_url: self.artwork_url,
            tracks: self
                .tracks
                .into_iter()
                .map(|track| track.map_date(convert))
                .collect(),
        }
    }
}

/// The Library file with dates in the Apple epoch
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryContents {
    /// The releases in Library sequence.
    pub releases: Vec<LibraryRelease<Number>>,
    /// The single tracks in Library sequence.
    pub single_tracks: Vec<LibraryTrack<Number>>,
}

/// A kind of follow
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FollowKind {
    /// An artist name.
    ArtistName,
    /// An artist publisher feed.
    ArtistPublisher,
    /// A public playlist.
    Playlist,
    /// A curator feed.
    Curator,
    /// A release feed.
    Release,
}

/// A follow identified by its kind and key
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Follow {
    /// The follow kind.
    pub kind: FollowKind,
    /// The name key or feed GUID.
    pub key: String,
    /// The display name.
    pub name: String,
}

/// The follows in add sequence
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FollowList {
    /// The stored follows.
    pub follows: Vec<Follow>,
    known_guids: HashMap<(FollowKind, String), KnownGuids>,
    pub(super) new_items: NewItems,
}

#[derive(Serialize, Deserialize)]
struct StoredFollow<F, K> {
    #[serde(flatten)]
    follow: F,
    #[serde(rename = "knownGuids", skip_serializing_if = "Option::is_none")]
    known_guids: Option<K>,
}

#[derive(Serialize, Deserialize)]
struct StoredFollows<F, K, N> {
    follows: Vec<StoredFollow<F, K>>,
    #[serde(rename = "newItems", skip_serializing_if = "Option::is_none")]
    new_items: Option<N>,
}

fn read_object<T: DeserializeOwned>(value: Value) -> Option<T> {
    if !value.is_object() {
        return None;
    }
    serde_json::from_value(value).ok()
}

impl Serialize for FollowList {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        StoredFollows {
            follows: self
                .follows
                .iter()
                .map(|follow| StoredFollow {
                    follow,
                    known_guids: self.known_guids(follow),
                })
                .collect(),
            new_items: (!self.new_items.is_empty()).then_some(&self.new_items),
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for FollowList {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let stored = StoredFollows::<Follow, Value, Value>::deserialize(deserializer)?;
        let mut list = Self {
            new_items: stored.new_items.and_then(read_object).unwrap_or_default(),
            ..Self::default()
        };
        for StoredFollow {
            follow,
            known_guids,
        } in stored.follows
        {
            if let Some(known) = known_guids.and_then(read_object) {
                list.known_guids
                    .insert((follow.kind, follow.key.clone()), known);
            }
            list.follows.push(follow);
        }
        Ok(list)
    }
}

impl LibraryContents {
    /// Reads file bytes, with an empty value for missing or unreadable data
    #[must_use]
    pub fn read(bytes: Option<&[u8]>) -> Self {
        bytes
            .and_then(|bytes| serde_json::from_slice(bytes).ok())
            .unwrap_or_default()
    }

    /// Gives compact JSON bytes with the iPhone keys
    ///
    /// # Panics
    /// Panics if serialization of these JSON-compatible fields fails.
    #[must_use]
    pub fn write(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("Library fields always serialize")
    }
}

impl FollowList {
    pub(super) fn known_guids(&self, follow: &Follow) -> Option<&KnownGuids> {
        self.known_guids.get(&(follow.kind, follow.key.clone()))
    }

    pub(super) fn record(&mut self, follow: &Follow, mut read: FollowRead, start: i64) -> bool {
        read.curators
            .retain(|item| !self.is_followed(FollowKind::Playlist, &item.playlist_guid));
        let key = (follow.kind, follow.key.clone());
        let previous = self.known_guids.get(&key);
        let known = self.new_items.record(follow, previous, read, start);
        if previous == Some(&known) {
            return false;
        }
        self.known_guids.insert(key, known);
        true
    }

    pub(super) fn unfollow(&mut self, kind: FollowKind, key: &str) -> bool {
        let count = self.follows.len();
        self.follows.retain(|follow| {
            let keep = follow.kind != kind || !same_key(&follow.key, key);
            if !keep {
                self.known_guids.remove(&(follow.kind, follow.key.clone()));
            }
            keep
        });
        if self.follows.len() == count {
            return false;
        }
        self.new_items.unfollow(kind, key);
        true
    }

    /// Reads file bytes, with an empty value for missing or unreadable data
    #[must_use]
    pub fn read(bytes: Option<&[u8]>) -> Self {
        bytes
            .and_then(|bytes| serde_json::from_slice(bytes).ok())
            .unwrap_or_default()
    }

    /// Gives compact JSON bytes with the iPhone keys
    ///
    /// # Panics
    /// Panics if serialization of these JSON-compatible fields fails.
    #[must_use]
    pub fn write(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("Follow fields always serialize")
    }

    /// `true` when a follow has the given kind and key
    #[must_use]
    pub fn is_followed(&self, kind: FollowKind, key: &str) -> bool {
        self.follows
            .iter()
            .any(|follow| follow.kind == kind && same_key(&follow.key, key))
    }
}

/// `true` when two keys are canonically equivalent
///
/// Swift `String` equality uses canonical equivalence, so `FollowList` of Rainbrook uses it for the key.
pub(crate) fn same_key(left: &str, right: &str) -> bool {
    use unicode_normalization::UnicodeNormalization;
    left == right || left.nfc().eq(right.nfc())
}

pub(crate) fn unix_date(date: &Number) -> i64 {
    if let Some(seconds) = date.as_i64() {
        return seconds.saturating_add(APPLE_EPOCH_OFFSET);
    }
    // Swift truncates the Unix date after it adds the epoch offset.
    #[expect(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
    {
        (date.as_f64().unwrap_or_default() + APPLE_EPOCH_OFFSET as f64) as i64
    }
}

pub(crate) fn stored_date(date: i64) -> Number {
    let seconds = i128::from(date) - i128::from(APPLE_EPOCH_OFFSET);
    serde_json::from_str(&seconds.to_string()).expect("The date fits a JSON number")
}

#[cfg(test)]
mod tests {
    use super::LibraryContents;

    #[test]
    fn a_write_keeps_the_stored_date_number() {
        // A Swift `Date` is a `Double`. The write must give the same number, not a number one unit away.
        let bytes = br#"{"releases":[{"feedGuid":"r","title":"R","artist":"A","typeWord":"Album","tracks":[],"releaseDate":978307100.1234567}],"singleTracks":[]}"#;
        let written = LibraryContents::read(Some(bytes)).write();
        let text = String::from_utf8(written).unwrap();
        assert!(
            text.contains(r#""releaseDate":978307100.1234567"#),
            "api task 010 item 3: the write changed the stored date. Keep the serde_json feature float_roundtrip in api/Cargo.toml. The write gave {text}"
        );
    }
}

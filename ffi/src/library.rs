//! The Library binding (musicindex ADR 0117 R-CORE-1).

use musicindex_api::library as core;
use std::sync::Mutex;

/// A JSON field that the binding could not read
#[derive(Debug, uniffi::Error)]
pub enum LibraryBindingError {
    /// An opaque field is not valid JSON.
    InvalidJson { detail: String },
}
impl std::fmt::Display for LibraryBindingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidJson { detail } => write!(f, "Invalid Library JSON: {detail}"),
        }
    }
}
impl std::error::Error for LibraryBindingError {}
fn read_json(text: Option<String>) -> Result<Option<serde_json::Value>, LibraryBindingError> {
    text.map(|text| {
        serde_json::from_str::<Option<serde_json::Value>>(&text).map_err(|error| {
            LibraryBindingError::InvalidJson {
                detail: error.to_string(),
            }
        })
    })
    .transpose()
    .map(Option::flatten)
}

/// The `LibraryPublisher` values of the core
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LibraryPublisher {
    /// The `publisher_feed_guid` value.
    pub publisher_feed_guid: Option<String>,
    /// The `remote_feed_title` value.
    pub remote_feed_title: Option<String>,
    /// The `direction` value.
    pub direction: Option<String>,
    /// The `music_feed_guid` value.
    pub music_feed_guid: Option<String>,
    /// The `remote_release_artist` value.
    pub remote_release_artist: Option<String>,
    /// The `remote_release_artist_source` value.
    pub remote_release_artist_source: Option<String>,
    /// The `two_way_validated` value.
    pub two_way_validated: Option<bool>,
    /// The `role_agreement` value.
    pub role_agreement: Option<String>,
    /// The `publisher_rel` value.
    pub publisher_rel: Option<String>,
    /// The `music_rel` value.
    pub music_rel: Option<String>,
}
impl From<core::LibraryPublisher> for LibraryPublisher {
    fn from(value: core::LibraryPublisher) -> Self {
        Self {
            publisher_feed_guid: value.publisher_feed_guid,
            remote_feed_title: value.remote_feed_title,
            direction: value.direction,
            music_feed_guid: value.music_feed_guid,
            remote_release_artist: value.remote_release_artist,
            remote_release_artist_source: value.remote_release_artist_source,
            two_way_validated: value.two_way_validated,
            role_agreement: value.role_agreement,
            publisher_rel: value.publisher_rel,
            music_rel: value.music_rel,
        }
    }
}
impl TryFrom<LibraryPublisher> for core::LibraryPublisher {
    type Error = LibraryBindingError;
    fn try_from(value: LibraryPublisher) -> Result<Self, Self::Error> {
        Ok(Self {
            publisher_feed_guid: value.publisher_feed_guid,
            remote_feed_title: value.remote_feed_title,
            direction: value.direction,
            music_feed_guid: value.music_feed_guid,
            remote_release_artist: value.remote_release_artist,
            remote_release_artist_source: value.remote_release_artist_source,
            two_way_validated: value.two_way_validated,
            role_agreement: value.role_agreement,
            publisher_rel: value.publisher_rel,
            music_rel: value.music_rel,
        })
    }
}

/// The `LibraryArtistInputs` values of the core
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LibraryArtistInputs {
    /// The `release_artist` value.
    pub release_artist: Option<String>,
    /// The `release_artist_source` value.
    pub release_artist_source: Option<String>,
    /// The `publishers` value.
    pub publishers: Vec<LibraryPublisher>,
}
impl From<core::LibraryArtistInputs> for LibraryArtistInputs {
    fn from(value: core::LibraryArtistInputs) -> Self {
        Self {
            release_artist: value.release_artist,
            release_artist_source: value.release_artist_source,
            publishers: value.publishers.into_iter().map(Into::into).collect(),
        }
    }
}
impl TryFrom<LibraryArtistInputs> for core::LibraryArtistInputs {
    type Error = LibraryBindingError;
    fn try_from(value: LibraryArtistInputs) -> Result<Self, Self::Error> {
        Ok(Self {
            release_artist: value.release_artist,
            release_artist_source: value.release_artist_source,
            publishers: value
                .publishers
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
        })
    }
}

/// The `LibraryTrack` values of the core
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LibraryTrack {
    /// The `feed_guid` value.
    pub feed_guid: String,
    /// The `track_guid` value.
    pub track_guid: String,
    /// The `title` value.
    pub title: String,
    /// The `artist` value.
    pub artist: String,
    /// The `artist_inputs` value.
    pub artist_inputs: Option<LibraryArtistInputs>,
    /// The `release_title` value.
    pub release_title: String,
    /// The `type_word` value.
    pub type_word: String,
    /// The `release_kind` value.
    pub release_kind: Option<String>,
    /// The `track_count` value.
    pub track_count: Option<i64>,
    /// The `source` value.
    pub source: Option<String>,
    /// The `medium` value.
    pub medium: Option<String>,
    /// The `podcast_guid` value.
    pub podcast_guid: Option<String>,
    /// The `value_blocks` value.
    pub value_blocks: Option<String>,
    /// The `release_date` value.
    pub release_date: Option<i64>,
    /// The `artwork_url` value.
    pub artwork_url: Option<String>,
    /// The `duration_seconds` value.
    pub duration_seconds: Option<i64>,
    /// The `audio_url` value.
    pub audio_url: String,
    /// The `match` value.
    pub r#match: Option<String>,
    /// The `item_guid` value.
    pub item_guid: Option<String>,
    /// The `channel_value_blocks` value.
    pub channel_value_blocks: Option<String>,
}
impl From<core::LibraryTrack<i64>> for LibraryTrack {
    fn from(value: core::LibraryTrack<i64>) -> Self {
        Self {
            feed_guid: value.feed_guid,
            track_guid: value.track_guid,
            title: value.title,
            artist: value.artist,
            artist_inputs: value.artist_inputs.map(Into::into),
            release_title: value.release_title,
            type_word: value.type_word,
            release_kind: value.release_kind,
            track_count: value.track_count,
            source: value.source.map(|value| value.to_string()),
            medium: value.medium,
            podcast_guid: value.podcast_guid,
            value_blocks: value.value_blocks.map(|value| value.to_string()),
            release_date: value.release_date,
            artwork_url: value.artwork_url,
            duration_seconds: value.duration_seconds,
            audio_url: value.audio_url,
            r#match: value.r#match,
            item_guid: value.item_guid,
            channel_value_blocks: value.channel_value_blocks.map(|value| value.to_string()),
        }
    }
}
impl TryFrom<LibraryTrack> for core::LibraryTrack<i64> {
    type Error = LibraryBindingError;
    fn try_from(value: LibraryTrack) -> Result<Self, Self::Error> {
        Ok(Self {
            feed_guid: value.feed_guid,
            track_guid: value.track_guid,
            title: value.title,
            artist: value.artist,
            artist_inputs: value.artist_inputs.map(TryInto::try_into).transpose()?,
            release_title: value.release_title,
            type_word: value.type_word,
            release_kind: value.release_kind,
            track_count: value.track_count,
            source: read_json(value.source)?,
            medium: value.medium,
            podcast_guid: value.podcast_guid,
            value_blocks: read_json(value.value_blocks)?,
            release_date: value.release_date,
            artwork_url: value.artwork_url,
            duration_seconds: value.duration_seconds,
            audio_url: value.audio_url,
            r#match: value.r#match,
            item_guid: value.item_guid,
            channel_value_blocks: read_json(value.channel_value_blocks)?,
        })
    }
}

/// The `LibraryRelease` values of the core
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LibraryRelease {
    /// The `feed_guid` value.
    pub feed_guid: String,
    /// The `title` value.
    pub title: String,
    /// The `artist` value.
    pub artist: String,
    /// The `artist_inputs` value.
    pub artist_inputs: Option<LibraryArtistInputs>,
    /// The `type_word` value.
    pub type_word: String,
    /// The `release_kind` value.
    pub release_kind: Option<String>,
    /// The `track_count` value.
    pub track_count: Option<i64>,
    /// The `source` value.
    pub source: Option<String>,
    /// The `medium` value.
    pub medium: Option<String>,
    /// The `podcast_guid` value.
    pub podcast_guid: Option<String>,
    /// The `value_blocks` value.
    pub value_blocks: Option<String>,
    /// The `release_date` value.
    pub release_date: Option<i64>,
    /// The `artwork_url` value.
    pub artwork_url: Option<String>,
    /// The `tracks` value.
    pub tracks: Vec<LibraryTrack>,
}
impl From<core::LibraryRelease<i64>> for LibraryRelease {
    fn from(value: core::LibraryRelease<i64>) -> Self {
        Self {
            feed_guid: value.feed_guid,
            title: value.title,
            artist: value.artist,
            artist_inputs: value.artist_inputs.map(Into::into),
            type_word: value.type_word,
            release_kind: value.release_kind,
            track_count: value.track_count,
            source: value.source.map(|value| value.to_string()),
            medium: value.medium,
            podcast_guid: value.podcast_guid,
            value_blocks: value.value_blocks.map(|value| value.to_string()),
            release_date: value.release_date,
            artwork_url: value.artwork_url,
            tracks: value.tracks.into_iter().map(Into::into).collect(),
        }
    }
}
impl TryFrom<LibraryRelease> for core::LibraryRelease<i64> {
    type Error = LibraryBindingError;
    fn try_from(value: LibraryRelease) -> Result<Self, Self::Error> {
        Ok(Self {
            feed_guid: value.feed_guid,
            title: value.title,
            artist: value.artist,
            artist_inputs: value.artist_inputs.map(TryInto::try_into).transpose()?,
            type_word: value.type_word,
            release_kind: value.release_kind,
            track_count: value.track_count,
            source: read_json(value.source)?,
            medium: value.medium,
            podcast_guid: value.podcast_guid,
            value_blocks: read_json(value.value_blocks)?,
            release_date: value.release_date,
            artwork_url: value.artwork_url,
            tracks: value
                .tracks
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
        })
    }
}

/// The kind of a follow
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum FollowKind {
    /// An artist name.
    ArtistName,
    /// An artist publisher feed.
    ArtistPublisher,
    /// A playlist feed.
    Playlist,
    /// A curator feed.
    Curator,
}
impl From<FollowKind> for core::FollowKind {
    fn from(value: FollowKind) -> Self {
        match value {
            FollowKind::ArtistName => Self::ArtistName,
            FollowKind::ArtistPublisher => Self::ArtistPublisher,
            FollowKind::Playlist => Self::Playlist,
            FollowKind::Curator => Self::Curator,
        }
    }
}
impl From<core::FollowKind> for FollowKind {
    fn from(value: core::FollowKind) -> Self {
        match value {
            core::FollowKind::ArtistName => Self::ArtistName,
            core::FollowKind::ArtistPublisher => Self::ArtistPublisher,
            core::FollowKind::Playlist => Self::Playlist,
            core::FollowKind::Curator => Self::Curator,
        }
    }
}
/// A follow with its stable kind and key
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct Follow {
    /// The kind of follow.
    pub kind: FollowKind,
    /// The name key or feed GUID.
    pub key: String,
    /// The display name.
    pub name: String,
}
impl From<core::Follow> for Follow {
    fn from(value: core::Follow) -> Self {
        Self {
            kind: value.kind.into(),
            key: value.key,
            name: value.name,
        }
    }
}
impl From<Follow> for core::Follow {
    fn from(value: Follow) -> Self {
        Self {
            kind: value.kind.into(),
            key: value.key,
            name: value.name,
        }
    }
}

/// An input to the Library model
#[derive(Clone, Debug, uniffi::Enum)]
pub enum LibraryEvent {
    /// Loads the stored file bytes.
    Load {
        library: Option<Vec<u8>>,
        follows: Option<Vec<u8>>,
    },
    /// Adds or replaces a release with Unix dates.
    AddRelease { release: LibraryRelease },
    /// Adds a track with a Unix date.
    AddTrack { track: LibraryTrack },
    /// Removes a release.
    RemoveRelease { feed_guid: String },
    /// Removes a track and keeps the other release tracks.
    RemoveTrack { track_guid: String },
    /// Sets the artist inputs of each item of a feed.
    SetArtistInputs {
        feed_guid: String,
        inputs: LibraryArtistInputs,
    },
    /// Adds a follow.
    Follow { follow: Follow },
    /// Removes a follow.
    Unfollow { kind: FollowKind, key: String },
    /// The screen closed.
    Closed,
    /// The app entered the background.
    AppPaused,
    /// The app returned from the background.
    AppResumed,
}
impl TryFrom<LibraryEvent> for core::LibraryEvent {
    type Error = LibraryBindingError;
    fn try_from(event: LibraryEvent) -> Result<Self, Self::Error> {
        Ok(match event {
            LibraryEvent::Load { library, follows } => Self::Load { library, follows },
            LibraryEvent::AddRelease { release } => Self::AddRelease {
                release: release.try_into()?,
            },
            LibraryEvent::AddTrack { track } => Self::AddTrack {
                track: track.try_into()?,
            },
            LibraryEvent::RemoveRelease { feed_guid } => Self::RemoveRelease { feed_guid },
            LibraryEvent::RemoveTrack { track_guid } => Self::RemoveTrack { track_guid },
            LibraryEvent::SetArtistInputs { feed_guid, inputs } => Self::SetArtistInputs {
                feed_guid,
                inputs: inputs.try_into()?,
            },
            LibraryEvent::Follow { follow } => Self::Follow {
                follow: follow.into(),
            },
            LibraryEvent::Unfollow { kind, key } => Self::Unfollow {
                kind: kind.into(),
                key,
            },
            LibraryEvent::Closed => Self::Closed,
            LibraryEvent::AppPaused => Self::AppPaused,
            LibraryEvent::AppResumed => Self::AppResumed,
        })
    }
}

/// A stored file for the app to write
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum LibraryEffect {
    /// Writes the Library file.
    SaveLibrary { json: Vec<u8> },
    /// Writes the follow file.
    SaveFollows { json: Vec<u8> },
}
impl From<core::LibraryEffect> for LibraryEffect {
    fn from(effect: core::LibraryEffect) -> Self {
        match effect {
            core::LibraryEffect::SaveLibrary { json } => Self::SaveLibrary { json },
            core::LibraryEffect::SaveFollows { json } => Self::SaveFollows { json },
        }
    }
}

/// The Library rows in stored sequence, with Unix dates
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LibraryView {
    /// The releases, identified by feed GUID.
    pub releases: Vec<LibraryRelease>,
    /// The single tracks, identified by track GUID.
    pub single_tracks: Vec<LibraryTrack>,
    /// The follows, identified by kind and key.
    pub follows: Vec<Follow>,
    /// Each track one time, with release tracks first.
    pub all_tracks: Vec<LibraryTrack>,
}
impl From<core::LibraryView> for LibraryView {
    fn from(view: core::LibraryView) -> Self {
        Self {
            releases: view.releases.into_iter().map(Into::into).collect(),
            single_tracks: view.single_tracks.into_iter().map(Into::into).collect(),
            follows: view.follows.into_iter().map(Into::into).collect(),
            all_tracks: view.all_tracks.into_iter().map(Into::into).collect(),
        }
    }
}

/// The Library step function of the core
#[derive(Debug, Default, uniffi::Object)]
pub struct LibraryModel {
    model: Mutex<core::LibraryModel>,
}

#[uniffi::export]
impl LibraryModel {
    /// Makes an empty Library
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Applies one event and gives the required file writes
    ///
    /// # Errors
    /// Returns an error if an opaque input field is not valid JSON.
    pub fn update(&self, event: LibraryEvent) -> Result<Vec<LibraryEffect>, LibraryBindingError> {
        let event = event.try_into()?;
        Ok(crate::lock(&self.model)
            .update(event)
            .into_iter()
            .map(Into::into)
            .collect())
    }

    /// Gives all Library rows
    #[must_use]
    pub fn view(&self) -> LibraryView {
        crate::lock(&self.model).view().into()
    }

    /// `true` when the Library has a release with this feed GUID
    #[must_use]
    pub fn contains_feed(&self, feed_guid: &str) -> bool {
        crate::lock(&self.model).view().contains_feed(feed_guid)
    }

    /// `true` when the Library has a track with this track GUID
    #[must_use]
    pub fn contains_track(&self, track_guid: &str) -> bool {
        crate::lock(&self.model).view().contains_track(track_guid)
    }

    /// `true` when a follow has this kind and key
    #[must_use]
    pub fn is_followed(&self, kind: FollowKind, key: &str) -> bool {
        crate::lock(&self.model)
            .view()
            .is_followed(kind.into(), key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_poisoned_lock_keeps_the_library() {
        let model = LibraryModel::new();
        model
            .update(LibraryEvent::Follow {
                follow: Follow {
                    kind: FollowKind::Curator,
                    key: "c".into(),
                    name: "C".into(),
                },
            })
            .unwrap();
        crate::test_support::poison(&model.model);
        assert!(model.is_followed(FollowKind::Curator, "c"));
        assert!(model.update(LibraryEvent::Closed).unwrap().is_empty());
    }

    #[test]
    fn invalid_json_does_not_change_state() {
        let model = LibraryModel::new();
        model
            .update(LibraryEvent::Load {
                library: Some(
                    include_bytes!("../../api/cases/library/iphone-library-current.json").to_vec(),
                ),
                follows: None,
            })
            .unwrap();
        let before = model.view();
        let mut track = before.single_tracks[0].clone();
        track.source = Some("{".into());
        assert!(model.update(LibraryEvent::AddTrack { track }).is_err());
        assert_eq!(model.view(), before);
        assert_eq!(read_json(Some("null".into())).unwrap(), None);
    }
}

//! The Library binding (musicindex ADR 0117 R-CORE-1).

use crate::player::QueueToolReason;
use crate::row_lines::RowLine;
use musicindex_api::library as core;
use musicindex_language::Language;
use std::sync::{Arc, Mutex};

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
    /// The item has the explicit mark.
    pub is_explicit: bool,
    /// The group of the feed.
    pub group: crate::station::MediumGroup,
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
    /// The publish date of the item in Unix seconds, or `None` for a record from before musicindex ADR 0151.
    #[uniffi(default = None)]
    pub pub_date: Option<i64>,
    /// The `artwork_url` value.
    pub artwork_url: Option<String>,
    /// The `duration_seconds` value.
    pub duration_seconds: Option<i64>,
    /// The `audio_url` value.
    pub audio_url: String,
    /// The media candidates in trial sequence.
    pub candidates: Vec<crate::feed::MediaCandidate>,
    pub versions: Vec<crate::feed::MediaCandidate>,
    /// The `match` value.
    pub r#match: Option<String>,
    /// The `item_guid` value.
    pub item_guid: Option<String>,
    /// The `channel_value_blocks` value.
    pub channel_value_blocks: Option<String>,
    /// `true` when a private item has a value time split with a remote item, or `None` when the record does not state it.
    #[uniffi(default = None)]
    pub has_songs: Option<bool>,
}
impl From<core::LibraryTrack<i64>> for LibraryTrack {
    fn from(value: core::LibraryTrack<i64>) -> Self {
        Self {
            is_explicit: value.is_explicit,
            group: value.group.into(),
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
            pub_date: value.pub_date,
            artwork_url: value.artwork_url,
            duration_seconds: value.duration_seconds,
            audio_url: value.audio_url,
            candidates: value.candidates.into_iter().map(Into::into).collect(),
            versions: value.versions.into_iter().map(Into::into).collect(),
            r#match: value.r#match,
            item_guid: value.item_guid,
            channel_value_blocks: value.channel_value_blocks.map(|value| value.to_string()),
            has_songs: value.has_songs,
        }
    }
}
impl TryFrom<LibraryTrack> for core::LibraryTrack<i64> {
    type Error = LibraryBindingError;
    fn try_from(value: LibraryTrack) -> Result<Self, Self::Error> {
        Ok(Self {
            is_explicit: value.is_explicit,
            group: value.group.into(),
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
            pub_date: value.pub_date,
            artwork_url: value.artwork_url,
            duration_seconds: value.duration_seconds,
            audio_url: value.audio_url,
            candidates: value.candidates.into_iter().map(Into::into).collect(),
            versions: value.versions.into_iter().map(Into::into).collect(),
            r#match: value.r#match,
            item_guid: value.item_guid,
            channel_value_blocks: read_json(value.channel_value_blocks)?,
            has_songs: value.has_songs,
        })
    }
}

/// The `LibraryRelease` values of the core
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LibraryRelease {
    /// The item has the explicit mark.
    pub is_explicit: bool,
    /// The group of the feed.
    pub group: crate::station::MediumGroup,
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
    /// The identities of the removed episodes of a show
    #[uniffi(default = [])]
    pub removed_episodes: Vec<String>,
}
impl From<core::LibraryRelease<i64>> for LibraryRelease {
    fn from(value: core::LibraryRelease<i64>) -> Self {
        Self {
            is_explicit: value.is_explicit,
            group: value.group.into(),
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
            removed_episodes: value.removed_episodes,
        }
    }
}
impl TryFrom<LibraryRelease> for core::LibraryRelease<i64> {
    type Error = LibraryBindingError;
    fn try_from(value: LibraryRelease) -> Result<Self, Self::Error> {
        Ok(Self {
            is_explicit: value.is_explicit,
            group: value.group.into(),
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
            removed_episodes: value.removed_episodes,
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
    /// A release feed.
    Release,
}
impl From<FollowKind> for core::FollowKind {
    fn from(value: FollowKind) -> Self {
        match value {
            FollowKind::ArtistName => Self::ArtistName,
            FollowKind::ArtistPublisher => Self::ArtistPublisher,
            FollowKind::Playlist => Self::Playlist,
            FollowKind::Curator => Self::Curator,
            FollowKind::Release => Self::Release,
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
            core::FollowKind::Release => Self::Release,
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
/// The followed feed GUIDs of one follow, identified by its kind and key
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LibraryFollowFeeds {
    /// The follow kind.
    pub kind: FollowKind,
    /// The follow key.
    pub key: String,
    /// The feed GUIDs of the last read of this follow.
    pub feed_guids: Vec<String>,
}
impl From<core::LibraryFollowFeeds> for LibraryFollowFeeds {
    fn from(value: core::LibraryFollowFeeds) -> Self {
        Self {
            kind: value.kind.into(),
            key: value.key,
            feed_guids: value.feed_guids,
        }
    }
}
/// The binding of a followed artist feed for the push
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LibraryPushFeed {
    pub feed_guid: String,
    pub explicit: Option<bool>,
    pub group: crate::station::MediumGroup,
}

impl From<core::LibraryPushFeed> for LibraryPushFeed {
    fn from(value: core::LibraryPushFeed) -> Self {
        Self {
            feed_guid: value.feed_guid,
            explicit: value.explicit,
            group: value.group.into(),
        }
    }
}

impl From<LibraryPushFeed> for core::LibraryPushFeed {
    fn from(value: LibraryPushFeed) -> Self {
        Self {
            feed_guid: value.feed_guid,
            explicit: value.explicit,
            group: value.group.into(),
        }
    }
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
    AddPrivateFeed {
        feed: crate::feed::PrivateFeed,
        source: PrivateFeedSource,
        release_id: String,
        track_ids: Vec<String>,
    },
    ApplyPrivateFeed {
        feed_guid: String,
        outcome: PrivateFeedOutcome,
        downloaded_track_keys: Vec<String>,
        track_ids: Vec<String>,
    },
    /// Sets the node capabilities.
    NodeOptions { options: crate::api::NodeOptions },
    /// Reads the publisher facts with a one-hour cache.
    ReadArtistFacts {
        now_ms: u64,
        unix_secs: i64,
        refresh: bool,
    },
    /// Reads the public curators and playlists.
    ReadPublicData { now_ms: u64, unix_secs: i64 },
    /// Sets the saved filter and its node fields.
    Filter {
        filter: Option<crate::api::ListFilter>,
    },
    /// Sets the public playlist filter toggle.
    PublicPlaylistsFilter { on: bool },
    /// Sets the artist push switch.
    PushArtists {
        on: bool,
        now_ms: u64,
        unix_secs: i64,
    },
    /// Sets automatic downloads for saved shows
    AutoDownloadPodcasts {
        on: bool,
        now_ms: u64,
        unix_secs: i64,
    },
    /// Starts a due read or an explicit refresh.
    ReadFollowedFeeds {
        now_ms: u64,
        unix_secs: i64,
        refresh: bool,
    },
    /// Gives the HTTP response of an open request.
    Response {
        request: u64,
        status: u16,
        retry_after: Option<String>,
        body: Vec<u8>,
        now_ms: u64,
    },
    /// The request gave no HTTP response.
    NetworkFailed { request: u64 },
    /// Gives the two app clocks and the start of the local day.
    Clock {
        now_ms: u64,
        unix_secs: i64,
        day_start_secs: i64,
    },
    /// Adds the play time since the last event for this track.
    Played {
        track_guid: String,
        played_ms: u64,
        duration_ms: Option<u64>,
    },
    /// Marks the new items of a row as heard.
    MarkHeard { row_id: String },
    /// Restores the new items of a row after Mark as Heard.
    UndoMarkHeard { row_id: String },
    /// Adds the resolved items.
    Add { items: LibraryAddItems },
    /// Adds the items of a batch and keeps them for undo.
    AddBatch {
        undo: u64,
        items: Vec<LibraryAddItems>,
    },
    /// Uses `later_downloads` to keep or remove the items of the batch.
    UndoAddBatch {
        undo: u64,
        later_downloads: Vec<String>,
    },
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
    /// Removes a track. The show stays if the track is an episode.
    RemoveTrack { track_guid: String },
    /// Restores named episodes to a saved show from its earlier record
    RestoreEpisodes {
        release: LibraryRelease,
        track_guids: Vec<String>,
    },
    /// Sets the artist inputs of each item of a feed.
    SetArtistInputs {
        feed_guid: String,
        inputs: LibraryArtistInputs,
    },
    /// Adds a follow.
    Follow { follow: Follow },
    /// Removes a follow.
    Unfollow { kind: FollowKind, key: String },
    /// Sets the sort of one Library list.
    Sort { list: LibraryList, sort: ListSort },
    /// Selects a view of the segment Podcasts (musicindex ADR 0151 R-LIBPOD-3 item 3).
    PodcastView { view: PodcastView },
    /// Sets the Library search text.
    Search { text: String },
    /// Keeps new search rows hidden while a message shows.
    SearchMessage { shown: bool },
    /// The screen closed.
    Closed,
    /// The app entered the background.
    AppPaused,
    /// The app returned from the background.
    AppResumed,
}
impl TryFrom<LibraryEvent> for core::LibraryEvent {
    type Error = LibraryBindingError;
    #[expect(
        clippy::too_many_lines,
        reason = "One match converts each Library event."
    )]
    fn try_from(event: LibraryEvent) -> Result<Self, Self::Error> {
        Ok(match event {
            LibraryEvent::AddPrivateFeed {
                feed,
                source,
                release_id,
                track_ids,
            } => Self::AddPrivateFeed {
                feed: feed.into(),
                source: source.into(),
                release_id,
                track_ids,
            },
            LibraryEvent::ApplyPrivateFeed {
                feed_guid,
                outcome,
                downloaded_track_keys,
                track_ids,
            } => Self::ApplyPrivateFeed {
                feed_guid,
                outcome: outcome.into(),
                downloaded_track_keys,
                track_ids,
            },
            LibraryEvent::NodeOptions { options } => Self::NodeOptions {
                options: options.into(),
            },
            LibraryEvent::ReadArtistFacts {
                now_ms,
                unix_secs,
                refresh,
            } => Self::ReadArtistFacts {
                now_ms,
                unix_secs,
                refresh,
            },
            LibraryEvent::ReadPublicData { now_ms, unix_secs } => {
                Self::ReadPublicData { now_ms, unix_secs }
            }
            LibraryEvent::Filter { filter } => Self::Filter {
                filter: filter.map(crate::api::ListFilter::into_core),
            },
            LibraryEvent::PublicPlaylistsFilter { on } => Self::PublicPlaylistsFilter { on },
            LibraryEvent::PushArtists {
                on,
                now_ms,
                unix_secs,
            } => Self::PushArtists {
                on,
                now_ms,
                unix_secs,
            },
            LibraryEvent::AutoDownloadPodcasts {
                on,
                now_ms,
                unix_secs,
            } => Self::AutoDownloadPodcasts {
                on,
                now_ms,
                unix_secs,
            },
            LibraryEvent::ReadFollowedFeeds {
                now_ms,
                unix_secs,
                refresh,
            } => Self::ReadFollowedFeeds {
                now_ms,
                unix_secs,
                refresh,
            },
            LibraryEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            } => Self::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            },
            LibraryEvent::NetworkFailed { request } => Self::NetworkFailed { request },
            LibraryEvent::Clock {
                now_ms,
                unix_secs,
                day_start_secs,
            } => Self::Clock {
                now_ms,
                unix_secs,
                day_start_secs,
            },
            LibraryEvent::Played {
                track_guid,
                played_ms,
                duration_ms,
            } => Self::Played {
                track_guid,
                played_ms,
                duration_ms,
            },
            LibraryEvent::MarkHeard { row_id } => Self::MarkHeard { row_id },
            LibraryEvent::UndoMarkHeard { row_id } => Self::UndoMarkHeard { row_id },
            LibraryEvent::Add { items } => Self::Add {
                items: items.try_into()?,
            },
            LibraryEvent::AddBatch { undo, items } => Self::AddBatch {
                undo,
                items: items
                    .into_iter()
                    .map(TryInto::try_into)
                    .collect::<Result<_, _>>()?,
            },
            LibraryEvent::UndoAddBatch {
                undo,
                later_downloads,
            } => Self::UndoAddBatch {
                undo,
                later_downloads,
            },
            LibraryEvent::Load { library, follows } => Self::Load { library, follows },
            LibraryEvent::AddRelease { release } => Self::AddRelease {
                release: release.try_into()?,
            },
            LibraryEvent::AddTrack { track } => Self::AddTrack {
                track: track.try_into()?,
            },
            LibraryEvent::RemoveRelease { feed_guid } => Self::RemoveRelease { feed_guid },
            LibraryEvent::RemoveTrack { track_guid } => Self::RemoveTrack { track_guid },
            LibraryEvent::RestoreEpisodes {
                release,
                track_guids,
            } => Self::RestoreEpisodes {
                release: release.try_into()?,
                track_guids,
            },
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
            LibraryEvent::Sort { list, sort } => Self::Sort {
                list: list.into(),
                sort: sort.into(),
            },
            LibraryEvent::PodcastView { view } => Self::PodcastView { view: view.into() },
            LibraryEvent::Search { text } => Self::Search { text },
            LibraryEvent::SearchMessage { shown } => Self::SearchMessage { shown },
            LibraryEvent::Closed => Self::Closed,
            LibraryEvent::AppPaused => Self::AppPaused,
            LibraryEvent::AppResumed => Self::AppResumed,
        })
    }
}

/// An effect for the app to do
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum LibraryEffect {
    /// Sends one GET request.
    Send { request: u64, url: String },
    /// Gives a clock event at this time or later.
    WakeAt { at_ms: u64 },
    /// Writes the Library file.
    SaveLibrary { json: Vec<u8> },
    /// Writes the follow file.
    SaveFollows { json: Vec<u8> },
    /// Gives new episodes to download
    Download { tracks: Vec<LibraryTrack> },
}
impl From<core::LibraryEffect> for LibraryEffect {
    fn from(effect: core::LibraryEffect) -> Self {
        match effect {
            core::LibraryEffect::Send { request, url } => Self::Send { request, url },
            core::LibraryEffect::WakeAt { at_ms } => Self::WakeAt { at_ms },
            core::LibraryEffect::SaveLibrary { json } => Self::SaveLibrary { json },
            core::LibraryEffect::SaveFollows { json } => Self::SaveFollows { json },
            core::LibraryEffect::Download { tracks } => Self::Download {
                tracks: tracks.into_iter().map(Into::into).collect(),
            },
        }
    }
}

/// The Library rows in stored sequence, with Unix dates
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Each flag gives a different property."
)]
pub struct LibraryView {
    /// A public playlist that shows has an unknown explicit flag.
    pub explicit_unknown: bool,
    pub private_feeds: Vec<LibraryPrivateFeed>,
    /// The publisher facts are available.
    pub has_artist_facts: bool,
    /// The start of the last facts read, in Unix seconds.
    pub artist_facts_read_at: Option<i64>,
    /// The facts read state.
    pub artist_facts_state: crate::api::ListState,
    /// The saved row facts and the current public playlists are complete.
    pub has_public_data: bool,
    /// The public playlist filter state.
    pub public_filter: crate::api::FilterState,

    /// The followed feed GUIDs without duplicates.
    pub followed_feeds: Vec<String>,
    /// The followed feed GUIDs of each follow with a cached read, in the sequence of the follows.
    pub followed_feeds_by_follow: Vec<LibraryFollowFeeds>,
    pub artist_push_feeds: Vec<LibraryPushFeed>,
    pub artist_push_feeds_known: bool,
    /// The followed feed read state.
    pub followed_feeds_state: crate::api::ListState,
    /// The start time of the last full read, in Unix seconds.
    pub followed_feeds_read_at: Option<i64>,
    /// `true` when a full read is due.
    pub followed_feeds_is_due: bool,
    /// The releases, identified by feed GUID.
    pub releases: Vec<LibraryRelease>,
    /// The single tracks, identified by track GUID.
    pub single_tracks: Vec<LibraryTrack>,
    /// The follows, identified by kind and key.
    pub follows: Vec<Follow>,
    /// Each track one time, with release tracks first.
    pub all_tracks: Vec<LibraryTrack>,
    /// The sorted lists and search result.
    pub lists: LibraryListsView,
}
impl LibraryView {
    fn from_core(view: core::LibraryView, language: Language) -> Self {
        Self {
            explicit_unknown: view.explicit_unknown,
            private_feeds: view.private_feeds.into_iter().map(Into::into).collect(),
            has_artist_facts: view.has_artist_facts,
            artist_facts_read_at: view.artist_facts_read_at,
            artist_facts_state: view.artist_facts_state.into(),
            has_public_data: view.has_public_data,
            public_filter: crate::api::FilterState::from_core(view.public_filter, language),
            followed_feeds: view.followed_feeds,
            followed_feeds_by_follow: view
                .followed_feeds_by_follow
                .into_iter()
                .map(Into::into)
                .collect(),
            artist_push_feeds: view.artist_push_feeds.into_iter().map(Into::into).collect(),
            artist_push_feeds_known: view.artist_push_feeds_known,
            followed_feeds_state: view.followed_feeds_state.into(),
            followed_feeds_read_at: view.followed_feeds_read_at,
            followed_feeds_is_due: view.followed_feeds_is_due,
            releases: view.releases.into_iter().map(Into::into).collect(),
            single_tracks: view.single_tracks.into_iter().map(Into::into).collect(),
            follows: view.follows.into_iter().map(Into::into).collect(),
            all_tracks: view.all_tracks.into_iter().map(Into::into).collect(),
            lists: view.lists.into(),
        }
    }
}

/// The Library step function of the core
#[derive(Debug, Default, uniffi::Object)]
pub struct LibraryModel {
    model: Mutex<core::LibraryModel>,
}

/// The binding type for `musicindex_api::library::LibraryNameField`
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum LibraryNameField {
    /// The artist field.
    Artist,
    /// The release field.
    Release,
}
impl From<LibraryNameField> for core::LibraryNameField {
    fn from(value: LibraryNameField) -> Self {
        match value {
            LibraryNameField::Artist => Self::Artist,
            LibraryNameField::Release => Self::Release,
        }
    }
}

/// The binding type for `musicindex_api::library::LibraryNameRow`
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LibraryNameRow {
    /// The saved release has the explicit mark.
    pub is_explicit: bool,
    /// The key with the prefix `Library:`. A key has no capital letter, so no ID of a node row is equal to it.
    pub id: String,
    /// The name to show.
    pub name: String,
}
impl From<core::LibraryNameRow> for LibraryNameRow {
    fn from(value: core::LibraryNameRow) -> Self {
        Self {
            is_explicit: value.is_explicit,
            id: value.id,
            name: value.name,
        }
    }
}

#[uniffi::export]
impl LibraryModel {
    /// Makes an empty Library
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Makes an empty Library with the API base URL
    #[uniffi::constructor]
    #[must_use]
    pub fn with_base_url(base_url: &str) -> Self {
        Self {
            model: Mutex::new(core::LibraryModel::with_base_url(base_url)),
        }
    }

    /// Gives the GUIDs of the podcast tracks in the Library
    pub fn podcast_track_guids(&self) -> Vec<String> {
        crate::lock(&self.model).podcast_track_guids()
    }

    /// Applies one event and gives the effects for the app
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

    /// Gives the number of items that the batch added
    #[must_use]
    pub fn batch_count(&self, undo: u64) -> u32 {
        crate::lock(&self.model).batch_count(undo)
    }

    /// Gives the track GUIDs that stay in the Library after undo
    #[must_use]
    #[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
    pub fn batch_kept(&self, undo: u64, later_downloads: Vec<String>) -> Vec<String> {
        crate::lock(&self.model).batch_kept(undo, &later_downloads)
    }

    /// Gives the segment for the first show of the Library
    ///
    /// The app calls this method at the first show of the Library.
    /// Before `Load`, the method gives `None`. The app calls it again after `Load`.
    /// The method then keeps the first result for the app run.
    /// The segment that the person selects always wins.
    #[must_use]
    pub fn first_segment(&self) -> Option<LibrarySegment> {
        crate::lock(&self.model).first_segment().map(Into::into)
    }

    /// Gives the revision of the Library view
    ///
    /// Keep the revision and language of the last view.
    /// Make a new view when the revision or language changes.
    pub fn view_revision(&self) -> u64 {
        crate::lock(&self.model).view_revision()
    }

    /// Gives all Library rows
    #[must_use]
    #[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
    pub fn view(&self, language: String) -> LibraryView {
        let language = Language::from_tag(&language);
        LibraryView::from_core(crate::lock(&self.model).view(language), language)
    }

    /// Gives Library names that start with the prefix
    #[must_use]
    pub fn field_names(&self, field: LibraryNameField, prefix: &str) -> Vec<LibraryNameRow> {
        crate::lock(&self.model)
            .field_names(field.into(), prefix)
            .into_iter()
            .map(Into::into)
            .collect()
    }

    /// Gives the saved items for a feed page
    #[must_use]
    pub fn saved_items(&self) -> crate::api::SavedItems {
        crate::lock(&self.model).saved_items().into()
    }

    /// `true` when the Library has a release with this feed GUID
    #[must_use]
    pub fn contains_feed(&self, feed_guid: &str) -> bool {
        crate::lock(&self.model).contains_feed(feed_guid)
    }

    /// `true` when the Library has a track with this track GUID
    #[must_use]
    pub fn contains_track(&self, track_guid: &str) -> bool {
        crate::lock(&self.model).contains_track(track_guid)
    }

    /// Tells if the track has the New dot
    #[must_use]
    pub fn is_new_track(&self, guid: &str) -> bool {
        crate::lock(&self.model).is_new_track(guid)
    }

    /// `true` when a follow has this kind and key
    #[must_use]
    pub fn is_followed(&self, kind: FollowKind, key: &str) -> bool {
        crate::lock(&self.model).is_followed(kind.into(), key)
    }

    /// Gives the rows of the **Live** section of an artist page
    ///
    /// The app calls this method only for an artist follow.
    /// The app calls this method again after each Library change and after each new Live tab view.
    #[must_use]
    pub fn live_rows(
        &self,
        follow: Follow,
        live_tab: crate::api::LiveTabView,
    ) -> Vec<crate::api::LiveTabRow> {
        let follow = core::Follow::from(follow);
        let live_now = live_tab.live_now.into_iter().map(Into::into).collect();
        let starting_soon = live_tab.starting_soon.into_iter().map(Into::into).collect();
        let rows =
            crate::lock(&self.model).live_rows(follow.kind, &follow.key, live_now, starting_soon);
        rows.into_iter().map(Into::into).collect()
    }

    /// Gives the saved episodes of one show for its Library page, with the newest publish date first (musicindex
    /// ADR 0151 R-LIBPOD-4 item 3)
    #[must_use]
    pub fn show_episodes(&self, feed_guid: &str) -> Vec<LibraryTrack> {
        crate::lock(&self.model)
            .show_episodes(feed_guid)
            .into_iter()
            .map(Into::into)
            .collect()
    }

    /// Selects a random saved album or EP and keeps its track sequence
    ///
    /// Supply the queue feed GUIDs and a seed.
    /// All seed values give the same availability.
    /// Use this method after each queue or Library change.
    /// Also use it after `Load`.
    /// For each tap, use a new random seed.
    /// Make queue items with new identities.
    /// Send `AddToQueue` with those items.
    #[must_use]
    #[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
    pub fn random_album(&self, queue_feed_guids: Vec<String>, seed: u64) -> RandomAlbum {
        match crate::lock(&self.model).random_album(&queue_feed_guids, seed) {
            core::RandomAlbum::Available { release } => RandomAlbum::Available {
                release: (*release).into(),
            },
            core::RandomAlbum::NotAvailable { reason } => RandomAlbum::NotAvailable {
                reason: reason.into(),
            },
        }
    }

    /// Gives the items for More from… or the cause of an empty menu
    ///
    /// Use this method after each queue or Library change.
    /// Also use it after `Load`.
    /// For each tap, call this method again.
    ///
    /// At the tap, call `queue_more_tracks` with the album tracks and the queue.
    /// After the app reads an album, an empty result means that the queue has all its tracks.
    /// For a saved album, the album item requires a playable track that the queue does not have.
    /// The artist item skips a release if the queue has one or more of its tracks.
    ///
    /// Use all tracks of the artist release.
    /// Make queue items with new identities.
    /// Send `AddToQueue` with those items.
    #[must_use]
    #[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
    pub fn queue_more(
        &self,
        queue: Arc<crate::player::PlaybackQueue>,
        album_title: Option<String>,
    ) -> QueueMore {
        let result = {
            let library = crate::lock(&self.model);
            let queue = queue.lock_model();
            library.queue_more(&queue, album_title.as_deref())
        };
        match result {
            core::QueueMore::Album {
                album,
                artist_release,
            } => QueueMore::Album {
                album: QueueMoreAlbum {
                    feed_guid: album.feed_guid,
                    title: album.title,
                    release: album.release.map(Into::into),
                },
                artist_release: artist_release.map(Into::into),
            },
            core::QueueMore::Artist { release } => QueueMore::Artist {
                release: release.into(),
            },
            core::QueueMore::NotAvailable { reason } => QueueMore::NotAvailable {
                reason: reason.into(),
            },
        }
    }
}

/// A random saved album or EP, or the cause of an unavailable result
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
#[expect(
    clippy::large_enum_variant,
    reason = "UniFFI takes the payload by value"
)]
pub enum RandomAlbum {
    /// The selected release in track sequence.
    Available { release: LibraryRelease },
    /// The cause of an unavailable Random Album result.
    NotAvailable { reason: QueueToolReason },
}

/// The items for More from… or the cause of an empty menu (Rainbrook ADR 0034)
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
#[expect(
    clippy::large_enum_variant,
    reason = "UniFFI takes the payload by value"
)]
pub enum QueueMore {
    /// The menu has the album item and can also have the artist item.
    Album {
        album: QueueMoreAlbum,
        artist_release: Option<LibraryRelease>,
    },
    /// The menu has only the artist item.
    Artist { release: LibraryRelease },
    /// The cause of an empty menu.
    NotAvailable { reason: QueueToolReason },
}

/// The album of the current track
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct QueueMoreAlbum {
    /// The feed GUID that the app uses to read the album.
    pub feed_guid: String,
    /// The album title when available.
    pub title: Option<String>,
    /// The complete Library release. If the Library has no release, the app reads the album.
    pub release: Option<LibraryRelease>,
}

/// Gives the album tracks that the queue does not have
///
/// Use the tracks of the saved release or the release that the app read.
/// Compare the feed GUID and track GUID with the current item, Up Next and the context.
/// The result keeps the album sequence.
/// The app can add a track from history again.
///
/// # Errors
/// Returns an error if a track has an invalid JSON field.
#[uniffi::export]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn queue_more_tracks(
    tracks: Vec<LibraryTrack>,
    queue: Arc<crate::player::PlaybackQueue>,
) -> Result<Vec<LibraryTrack>, LibraryBindingError> {
    let tracks = tracks
        .into_iter()
        .map(TryInto::try_into)
        .collect::<Result<_, _>>()?;
    let tracks = core::queue_more_tracks(tracks, &queue.lock_model());
    Ok(tracks.into_iter().map(Into::into).collect())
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
        assert_eq!(model.update(LibraryEvent::Closed).unwrap().len(), 0);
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
        let before = model.view("en".into());
        let mut track = before.single_tracks[0].clone();
        track.source = Some("{".into());
        assert!(model.update(LibraryEvent::AddTrack { track }).is_err());
        assert_eq!(model.view("en".into()), before);
        assert_eq!(read_json(Some("null".into())).unwrap(), None);
    }
}

/// The sort of a list
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum ListSort {
    /// The newest date first.
    Newest,
    /// The oldest date first.
    Oldest,
    /// Names from A to Z.
    AToZ,
    /// Names from Z to A.
    ZToA,
    /// The source sequence.
    PageOrder,
    /// The reverse of the source sequence.
    PageOrderReversed,
}
impl From<ListSort> for core::ListSort {
    fn from(value: ListSort) -> Self {
        match value {
            ListSort::Newest => Self::Newest,
            ListSort::Oldest => Self::Oldest,
            ListSort::AToZ => Self::AToZ,
            ListSort::ZToA => Self::ZToA,
            ListSort::PageOrder => Self::PageOrder,
            ListSort::PageOrderReversed => Self::PageOrderReversed,
        }
    }
}
impl From<core::ListSort> for ListSort {
    fn from(value: core::ListSort) -> Self {
        match value {
            core::ListSort::Newest => Self::Newest,
            core::ListSort::Oldest => Self::Oldest,
            core::ListSort::AToZ => Self::AToZ,
            core::ListSort::ZToA => Self::ZToA,
            core::ListSort::PageOrder => Self::PageOrder,
            core::ListSort::PageOrderReversed => Self::PageOrderReversed,
        }
    }
}
/// One Library list
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum LibraryList {
    /// The artist list.
    Artists,
    /// The release list.
    Releases,
    /// The track list.
    Tracks,
    /// The public follow and playlist list.
    Playlists,
}
impl From<LibraryList> for core::LibraryList {
    fn from(value: LibraryList) -> Self {
        match value {
            LibraryList::Artists => Self::Artists,
            LibraryList::Releases => Self::Releases,
            LibraryList::Tracks => Self::Tracks,
            LibraryList::Playlists => Self::Playlists,
        }
    }
}
impl From<core::LibraryList> for LibraryList {
    fn from(value: core::LibraryList) -> Self {
        match value {
            core::LibraryList::Artists => Self::Artists,
            core::LibraryList::Releases => Self::Releases,
            core::LibraryList::Tracks => Self::Tracks,
            core::LibraryList::Playlists => Self::Playlists,
        }
    }
}
/// The kind of a Library artist row
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum LibraryArtistKind {
    /// An artist stated by public facts.
    Stated,
    /// An artist inferred from public facts.
    Inferred,
    /// An artist name.
    Names,
    /// A publisher without artist facts.
    Other,
    /// No artist is known.
    NoArtist,
}
impl From<LibraryArtistKind> for core::LibraryArtistKind {
    fn from(value: LibraryArtistKind) -> Self {
        match value {
            LibraryArtistKind::Stated => Self::Stated,
            LibraryArtistKind::Inferred => Self::Inferred,
            LibraryArtistKind::Names => Self::Names,
            LibraryArtistKind::Other => Self::Other,
            LibraryArtistKind::NoArtist => Self::NoArtist,
        }
    }
}
impl From<core::LibraryArtistKind> for LibraryArtistKind {
    fn from(value: core::LibraryArtistKind) -> Self {
        match value {
            core::LibraryArtistKind::Stated => Self::Stated,
            core::LibraryArtistKind::Inferred => Self::Inferred,
            core::LibraryArtistKind::Names => Self::Names,
            core::LibraryArtistKind::Other => Self::Other,
            core::LibraryArtistKind::NoArtist => Self::NoArtist,
        }
    }
}

/// The route values for a Library artist
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum LibraryArtistRoute {
    /// An artist name route.
    Name { key: String, name: String },
    /// A publisher route.
    Publisher { feed_guid: String, name: String },
}
impl From<core::LibraryArtistRoute> for LibraryArtistRoute {
    fn from(value: core::LibraryArtistRoute) -> Self {
        match value {
            core::LibraryArtistRoute::Name { key, name } => Self::Name { key, name },
            core::LibraryArtistRoute::Publisher { feed_guid, name } => {
                Self::Publisher { feed_guid, name }
            }
        }
    }
}
impl From<LibraryArtistRoute> for core::LibraryArtistRoute {
    fn from(value: LibraryArtistRoute) -> Self {
        match value {
            LibraryArtistRoute::Name { key, name } => Self::Name { key, name },
            LibraryArtistRoute::Publisher { feed_guid, name } => {
                Self::Publisher { feed_guid, name }
            }
        }
    }
}
/// One Library search row
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum LibrarySearchRow {
    /// A release and its matched track title.
    Release {
        id: String,
        release: LibraryRelease,
        matched_track: Option<String>,
    },
    /// A single track.
    Track { id: String, track: LibraryTrack },
}
impl From<core::LibrarySearchRow> for LibrarySearchRow {
    fn from(value: core::LibrarySearchRow) -> Self {
        match value {
            core::LibrarySearchRow::Release {
                id,
                release,
                matched_track,
            } => Self::Release {
                id,
                release: release.into(),
                matched_track,
            },
            core::LibrarySearchRow::Track { id, track } => Self::Track {
                id,
                track: track.into(),
            },
        }
    }
}
/// One Library artist and its Library item IDs
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LibraryArtistRow {
    /// The item has the explicit mark.
    pub is_explicit: bool,
    /// The stable row ID.
    pub id: String,
    /// The display name.
    pub title: String,
    /// The publisher image URL.
    pub artwork_url: Option<String>,
    /// The artist kind.
    pub kind: LibraryArtistKind,
    /// The type word: the row text of musicindex ADR 0143 R-LINKSTATE-2 item 2,
    /// as on an artist browse row. `None` on a publisher with no artist facts
    /// and on a row with no artist.
    #[uniffi(default = None)]
    pub type_word: Option<String>,
    /// `true` when the dot is a ring. A row with the link state `Name` has no
    /// dot and no ring (musicindex ADR 0143 R-LINKSTATE-3).
    #[uniffi(default = false)]
    pub hollow: bool,
    /// The link state of the kind (musicindex ADR 0143 R-LINKSTATE-1).
    #[uniffi(default = None)]
    pub link_state: Option<crate::publisher::LinkState>,
    /// The route values, or no route for an unknown artist.
    pub route: Option<LibraryArtistRoute>,
    /// The newest date of the items of the artist.
    pub sort_date: Option<i64>,
    /// The feed GUIDs in Library sequence.
    pub feed_guids: Vec<String>,
    /// The release IDs in Library sequence.
    pub release_ids: Vec<String>,
    /// The single track IDs in Library sequence.
    pub single_track_ids: Vec<String>,
    /// The cover image URLs of the publisher's releases.
    #[uniffi(default = [])]
    pub cover_image_urls: Vec<String>,
    /// The lines below the title.
    #[uniffi(default = [])]
    pub lines: Vec<RowLine>,
}
impl From<core::LibraryArtistRow> for LibraryArtistRow {
    fn from(value: core::LibraryArtistRow) -> Self {
        Self {
            lines: value.lines.into_iter().map(Into::into).collect(),
            is_explicit: value.is_explicit,
            id: value.id,
            title: value.title,
            artwork_url: value.artwork_url,
            cover_image_urls: value.cover_image_urls,
            kind: value.kind.into(),
            type_word: value.type_word,
            hollow: value.hollow,
            link_state: value.link_state.map(Into::into),
            route: value.route.map(Into::into),
            sort_date: value.sort_date,
            feed_guids: value.feed_guids,
            release_ids: value.release_ids,
            single_track_ids: value.single_track_ids,
        }
    }
}
/// One section of a sorted list
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LibrarySection {
    /// The section letter, or an empty string for a date sort.
    pub letter: String,
    /// The row IDs in this section.
    pub ids: Vec<String>,
}
impl From<core::LibrarySection> for LibrarySection {
    fn from(value: core::LibrarySection) -> Self {
        Self {
            letter: value.letter,
            ids: value.ids,
        }
    }
}
/// The rows and badge of the Library segment New
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct NewView {
    pub sections: Vec<NewSection>,
    pub count: u32,
    pub badge_label: Option<String>,
    pub new_track_guids: Vec<String>,
}

impl From<core::NewView> for NewView {
    fn from(value: core::NewView) -> Self {
        Self {
            sections: value.sections.into_iter().map(Into::into).collect(),
            count: value.count,
            badge_label: value.badge_label,
            new_track_guids: value.new_track_guids,
        }
    }
}

/// New rows in one time range
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct NewSection {
    pub heading: NewHeading,
    pub heading_text: String,
    pub rows: Vec<NewRow>,
}

impl From<core::NewSection> for NewSection {
    fn from(value: core::NewSection) -> Self {
        Self {
            heading: value.heading.into(),
            heading_text: value.heading_text,
            rows: value.rows.into_iter().map(Into::into).collect(),
        }
    }
}

/// The time range of a section in New
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum NewHeading {
    Today,
    ThisWeek,
    Earlier,
}

impl From<core::NewHeading> for NewHeading {
    fn from(value: core::NewHeading) -> Self {
        match value {
            core::NewHeading::Today => Self::Today,
            core::NewHeading::ThisWeek => Self::ThisWeek,
            core::NewHeading::Earlier => Self::Earlier,
        }
    }
}

/// The type of an item in New
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum NewRowKind {
    Release,
    Track,
    Playlist,
    /// A new playlist of a followed curator. The title, the page and the GUID are those of the playlist.
    ///
    /// Its report uses `ReportKind::Playlist` (musicindex ADR 0164 R-EXPLICIT-6 item 1).
    Curator,
}

impl From<core::NewRowKind> for NewRowKind {
    fn from(value: core::NewRowKind) -> Self {
        match value {
            core::NewRowKind::Release => Self::Release,
            core::NewRowKind::Track => Self::Track,
            core::NewRowKind::Playlist => Self::Playlist,
            core::NewRowKind::Curator => Self::Curator,
        }
    }
}

/// One row in the Library segment New
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct NewRow {
    /// The item has the explicit mark.
    pub is_explicit: bool,
    pub id: String,
    pub kind: NewRowKind,
    pub title: String,
    pub subtitle: String,
    pub image_url: Option<String>,
    pub new_count: u32,
    pub found_at: i64,
    pub accessibility_label: String,
    pub page_open: crate::api::FeedPageEvent,
    pub menu: Vec<crate::download::TrackRowItem>,
    /// The line below the title
    #[uniffi(default = [])]
    pub lines: Vec<RowLine>,
}

impl From<core::NewRow> for NewRow {
    fn from(value: core::NewRow) -> Self {
        Self {
            is_explicit: value.is_explicit,
            id: value.id,
            kind: value.kind.into(),
            title: value.title,
            subtitle: value.subtitle,
            image_url: value.image_url,
            new_count: value.new_count,
            found_at: value.found_at,
            accessibility_label: value.accessibility_label,
            page_open: crate::api::open_event(value.page_open)
                .expect("Each New row opens a feed page"),
            menu: value.menu.into_iter().map(Into::into).collect(),
            lines: value.lines.into_iter().map(Into::into).collect(),
        }
    }
}

/// The sorted Library lists and the search rows
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LibraryListsView {
    /// The Library segments in their sequence (musicindex ADR 0151 R-LIBPOD-1 item 1).
    pub segments: Vec<LibrarySegment>,
    /// The segment New (musicindex ADR 0155).
    pub new: NewView,
    /// The segment Podcasts (musicindex ADR 0151 R-LIBPOD-3).
    pub podcasts: LibraryPodcastsView,
    /// The sort of Artists, Releases, Tracks and Playlists, in that sequence.
    pub sorts: Vec<ListSort>,
    /// The saved music releases in the current sort (musicindex ADR 0151 R-LIBPOD-2 item 1).
    pub releases: Vec<LibraryRelease>,
    /// The saved music tracks, without private show tracks.
    pub tracks: Vec<LibraryTrack>,
    /// The artists from the music records of the Library (musicindex ADR 0151 R-LIBPOD-2 item 2).
    pub artists: Vec<LibraryArtistRow>,
    /// The public follow and playlist rows.
    pub public_rows: Vec<LibraryFollowRow>,
    /// The sections of Artists, Releases and Tracks, in that sequence.
    pub sections: Vec<Vec<LibrarySection>>,
    /// The search rows that show, with a limit of five.
    pub search: Vec<LibrarySearchRow>,
    /// If publisher facts are needed.
    pub needs_facts: bool,
    /// The public feeds without artist inputs, in Library sequence.
    pub missing_feed_guids: Vec<String>,
}
impl From<core::LibraryListsView> for LibraryListsView {
    fn from(value: core::LibraryListsView) -> Self {
        Self {
            segments: value.segments.into_iter().map(Into::into).collect(),
            new: value.new.into(),
            podcasts: value.podcasts.into(),
            sorts: value.sorts.into_iter().map(Into::into).collect(),
            releases: value.releases.into_iter().map(Into::into).collect(),
            tracks: value.tracks.into_iter().map(Into::into).collect(),
            artists: value.artists.into_iter().map(Into::into).collect(),
            public_rows: value.public_rows.into_iter().map(Into::into).collect(),
            sections: value
                .sections
                .into_iter()
                .map(|sections| sections.into_iter().map(Into::into).collect())
                .collect(),
            search: value.search.into_iter().map(Into::into).collect(),
            needs_facts: value.needs_facts,
            missing_feed_guids: value.missing_feed_guids,
        }
    }
}

/// One segment of the Library (musicindex ADR 0151 R-LIBPOD-1 item 1)
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum LibrarySegment {
    /// The new items from follows.
    New,
    /// The artists of the music records.
    Artists,
    /// The releases of the music records.
    Releases,
    /// The tracks of the music records.
    Tracks,
    /// The public follows and the playlists.
    Playlists,
    /// The saved shows and episodes.
    Podcasts,
}
impl From<core::LibrarySegment> for LibrarySegment {
    fn from(value: core::LibrarySegment) -> Self {
        match value {
            core::LibrarySegment::New => Self::New,
            core::LibrarySegment::Artists => Self::Artists,
            core::LibrarySegment::Releases => Self::Releases,
            core::LibrarySegment::Tracks => Self::Tracks,
            core::LibrarySegment::Playlists => Self::Playlists,
            core::LibrarySegment::Podcasts => Self::Podcasts,
        }
    }
}

/// One view of the segment Podcasts (musicindex ADR 0151 R-LIBPOD-3)
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum PodcastView {
    /// One row for each show. This view opens first.
    Shows,
    /// Each saved episode, with the newest first.
    Episodes,
}
impl From<PodcastView> for core::PodcastView {
    fn from(value: PodcastView) -> Self {
        match value {
            PodcastView::Shows => Self::Shows,
            PodcastView::Episodes => Self::Episodes,
        }
    }
}
impl From<core::PodcastView> for PodcastView {
    fn from(value: core::PodcastView) -> Self {
        match value {
            core::PodcastView::Shows => Self::Shows,
            core::PodcastView::Episodes => Self::Episodes,
        }
    }
}

/// The binding form of `musicindex_api::library::LibraryShowRow` (musicindex ADR 0151 R-LIBPOD-4)
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LibraryShowRow {
    /// The item has the explicit mark.
    pub is_explicit: bool,
    /// The feed GUID of the show. It is the stable ID of the row.
    pub feed_guid: String,
    /// The title of the saved show, else the release title of its first saved episode.
    pub title: String,
    /// The host of the saved show, else the artist of its first saved episode.
    pub artist: String,
    /// The artwork of the saved show, else the artwork of its first saved episode that has one.
    pub artwork_url: Option<String>,
    /// `true` when the Library has the show as a release.
    pub is_saved_show: bool,
    /// The number of saved episodes of the show.
    pub episode_count: u64,
}
impl From<core::LibraryShowRow> for LibraryShowRow {
    fn from(value: core::LibraryShowRow) -> Self {
        Self {
            is_explicit: value.is_explicit,
            feed_guid: value.feed_guid,
            title: value.title,
            artist: value.artist,
            artwork_url: value.artwork_url,
            is_saved_show: value.is_saved_show,
            episode_count: value.episode_count,
        }
    }
}

/// The binding form of `musicindex_api::library::LibraryPodcastsView` (musicindex ADR 0151 R-LIBPOD-3 to R-LIBPOD-5)
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LibraryPodcastsView {
    /// The two views in their sequence.
    pub views: Vec<PodcastView>,
    /// The view that shows: Shows at the first open, then the last view that the person selected.
    pub view: PodcastView,
    /// The shows from A to Z.
    pub shows: Vec<LibraryShowRow>,
    /// The episodes with the newest publish date first. An episode with no date is last.
    pub episodes: Vec<LibraryTrack>,
    /// `true` when Shows has no row. The app gives the words of the empty state.
    pub shows_empty: bool,
    /// `true` when Episodes has no row. The app gives the words of the empty state.
    pub episodes_empty: bool,
}
impl From<core::LibraryPodcastsView> for LibraryPodcastsView {
    fn from(value: core::LibraryPodcastsView) -> Self {
        Self {
            views: value.views.into_iter().map(Into::into).collect(),
            view: value.view.into(),
            shows: value.shows.into_iter().map(Into::into).collect(),
            episodes: value.episodes.into_iter().map(Into::into).collect(),
            shows_empty: value.shows_empty,
            episodes_empty: value.episodes_empty,
        }
    }
}

/// Gives the sort menu sequence of one Library list
#[uniffi::export]
#[must_use]
pub fn library_list_sorts(list: LibraryList) -> Vec<ListSort> {
    core::LibraryList::from(list)
        .sorts()
        .into_iter()
        .map(Into::into)
        .collect()
}

/// The source of a Library add
#[derive(Clone, Debug, uniffi::Enum)]
#[expect(
    clippy::large_enum_variant,
    reason = "The value API also serves the Swift and Kotlin bindings."
)]
pub enum LibraryAddTarget {
    /// A resolved release.
    Release { release: LibraryRelease },
    /// Resolved tracks.
    Tracks { tracks: Vec<LibraryTrack> },
    /// A release page in its medium group.
    ReleaseFeed {
        feed_guid: String,
        group: crate::station::MediumGroup,
    },
    /// One track of a release page in its medium group.
    Track {
        feed_guid: String,
        track_guid: String,
        group: crate::station::MediumGroup,
    },
}
impl TryFrom<LibraryAddTarget> for core::LibraryAddTarget {
    type Error = LibraryBindingError;
    fn try_from(value: LibraryAddTarget) -> Result<Self, Self::Error> {
        Ok(match value {
            LibraryAddTarget::Release { release } => Self::Release {
                release: release.try_into()?,
            },
            LibraryAddTarget::Tracks { tracks } => Self::Tracks {
                tracks: tracks
                    .into_iter()
                    .map(TryInto::try_into)
                    .collect::<Result<_, _>>()?,
            },
            LibraryAddTarget::ReleaseFeed { feed_guid, group } => Self::ReleaseFeed {
                feed_guid,
                group: group.into(),
            },
            LibraryAddTarget::Track {
                feed_guid,
                track_guid,
                group,
            } => Self::Track {
                feed_guid,
                track_guid,
                group: group.into(),
            },
        })
    }
}
/// The resolved items of one Library add
#[derive(Clone, Debug, uniffi::Enum)]
#[expect(
    clippy::large_enum_variant,
    reason = "The value API also serves the Swift and Kotlin bindings."
)]
pub enum LibraryAddItems {
    /// A release and its tracks.
    Release { release: LibraryRelease },
    /// Tracks in input sequence.
    Tracks { tracks: Vec<LibraryTrack> },
}
impl From<core::LibraryAddItems> for LibraryAddItems {
    fn from(value: core::LibraryAddItems) -> Self {
        match value {
            core::LibraryAddItems::Release { release } => Self::Release {
                release: release.into(),
            },
            core::LibraryAddItems::Tracks { tracks } => Self::Tracks {
                tracks: tracks.into_iter().map(Into::into).collect(),
            },
        }
    }
}
impl TryFrom<LibraryAddItems> for core::LibraryAddItems {
    type Error = LibraryBindingError;
    fn try_from(value: LibraryAddItems) -> Result<Self, Self::Error> {
        Ok(match value {
            LibraryAddItems::Release { release } => Self::Release {
                release: release.try_into()?,
            },
            LibraryAddItems::Tracks { tracks } => Self::Tracks {
                tracks: tracks
                    .into_iter()
                    .map(TryInto::try_into)
                    .collect::<Result<_, _>>()?,
            },
        })
    }
}
/// A Library add that the binding cannot resolve
#[derive(Debug, uniffi::Error)]
pub enum LibraryAddError {
    /// The page hides one or more tracks of the release.
    HiddenTracks,
    /// The page has no complete release with a playable track.
    UnplayableRelease,
    /// The page has no playable target track.
    UnresolvedTrack,
    /// A JSON input field cannot be read.
    InvalidJson { detail: String },
}
impl std::fmt::Display for LibraryAddError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::HiddenTracks => f.write_str("The page hides one or more tracks of the release"),
            Self::UnplayableRelease => {
                f.write_str("The page has no complete release with a playable track")
            }
            Self::UnresolvedTrack => f.write_str("The track cannot be resolved"),
            Self::InvalidJson { detail } => write!(f, "Invalid Library JSON: {detail}"),
        }
    }
}
impl std::error::Error for LibraryAddError {}
impl From<LibraryBindingError> for LibraryAddError {
    fn from(error: LibraryBindingError) -> Self {
        match error {
            LibraryBindingError::InvalidJson { detail } => Self::InvalidJson { detail },
        }
    }
}
impl From<core::LibraryAddError> for LibraryAddError {
    fn from(error: core::LibraryAddError) -> Self {
        match error {
            core::LibraryAddError::HiddenTracks => Self::HiddenTracks,
            core::LibraryAddError::UnplayableRelease => Self::UnplayableRelease,
            core::LibraryAddError::UnresolvedTrack => Self::UnresolvedTrack,
        }
    }
}

// Add functions keep the request state and the playable items of a page.
fn add_page(page: crate::api::FeedPageView) -> musicindex_api::FeedPageView {
    musicindex_api::FeedPageView {
        has_live_item: page.has_live_item,
        live_row: None,
        is_withheld: page.is_withheld,
        explicit_note: page.explicit_note,
        hidden_count: page.hidden_count,
        explicit_unknown: page.explicit_unknown,
        group: page.group.into(),
        kind: page.kind.map(Into::into),
        state: match page.state {
            crate::api::ListState::Idle => musicindex_api::ListState::Idle,
            crate::api::ListState::Loading => musicindex_api::ListState::Loading,
            crate::api::ListState::Paused { until_ms } => {
                musicindex_api::ListState::Paused { until_ms }
            }
            crate::api::ListState::Failed { text, failure } => musicindex_api::ListState::Failed {
                text,
                failure: failure.into(),
            },
        },
        header: None,
        footer: page.footer.map(|footer| musicindex_api::PageFooter {
            date: footer.date,
            total: footer.total,
        }),
        release: page.release.map(Into::into),
        complete_tracks: page.complete_tracks,
        can_play: page.can_play,
        can_add_release: page.can_add_release,
        add_release_reason: page.add_release_reason,
        works: None,
        episodes: None,
        rows: page.rows.into_iter().map(Into::into).collect(),
    }
}
/// Gives the resolved items of a Library add
///
/// # Errors
/// Returns an error for invalid JSON or an unresolved target.
#[uniffi::export]
pub fn library_add_items(
    target: LibraryAddTarget,
    page: Option<crate::api::FeedPageView>,
) -> Result<LibraryAddItems, LibraryAddError> {
    let page = page.map(add_page);
    Ok(core::library_add_items(target.try_into()?, page.as_ref())?.into())
}
/// Gives the open event of the page that a Library add reads, or `None` when
/// the target needs no page (musicindex ADR 0149 R-PODSEARCH-5 items 1 and 4)
///
/// For a release add, read the page with `ExplicitItems { show: true }`.
/// Play Next and Add to Queue can use the same read, because the queue removes the blocked tracks.
///
/// # Errors
/// Returns an error for an invalid record of the target.
#[uniffi::export]
pub fn library_add_page_open(
    target: LibraryAddTarget,
) -> Result<Option<crate::api::FeedPageEvent>, LibraryBindingError> {
    let target: core::LibraryAddTarget = target.try_into()?;
    Ok(target.page_open().and_then(crate::api::open_event))
}
/// Gives the open events of the pages that `library_add_tracks` needs: one
/// release page for each feed and group, in item sequence
#[uniffi::export]
#[must_use]
pub fn library_add_track_page_opens(
    items: Vec<crate::api::FeedPageItem>,
) -> Vec<crate::api::FeedPageEvent> {
    let items: Vec<musicindex_api::FeedPageItem> = items.into_iter().map(Into::into).collect();
    core::library_add_track_page_opens(&items)
        .into_iter()
        .filter_map(crate::api::open_event)
        .collect()
}
/// Gives queue tracks in input sequence with one page for each feed
///
/// # Errors
/// Returns an error when a release or track cannot be resolved.
#[uniffi::export]
pub fn library_add_tracks(
    items: Vec<crate::api::FeedPageItem>,
    pages: Vec<crate::api::FeedPageView>,
) -> Result<Vec<LibraryTrack>, LibraryAddError> {
    let items: Vec<_> = items.into_iter().map(Into::into).collect();
    let pages: Vec<_> = pages.into_iter().map(add_page).collect();
    Ok(core::library_add_tracks(&items, &pages)?
        .into_iter()
        .map(Into::into)
        .collect())
}

/// One item of a batch
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LibraryBatchItem {
    /// The item of the queue.
    pub item: crate::api::FeedPageItem,
    /// The track that the phone keeps, or `None`.
    pub kept: Option<LibraryTrack>,
}

impl TryFrom<LibraryBatchItem> for core::LibraryBatchItem {
    type Error = LibraryBindingError;

    fn try_from(value: LibraryBatchItem) -> Result<Self, Self::Error> {
        Ok(Self {
            item: value.item.into(),
            kept: value.kept.map(TryInto::try_into).transpose()?,
        })
    }
}

/// The tracks of a batch
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LibraryBatchTracks {
    /// The tracks in input sequence.
    pub tracks: Vec<LibraryTrack>,
    /// The items that the batch cannot use, in input sequence.
    pub unused: Vec<crate::api::FeedPageItem>,
}

/// Gives a `FeedPageEvent::Open` for each feed and group that needs a page
///
/// # Errors
/// Returns an error if a kept track has invalid JSON.
#[uniffi::export]
pub fn library_batch_page_opens(
    items: Vec<LibraryBatchItem>,
) -> Result<Vec<crate::api::FeedPageEvent>, LibraryBindingError> {
    let items = items
        .into_iter()
        .map(TryInto::try_into)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(core::library_batch_page_opens(&items)
        .into_iter()
        .filter_map(crate::api::open_event)
        .collect())
}

/// Gives the tracks and the items that the batch cannot use
///
/// # Errors
/// Returns an error if a kept track has invalid JSON.
#[uniffi::export]
pub fn library_batch_tracks(
    items: Vec<LibraryBatchItem>,
    pages: Vec<crate::api::FeedPageView>,
) -> Result<LibraryBatchTracks, LibraryBindingError> {
    let items = items
        .into_iter()
        .map(TryInto::try_into)
        .collect::<Result<Vec<_>, _>>()?;
    let pages: Vec<_> = pages.into_iter().map(add_page).collect();
    let result = core::library_batch_tracks(items, &pages);
    Ok(LibraryBatchTracks {
        tracks: result.tracks.into_iter().map(Into::into).collect(),
        unused: result.unused.into_iter().map(Into::into).collect(),
    })
}

/// The binding form of the public Library row data
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LibraryFollowRoute {
    /// The route kind.
    pub kind: FollowKind,
    /// The feed key.
    pub key: String,
    /// The saved route title.
    pub name: String,
}
impl From<core::LibraryFollowRoute> for LibraryFollowRoute {
    fn from(value: core::LibraryFollowRoute) -> Self {
        Self {
            kind: value.kind.into(),
            key: value.key,
            name: value.name,
        }
    }
}

/// The binding form of the public Library row data
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LibraryCuratorData {
    /// The known roles in their display sequence.
    pub roles: Vec<String>,
    /// The curator feed GUID.
    pub feed_guid: String,
    /// The curator title.
    pub title: String,
    /// The role label.
    pub label: String,
    /// The color token of the dot: the first known role, or `neutral` for a
    /// label with only other roles (musicindex ADR 0158 R-AGREED-2). `None`
    /// gives the feed ring.
    pub role: Option<String>,
    /// The playlist count.
    pub count: Option<i64>,
    /// The playlist count words.
    pub count_text: Option<String>,
    /// The newest playlist date in Unix seconds.
    pub newest_playlist_at: Option<i64>,
}
impl From<core::LibraryCuratorData> for LibraryCuratorData {
    fn from(value: core::LibraryCuratorData) -> Self {
        Self {
            roles: value.roles,
            feed_guid: value.feed_guid,
            title: value.title,
            label: value.label,
            role: value.role,
            count: value.count,
            count_text: value.count_text,
            newest_playlist_at: value.newest_playlist_at,
        }
    }
}

/// The binding form of the public Library row data
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LibraryFollowRow {
    /// The row has the explicit mark.
    pub is_explicit: bool,
    /// The stable row ID.
    pub id: String,
    /// The saved follow or public playlist identity.
    pub follow: Follow,
    /// The display title.
    pub title: String,
    /// The name for sorting.
    pub sort_name: String,
    /// The date for sorting, in Unix seconds.
    pub sort_date: Option<i64>,
    /// The curator details.
    pub curator: Option<LibraryCuratorData>,
    /// The note, if available.
    pub note: Option<String>,
    /// The artwork URL.
    pub artwork_url: Option<String>,
    /// The listener follows this row.
    pub is_followed: bool,
    /// The route values.
    pub route: LibraryFollowRoute,
    /// The lines below the title.
    #[uniffi(default = [])]
    pub lines: Vec<RowLine>,
}
impl From<core::LibraryFollowRow> for LibraryFollowRow {
    fn from(value: core::LibraryFollowRow) -> Self {
        Self {
            lines: value.lines.into_iter().map(Into::into).collect(),
            is_explicit: value.is_explicit,
            id: value.id,
            follow: value.follow.into(),
            title: value.title,
            sort_name: value.sort_name,
            sort_date: value.sort_date,
            curator: value.curator.map(Into::into),
            note: value.note,
            artwork_url: value.artwork_url,
            is_followed: value.is_followed,
            route: value.route.into(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum PrivateFeedFetchResult {
    Added,
    Changed,
    NotModified,
    Failed,
}
impl From<PrivateFeedFetchResult> for core::PrivateFeedFetchResult {
    fn from(v: PrivateFeedFetchResult) -> Self {
        match v {
            PrivateFeedFetchResult::Added => Self::Added,
            PrivateFeedFetchResult::Changed => Self::Changed,
            PrivateFeedFetchResult::NotModified => Self::NotModified,
            PrivateFeedFetchResult::Failed => Self::Failed,
        }
    }
}
impl From<core::PrivateFeedFetchResult> for PrivateFeedFetchResult {
    fn from(v: core::PrivateFeedFetchResult) -> Self {
        match v {
            core::PrivateFeedFetchResult::Added => Self::Added,
            core::PrivateFeedFetchResult::Changed => Self::Changed,
            core::PrivateFeedFetchResult::NotModified => Self::NotModified,
            core::PrivateFeedFetchResult::Failed => Self::Failed,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum PrivateFeedFetchError {
    Unreadable,
    NoMedium,
    NoAudioEnclosure,
    /// The app got no answer.
    Network,
    /// The server gave a status with no feed, for example 404.
    Status,
}
impl From<PrivateFeedFetchError> for core::PrivateFeedFetchError {
    fn from(v: PrivateFeedFetchError) -> Self {
        match v {
            PrivateFeedFetchError::Unreadable => Self::Unreadable,
            PrivateFeedFetchError::NoMedium => Self::NoMedium,
            PrivateFeedFetchError::NoAudioEnclosure => Self::NoAudioEnclosure,
            PrivateFeedFetchError::Network => Self::Network,
            PrivateFeedFetchError::Status => Self::Status,
        }
    }
}
impl From<core::PrivateFeedFetchError> for PrivateFeedFetchError {
    fn from(v: core::PrivateFeedFetchError) -> Self {
        match v {
            core::PrivateFeedFetchError::Unreadable => Self::Unreadable,
            core::PrivateFeedFetchError::NoMedium => Self::NoMedium,
            core::PrivateFeedFetchError::NoAudioEnclosure => Self::NoAudioEnclosure,
            core::PrivateFeedFetchError::Network => Self::Network,
            core::PrivateFeedFetchError::Status => Self::Status,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PrivateFeedHeader {
    pub name: String,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PrivateFeedSource {
    pub url: String,
    pub etag: Option<String>,
    pub last_modified: Option<String>,
    pub last_fetch: Option<f64>,
    pub last_result: Option<PrivateFeedFetchResult>,
}
impl From<core::PrivateFeedSource> for PrivateFeedSource {
    fn from(v: core::PrivateFeedSource) -> Self {
        Self {
            url: v.url,
            etag: v.etag,
            last_modified: v.last_modified,
            last_fetch: v.last_fetch,
            last_result: v.last_result.map(Into::into),
        }
    }
}
impl From<PrivateFeedSource> for core::PrivateFeedSource {
    fn from(v: PrivateFeedSource) -> Self {
        Self {
            url: v.url,
            etag: v.etag,
            last_modified: v.last_modified,
            last_fetch: v.last_fetch,
            last_result: v.last_result.map(Into::into),
        }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PrivateFeedOutcome {
    pub source: PrivateFeedSource,
    pub feed: Option<crate::feed::PrivateFeed>,
    pub error: Option<PrivateFeedFetchError>,
    pub skipped: bool,
}
impl From<core::PrivateFeedOutcome> for PrivateFeedOutcome {
    fn from(v: core::PrivateFeedOutcome) -> Self {
        Self {
            source: v.source.into(),
            feed: v.feed.map(Into::into),
            error: v.error.map(Into::into),
            skipped: v.skipped,
        }
    }
}
impl From<PrivateFeedOutcome> for core::PrivateFeedOutcome {
    fn from(v: PrivateFeedOutcome) -> Self {
        Self {
            source: v.source.into(),
            feed: v.feed.map(Into::into),
            error: v.error.map(Into::into),
            skipped: v.skipped,
        }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PrivateFeedRequest {
    pub url: String,
    pub headers: Vec<PrivateFeedHeader>,
    pub adding: bool,
    pub source: PrivateFeedSource,
}
impl From<core::PrivateFeedRequest> for PrivateFeedRequest {
    fn from(v: core::PrivateFeedRequest) -> Self {
        Self {
            url: v.url,
            headers: v
                .headers
                .into_iter()
                .map(|(name, value)| PrivateFeedHeader { name, value })
                .collect(),
            adding: v.adding,
            source: v.source.into(),
        }
    }
}
impl From<PrivateFeedRequest> for core::PrivateFeedRequest {
    fn from(v: PrivateFeedRequest) -> Self {
        Self {
            url: v.url,
            headers: v.headers.into_iter().map(|h| (h.name, h.value)).collect(),
            adding: v.adding,
            source: v.source.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct LibraryPrivateFeed {
    pub feed_guid: String,
    pub source: PrivateFeedSource,
}
impl From<core::LibraryPrivateFeed> for LibraryPrivateFeed {
    fn from(v: core::LibraryPrivateFeed) -> Self {
        Self {
            feed_guid: v.feed_guid,
            source: v.source.into(),
        }
    }
}
impl From<LibraryPrivateFeed> for core::LibraryPrivateFeed {
    fn from(v: LibraryPrivateFeed) -> Self {
        Self {
            feed_guid: v.feed_guid,
            source: v.source.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PrivateFeedRow {
    /// The item has the explicit mark.
    pub is_explicit: bool,
    pub title: String,
    pub second_line: String,
    pub is_private: bool,
    pub mark: Option<String>,
}
impl From<core::PrivateFeedRow> for PrivateFeedRow {
    fn from(v: core::PrivateFeedRow) -> Self {
        Self {
            is_explicit: v.is_explicit,
            title: v.title,
            second_line: v.second_line,
            is_private: v.is_private,
            mark: v.mark,
        }
    }
}
impl From<PrivateFeedRow> for core::PrivateFeedRow {
    fn from(v: PrivateFeedRow) -> Self {
        Self {
            is_explicit: v.is_explicit,
            title: v.title,
            second_line: v.second_line,
            is_private: v.is_private,
            mark: v.mark,
        }
    }
}

#[derive(Clone, Debug, uniffi::Enum)]
pub enum PrivateFeedStep {
    Done { outcome: PrivateFeedOutcome },
    Request { request: PrivateFeedRequest },
}
impl From<core::PrivateFeedStep> for PrivateFeedStep {
    fn from(v: core::PrivateFeedStep) -> Self {
        match v {
            core::PrivateFeedStep::Done(outcome) => Self::Done {
                outcome: outcome.into(),
            },
            core::PrivateFeedStep::Request(request) => Self::Request {
                request: request.into(),
            },
        }
    }
}
#[derive(Clone, Debug, uniffi::Enum)]
pub enum PrivateFeedResponse {
    Http {
        status: u16,
        etag: Option<String>,
        last_modified: Option<String>,
        body: Vec<u8>,
    },
    NetworkFailed,
}
impl From<PrivateFeedResponse> for core::PrivateFeedResponse {
    fn from(v: PrivateFeedResponse) -> Self {
        match v {
            PrivateFeedResponse::Http {
                status,
                etag,
                last_modified,
                body,
            } => Self::Http {
                status,
                etag,
                last_modified,
                body,
            },
            PrivateFeedResponse::NetworkFailed => Self::NetworkFailed,
        }
    }
}
#[uniffi::export]
#[must_use]
pub fn private_feed_add(url: String, now_ms: u64) -> PrivateFeedStep {
    core::PrivateFeedFetch::add(url, now_ms).into()
}
#[uniffi::export]
#[must_use]
pub fn private_feed_refresh(source: PrivateFeedSource, now_ms: u64) -> PrivateFeedStep {
    core::PrivateFeedFetch::refresh(source.into(), now_ms).into()
}
#[uniffi::export]
#[must_use]
pub fn private_feed_finish(
    request: PrivateFeedRequest,
    response: PrivateFeedResponse,
) -> PrivateFeedOutcome {
    core::PrivateFeedFetch::finish(request.into(), response.into()).into()
}
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI passes the language by value."
)]
pub fn private_feed_error_text(error: PrivateFeedFetchError, language: String) -> String {
    core::PrivateFeedFetchError::from(error).text(Language::from_tag(&language))
}
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI passes the language by value."
)]
pub fn private_feed_alert_title(language: String) -> String {
    core::private_feed_alert_title(Language::from_tag(&language))
}
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI passes the language by value."
)]
pub fn private_feed_row_mark(language: String) -> String {
    core::private_feed_row_mark(Language::from_tag(&language))
}
/// Gives the crate result with binding types.
///
/// # Errors
/// Returns an error when an opaque JSON field cannot be read.
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI passes the language by value."
)]
pub fn private_release_row(
    release: LibraryRelease,
    language: String,
) -> Result<PrivateFeedRow, LibraryBindingError> {
    Ok(core::private_release_row(&release.try_into()?, Language::from_tag(&language)).into())
}
/// Gives the crate result with binding types.
///
/// # Errors
/// Returns an error when an opaque JSON field cannot be read.
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI passes the language by value."
)]
pub fn private_track_row(
    track: LibraryTrack,
    language: String,
) -> Result<PrivateFeedRow, LibraryBindingError> {
    Ok(core::private_track_row(&track.try_into()?, Language::from_tag(&language)).into())
}
/// Gives the crate result with binding types.
///
/// # Errors
/// Returns an error when an opaque JSON field cannot be read.
#[uniffi::export]
pub fn private_value_payload(
    track: LibraryTrack,
    play_id: &str,
) -> Result<Option<crate::relay::RelayValuePayload>, LibraryBindingError> {
    Ok(core::private_value_payload(&track.try_into()?, play_id).map(Into::into))
}
/// Gives the crate result with binding types.
///
/// # Errors
/// Returns an error when an opaque JSON field cannot be read.
#[uniffi::export]
pub fn private_value_play(
    track: LibraryTrack,
    play_id: &str,
) -> Result<Option<crate::relay::RelayTrackPlay>, LibraryBindingError> {
    Ok(
        core::private_value_play(&track.try_into()?, play_id).map(|p| {
            crate::relay::RelayTrackPlay {
                title: p.title,
                feed_guid: p.feed_guid,
                item_guid: p.item_guid,
                feed_title: Some(p.feed_title),
                play_id: p.play_id,
                destinations: p.destinations.into_iter().map(Into::into).collect(),
            }
        }),
    )
}

impl From<LibraryFollowRoute> for core::LibraryFollowRoute {
    fn from(value: LibraryFollowRoute) -> Self {
        Self {
            kind: value.kind.into(),
            key: value.key,
            name: value.name,
        }
    }
}

impl From<LibraryCuratorData> for core::LibraryCuratorData {
    fn from(value: LibraryCuratorData) -> Self {
        Self {
            roles: value.roles,
            feed_guid: value.feed_guid,
            title: value.title,
            label: value.label,
            role: value.role,
            count: value.count,
            count_text: value.count_text,
            newest_playlist_at: value.newest_playlist_at,
        }
    }
}

impl From<LibraryFollowRow> for core::LibraryFollowRow {
    fn from(value: LibraryFollowRow) -> Self {
        Self {
            lines: value.lines.into_iter().map(Into::into).collect(),
            is_explicit: value.is_explicit,
            id: value.id,
            follow: value.follow.into(),
            title: value.title,
            sort_name: value.sort_name,
            sort_date: value.sort_date,
            curator: value.curator.map(Into::into),
            note: value.note,
            artwork_url: value.artwork_url,
            is_followed: value.is_followed,
            route: value.route.into(),
        }
    }
}

/// Gives the display text of a stored Library type word
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI passes the language by value."
)]
pub fn stored_type_word_text(type_word: &str, language: String) -> String {
    core::stored_type_word_text(type_word, Language::from_tag(&language))
}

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
    /// Sets the saved catalog filter for followed feed reads.
    Filter {
        filter: Option<crate::api::ListFilter>,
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
    /// Gives the two app clocks.
    Clock { now_ms: u64, unix_secs: i64 },
    /// Adds the resolved items.
    Add { items: LibraryAddItems },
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
    /// Sets the sort of one Library list.
    Sort { list: LibraryList, sort: ListSort },
    /// Sets the saved filter text.
    SavedFilter { text: String },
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
    fn try_from(event: LibraryEvent) -> Result<Self, Self::Error> {
        Ok(match event {
            LibraryEvent::NodeOptions { options } => Self::NodeOptions {
                options: musicindex_api::NodeOptions {
                    list: options.list.into(),
                    link_facts: options.link_facts,
                    filter_fields: options.filter_fields.into(),
                },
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
                filter: filter.and_then(crate::api::ListFilter::parsed),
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
            LibraryEvent::Clock { now_ms, unix_secs } => Self::Clock { now_ms, unix_secs },
            LibraryEvent::Add { items } => Self::Add {
                items: items.try_into()?,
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
            LibraryEvent::SavedFilter { text } => Self::SavedFilter { text },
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
}
impl From<core::LibraryEffect> for LibraryEffect {
    fn from(effect: core::LibraryEffect) -> Self {
        match effect {
            core::LibraryEffect::Send { request, url } => Self::Send { request, url },
            core::LibraryEffect::WakeAt { at_ms } => Self::WakeAt { at_ms },
            core::LibraryEffect::SaveLibrary { json } => Self::SaveLibrary { json },
            core::LibraryEffect::SaveFollows { json } => Self::SaveFollows { json },
        }
    }
}

/// The Library rows in stored sequence, with Unix dates
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LibraryView {
    /// The publisher facts are available.
    pub has_artist_facts: bool,
    /// The start of the last facts read, in Unix seconds.
    pub artist_facts_read_at: Option<i64>,
    /// The facts read state.
    pub artist_facts_state: crate::api::ListState,
    /// The public data matches the catalog filter.
    pub has_public_data: bool,
    /// The curator filter state.
    pub curator_filter: crate::api::FilterState,
    /// The public playlist filter state.
    pub public_filter: crate::api::FilterState,

    /// The followed feed GUIDs without duplicates.
    pub followed_feeds: Vec<String>,
    /// The followed feed GUIDs of each follow with a cached read, in the sequence of the follows.
    pub followed_feeds_by_follow: Vec<LibraryFollowFeeds>,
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
impl From<core::LibraryView> for LibraryView {
    fn from(view: core::LibraryView) -> Self {
        Self {
            has_artist_facts: view.has_artist_facts,
            artist_facts_read_at: view.artist_facts_read_at,
            artist_facts_state: view.artist_facts_state.into(),
            has_public_data: view.has_public_data,
            curator_filter: view.curator_filter.into(),
            public_filter: view.public_filter.into(),
            followed_feeds: view.followed_feeds,
            followed_feeds_by_follow: view
                .followed_feeds_by_follow
                .into_iter()
                .map(Into::into)
                .collect(),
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

/// The sort of one Library list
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
}
impl From<ListSort> for core::ListSort {
    fn from(value: ListSort) -> Self {
        match value {
            ListSort::Newest => Self::Newest,
            ListSort::Oldest => Self::Oldest,
            ListSort::AToZ => Self::AToZ,
            ListSort::ZToA => Self::ZToA,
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
    /// The stable row ID.
    pub id: String,
    /// The display name.
    pub title: String,
    /// The publisher image URL.
    pub artwork_url: Option<String>,
    /// The artist kind.
    pub kind: LibraryArtistKind,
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
}
impl From<core::LibraryArtistRow> for LibraryArtistRow {
    fn from(value: core::LibraryArtistRow) -> Self {
        Self {
            id: value.id,
            title: value.title,
            artwork_url: value.artwork_url,
            kind: value.kind.into(),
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
/// The sorted Library lists and the search rows
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LibraryListsView {
    /// The sort of Artists, Releases, Tracks and Playlists, in that sequence.
    pub sorts: Vec<ListSort>,
    /// The filtered releases in the current sort.
    pub releases: Vec<LibraryRelease>,
    /// The filtered tracks, without private show tracks.
    pub tracks: Vec<LibraryTrack>,
    /// The artists from the full Library.
    pub artists: Vec<LibraryArtistRow>,
    /// The public follow and playlist rows.
    pub public_rows: Vec<LibraryFollowRow>,
    /// The sections of Artists, Releases and Tracks, in that sequence.
    pub sections: Vec<Vec<LibrarySection>>,
    /// The saved filter fields that the Library cannot apply.
    pub missing: Vec<String>,
    /// The search rows that show, with a limit of five.
    pub search: Vec<LibrarySearchRow>,
    /// The saved filter fields that search cannot apply.
    pub search_missing: Vec<String>,
    /// If publisher facts are needed.
    pub needs_facts: bool,
    /// The public feeds without artist inputs, in Library sequence.
    pub missing_feed_guids: Vec<String>,
}
impl From<core::LibraryListsView> for LibraryListsView {
    fn from(value: core::LibraryListsView) -> Self {
        Self {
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
            missing: value.missing,
            search: value.search.into_iter().map(Into::into).collect(),
            search_missing: value.search_missing,
            needs_facts: value.needs_facts,
            missing_feed_guids: value.missing_feed_guids,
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
    /// A release page.
    ReleaseFeed { feed_guid: String },
    /// One track of a release page.
    Track {
        feed_guid: String,
        track_guid: String,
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
            LibraryAddTarget::ReleaseFeed { feed_guid } => Self::ReleaseFeed { feed_guid },
            LibraryAddTarget::Track {
                feed_guid,
                track_guid,
            } => Self::Track {
                feed_guid,
                track_guid,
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
    /// The page has no playable release.
    UnplayableRelease,
    /// The page has no playable target track.
    UnresolvedTrack,
    /// A JSON input field cannot be read.
    InvalidJson { detail: String },
}
impl std::fmt::Display for LibraryAddError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnplayableRelease => f.write_str("The release has no playable tracks"),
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
            core::LibraryAddError::UnplayableRelease => Self::UnplayableRelease,
            core::LibraryAddError::UnresolvedTrack => Self::UnresolvedTrack,
        }
    }
}

// Add functions keep the request state and the playable items of a page.
fn add_page(page: crate::api::FeedPageView) -> musicindex_api::FeedPageView {
    musicindex_api::FeedPageView {
        kind: page.kind.map(Into::into),
        state: match page.state {
            crate::api::ListState::Idle => musicindex_api::ListState::Idle,
            crate::api::ListState::Loading => musicindex_api::ListState::Loading,
            crate::api::ListState::Paused { until_ms } => {
                musicindex_api::ListState::Paused { until_ms }
            }
            crate::api::ListState::Failed { text } => musicindex_api::ListState::Failed { text },
        },
        header: None,
        release: page.release.map(Into::into),
        can_play: page.can_play,
        rows: page
            .rows
            .into_iter()
            .map(|row| musicindex_api::FeedPageRow {
                id: row.id,
                title: row.title,
                title_is_fallback: row.title_is_fallback,
                artist: row.artist,
                artist_is_fallback: row.artist_is_fallback,
                duration_secs: row.duration_secs,
                image_url: row.image_url,
                pending: row.pending,
                item: row.item.map(Into::into),
                queue_index: row.queue_index,
            })
            .collect(),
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
    /// The first role token, for the dot.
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
}
impl From<core::LibraryFollowRow> for LibraryFollowRow {
    fn from(value: core::LibraryFollowRow) -> Self {
        Self {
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

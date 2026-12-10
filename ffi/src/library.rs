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
    /// The sorted lists and search result.
    pub lists: LibraryListsView,
}
impl From<core::LibraryView> for LibraryView {
    fn from(view: core::LibraryView) -> Self {
        Self {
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
}
impl From<LibraryList> for core::LibraryList {
    fn from(value: LibraryList) -> Self {
        match value {
            LibraryList::Artists => Self::Artists,
            LibraryList::Releases => Self::Releases,
            LibraryList::Tracks => Self::Tracks,
        }
    }
}
impl From<core::LibraryList> for LibraryList {
    fn from(value: core::LibraryList) -> Self {
        match value {
            core::LibraryList::Artists => Self::Artists,
            core::LibraryList::Releases => Self::Releases,
            core::LibraryList::Tracks => Self::Tracks,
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
    /// The sort of Artists, Releases and Tracks, in that sequence.
    pub sorts: Vec<ListSort>,
    /// The filtered releases in the current sort.
    pub releases: Vec<LibraryRelease>,
    /// The filtered tracks, without private show tracks.
    pub tracks: Vec<LibraryTrack>,
    /// The artists from the full Library.
    pub artists: Vec<LibraryArtistRow>,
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

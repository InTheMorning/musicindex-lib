//! Playback binding types. The crate owns the rules (musicindex ADR 0117).
use crate::api::{PlayFeed, SearchListRowTarget, UpNextPlace};
use crate::boost::EpisodeSongRange;
use crate::download::LibraryItemState;
use crate::relay::RelayValuePayload;
use crate::station::{MediumGroup, StationKind};
use crate::stream::{HlsPlayback, HlsVariant};
use musicindex_api::player as api;
use musicindex_language::Language;
use std::sync::{Arc, Mutex};

/// The feed of the current song.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PlayerSongFeed {
    pub feed_guid: String,
    pub group: MediumGroup,
}

/// Gives the feed of the queue item or live song.
///
/// Use the payload from `BoostPairing::song_payload`.
#[uniffi::export]
#[must_use]
pub fn player_song_feed(
    queue: Option<QueueItem>,
    payload: Option<RelayValuePayload>,
) -> Option<PlayerSongFeed> {
    let queue = queue.map(Into::into);
    let payload = payload.map(Into::into);
    api::player_song_feed(queue.as_ref(), payload.as_ref()).map(|song| PlayerSongFeed {
        feed_guid: song.feed_guid,
        group: song.group.into(),
    })
}

/// Gives the track GUID of the song that `player_song_feed` selects.
#[uniffi::export]
#[must_use]
pub fn player_song_track(
    queue: Option<QueueItem>,
    payload: Option<RelayValuePayload>,
) -> Option<String> {
    let queue = queue.map(Into::into);
    let payload = payload.map(Into::into);
    api::player_song_track(queue.as_ref(), payload.as_ref())
}

/// The values that determine the routes of the player lines.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PlayerLinesInput {
    pub song: Option<PlayerSongFeed>,
    pub title: String,
    pub artist_text: String,
    pub is_live_stream: bool,
    /// The result of `read_play_feed` for an HTTP 200 response.
    pub feed: Option<PlayFeed>,
    /// The result of `player_song_track`. The title line has no page with `None`.
    #[uniffi(default = None)]
    pub track_guid: Option<String>,
}

/// The values that open a release or show page.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PlayerReleaseRoute {
    pub feed_guid: String,
    /// The show title when available, or the song title.
    pub title: String,
    pub group: MediumGroup,
}

/// The route and accent flag of each player line.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PlayerLines {
    pub artist: Option<SearchListRowTarget>,
    pub artist_accent: bool,
    pub release: Option<PlayerReleaseRoute>,
    pub release_accent: bool,
    /// The page that the title line opens.
    #[uniffi(default = None)]
    pub title: Option<SearchListRowTarget>,
    #[uniffi(default = false)]
    pub title_accent: bool,
    /// The text of the third line for an episode.
    #[uniffi(default = None)]
    pub show_title: Option<String>,
}

/// Gives the routes and accent flags for the current song.
#[uniffi::export]
#[must_use]
pub fn player_lines(input: PlayerLinesInput) -> PlayerLines {
    let result = api::player_lines(&api::PlayerLinesInput {
        song: input.song.map(|song| api::PlayerSongFeed {
            feed_guid: song.feed_guid,
            group: song.group.into(),
        }),
        title: input.title,
        artist_text: input.artist_text,
        is_live_stream: input.is_live_stream,
        feed: input.feed.map(Into::into),
        track_guid: input.track_guid,
    });
    PlayerLines {
        title: result.title.map(Into::into),
        title_accent: result.title_accent,
        artist: result.artist.map(Into::into),
        artist_accent: result.artist_accent,
        release: result.release.map(|release| PlayerReleaseRoute {
            feed_guid: release.feed_guid,
            title: release.title,
            group: release.group.into(),
        }),
        release_accent: result.release_accent,
        show_title: result.show_title,
    }
}

/// The app uses this `QueueItem` value
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct QueueItem {
    /// The item has the explicit mark.
    pub is_explicit: bool,
    /// The group of the feed.
    pub group: crate::station::MediumGroup,
    /// The app supplies a new identity for each Up Next copy.
    pub id: String,
    /// The app uses this feed GUID to find the feed.
    pub feed_guid: String,
    /// The app uses this track GUID to find the track.
    pub track_guid: String,
    /// The app shows this title.
    pub title: String,
    /// The app shows this artist when present.
    pub artist: Option<String>,
    /// The app loads this image when present.
    pub image_url: Option<String>,
    /// The first source URL for older app versions.
    pub audio_url: String,
    /// The media candidates in trial sequence.
    pub candidates: Vec<crate::feed::MediaCandidate>,
    pub versions: Vec<crate::feed::MediaCandidate>,
    /// The app uses this duration when present.
    pub duration_seconds: Option<f64>,
}

impl From<QueueItem> for api::QueueItem {
    fn from(value: QueueItem) -> Self {
        Self {
            is_explicit: value.is_explicit,
            group: value.group.into(),
            id: value.id,
            feed_guid: value.feed_guid,
            track_guid: value.track_guid,
            title: value.title,
            artist: value.artist,
            image_url: value.image_url,
            audio_url: value.audio_url,
            candidates: value.candidates.into_iter().map(Into::into).collect(),
            versions: value.versions.into_iter().map(Into::into).collect(),
            duration_seconds: value.duration_seconds,
        }
    }
}
impl From<api::QueueItem> for QueueItem {
    fn from(value: api::QueueItem) -> Self {
        Self {
            is_explicit: value.is_explicit,
            group: value.group.into(),
            id: value.id,
            feed_guid: value.feed_guid,
            track_guid: value.track_guid,
            title: value.title,
            artist: value.artist,
            image_url: value.image_url,
            audio_url: value.audio_url,
            candidates: value.candidates.into_iter().map(Into::into).collect(),
            versions: value.versions.into_iter().map(Into::into).collect(),
            duration_seconds: value.duration_seconds,
        }
    }
}
/// The app uses this `IndexedQueueItem` value
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct IndexedQueueItem {
    /// The app restores the item at this original index.
    pub index: u32,
    /// The app keeps the complete removed item.
    pub item: QueueItem,
}

impl From<IndexedQueueItem> for api::IndexedQueueItem {
    fn from(value: IndexedQueueItem) -> Self {
        Self {
            index: value.index,
            item: value.item.into(),
        }
    }
}
impl From<api::IndexedQueueItem> for IndexedQueueItem {
    fn from(value: api::IndexedQueueItem) -> Self {
        Self {
            index: value.index,
            item: value.item.into(),
        }
    }
}
/// The app uses this `QueueOrigin` value
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum QueueOrigin {
    /// The app plays an item from the context.
    Context,
    /// The app plays an item from Up Next.
    UpNext,
    /// The app plays an item from History.
    History,
}

impl From<QueueOrigin> for api::QueueOrigin {
    fn from(value: QueueOrigin) -> Self {
        match value {
            QueueOrigin::Context => Self::Context,
            QueueOrigin::UpNext => Self::UpNext,
            QueueOrigin::History => Self::History,
        }
    }
}
impl From<api::QueueOrigin> for QueueOrigin {
    fn from(value: api::QueueOrigin) -> Self {
        match value {
            api::QueueOrigin::Context => Self::Context,
            api::QueueOrigin::UpNext => Self::UpNext,
            api::QueueOrigin::History => Self::History,
        }
    }
}

/// The binding type for `QueueSection`
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum QueueSection {
    UpNext,
    Context,
    History,
}

impl From<QueueSection> for api::QueueSection {
    fn from(value: QueueSection) -> Self {
        match value {
            QueueSection::UpNext => Self::UpNext,
            QueueSection::Context => Self::Context,
            QueueSection::History => Self::History,
        }
    }
}
impl From<api::QueueSection> for QueueSection {
    fn from(value: api::QueueSection) -> Self {
        match value {
            api::QueueSection::UpNext => Self::UpNext,
            api::QueueSection::Context => Self::Context,
            api::QueueSection::History => Self::History,
        }
    }
}

/// The binding type for `QueueBatchAction`
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum QueueBatchAction {
    Remove,
    PlayNext,
    AddToQueue,
    AddToPlaylist,
    AddToLibrary,
    Download,
}

impl From<QueueBatchAction> for api::QueueBatchAction {
    fn from(value: QueueBatchAction) -> Self {
        match value {
            QueueBatchAction::Remove => Self::Remove,
            QueueBatchAction::PlayNext => Self::PlayNext,
            QueueBatchAction::AddToQueue => Self::AddToQueue,
            QueueBatchAction::AddToPlaylist => Self::AddToPlaylist,
            QueueBatchAction::AddToLibrary => Self::AddToLibrary,
            QueueBatchAction::Download => Self::Download,
        }
    }
}

impl From<api::QueueBatchAction> for QueueBatchAction {
    fn from(value: api::QueueBatchAction) -> Self {
        match value {
            api::QueueBatchAction::Remove => Self::Remove,
            api::QueueBatchAction::PlayNext => Self::PlayNext,
            api::QueueBatchAction::AddToQueue => Self::AddToQueue,
            api::QueueBatchAction::AddToPlaylist => Self::AddToPlaylist,
            api::QueueBatchAction::AddToLibrary => Self::AddToLibrary,
            api::QueueBatchAction::Download => Self::Download,
        }
    }
}

/// The binding type for `QueueRow`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct QueueRow {
    pub play_block: Option<crate::api::PlayBlock>,
    pub id: String,
    pub section: QueueSection,
    pub index: u32,
    pub item: QueueItem,
}

impl From<api::QueueRow> for QueueRow {
    fn from(value: api::QueueRow) -> Self {
        Self {
            id: value.id,
            section: value.section.into(),
            index: value.index,
            item: value.item.into(),
            play_block: value.play_block.map(Into::into),
        }
    }
}

/// The cause of an unavailable queue tool result
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum QueueToolReason {
    /// The model did not receive `Load`, for example immediately after the app starts.
    LibraryNotRead,
    /// No Library release qualifies as a queue album, for example when the Library has only shows.
    NoAlbumInLibrary,
    /// The queue has all eligible albums, for example when the context has the only eligible album.
    AllAlbumsInQueue,
    /// The queue has no current item, for example when the queue is empty.
    NoCurrentItem,
    /// The current item has a group other than Music, or its saved release is a show or has a group other than Music.
    /// For example, the current item is a podcast episode.
    Episode,
    /// The queue has one or more tracks of each other playable release of the artist.
    ArtistReleasesInQueue,
    /// The context is the album, or the queue has each other playable track of the album.
    /// The artist is known, and the Library has no other music release of the artist.
    AlbumInQueue,
    /// The menu is empty for a different cause, for example when the album has only the current track.
    NothingToAdd,
    /// The history has no row, for example before the first track change.
    HistoryEmpty,
}

impl From<api::QueueToolReason> for QueueToolReason {
    fn from(value: api::QueueToolReason) -> Self {
        match value {
            api::QueueToolReason::LibraryNotRead => Self::LibraryNotRead,
            api::QueueToolReason::NoAlbumInLibrary => Self::NoAlbumInLibrary,
            api::QueueToolReason::AllAlbumsInQueue => Self::AllAlbumsInQueue,
            api::QueueToolReason::NoCurrentItem => Self::NoCurrentItem,
            api::QueueToolReason::Episode => Self::Episode,
            api::QueueToolReason::ArtistReleasesInQueue => Self::ArtistReleasesInQueue,
            api::QueueToolReason::AlbumInQueue => Self::AlbumInQueue,
            api::QueueToolReason::NothingToAdd => Self::NothingToAdd,
            api::QueueToolReason::HistoryEmpty => Self::HistoryEmpty,
        }
    }
}

/// The result of the History tool
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum QueueHistory {
    /// The history rows, newest first.
    Available { rows: Vec<QueueRow> },
    /// The cause of an unavailable History result.
    NotAvailable { reason: QueueToolReason },
}

impl From<api::QueueHistory> for QueueHistory {
    fn from(value: api::QueueHistory) -> Self {
        match value {
            api::QueueHistory::Available { rows } => Self::Available {
                rows: rows.into_iter().map(Into::into).collect(),
            },
            api::QueueHistory::NotAvailable { reason } => Self::NotAvailable {
                reason: reason.into(),
            },
        }
    }
}

/// The binding type for `QueueSelectedRow`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct QueueSelectedRow {
    pub id: String,
    pub state: LibraryItemState,
}

impl From<api::QueueSelectedRow> for QueueSelectedRow {
    fn from(value: api::QueueSelectedRow) -> Self {
        Self {
            id: value.id,
            state: value.state.into(),
        }
    }
}

impl From<QueueSelectedRow> for api::QueueSelectedRow {
    fn from(value: QueueSelectedRow) -> Self {
        Self {
            id: value.id,
            state: value.state.into(),
        }
    }
}

/// The binding type for `QueueBatchItem`
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct QueueBatchItem {
    pub action: QueueBatchAction,
    pub label: String,
    pub active: bool,
}

impl From<api::QueueBatchItem> for QueueBatchItem {
    fn from(value: api::QueueBatchItem) -> Self {
        Self {
            action: value.action.into(),
            label: value.label,
            active: value.active,
        }
    }
}

/// The binding type for `QueueSelection`
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct QueueSelection {
    pub rows: Vec<String>,
    pub count_text: String,
    pub remove: QueueBatchItem,
    pub actions: Vec<QueueBatchItem>,
    pub actions_active: bool,
}

impl From<api::QueueSelection> for QueueSelection {
    fn from(value: api::QueueSelection) -> Self {
        Self {
            rows: value.rows,
            count_text: value.count_text,
            remove: value.remove.into(),
            actions: value.actions.into_iter().map(Into::into).collect(),
            actions_active: value.actions_active,
        }
    }
}

/// The page where the queue context started
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum QueuePage {
    /// A page that a `SearchListRowTarget` opens.
    Target { target: SearchListRowTarget },
    /// A page that only the app knows, for example a personal playlist, a private release or a Library list.
    /// The app writes and reads `value`. The crate only keeps it.
    App { value: String },
}

impl From<QueuePage> for api::QueuePage {
    fn from(value: QueuePage) -> Self {
        match value {
            QueuePage::Target { target } => Self::Target {
                target: target.into(),
            },
            QueuePage::App { value } => Self::App { value },
        }
    }
}

impl From<api::QueuePage> for QueuePage {
    fn from(value: api::QueuePage) -> Self {
        match value {
            api::QueuePage::Target { target } => Self::Target {
                target: target.into(),
            },
            api::QueuePage::App { value } => Self::App { value },
        }
    }
}

/// The app uses this `QueueEvent` value
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum QueueEvent {
    /// Set the explicit setting after construction, after a read and after each change.
    ExplicitItems {
        /// The current value of Show explicit content.
        show: bool,
        /// The current queue item is playing.
        playing: bool,
    },
    /// Starts a context and removes Up Next items when `clear_up_next` is `true`
    ///
    /// If the result is `None` or `Removed`, start playback of `view().current` if it exists.
    /// For Undo, send the items from `Removed` with `RestoreUpNext`.
    StartContext {
        /// The app supplies the context items in order.
        items: Vec<QueueItem>,
        /// The app selects this context index.
        index: u32,
        /// The app supplies the context title when present.
        title: Option<String>,
        /// Set this field to remove all Up Next items.
        #[uniffi(default = false)]
        clear_up_next: bool,
        /// The page that supplied the context.
        #[uniffi(default = None)]
        page: Option<QueuePage>,
    },
    /// The app puts these items first in Up Next.
    PlayNext {
        /// The app supplies items in playback order.
        items: Vec<QueueItem>,
        /// Give a `PlaybackState` for a tap or menu selection on the Play button of a page.
        /// Give `None` for all other actions.
        #[uniffi(default = None)]
        start_if_idle: Option<PlaybackState>,
    },
    /// The app puts these items last in Up Next.
    AddToQueue {
        /// The app supplies items in playback order.
        items: Vec<QueueItem>,
        /// Give a `PlaybackState` for a tap or menu selection on the Play button of a page.
        /// Give `None` for all other actions.
        #[uniffi(default = None)]
        start_if_idle: Option<PlaybackState>,
    },
    /// Shuffles the items in Up Next one time
    ///
    /// Give a new random seed for each tap.
    ShuffleUpNext {
        /// The app supplies this seed.
        seed: u64,
    },
    /// The app moves selected Up Next items.
    MoveUpNext {
        /// The app supplies the original indices.
        from: Vec<u32>,
        /// The app supplies the destination before removal.
        to: u32,
    },
    /// Takes back the added rows that stay in Up Next.
    RemoveAdded { ids: Vec<String> },
    /// The app removes selected Up Next items and keeps the result for undo.
    RemoveUpNext {
        /// The app supplies the original indices.
        at: Vec<u32>,
    },
    /// The app removes all Up Next items and keeps the result for undo.
    ClearUpNext,
    /// The app restores a removal from its undo data.
    RestoreUpNext {
        /// The app supplies the removed items and their original indices.
        items: Vec<IndexedQueueItem>,
    },
    /// The app requests Previous for the current item.
    Previous {
        /// The app supplies the current audio position.
        position_seconds: f64,
    },
    /// The app requests Next for the current item.
    Next {
        /// The app supplies its selected end action.
        end_action: QueueEndAction,
        /// The app states whether a selected station exists.
        has_station: bool,
    },
    /// The app records the position where playback stopped.
    SetResumeSeconds {
        /// The app supplies the audio position.
        seconds: f64,
    },
    /// The app plays a row from the queue view.
    PlayRow {
        /// The app supplies the section of the row.
        section: QueueSection,
        /// The app supplies the index in the full list for that section.
        index: u32,
    },
    /// The app sends a batch operation for the selected rows.
    Batch {
        action: QueueBatchAction,
        rows: Vec<QueueSelectedRow>,
        copy_id: String,
    },
}

impl From<QueueEvent> for api::QueueEvent {
    fn from(value: QueueEvent) -> Self {
        match value {
            QueueEvent::StartContext {
                items,
                index,
                title,
                clear_up_next,
                page,
            } => Self::StartContext {
                items: items.into_iter().map(Into::into).collect(),
                index,
                title,
                clear_up_next,
                page: page.map(Into::into),
            },
            QueueEvent::ExplicitItems { show, playing } => Self::ExplicitItems { show, playing },
            QueueEvent::PlayNext {
                items,
                start_if_idle,
            } => Self::PlayNext {
                items: items.into_iter().map(Into::into).collect(),
                start_if_idle: start_if_idle.map(Into::into),
            },
            QueueEvent::AddToQueue {
                items,
                start_if_idle,
            } => Self::AddToQueue {
                items: items.into_iter().map(Into::into).collect(),
                start_if_idle: start_if_idle.map(Into::into),
            },
            QueueEvent::ShuffleUpNext { seed } => Self::ShuffleUpNext { seed },
            QueueEvent::MoveUpNext { from, to } => Self::MoveUpNext { from, to },
            QueueEvent::RemoveAdded { ids } => Self::RemoveAdded { ids },
            QueueEvent::RemoveUpNext { at } => Self::RemoveUpNext { at },
            QueueEvent::ClearUpNext => Self::ClearUpNext,
            QueueEvent::RestoreUpNext { items } => Self::RestoreUpNext {
                items: items.into_iter().map(Into::into).collect(),
            },
            QueueEvent::Previous { position_seconds } => Self::Previous { position_seconds },
            QueueEvent::Next {
                end_action,
                has_station,
            } => Self::Next {
                end_action: end_action.into(),
                has_station,
            },
            QueueEvent::SetResumeSeconds { seconds } => Self::SetResumeSeconds { seconds },
            QueueEvent::PlayRow { section, index } => Self::PlayRow {
                section: section.into(),
                index,
            },
            QueueEvent::Batch {
                action,
                rows,
                copy_id,
            } => Self::Batch {
                action: action.into(),
                rows: rows.into_iter().map(Into::into).collect(),
                copy_id,
            },
        }
    }
}
impl From<api::QueueEvent> for QueueEvent {
    fn from(value: api::QueueEvent) -> Self {
        match value {
            api::QueueEvent::StartContext {
                items,
                index,
                title,
                clear_up_next,
                page,
            } => Self::StartContext {
                items: items.into_iter().map(Into::into).collect(),
                index,
                title,
                clear_up_next,
                page: page.map(Into::into),
            },
            api::QueueEvent::ExplicitItems { show, playing } => {
                Self::ExplicitItems { show, playing }
            }
            api::QueueEvent::PlayNext {
                items,
                start_if_idle,
            } => Self::PlayNext {
                items: items.into_iter().map(Into::into).collect(),
                start_if_idle: start_if_idle.map(Into::into),
            },
            api::QueueEvent::AddToQueue {
                items,
                start_if_idle,
            } => Self::AddToQueue {
                items: items.into_iter().map(Into::into).collect(),
                start_if_idle: start_if_idle.map(Into::into),
            },
            api::QueueEvent::ShuffleUpNext { seed } => Self::ShuffleUpNext { seed },
            api::QueueEvent::MoveUpNext { from, to } => Self::MoveUpNext { from, to },
            api::QueueEvent::RemoveAdded { ids } => Self::RemoveAdded { ids },
            api::QueueEvent::RemoveUpNext { at } => Self::RemoveUpNext { at },
            api::QueueEvent::ClearUpNext => Self::ClearUpNext,
            api::QueueEvent::RestoreUpNext { items } => Self::RestoreUpNext {
                items: items.into_iter().map(Into::into).collect(),
            },
            api::QueueEvent::Previous { position_seconds } => Self::Previous { position_seconds },
            api::QueueEvent::Next {
                end_action,
                has_station,
            } => Self::Next {
                end_action: end_action.into(),
                has_station,
            },
            api::QueueEvent::SetResumeSeconds { seconds } => Self::SetResumeSeconds { seconds },
            api::QueueEvent::PlayRow { section, index } => Self::PlayRow {
                section: section.into(),
                index,
            },
            api::QueueEvent::Batch {
                action,
                rows,
                copy_id,
            } => Self::Batch {
                action: action.into(),
                rows: rows.into_iter().map(Into::into).collect(),
                copy_id,
            },
        }
    }
}
impl From<musicindex_api::UpNextPlace> for UpNextPlace {
    fn from(value: musicindex_api::UpNextPlace) -> Self {
        match value {
            musicindex_api::UpNextPlace::Next => Self::Next,
            musicindex_api::UpNextPlace::End => Self::End,
        }
    }
}

/// The app uses this `QueueResult` value
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum QueueResult {
    /// The app shows the reason that the track cannot play.
    NotPlayable { reason: crate::api::PlayBlock },
    /// The app has no playback operation.
    None,
    /// The app keeps these items for undo.
    Removed {
        /// The app receives removed items in original index order.
        items: Vec<IndexedQueueItem>,
    },
    /// The app starts this item.
    Play {
        /// The app receives the complete item to play.
        item: QueueItem,
    },
    /// The app seeks the current item to zero.
    Restart,
    /// The app starts its selected station.
    PlayStation,
    /// The app shows this item at 0:00 and pauses playback.
    Cue {
        /// The app receives the complete item to show.
        item: QueueItem,
    },
    /// The app stops playback because the queue has no next playable item.
    EndOfQueue,
    /// The app shows a pill for the copies in Up Next.
    Copied {
        place: UpNextPlace,
        tracks: u32,
        /// The identities of the copies, in copy sequence.
        ids: Vec<String>,
    },
    /// The app runs a batch operation on these items.
    RunBatch {
        action: QueueBatchAction,
        items: Vec<QueueItem>,
    },
}

impl From<QueueResult> for api::QueueResult {
    fn from(value: QueueResult) -> Self {
        match value {
            QueueResult::NotPlayable { reason } => Self::NotPlayable {
                reason: reason.into(),
            },
            QueueResult::None => Self::None,
            QueueResult::Removed { items } => Self::Removed {
                items: items.into_iter().map(Into::into).collect(),
            },
            QueueResult::Play { item } => Self::Play { item: item.into() },
            QueueResult::Restart => Self::Restart,
            QueueResult::PlayStation => Self::PlayStation,
            QueueResult::Cue { item } => Self::Cue { item: item.into() },
            QueueResult::EndOfQueue => Self::EndOfQueue,
            QueueResult::Copied { place, tracks, ids } => Self::Copied {
                place: place.into(),
                tracks,
                ids,
            },
            QueueResult::RunBatch { action, items } => Self::RunBatch {
                action: action.into(),
                items: items.into_iter().map(Into::into).collect(),
            },
        }
    }
}
impl From<api::QueueResult> for QueueResult {
    fn from(value: api::QueueResult) -> Self {
        match value {
            api::QueueResult::NotPlayable { reason } => Self::NotPlayable {
                reason: reason.into(),
            },
            api::QueueResult::None => Self::None,
            api::QueueResult::Removed { items } => Self::Removed {
                items: items.into_iter().map(Into::into).collect(),
            },
            api::QueueResult::Play { item } => Self::Play { item: item.into() },
            api::QueueResult::Restart => Self::Restart,
            api::QueueResult::PlayStation => Self::PlayStation,
            api::QueueResult::Cue { item } => Self::Cue { item: item.into() },
            api::QueueResult::EndOfQueue => Self::EndOfQueue,
            api::QueueResult::Copied { place, tracks, ids } => Self::Copied {
                place: place.into(),
                tracks,
                ids,
            },
            api::QueueResult::RunBatch { action, items } => Self::RunBatch {
                action: action.into(),
                items: items.into_iter().map(Into::into).collect(),
            },
        }
    }
}
/// The app uses this `QueueView` value
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct QueueView {
    pub current_block: Option<crate::api::PlayBlock>,
    /// The app shows these context items in order.
    pub context: Vec<QueueItem>,
    /// The app shows this context title when present.
    pub context_title: Option<String>,
    /// The app marks this context index when present.
    pub context_position: Option<u32>,
    /// The app shows these Up Next items in order.
    pub up_next: Vec<QueueItem>,
    /// The app shows at most 50 history items, newest first.
    pub history: Vec<QueueItem>,
    /// The current item, which can have a play block.
    pub current: Option<QueueItem>,
    /// The app identifies the current queue part with this value.
    pub current_origin: Option<QueueOrigin>,
    /// The app resumes playback at this audio position.
    pub resume_seconds: f64,
    /// The page that supplied the context.
    #[uniffi(default = None)]
    pub context_page: Option<QueuePage>,
}

impl From<QueueView> for api::QueueView {
    fn from(value: QueueView) -> Self {
        Self {
            context: value.context.into_iter().map(Into::into).collect(),
            context_title: value.context_title,
            context_page: value.context_page.map(Into::into),
            context_position: value.context_position,
            up_next: value.up_next.into_iter().map(Into::into).collect(),
            history: value.history.into_iter().map(Into::into).collect(),
            current: value.current.map(Into::into),
            current_origin: value.current_origin.map(Into::into),
            resume_seconds: value.resume_seconds,
            current_block: value.current_block.map(Into::into),
        }
    }
}
impl From<api::QueueView> for QueueView {
    fn from(value: api::QueueView) -> Self {
        Self {
            context: value.context.into_iter().map(Into::into).collect(),
            context_title: value.context_title,
            context_page: value.context_page.map(Into::into),
            context_position: value.context_position,
            up_next: value.up_next.into_iter().map(Into::into).collect(),
            history: value.history.into_iter().map(Into::into).collect(),
            current: value.current.map(Into::into),
            current_origin: value.current_origin.map(Into::into),
            resume_seconds: value.resume_seconds,
            current_block: value.current_block.map(Into::into),
        }
    }
}
/// The app uses this `QueueEndAction` value
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum QueueEndAction {
    /// The app stops playback.
    Stop,
    /// The app plays its selected station, if one exists.
    PlayStation,
    /// The app starts the context again.
    RepeatContext,
}

impl From<QueueEndAction> for api::QueueEndAction {
    fn from(value: QueueEndAction) -> Self {
        match value {
            QueueEndAction::Stop => Self::Stop,
            QueueEndAction::PlayStation => Self::PlayStation,
            QueueEndAction::RepeatContext => Self::RepeatContext,
        }
    }
}
impl From<api::QueueEndAction> for QueueEndAction {
    fn from(value: api::QueueEndAction) -> Self {
        match value {
            api::QueueEndAction::Stop => Self::Stop,
            api::QueueEndAction::PlayStation => Self::PlayStation,
            api::QueueEndAction::RepeatContext => Self::RepeatContext,
        }
    }
}
/// The app uses this `QueueEndActionSetting` value
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct QueueEndActionSetting {
    /// The app uses this action.
    pub action: QueueEndAction,
    /// The app writes this text when present.
    pub write: Option<String>,
    /// The app removes the old Boolean key when true.
    pub remove_then_play_station: bool,
}

impl From<QueueEndActionSetting> for api::QueueEndActionSetting {
    fn from(value: QueueEndActionSetting) -> Self {
        Self {
            action: value.action.into(),
            write: value.write,
            remove_then_play_station: value.remove_then_play_station,
        }
    }
}
impl From<api::QueueEndActionSetting> for QueueEndActionSetting {
    fn from(value: api::QueueEndActionSetting) -> Self {
        Self {
            action: value.action.into(),
            write: value.write,
            remove_then_play_station: value.remove_then_play_station,
        }
    }
}
/// The app uses this `PlayMoment` value
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PlayMoment {
    /// The app supplies this play identity.
    pub play_id: String,
    /// The app supplies this queue item identity.
    pub item_id: String,
    /// The app receives the counted audio seconds.
    pub played_seconds: f64,
    /// The app receives the duration given at the start.
    pub duration_seconds: Option<f64>,
}

impl From<PlayMoment> for api::PlayMoment {
    fn from(value: PlayMoment) -> Self {
        Self {
            play_id: value.play_id,
            item_id: value.item_id,
            played_seconds: value.played_seconds,
            duration_seconds: value.duration_seconds,
        }
    }
}
impl From<api::PlayMoment> for PlayMoment {
    fn from(value: api::PlayMoment) -> Self {
        Self {
            play_id: value.play_id,
            item_id: value.item_id,
            played_seconds: value.played_seconds,
            duration_seconds: value.duration_seconds,
        }
    }
}
/// The app uses this `CurrentPlay` value
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct CurrentPlay {
    /// The app supplies this play identity at the first start.
    pub play_id: String,
    /// The app supplies this queue item identity.
    pub item_id: String,
    /// The app receives the counted audio seconds.
    pub played_seconds: f64,
    /// The app receives the duration given at the first start.
    pub duration_seconds: Option<f64>,
    /// The app receives true after the boost moment was taken.
    pub boosted: bool,
}

impl From<CurrentPlay> for api::CurrentPlay {
    fn from(value: CurrentPlay) -> Self {
        Self {
            play_id: value.play_id,
            item_id: value.item_id,
            played_seconds: value.played_seconds,
            duration_seconds: value.duration_seconds,
            boosted: value.boosted,
        }
    }
}
impl From<api::CurrentPlay> for CurrentPlay {
    fn from(value: api::CurrentPlay) -> Self {
        Self {
            play_id: value.play_id,
            item_id: value.item_id,
            played_seconds: value.played_seconds,
            duration_seconds: value.duration_seconds,
            boosted: value.boosted,
        }
    }
}
/// The count for the current visit to a song
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct CurrentSong {
    pub split: u32,
    pub play_id: String,
    pub played_seconds: f64,
    pub duration_seconds: Option<f64>,
}

impl From<api::CurrentSong> for CurrentSong {
    fn from(value: api::CurrentSong) -> Self {
        Self {
            split: u32::try_from(value.split).unwrap_or(u32::MAX),
            play_id: value.play_id,
            played_seconds: value.played_seconds,
            duration_seconds: value.duration_seconds,
        }
    }
}

impl From<CurrentSong> for api::CurrentSong {
    fn from(value: CurrentSong) -> Self {
        Self {
            split: value.split as usize,
            play_id: value.play_id,
            played_seconds: value.played_seconds,
            duration_seconds: value.duration_seconds,
        }
    }
}

/// The app uses this `OnDemandView` value
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct OnDemandView {
    /// The app receives the current play, if one exists.
    pub current: Option<CurrentPlay>,
    #[uniffi(default = None)]
    pub current_song: Option<CurrentSong>,
}

impl From<OnDemandView> for api::OnDemandView {
    fn from(value: OnDemandView) -> Self {
        Self {
            current: value.current.map(Into::into),
            current_song: value.current_song.map(Into::into),
        }
    }
}
impl From<api::OnDemandView> for OnDemandView {
    fn from(value: api::OnDemandView) -> Self {
        Self {
            current: value.current.map(Into::into),
            current_song: value.current_song.map(Into::into),
        }
    }
}
/// The app uses this `OnDemandEvent` value
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum OnDemandEvent {
    /// The app starts or resumes an item.
    Start {
        /// The app supplies the queue item identity.
        item_id: String,
        /// The app supplies a new play identity for a different item.
        play_id: String,
        /// The app supplies the duration when known.
        duration_seconds: Option<f64>,
        /// The app supplies the current audio position.
        position: f64,
    },
    /// The app supplies the song ranges after the value read.
    Songs {
        item_id: String,
        ranges: Vec<EpisodeSongRange>,
    },
    /// The app reports a position during playback.
    Played {
        /// The app supplies the current audio position.
        position: f64,
    },
    /// The app stops counting during a pause or station wait.
    Pause,
    /// The app reports a seek without adding play time.
    Seek {
        /// The app supplies the new audio position.
        position: f64,
    },
    /// The app leaves the item and receives its play moment.
    Leave {
        /// The app states whether playback reached the end.
        ended: bool,
    },
    /// The app checks whether this play reached its boost threshold.
    TakeBoostMoment {
        /// The app supplies the minimum play setting in seconds.
        minimum_play_seconds: i64,
    },
}

impl From<OnDemandEvent> for api::OnDemandEvent {
    fn from(value: OnDemandEvent) -> Self {
        match value {
            OnDemandEvent::Start {
                item_id,
                play_id,
                duration_seconds,
                position,
            } => Self::Start {
                item_id,
                play_id,
                duration_seconds,
                position,
            },
            OnDemandEvent::Songs { item_id, ranges } => Self::Songs {
                item_id,
                ranges: ranges.into_iter().map(Into::into).collect(),
            },
            OnDemandEvent::Played { position } => Self::Played { position },
            OnDemandEvent::Pause => Self::Pause,
            OnDemandEvent::Seek { position } => Self::Seek { position },
            OnDemandEvent::Leave { ended } => Self::Leave { ended },
            OnDemandEvent::TakeBoostMoment {
                minimum_play_seconds,
            } => Self::TakeBoostMoment {
                minimum_play_seconds,
            },
        }
    }
}
impl From<api::OnDemandEvent> for OnDemandEvent {
    fn from(value: api::OnDemandEvent) -> Self {
        match value {
            api::OnDemandEvent::Start {
                item_id,
                play_id,
                duration_seconds,
                position,
            } => Self::Start {
                item_id,
                play_id,
                duration_seconds,
                position,
            },
            api::OnDemandEvent::Songs { item_id, ranges } => Self::Songs {
                item_id,
                ranges: ranges.into_iter().map(Into::into).collect(),
            },
            api::OnDemandEvent::Played { position } => Self::Played { position },
            api::OnDemandEvent::Pause => Self::Pause,
            api::OnDemandEvent::Seek { position } => Self::Seek { position },
            api::OnDemandEvent::Leave { ended } => Self::Leave { ended },
            api::OnDemandEvent::TakeBoostMoment {
                minimum_play_seconds,
            } => Self::TakeBoostMoment {
                minimum_play_seconds,
            },
        }
    }
}
/// The app uses this `OnDemandResult` value
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum OnDemandResult {
    /// The app receives the count at the end of a song visit.
    SongLeft { split: u32, moment: PlayMoment },
    /// The app applies this final play moment.
    Left {
        /// The app receives the play that ended or was replaced.
        moment: PlayMoment,
    },
    /// The app can boost this play once.
    BoostMoment,
}

impl From<OnDemandResult> for api::OnDemandResult {
    fn from(value: OnDemandResult) -> Self {
        match value {
            OnDemandResult::SongLeft { split, moment } => Self::SongLeft {
                split: split as usize,
                moment: moment.into(),
            },
            OnDemandResult::Left { moment } => Self::Left {
                moment: moment.into(),
            },
            OnDemandResult::BoostMoment => Self::BoostMoment,
        }
    }
}
impl From<api::OnDemandResult> for OnDemandResult {
    fn from(value: api::OnDemandResult) -> Self {
        match value {
            api::OnDemandResult::SongLeft { split, moment } => Self::SongLeft {
                split: u32::try_from(split).unwrap_or(u32::MAX),
                moment: moment.into(),
            },
            api::OnDemandResult::Left { moment } => Self::Left {
                moment: moment.into(),
            },
            api::OnDemandResult::BoostMoment => Self::BoostMoment,
        }
    }
}
/// The app uses this `LogEntry` value
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct LogEntry {
    /// The app gives seconds from 2001-01-01T00:00:00Z, as the Swift encoder does.
    /// Android gives `System.currentTimeMillis() / 1000.0 - 978307200.0`.
    pub date: f64,
    /// The app supplies the playback event text.
    pub text: String,
}

impl From<LogEntry> for api::LogEntry {
    fn from(value: LogEntry) -> Self {
        Self {
            date: value.date,
            text: value.text,
        }
    }
}
impl From<api::LogEntry> for LogEntry {
    fn from(value: api::LogEntry) -> Self {
        Self {
            date: value.date,
            text: value.text,
        }
    }
}
/// The app uses this `LogEvent` value
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum LogEvent {
    /// The app records a playback event.
    Add {
        /// The app supplies the event time and text.
        entry: LogEntry,
    },
    /// The app removes all log entries.
    Clear,
}

impl From<LogEvent> for api::LogEvent {
    fn from(value: LogEvent) -> Self {
        match value {
            LogEvent::Add { entry } => Self::Add {
                entry: entry.into(),
            },
            LogEvent::Clear => Self::Clear,
        }
    }
}
impl From<api::LogEvent> for LogEvent {
    fn from(value: api::LogEvent) -> Self {
        match value {
            api::LogEvent::Add { entry } => Self::Add {
                entry: entry.into(),
            },
            api::LogEvent::Clear => Self::Clear,
        }
    }
}
/// The app updates this `PlaybackQueue` object and performs its output operations
#[derive(Debug, Default, uniffi::Object)]
pub struct PlaybackQueue {
    model: Mutex<api::PlaybackQueue>,
}
impl PlaybackQueue {
    /// Locks the queue for More from… (Rainbrook ADR 0034)
    ///
    /// If a function also locks the Library model, it locks the Library model first.
    pub(crate) fn lock_model(&self) -> std::sync::MutexGuard<'_, api::PlaybackQueue> {
        crate::lock(&self.model)
    }
}
#[uniffi::export]
impl PlaybackQueue {
    /// Makes an empty model for the app
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Applies the event that the app supplies
    pub fn update(&self, event: QueueEvent) -> QueueResult {
        crate::lock(&self.model).update(event.into()).into()
    }
    /// Gives the complete view for the app
    #[must_use]
    pub fn view(&self) -> QueueView {
        crate::lock(&self.model).view().into()
    }
    /// Gives unique feed GUIDs from the current item, Up Next, then the context
    #[must_use]
    pub fn feed_guids(&self) -> Vec<String> {
        crate::lock(&self.model).feed_guids()
    }
    /// Tells if Up Next has two or more items
    #[must_use]
    pub fn can_shuffle_up_next(&self) -> bool {
        crate::lock(&self.model).can_shuffle_up_next()
    }
    /// Gives the selectable queue rows in the sequence of the screen
    #[must_use]
    pub fn rows(&self) -> Vec<QueueRow> {
        crate::lock(&self.model)
            .rows()
            .into_iter()
            .map(Into::into)
            .collect()
    }
    /// Gives the history rows, newest first, or the cause of empty history
    ///
    /// Use this method again after each queue change.
    #[must_use]
    pub fn history(&self) -> QueueHistory {
        crate::lock(&self.model).history().into()
    }
    /// Gives the current selection and its actions in the requested language
    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI receives owned strings"
    )]
    pub fn selection(&self, rows: Vec<QueueSelectedRow>, language: String) -> QueueSelection {
        let rows: Vec<_> = rows.into_iter().map(Into::into).collect();
        crate::lock(&self.model)
            .selection(&rows, Language::from_tag(&language))
            .into()
    }
    /// Reads the file bytes that the app supplies
    #[uniffi::constructor]
    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI receives owned byte arrays"
    )]
    pub fn read(bytes: Vec<u8>) -> Self {
        Self {
            model: Mutex::new(api::PlaybackQueue::read(&bytes).unwrap_or_default()),
        }
    }
    /// Gives the JSON bytes that the app writes
    #[must_use]
    pub fn to_json(&self) -> Vec<u8> {
        crate::lock(&self.model).to_json()
    }
}
/// The app updates this `OnDemandPlays` object and performs its output operations
#[derive(Debug, Default, uniffi::Object)]
pub struct OnDemandPlays {
    model: Mutex<api::OnDemandPlays>,
}
#[uniffi::export]
impl OnDemandPlays {
    /// Makes an empty model for the app
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Applies the event that the app supplies
    pub fn update(&self, event: OnDemandEvent) -> Vec<OnDemandResult> {
        crate::lock(&self.model)
            .update(event.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }
    /// Gives the complete view for the app
    #[must_use]
    pub fn view(&self) -> OnDemandView {
        crate::lock(&self.model).view().into()
    }
}
/// The app updates this `PlaybackLog` object and performs its output operations
#[derive(Debug, Default, uniffi::Object)]
pub struct PlaybackLog {
    model: Mutex<api::PlaybackLog>,
}
#[uniffi::export]
impl PlaybackLog {
    /// Makes an empty model for the app
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Applies the event that the app supplies
    pub fn update(&self, event: LogEvent) {
        crate::lock(&self.model).update(event.into());
    }
    /// Gives the complete view for the app
    #[must_use]
    pub fn view(&self) -> Vec<LogEntry> {
        crate::lock(&self.model)
            .view()
            .into_iter()
            .map(Into::into)
            .collect()
    }
    /// Reads the file bytes that the app supplies
    #[uniffi::constructor]
    ///
    /// # Errors
    /// Gives the decoder detail when the log bytes cannot be read.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI receives owned byte arrays"
    )]
    pub fn read(bytes: Vec<u8>) -> Result<Self, PlaybackReadError> {
        api::PlaybackLog::read(&bytes)
            .map(|model| Self {
                model: Mutex::new(model),
            })
            .map_err(|error| PlaybackReadError::Invalid {
                detail: error.to_string(),
            })
    }
    /// Gives the JSON bytes that the app writes
    #[must_use]
    pub fn to_json(&self) -> Vec<u8> {
        crate::lock(&self.model).to_json()
    }
    /// Gives the log text that the app can share
    #[must_use]
    pub fn text(&self) -> String {
        crate::lock(&self.model).text()
    }
}
/// A log read error that the app can report
#[derive(Debug, uniffi::Error)]
pub enum PlaybackReadError {
    /// The app receives the reason that the log could not be read.
    Invalid {
        /// The app can report this decoder detail.
        detail: String,
    },
}
impl std::fmt::Display for PlaybackReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid { detail } => f.write_str(detail),
        }
    }
}
impl std::error::Error for PlaybackReadError {}

/// Gives the queue read error for the tests or the app
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI receives owned byte arrays"
)]
pub fn queue_read_error(bytes: Vec<u8>) -> Option<String> {
    api::PlaybackQueue::read(&bytes)
        .err()
        .map(|error| error.to_string())
}

/// Gives a queue item with the identity that the app supplies
#[uniffi::export]
#[must_use]
pub fn queue_item(item: crate::api::FeedPageItem, id: String) -> QueueItem {
    api::queue_item(&item.into(), id).into()
}
/// The last source that the listener started (Rainbrook ADR 0034 §Persistence)
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum LastSource {
    /// The queue played last.
    Queue,
    /// The station with this ID played last.
    Station { id: String },
    /// The live item with this ID played last.
    LiveItem { id: String },
}
impl From<api::LastSource> for LastSource {
    fn from(value: api::LastSource) -> Self {
        match value {
            api::LastSource::Queue => Self::Queue,
            api::LastSource::Station { id } => Self::Station { id },
            api::LastSource::LiveItem { id } => Self::LiveItem { id },
        }
    }
}
impl From<LastSource> for api::LastSource {
    fn from(value: LastSource) -> Self {
        match value {
            LastSource::Queue => Self::Queue,
            LastSource::Station { id } => Self::Station { id },
            LastSource::LiveItem { id } => Self::LiveItem { id },
        }
    }
}
/// What the player shows after a start of the app
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum LaunchShown {
    /// The stored station.
    Station { id: String },
    /// The stored live item, which is live now.
    LiveItem { id: String },
    /// The current queue item.
    QueueItem,
    /// No item: the queue is empty.
    Nothing,
    /// The stored live item waits for the first read of the live rows.
    WaitForLive,
}
impl From<api::LaunchShown> for LaunchShown {
    fn from(value: api::LaunchShown) -> Self {
        match value {
            api::LaunchShown::Station { id } => Self::Station { id },
            api::LaunchShown::LiveItem { id } => Self::LiveItem { id },
            api::LaunchShown::QueueItem => Self::QueueItem,
            api::LaunchShown::Nothing => Self::Nothing,
            api::LaunchShown::WaitForLive => Self::WaitForLive,
        }
    }
}
/// Reads `last-source.json`. No bytes or bad bytes give the queue
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values.")]
pub fn last_source_read(bytes: Option<Vec<u8>>) -> LastSource {
    api::LastSource::read(bytes.as_deref()).into()
}
/// Gives the bytes of `last-source.json`
#[uniffi::export]
#[must_use]
pub fn last_source_json(source: LastSource) -> Vec<u8> {
    api::LastSource::from(source).to_json()
}
/// Gives the start state from the stored last source (Rainbrook ADR 0034 §Persistence)
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values.")]
pub fn launch_shown(
    stored: LastSource,
    station_ids: Vec<String>,
    live_now_ids: Option<Vec<String>>,
    queue_has_current: bool,
) -> LaunchShown {
    api::launch_shown(
        &stored.into(),
        &station_ids,
        live_now_ids.as_deref(),
        queue_has_current,
    )
    .into()
}
/// Gives the setting and store operations that the app applies
#[uniffi::export]
#[must_use]
pub fn queue_end_action_setting(
    stored: Option<String>,
    then_play_station: bool,
) -> QueueEndActionSetting {
    api::queue_end_action_setting(stored, then_play_station).into()
}
/// Gives the action text that the app stores
#[uniffi::export]
#[must_use]
pub fn queue_end_action_text(action: QueueEndAction) -> String {
    api::QueueEndAction::from(action).text().into()
}
/// Gives the action label that the app shows
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn queue_end_action_label(action: QueueEndAction, language: String) -> String {
    api::QueueEndAction::from(action).label(Language::from_tag(&language))
}
/// Gives the threshold that the app uses for a boost
#[uniffi::export]
#[must_use]
pub fn boost_threshold_seconds(duration_seconds: Option<f64>, minimum_play_seconds: i64) -> f64 {
    api::boost_threshold_seconds(duration_seconds, minimum_play_seconds)
}

/// The binding type for `PlaybackState`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum PlaybackState {
    Stopped,
    Connecting,
    Playing,
    Paused,
    Released,
    Interrupted,
    Failed { message: String },
    FailedAtDropLimit,
    FailedAtStallBudget,
}
impl From<PlaybackState> for api::PlaybackState {
    fn from(value: PlaybackState) -> Self {
        match value {
            PlaybackState::Stopped => Self::Stopped,
            PlaybackState::Connecting => Self::Connecting,
            PlaybackState::Playing => Self::Playing,
            PlaybackState::Paused => Self::Paused,
            PlaybackState::Released => Self::Released,
            PlaybackState::Interrupted => Self::Interrupted,
            PlaybackState::Failed { message } => Self::Failed { message },
            PlaybackState::FailedAtDropLimit => Self::FailedAtDropLimit,
            PlaybackState::FailedAtStallBudget => Self::FailedAtStallBudget,
        }
    }
}
impl From<api::PlaybackState> for PlaybackState {
    fn from(value: api::PlaybackState) -> Self {
        match value {
            api::PlaybackState::Stopped => Self::Stopped,
            api::PlaybackState::Connecting => Self::Connecting,
            api::PlaybackState::Playing => Self::Playing,
            api::PlaybackState::Paused => Self::Paused,
            api::PlaybackState::Released => Self::Released,
            api::PlaybackState::Interrupted => Self::Interrupted,
            api::PlaybackState::Failed { message } => Self::Failed { message },
            api::PlaybackState::FailedAtDropLimit => Self::FailedAtDropLimit,
            api::PlaybackState::FailedAtStallBudget => Self::FailedAtStallBudget,
        }
    }
}
/// The binding type for `TransportSource`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum TransportSource {
    IcecastStation,
    HlsStation,
    Track,
    EpisodeWithSongs,
    Episode,
}
impl From<TransportSource> for api::TransportSource {
    fn from(value: TransportSource) -> Self {
        match value {
            TransportSource::IcecastStation => Self::IcecastStation,
            TransportSource::HlsStation => Self::HlsStation,
            TransportSource::Track => Self::Track,
            TransportSource::EpisodeWithSongs => Self::EpisodeWithSongs,
            TransportSource::Episode => Self::Episode,
        }
    }
}
impl From<api::TransportSource> for TransportSource {
    fn from(value: api::TransportSource) -> Self {
        match value {
            api::TransportSource::IcecastStation => Self::IcecastStation,
            api::TransportSource::HlsStation => Self::HlsStation,
            api::TransportSource::Track => Self::Track,
            api::TransportSource::EpisodeWithSongs => Self::EpisodeWithSongs,
            api::TransportSource::Episode => Self::Episode,
        }
    }
}
/// The binding type for `MainControl`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum MainControl {
    Play,
    Pause,
    Stop,
}
impl From<MainControl> for api::MainControl {
    fn from(value: MainControl) -> Self {
        match value {
            MainControl::Play => Self::Play,
            MainControl::Pause => Self::Pause,
            MainControl::Stop => Self::Stop,
        }
    }
}
impl From<api::MainControl> for MainControl {
    fn from(value: api::MainControl) -> Self {
        match value {
            api::MainControl::Play => Self::Play,
            api::MainControl::Pause => Self::Pause,
            api::MainControl::Stop => Self::Stop,
        }
    }
}
/// The binding type for `LockCommand`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum LockCommand {
    Play,
    Pause,
    Stop,
    TogglePlayPause,
    SkipBackward,
    SkipForward,
    NextTrack,
    PreviousTrack,
    ChangePlaybackPosition,
}
impl From<LockCommand> for api::LockCommand {
    fn from(value: LockCommand) -> Self {
        match value {
            LockCommand::Play => Self::Play,
            LockCommand::Pause => Self::Pause,
            LockCommand::Stop => Self::Stop,
            LockCommand::TogglePlayPause => Self::TogglePlayPause,
            LockCommand::SkipBackward => Self::SkipBackward,
            LockCommand::SkipForward => Self::SkipForward,
            LockCommand::NextTrack => Self::NextTrack,
            LockCommand::PreviousTrack => Self::PreviousTrack,
            LockCommand::ChangePlaybackPosition => Self::ChangePlaybackPosition,
        }
    }
}
impl From<api::LockCommand> for LockCommand {
    fn from(value: api::LockCommand) -> Self {
        match value {
            api::LockCommand::Play => Self::Play,
            api::LockCommand::Pause => Self::Pause,
            api::LockCommand::Stop => Self::Stop,
            api::LockCommand::TogglePlayPause => Self::TogglePlayPause,
            api::LockCommand::SkipBackward => Self::SkipBackward,
            api::LockCommand::SkipForward => Self::SkipForward,
            api::LockCommand::NextTrack => Self::NextTrack,
            api::LockCommand::PreviousTrack => Self::PreviousTrack,
            api::LockCommand::ChangePlaybackPosition => Self::ChangePlaybackPosition,
        }
    }
}
/// The binding type for `PreviousNext`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum PreviousNext {
    QueueTracks,
    BackOnly,
    EpisodeSongs,
    SkipBackForward,
    None,
}
impl From<PreviousNext> for api::PreviousNext {
    fn from(value: PreviousNext) -> Self {
        match value {
            PreviousNext::QueueTracks => Self::QueueTracks,
            PreviousNext::BackOnly => Self::BackOnly,
            PreviousNext::EpisodeSongs => Self::EpisodeSongs,
            PreviousNext::SkipBackForward => Self::SkipBackForward,
            PreviousNext::None => Self::None,
        }
    }
}
impl From<api::PreviousNext> for PreviousNext {
    fn from(value: api::PreviousNext) -> Self {
        match value {
            api::PreviousNext::QueueTracks => Self::QueueTracks,
            api::PreviousNext::BackOnly => Self::BackOnly,
            api::PreviousNext::EpisodeSongs => Self::EpisodeSongs,
            api::PreviousNext::SkipBackForward => Self::SkipBackForward,
            api::PreviousNext::None => Self::None,
        }
    }
}
/// The binding type for `SeekRange`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum SeekRange {
    Item,
    ServerWindow,
    None,
}
impl From<SeekRange> for api::SeekRange {
    fn from(value: SeekRange) -> Self {
        match value {
            SeekRange::Item => Self::Item,
            SeekRange::ServerWindow => Self::ServerWindow,
            SeekRange::None => Self::None,
        }
    }
}
impl From<api::SeekRange> for SeekRange {
    fn from(value: api::SeekRange) -> Self {
        match value {
            api::SeekRange::Item => Self::Item,
            api::SeekRange::ServerWindow => Self::ServerWindow,
            api::SeekRange::None => Self::None,
        }
    }
}
/// The binding type for `WindowRow`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct WindowRow {
    /// The start of the seek window in seconds
    pub start: f64,
    /// The latest seek position in seconds
    pub latest_position: f64,
    /// The play position in seconds
    pub position: f64,
    /// The play position limited to the seek window
    pub bar_position: f64,
    /// The distance text when Go live shows
    pub behind_live: Option<String>,
    /// The spoken distance text when Go live shows
    pub spoken_behind_live: Option<String>,
    /// True when the distance exceeds the Go live threshold
    pub shows_go_live: bool,
}
impl From<api::WindowRow> for WindowRow {
    fn from(value: api::WindowRow) -> Self {
        Self {
            start: value.start,
            latest_position: value.latest_position,
            position: value.position,
            bar_position: value.bar_position,
            behind_live: value.behind_live,
            spoken_behind_live: value.spoken_behind_live,
            shows_go_live: value.shows_go_live,
        }
    }
}
/// The binding type for `SeekRow`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct SeekRow {
    /// The elapsed time text
    pub elapsed: String,
    /// The remaining time text with a minus sign
    pub remaining: String,
    /// The spoken position and duration
    pub spoken_value: String,
    /// The position as a fraction of the duration
    pub fraction: f64,
}
impl From<api::SeekRow> for SeekRow {
    fn from(value: api::SeekRow) -> Self {
        Self {
            elapsed: value.elapsed,
            remaining: value.remaining,
            spoken_value: value.spoken_value,
            fraction: value.fraction,
        }
    }
}
/// The binding type for `PlayerScreenView`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PlayerScreenView {
    /// The status text, or none
    pub status: Option<String>,
    /// The main playback control
    pub control: MainControl,
    /// True when the main control is enabled
    pub is_control_enabled: bool,
    /// True when the connection control pulses
    pub is_connecting: bool,
    /// The HLS window row, or none
    pub window_row: Option<WindowRow>,
    /// The item seek row, or none
    pub seek_row: Option<SeekRow>,
}
impl From<api::PlayerScreenView> for PlayerScreenView {
    fn from(value: api::PlayerScreenView) -> Self {
        Self {
            status: value.status,
            control: value.control.into(),
            is_control_enabled: value.is_control_enabled,
            is_connecting: value.is_connecting,
            window_row: value.window_row.map(Into::into),
            seek_row: value.seek_row.map(Into::into),
        }
    }
}
/// The binding type for `SourceName`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct SourceName {
    /// The source title
    pub title: String,
    /// The episode subtitle, or none
    pub subtitle: Option<String>,
    /// The page that the source title opens.
    #[uniffi(default = None)]
    pub page: Option<QueuePage>,
    /// The source title uses the accent color, because it is a live item or a station with a page.
    #[uniffi(default = false)]
    pub page_accent: bool,
}
impl From<api::SourceName> for SourceName {
    fn from(value: api::SourceName) -> Self {
        Self {
            title: value.title,
            subtitle: value.subtitle,
            page: value.page.map(Into::into),
            page_accent: value.page_accent,
        }
    }
}
/// The inputs of the player screen
#[derive(Clone, Debug, uniffi::Record)]
pub struct PlayerScreenInput {
    /// The playback state
    pub state: PlaybackState,
    /// True when the app has a saved station
    pub has_saved_stream: bool,
    /// True while a connection attempt waits for a network path
    pub waiting_for_network: bool,
    /// The source of the audio
    pub source: TransportSource,
    /// The current HLS seek window
    pub window: Option<std::sync::Arc<crate::stream::HlsWindow>>,
    /// The play position in seconds
    pub position: Option<f64>,
    /// The item duration in seconds
    pub duration_seconds: Option<f64>,
}
/// Gives the player screen
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn player_screen(input: PlayerScreenInput, language: String) -> PlayerScreenView {
    api::player_screen(
        &api::PlayerScreenInput {
            state: input.state.into(),
            has_saved_stream: input.has_saved_stream,
            waiting_for_network: input.waiting_for_network,
            source: input.source.into(),
            window: input.window.map(|w| w.core_window()),
            position: input.position,
            duration_seconds: input.duration_seconds,
        },
        Language::from_tag(&language),
    )
    .into()
}
/// Gives the source name
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned optional strings"
)]
#[uniffi::export(default(queue_context_page = None, station = None))]
#[must_use]
pub fn source_name(
    live_item: Option<crate::api::LiveTabRow>,
    queue_context_title: Option<String>,
    station_name: Option<String>,
    app_name: &str,
    queue_context_page: Option<QueuePage>,
    station: Option<StationKind>,
) -> SourceName {
    let live_item = live_item.map(|v| musicindex_api::LiveTabRow {
        is_explicit: v.is_explicit,
        group: v.group.into(),
        status: v.status,
        added: v.added,
        id: v.id,
        section: match v.section {
            crate::api::LiveTabSection::LiveNow => musicindex_api::LiveTabSection::LiveNow,
            crate::api::LiveTabSection::StartingSoon => {
                musicindex_api::LiveTabSection::StartingSoon
            }
            crate::api::LiveTabSection::RecentlyLive => {
                musicindex_api::LiveTabSection::RecentlyLive
            }
        },
        feed_guid: v.feed_guid,
        title: v.title,
        feed_title: v.feed_title,
        image_url: v.image_url,
        scheduled_start: v.scheduled_start,
        scheduled_end: v.scheduled_end,
        stream_url: v.stream_url,
        candidates: v.candidates.into_iter().map(Into::into).collect(),
        versions: v.versions.into_iter().map(Into::into).collect(),
        live_values: v
            .live_values
            .into_iter()
            .map(|v| musicindex_relay_client::live_item::LiveValueTag {
                uri: v.uri,
                protocol: v.protocol,
            })
            .collect(),
        shows_live_dot: v.shows_live_dot,
        can_play: v.can_play,
    });
    api::source_name(
        live_item.as_ref(),
        queue_context_title.as_deref(),
        station_name.as_deref(),
        app_name,
        queue_context_page.map(Into::into).as_ref(),
        station.map(Into::into).as_ref(),
    )
    .into()
}
/// Gives the `playback_status_text` value
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn playback_status_text(state: PlaybackState, language: String) -> Option<String> {
    api::PlaybackState::from(state).status_text(Language::from_tag(&language))
}
/// Gives the `playback_can_stop` value
#[uniffi::export]
#[must_use]
pub fn playback_can_stop(state: PlaybackState) -> bool {
    api::PlaybackState::from(state).can_stop()
}
/// Gives the `playback_error_message` value
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn playback_error_message(state: PlaybackState, language: String) -> Option<String> {
    api::PlaybackState::from(state).error_message(Language::from_tag(&language))
}

/// The cause of a stream start error
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum StreamStartError {
    CouldNotPlay,
    NoResponse { seconds: u32 },
    Ended,
}

/// Gives the stream start error message in the selected language
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn stream_start_error_message(error: StreamStartError, language: String) -> String {
    let error = match error {
        StreamStartError::CouldNotPlay => api::StreamStartError::CouldNotPlay,
        StreamStartError::NoResponse { seconds } => api::StreamStartError::NoResponse { seconds },
        StreamStartError::Ended => api::StreamStartError::Ended,
    };
    error.message(Language::from_tag(&language))
}

/// Gives the transport source of an on-demand item (Rainbrook ADR 0035 §The
/// sources). `private_medium` is the medium of a private feed, and an item of the
/// node does not read it. An unknown `has_songs` gives `Episode`.
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn transport_on_demand_source(
    feed_guid: &str,
    group: crate::station::MediumGroup,
    private_medium: Option<String>,
    has_songs: Option<bool>,
) -> TransportSource {
    api::TransportSource::on_demand(
        feed_guid,
        group.into(),
        private_medium.as_deref(),
        has_songs,
    )
    .into()
}
/// Gives the `transport_lock_commands` value
#[uniffi::export]
#[must_use]
pub fn transport_lock_commands(source: TransportSource) -> Vec<LockCommand> {
    api::TransportSource::from(source)
        .lock_commands()
        .into_iter()
        .map(Into::into)
        .collect()
}
/// Gives the `transport_previous_next` value
#[uniffi::export]
#[must_use]
pub fn transport_previous_next(source: TransportSource) -> PreviousNext {
    api::TransportSource::from(source).previous_next().into()
}
/// Gives the `transport_seek_range` value
#[uniffi::export]
#[must_use]
pub fn transport_seek_range(source: TransportSource) -> SeekRange {
    api::TransportSource::from(source).seek_range().into()
}
/// Gives the `transport_has_window` value
#[uniffi::export]
#[must_use]
pub fn transport_has_window(source: TransportSource) -> bool {
    api::TransportSource::from(source).has_window()
}
/// Gives the `transport_main_control` value
#[uniffi::export]
#[must_use]
pub fn transport_main_control(source: TransportSource, state: PlaybackState) -> MainControl {
    api::TransportSource::from(source)
        .main_control(&state.into())
        .into()
}
/// Gives the `play_time_text` value
#[uniffi::export]
#[must_use]
pub fn play_time_text(seconds: f64) -> String {
    api::play_time::text(seconds)
}
/// Gives the `play_time_behind_live` value
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn play_time_behind_live(seconds: f64, language: String) -> String {
    api::play_time::behind_live(seconds, Language::from_tag(&language))
}
/// Gives the `play_time_spoken` value
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn play_time_spoken(seconds: f64, language: String) -> String {
    api::play_time::spoken(seconds, Language::from_tag(&language))
}
/// Gives the `waiting_for_network_status` value
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn waiting_for_network_status(language: String) -> String {
    api::waiting_for_network_status(Language::from_tag(&language))
}
/// Gives the `no_station_status` value
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn no_station_status(language: String) -> String {
    api::no_station_status(Language::from_tag(&language))
}
/// Gives the `skip_backward_seconds` value
#[uniffi::export]
#[must_use]
pub fn skip_backward_seconds() -> f64 {
    api::SKIP_BACKWARD_SECONDS
}
/// Gives the forward skip interval of an episode with no songs, in seconds
#[uniffi::export]
#[must_use]
pub fn skip_forward_seconds() -> f64 {
    api::SKIP_FORWARD_SECONDS
}
/// Gives the `restart_threshold_seconds` value
#[uniffi::export]
#[must_use]
pub fn restart_threshold_seconds() -> f64 {
    api::RESTART_THRESHOLD_SECONDS
}

/// Gives the seek row with valid times
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn player_seek_row(position: f64, duration_seconds: f64, language: String) -> SeekRow {
    api::SeekRow::new(position, duration_seconds, Language::from_tag(&language)).into()
}
/// The app uses this `LimitsEvent` value
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum LimitsEvent {
    /// The listener paused a source that has Pause. A drop ends.
    Pause { at: f64 },
    /// The listener tapped Play. Each limit ends.
    Play { at: f64 },
    /// The listener tapped Stop. Each limit ends.
    Stop { at: f64 },
    /// The listener moved the position. A pause limit starts again from 0.
    Seek { at: f64 },
    /// The app starts a new source. Each limit ends.
    SourceChange { at: f64 },
    /// A drop in the played phase started. A drop that runs continues.
    DropStart { at: f64 },
    /// The audio played again, so the drop ended.
    DropEnd { at: f64 },
    /// One second of a drop ended. A second with a satisfied path counts for the stall budget.
    Second { at: f64, path_satisfied: bool },
    /// The timer of the app fired, or the app runs again after a suspension.
    Time { at: f64 },
}
impl From<LimitsEvent> for api::LimitsEvent {
    fn from(value: LimitsEvent) -> Self {
        match value {
            LimitsEvent::Pause { at } => Self::Pause { at },
            LimitsEvent::Play { at } => Self::Play { at },
            LimitsEvent::Stop { at } => Self::Stop { at },
            LimitsEvent::Seek { at } => Self::Seek { at },
            LimitsEvent::SourceChange { at } => Self::SourceChange { at },
            LimitsEvent::DropStart { at } => Self::DropStart { at },
            LimitsEvent::DropEnd { at } => Self::DropEnd { at },
            LimitsEvent::Second { at, path_satisfied } => Self::Second { at, path_satisfied },
            LimitsEvent::Time { at } => Self::Time { at },
        }
    }
}
/// The app uses this `LimitsAction` value
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum LimitsAction {
    /// The app starts the chime of the drop, if the chime setting is on.
    StartChime,
    /// The app stops the chime of the drop.
    StopChime,
    /// The app releases the player as at Stop, keeps the position and sets `Released`.
    ReleaseAtPauseLimit,
    /// The app stops, keeps the position and sets `PlaybackState::FailedAtDropLimit`.
    StopAtDropLimit,
    /// The app fails the stream and sets `PlaybackState::FailedAtStallBudget`.
    FailAtStallBudget,
}
impl From<api::LimitsAction> for LimitsAction {
    fn from(value: api::LimitsAction) -> Self {
        match value {
            api::LimitsAction::StartChime => Self::StartChime,
            api::LimitsAction::StopChime => Self::StopChime,
            api::LimitsAction::ReleaseAtPauseLimit => Self::ReleaseAtPauseLimit,
            api::LimitsAction::StopAtDropLimit => Self::StopAtDropLimit,
            api::LimitsAction::FailAtStallBudget => Self::FailAtStallBudget,
        }
    }
}
/// The app uses this `LimitsPhase` value
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum LimitsPhase {
    /// No limit runs.
    None,
    /// The pause limit runs.
    Paused,
    /// The pause limit ended.
    Released,
    /// A drop runs.
    Drop,
    /// A drop limit or the stall budget ended.
    Failed,
}
impl From<api::LimitsPhase> for LimitsPhase {
    fn from(value: api::LimitsPhase) -> Self {
        match value {
            api::LimitsPhase::None => Self::None,
            api::LimitsPhase::Paused => Self::Paused,
            api::LimitsPhase::Released => Self::Released,
            api::LimitsPhase::Drop => Self::Drop,
            api::LimitsPhase::Failed => Self::Failed,
        }
    }
}
/// The app uses this `LimitsView` value
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct LimitsView {
    /// The app receives the limit that runs.
    pub phase: LimitsPhase,
    /// The app runs a timer to this time, if present, and then sends `Time`.
    pub next_deadline: Option<f64>,
    /// The app receives the action at the next deadline, if present.
    pub deadline_action: Option<LimitsAction>,
    /// The app receives the seconds that the stall budget counted in this drop.
    pub counted_seconds: u32,
    /// The app plays the chime of a drop only when this value is true.
    pub chime_allowed: bool,
}
impl From<api::LimitsView> for LimitsView {
    fn from(value: api::LimitsView) -> Self {
        Self {
            phase: value.phase.into(),
            next_deadline: value.next_deadline,
            deadline_action: value.deadline_action.map(Into::into),
            counted_seconds: value.counted_seconds,
            chime_allowed: value.chime_allowed,
        }
    }
}
/// The app updates this `PlaybackLimits` object and runs the timer to its next deadline
#[derive(Debug, Default, uniffi::Object)]
pub struct PlaybackLimits {
    model: Mutex<api::PlaybackLimits>,
}
#[uniffi::export]
impl PlaybackLimits {
    /// Makes a model with no limit that runs
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Applies the event that the app supplies and gives the actions in deadline order
    pub fn update(&self, event: LimitsEvent) -> Vec<LimitsAction> {
        crate::lock(&self.model)
            .update(event.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }
    /// Gives the complete view for the app
    #[must_use]
    pub fn view(&self) -> LimitsView {
        crate::lock(&self.model).view().into()
    }
}

/// The item that plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SelectionItem {
    Track,
    LiveItem,
    TypedStation,
    FeedStation,
}

impl From<SelectionItem> for api::SelectionItem {
    fn from(item: SelectionItem) -> Self {
        match item {
            SelectionItem::Track => Self::Track,
            SelectionItem::LiveItem => Self::LiveItem,
            SelectionItem::TypedStation => Self::TypedStation,
            SelectionItem::FeedStation => Self::FeedStation,
        }
    }
}

/// The group of a source entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SourceGroup {
    Format,
    Version,
}

impl From<SourceGroup> for api::SourceGroup {
    fn from(group: SourceGroup) -> Self {
        match group {
            SourceGroup::Format => Self::Format,
            SourceGroup::Version => Self::Version,
        }
    }
}

impl From<api::SourceGroup> for SourceGroup {
    fn from(group: api::SourceGroup) -> Self {
        match group {
            api::SourceGroup::Format => Self::Format,
            api::SourceGroup::Version => Self::Version,
        }
    }
}

/// A source entry in the player menu.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SourceEntry {
    pub group: SourceGroup,
    pub kind: crate::feed::MediaKind,
    pub label: String,
    pub is_current: bool,
    pub candidate: crate::feed::MediaCandidate,
}

/// The binding of the quality state for one play
#[derive(Debug, uniffi::Object)]
pub struct Quality {
    inner: Mutex<api::Quality>,
}

/// Starts the quality state for a station or live item
#[uniffi::export]
#[must_use]
pub fn new_quality(
    item: SelectionItem,
    stored_bandwidth: Option<i64>,
    usual_maximum: Option<i64>,
) -> Option<Arc<Quality>> {
    api::Quality::new(item.into(), stored_bandwidth, usual_maximum).map(|quality| {
        Arc::new(Quality {
            inner: Mutex::new(quality),
        })
    })
}

#[uniffi::export]
impl Quality {
    /// Gives the playback for the current source
    pub fn playback(&self, master_url: &str, variants: Vec<HlsVariant>) -> Option<HlsPlayback> {
        let variants: Vec<_> = variants.into_iter().map(Into::into).collect();
        crate::lock(&self.inner)
            .playback(master_url, &variants)
            .map(Into::into)
    }

    /// Selects a variant or restores the usual quality
    pub fn select(&self, variant: Option<HlsVariant>) {
        crate::lock(&self.inner).select(variant.map(Into::into));
    }

    /// Gives whether to try usual quality on the same source
    pub fn failed(&self) -> bool {
        crate::lock(&self.inner).failed()
    }

    /// Applies a format selection by the listener
    pub fn source_changed(&self) {
        crate::lock(&self.inner).source_changed();
    }
}

/// The quality state and variants for the source menu
#[derive(Clone, Debug, uniffi::Record)]
pub struct QualityMenu {
    pub state: Arc<Quality>,
    pub variants: Vec<HlsVariant>,
}

/// A quality entry in the player menu
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct QualityEntry {
    pub label: String,
    pub is_current: bool,
    pub variant: Option<HlsVariant>,
}

/// The source menu and source line of the player.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SourceSelection {
    pub entries: Vec<SourceEntry>,
    pub shows_control: bool,
    pub current_label: Option<String>,
    pub formats_title: String,
    pub versions_title: String,
    pub quality_title: String,
    pub quality_entries: Vec<QualityEntry>,
}

/// The start and kept positions for a selected source.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct SelectionStart {
    /// The source starts at this position. `None` means the live position.
    pub start: Option<f64>,
    /// The app keeps this position for the next source selection.
    pub kept_position: Option<f64>,
}

/// Gives the source menu for a track or a live item.
#[uniffi::export(default(quality = None))]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn source_selection(
    item: SelectionItem,
    candidates: Vec<crate::feed::MediaCandidate>,
    versions: Vec<crate::feed::MediaCandidate>,
    playable_types: Option<Vec<String>>,
    current_url: Option<String>,
    language: String,
    quality: Option<QualityMenu>,
) -> SourceSelection {
    let candidates: Vec<_> = candidates.into_iter().map(Into::into).collect();
    let versions: Vec<_> = versions.into_iter().map(Into::into).collect();
    let playable = playable_types.map_or(
        musicindex_feed::PlayableTypes::Any,
        musicindex_feed::PlayableTypes::Only,
    );
    let quality = quality.map(|menu| {
        let variants: Vec<_> = menu.variants.into_iter().map(Into::into).collect();
        (menu.state, variants)
    });
    let quality = quality
        .as_ref()
        .map(|(state, variants)| (crate::lock(&state.inner), variants.as_slice()));
    let selection = api::source_selection(
        item.into(),
        &candidates,
        &versions,
        &playable,
        current_url.as_deref(),
        Language::from_tag(&language),
        quality
            .as_ref()
            .map(|(state, variants)| (&**state, *variants)),
    );
    SourceSelection {
        entries: selection
            .entries
            .into_iter()
            .map(|entry| SourceEntry {
                group: entry.group.into(),
                kind: entry.kind.into(),
                label: entry.label,
                is_current: entry.is_current,
                candidate: entry.candidate.into(),
            })
            .collect(),
        shows_control: selection.shows_control,
        current_label: selection.current_label,
        formats_title: selection.formats_title,
        versions_title: selection.versions_title,
        quality_title: selection.quality_title,
        quality_entries: selection
            .quality_entries
            .into_iter()
            .map(|entry| QualityEntry {
                label: entry.label,
                is_current: entry.is_current,
                variant: entry.variant.map(Into::into),
            })
            .collect(),
    }
}

/// Gives the start and kept positions for the selected source.
/// `position` is the play position of the source that plays.
/// `kept_position` is the value from the last selection. It is `None` when no version plays.
///
/// A track format starts at the kept position or at `position`. It clears the kept position.
/// A track version starts at zero. It keeps the track position.
/// A live item or typed station gives no start or kept position.
#[uniffi::export]
#[must_use]
pub fn selection_start(
    item: SelectionItem,
    group: SourceGroup,
    position: f64,
    kept_position: Option<f64>,
) -> SelectionStart {
    let value = api::selection_start(item.into(), group.into(), position, kept_position);
    SelectionStart {
        start: value.start,
        kept_position: value.kept_position,
    }
}

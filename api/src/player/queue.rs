//! The playback queue (Rainbrook ADRs 0034 and 0035, and musicindex ADR 0170).

use super::{PlaybackState, QueueEndAction};
use crate::phone_list::queue_list_menu;
use crate::shuffle::{ShuffleKey, shuffle_after};
use crate::{FeedPageItem, ListMenu, MediumGroup, RowTarget, UpNextPlace};
use musicindex_feed::MediaCandidate;
use musicindex_language::Language;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeSet;

mod select;

pub use select::{QueueBatchAction, QueueBatchItem, QueueRow, QueueSelectedRow, QueueSelection};

/// The cause of an unavailable queue tool result
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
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

/// The result of the History tool
#[derive(Clone, Debug, PartialEq)]
pub enum QueueHistory {
    /// The history rows, newest first.
    Available { rows: Vec<QueueRow> },
    /// The cause of an unavailable History result.
    NotAvailable { reason: QueueToolReason },
}

/// An item that the app can play
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", rename_all = "camelCase")]
pub struct QueueItem {
    /// The item has the explicit mark.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_explicit: bool,
    /// The group of the feed.
    #[serde(default, skip_serializing_if = "MediumGroup::is_music")]
    pub group: MediumGroup,
    /// The app supplies a new identity for each Up Next copy.
    pub id: String,
    /// The app uses this feed GUID to find the feed.
    pub feed_guid: String,
    /// The app uses this track GUID to find the track.
    pub track_guid: String,
    /// The app shows this title.
    pub title: String,
    /// The app shows this artist when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artist: Option<String>,
    /// The app loads this image when present.
    #[serde(rename = "imageURL", skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    /// The first source URL for older app versions.
    #[serde(rename = "audioURL")]
    pub audio_url: String,
    /// The media candidates in trial sequence.
    #[serde(default)]
    pub candidates: Vec<MediaCandidate>,
    /// The versions in feed sequence.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub versions: Vec<MediaCandidate>,
    /// The app uses this duration when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_seconds: Option<f64>,
}

impl Serialize for QueueItem {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, serializer)
    }
}

impl<'de> Deserialize<'de> for QueueItem {
    fn deserialize<R: Deserializer<'de>>(deserializer: R) -> Result<Self, R::Error> {
        let mut item = Self::deserialize(deserializer)?;
        if item.candidates.is_empty() {
            item.candidates
                .extend(MediaCandidate::from_url(&item.audio_url));
        }
        Ok(item)
    }
}

/// Gives a queue item with the identity that the app supplies
#[must_use]
#[expect(
    clippy::cast_precision_loss,
    reason = "The queue duration uses the Swift Double representation"
)]
pub fn queue_item(item: &FeedPageItem, id: String) -> QueueItem {
    QueueItem {
        is_explicit: item.is_explicit,
        group: item.group,
        id,
        feed_guid: item.feed_guid.clone(),
        track_guid: item.track_guid.clone(),
        title: item.title.clone(),
        artist: item.artist.clone(),
        image_url: item.image_url.clone(),
        audio_url: item.audio_url.clone(),
        candidates: item.candidates.clone(),
        versions: item.versions.clone(),
        duration_seconds: item.duration_secs.map(|v| v as f64),
    }
}

/// An item that the app keeps for undo
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IndexedQueueItem {
    /// The app restores the item at this original index.
    pub index: u32,
    /// The app keeps the complete removed item.
    pub item: QueueItem,
}

/// The app uses this origin to identify the current queue part
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum QueueOrigin {
    /// The app plays an item from the context.
    Context,
    /// The app plays an item from Up Next.
    UpNext,
    /// The app plays an item from History.
    History,
}

/// A section of the queue view
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueueSection {
    /// The items in Up Next.
    UpNext,
    /// The full context.
    Context,
    /// The items in History, newest first.
    History,
}

/// The page where the queue context started
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum QueuePage {
    /// A page that a `RowTarget` opens.
    Target { target: RowTarget },
    /// A page that only the app knows, for example a personal playlist, a private release or a Library list.
    /// The app writes and reads `value`. The crate only keeps it.
    App { value: String },
}

fn read_context_page<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<QueuePage>, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    // Serde also reads an array as a tagged enum, and that is not a stored page.
    Ok(value
        .is_object()
        .then(|| serde_json::from_value(value).ok())
        .flatten())
}

/// An operation that the app sends to the queue
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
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
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        clear_up_next: bool,
        /// The page that supplied the context.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        page: Option<QueuePage>,
    },
    /// The app puts these items first in Up Next.
    PlayNext {
        /// The app supplies items in playback order.
        items: Vec<QueueItem>,
        /// Give a `PlaybackState` for a tap or menu selection on the Play button of a page.
        /// Give `None` for all other actions.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        start_if_idle: Option<PlaybackState>,
    },
    /// The app puts these items last in Up Next.
    AddToQueue {
        /// The app supplies items in playback order.
        items: Vec<QueueItem>,
        /// Give a `PlaybackState` for a tap or menu selection on the Play button of a page.
        /// Give `None` for all other actions.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        start_if_idle: Option<PlaybackState>,
    },
    /// Shuffles the items in Up Next one time
    ///
    /// Give a new random seed for each tap.
    ShuffleUpNext {
        /// The app supplies this seed.
        seed: u64,
    },
    /// Takes back the added rows that stay in Up Next.
    RemoveAdded { ids: Vec<String> },
    /// The app moves selected Up Next items.
    MoveUpNext {
        /// The app supplies the original indices.
        from: Vec<u32>,
        /// The app supplies the destination before removal.
        to: u32,
    },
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
        /// The app selects this operation.
        action: QueueBatchAction,
        /// The app supplies the identity and `LibraryItemState` of each row.
        rows: Vec<QueueSelectedRow>,
        /// The app supplies a new identity prefix for the copies.
        copy_id: String,
    },
}

/// The operation that the app performs after a queue event
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum QueueResult {
    /// The app shows the reason that the track cannot play.
    NotPlayable { reason: crate::PlayBlock },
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
        /// The copies start or end Up Next.
        place: UpNextPlace,
        /// The app shows this track count.
        tracks: u32,
        /// The identities of the copies, in copy sequence.
        ids: Vec<String>,
    },
    /// The app runs a batch operation on these items.
    RunBatch {
        /// The app runs this operation.
        action: QueueBatchAction,
        /// The app receives items in the sequence of the screen.
        items: Vec<QueueItem>,
    },
}

/// The complete queue state that the app shows
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QueueView {
    /// The reason that the current item cannot play.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_block: Option<crate::PlayBlock>,
    /// The app shows these context items in order.
    pub context: Vec<QueueItem>,
    /// The app shows this context title when present.
    pub context_title: Option<String>,
    /// The page that supplied the context.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_page: Option<QueuePage>,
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
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct HistoryEntry {
    #[serde(skip)]
    serial: u64,
    item: QueueItem,
    origin: QueueOrigin,
    #[serde(skip_serializing_if = "Option::is_none")]
    context_position: Option<u32>,
    #[serde(rename = "contextID")]
    context_id: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum QueueEnd {
    Cued,
    Finished,
}

/// A stored queue error that the app can report
#[derive(Debug)]
pub struct QueueReadError(serde_json::Error);
impl std::fmt::Display for QueueReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for QueueReadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// The queue model that the app updates without audio or file operations
///
/// # Examples
/// ```
/// use musicindex_api::player::PlaybackQueue;
/// assert!(PlaybackQueue::new().view().current.is_none());
/// ```
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", rename_all = "camelCase")]
pub struct PlaybackQueue {
    #[serde(skip)]
    show_explicit: bool,
    context: Vec<QueueItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    context_title: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "read_context_page"
    )]
    context_page: Option<QueuePage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    context_position: Option<u32>,
    #[serde(rename = "contextID")]
    context_id: i64,
    up_next: Vec<QueueItem>,
    history_entries: Vec<HistoryEntry>,
    #[serde(skip)]
    next_history_serial: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    current: Option<QueueItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    current_origin: Option<QueueOrigin>,
    resume_seconds: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    queue_end: Option<QueueEnd>,
}

impl Serialize for PlaybackQueue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, serializer)
    }
}

impl<'de> Deserialize<'de> for PlaybackQueue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut queue = Self::deserialize(deserializer)?;
        for (serial, entry) in (0..).zip(queue.history_entries.iter_mut().rev()) {
            entry.serial = serial;
            queue.next_history_serial = serial + 1;
        }
        Ok(queue)
    }
}

impl PlaybackQueue {
    /// Makes an empty queue for the app
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Reads the bytes that the app loaded from its queue file
    ///
    /// # Errors
    /// Gives an error for invalid JSON, missing required keys or incorrect value types.
    pub fn read(bytes: &[u8]) -> Result<Self, QueueReadError> {
        let mut queue: Self = serde_json::from_slice(bytes).map_err(QueueReadError)?;
        // A file from an earlier version can keep the position at the end of the last item. That item then cannot
        // play, so the read starts it at 0:00 when the item gives its duration.
        if let Some(duration) = queue.current.as_ref().and_then(|v| v.duration_seconds)
            && queue.resume_seconds >= duration
        {
            queue.resume_seconds = 0.0;
        }
        Ok(queue)
    }
    /// Gives the JSON bytes that the app writes to its queue file
    #[must_use]
    pub fn to_json(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_default()
    }
    pub(crate) fn shows_explicit(&self) -> bool {
        self.show_explicit
    }

    fn block(&self, item: &QueueItem) -> Option<crate::PlayBlock> {
        crate::play_block(item.is_explicit, self.show_explicit)
    }

    /// Borrows the current item for More from… (Rainbrook ADR 0034)
    pub(crate) fn current_item(&self) -> Option<&QueueItem> {
        self.current.as_ref()
    }
    /// Checks if the context has two or more tracks of one album (Rainbrook ADR 0034)
    pub(crate) fn context_is_album(&self, feed_guid: &str) -> bool {
        self.context.len() > 1 && self.context.iter().all(|item| item.feed_guid == feed_guid)
    }
    /// Borrows the current item and all items in Up Next and the context
    pub(crate) fn queued_items(&self) -> impl Iterator<Item = &QueueItem> {
        self.current
            .iter()
            .chain(&self.up_next)
            .chain(&self.context)
    }
    /// Gives unique feed GUIDs from the current item, Up Next, then the context
    #[must_use]
    pub fn feed_guids(&self) -> Vec<String> {
        let mut seen = BTreeSet::new();
        self.queued_items()
            .map(|item| &item.feed_guid)
            .filter(|guid| seen.insert(guid.as_str()))
            .cloned()
            .collect()
    }
    /// Gives the complete queue view for the app
    #[must_use]
    pub fn view(&self) -> QueueView {
        QueueView {
            current_block: self.current.as_ref().and_then(|item| self.block(item)),
            context: self.context.clone(),
            context_title: self.context_title.clone(),
            context_page: self.context_page.clone(),
            context_position: self.context_position,
            up_next: self.up_next.clone(),
            history: self
                .history_entries
                .iter()
                .map(|v| v.item.clone())
                .collect(),
            current: self.current.clone(),
            current_origin: self.current_origin,
            resume_seconds: self.resume_seconds,
        }
    }
    /// Gives the Queue menu when Select mode is off
    #[must_use]
    pub fn list_menu(&self, selecting: bool, language: Language) -> Option<ListMenu> {
        if selecting {
            return None;
        }
        let rows = self.rows();
        let clear = rows.iter().any(|row| row.section == QueueSection::UpNext);
        let select = clear || rows.iter().any(|row| row.section == QueueSection::Context);
        queue_list_menu(self.can_shuffle_up_next(), clear, select, language)
    }

    fn can_shuffle_up_next(&self) -> bool {
        self.up_next.len() >= 2
    }
    /// Applies an app event and gives the next app operation
    pub fn update(&mut self, event: QueueEvent) -> QueueResult {
        match event {
            QueueEvent::ExplicitItems { show, playing } => {
                return self.explicit_items(show, playing);
            }
            QueueEvent::StartContext {
                items,
                index,
                title,
                clear_up_next,
                page,
            } => return self.start_context(items, index, title, clear_up_next, page),
            QueueEvent::PlayNext {
                items,
                start_if_idle,
            } => {
                return self.queue_items(items, UpNextPlace::Next, start_if_idle.as_ref());
            }
            QueueEvent::AddToQueue {
                items,
                start_if_idle,
            } => {
                return self.queue_items(items, UpNextPlace::End, start_if_idle.as_ref());
            }
            QueueEvent::ShuffleUpNext { seed } => self.shuffle_up_next(seed),
            QueueEvent::RemoveAdded { ids } => {
                let ids: BTreeSet<_> = ids.into_iter().collect();
                self.up_next.retain(|item| !ids.contains(&item.id));
            }
            QueueEvent::MoveUpNext { from, to } => {
                let from: BTreeSet<_> = from.into_iter().collect();
                let selected: Vec<_> = self
                    .up_next
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| from.contains(&u32::try_from(*i).unwrap_or(u32::MAX)))
                    .map(|(_, v)| v.clone())
                    .collect();
                if selected.is_empty() {
                    return QueueResult::None;
                }
                let before = from.iter().filter(|i| **i < to).count();
                self.remove(&from);
                let at = (to as usize).saturating_sub(before).min(self.up_next.len());
                self.up_next.splice(at..at, selected);
            }
            QueueEvent::RemoveUpNext { at } => {
                return QueueResult::Removed {
                    items: self.remove(&at.into_iter().collect()),
                };
            }
            QueueEvent::ClearUpNext => {
                return QueueResult::Removed {
                    items: self.clear_up_next(),
                };
            }
            QueueEvent::RestoreUpNext { mut items } => {
                items.sort_by_key(|v| v.index);
                for entry in items {
                    if self.current.as_ref().is_some_and(|v| v.id == entry.item.id)
                        || self.up_next.iter().any(|v| v.id == entry.item.id)
                    {
                        continue;
                    }
                    self.up_next
                        .insert((entry.index as usize).min(self.up_next.len()), entry.item);
                }
            }
            QueueEvent::SetResumeSeconds { seconds } => self.set_resume_seconds(seconds),
            QueueEvent::PlayRow { section, index } => return self.play_row(section, index),
            QueueEvent::Batch {
                action,
                rows,
                copy_id,
            } => {
                return self.batch(action, &rows, &copy_id);
            }
            QueueEvent::Previous { position_seconds } => {
                return self.previous(position_seconds);
            }
            QueueEvent::Next {
                end_action,
                has_station,
            } => {
                return self.next(end_action, has_station);
            }
        }
        QueueResult::None
    }
    fn start_context(
        &mut self,
        mut items: Vec<QueueItem>,
        mut index: u32,
        title: Option<String>,
        clear_up_next: bool,
        page: Option<QueuePage>,
    ) -> QueueResult {
        if let Some(reason) = items.iter().find_map(|item| self.block(item)) {
            let before = items
                .iter()
                .take(index as usize)
                .filter(|item| self.block(item).is_none())
                .count();
            items.retain(|item| self.block(item).is_none());
            if before >= items.len() {
                return QueueResult::NotPlayable { reason };
            }
            index = u32::try_from(before).unwrap_or(index);
        }
        self.record_current();
        self.context = items;
        self.context_title = title;
        self.context_page = page;
        self.context_id = self.context_id.wrapping_add(1);
        self.current = self.context.get(index as usize).cloned();
        self.context_position = self.current.as_ref().map(|_| index);
        self.current_origin = self.current.as_ref().map(|_| QueueOrigin::Context);
        self.resume_seconds = 0.0;
        self.queue_end = None;
        if clear_up_next && !self.up_next.is_empty() {
            return QueueResult::Removed {
                items: self.clear_up_next(),
            };
        }
        QueueResult::None
    }

    fn explicit_items(&mut self, show: bool, playing: bool) -> QueueResult {
        self.show_explicit = show;
        if self
            .current
            .as_ref()
            .is_none_or(|item| self.block(item).is_none())
        {
            return QueueResult::None;
        }
        if let Some(QueueResult::Play { item }) = self.play_next_item() {
            if playing {
                return QueueResult::Play { item };
            }
            return QueueResult::Cue { item };
        }
        self.queue_end = Some(QueueEnd::Finished);
        QueueResult::EndOfQueue
    }

    fn queue_items(
        &mut self,
        mut items: Vec<QueueItem>,
        place: UpNextPlace,
        start_if_idle: Option<&PlaybackState>,
    ) -> QueueResult {
        if items.is_empty() {
            return QueueResult::None;
        }
        if let Some(reason) = items.iter().find_map(|item| self.block(item)) {
            items.retain(|item| self.block(item).is_none());
            if items.is_empty() {
                return QueueResult::NotPlayable { reason };
            }
        }
        match place {
            UpNextPlace::Next => {
                self.up_next.splice(..0, items);
            }
            UpNextPlace::End => self.up_next.extend(items),
        }
        if start_if_idle.is_some_and(|state| !state.can_stop())
            && (self.current.is_none() || self.queue_end.is_some())
            && let Some(index) = self.first_playable_up_next()
        {
            return self.play_row(QueueSection::UpNext, index);
        }
        QueueResult::None
    }
    fn shuffle_up_next(&mut self, seed: u64) {
        if !self.can_shuffle_up_next() {
            return;
        }
        let key = |item: &QueueItem| ShuffleKey {
            artist: item.artist.clone(),
            release: item.feed_guid.clone(),
        };
        let previous = self.current.as_ref().map(key);
        let keys: Vec<_> = self.up_next.iter().map(key).collect();
        let order = shuffle_after(&keys, seed, previous.as_ref());
        let mut destinations = vec![0; order.len()];
        for (new, old) in order.into_iter().enumerate() {
            destinations[old as usize] = new;
        }
        for index in 0..destinations.len() {
            while destinations[index] != index {
                let destination = destinations[index];
                self.up_next.swap(index, destination);
                destinations.swap(index, destination);
            }
        }
    }
    fn play_row(&mut self, section: QueueSection, index: u32) -> QueueResult {
        let row = index as usize;
        let (item, origin) = match section {
            QueueSection::Context => (self.context.get(row), QueueOrigin::Context),
            QueueSection::UpNext => (self.up_next.get(row), QueueOrigin::UpNext),
            QueueSection::History => (
                self.history_entries.get(row).map(|entry| &entry.item),
                QueueOrigin::History,
            ),
        };
        let Some(item) = item else {
            return QueueResult::None;
        };
        if let Some(reason) = self.block(item) {
            return QueueResult::NotPlayable { reason };
        }
        if section == QueueSection::Context
            && self.current_origin == Some(QueueOrigin::Context)
            && self.context_position == Some(index)
        {
            return QueueResult::None;
        }
        let item = if section == QueueSection::UpNext {
            self.up_next.remove(row)
        } else {
            item.clone()
        };
        self.set_current(item.clone(), origin, index);
        QueueResult::Play { item }
    }
    fn set_current(&mut self, item: QueueItem, origin: QueueOrigin, index: u32) {
        self.record_current();
        if origin == QueueOrigin::Context {
            self.context_position = Some(index);
        }
        self.current = Some(item);
        self.current_origin = Some(origin);
        self.resume_seconds = 0.0;
        self.queue_end = None;
    }
    fn previous(&mut self, position_seconds: f64) -> QueueResult {
        let Some(current) = &self.current else {
            return QueueResult::None;
        };
        let current_block = self.block(current);
        if current_block.is_none()
            && (position_seconds.is_nan() || position_seconds > super::RESTART_THRESHOLD_SECONDS)
        {
            return QueueResult::Restart;
        }
        let Some(index) = self
            .history_entries
            .iter()
            .position(|entry| self.block(&entry.item).is_none())
        else {
            return current_block.map_or(QueueResult::Restart, |reason| QueueResult::NotPlayable {
                reason,
            });
        };
        let entry = self.history_entries.remove(index);
        if self.current_origin == Some(QueueOrigin::UpNext)
            && let Some(current) = self.current.take()
        {
            self.up_next.insert(0, current);
        }
        self.current = Some(entry.item.clone());
        if entry.context_id == self.context_id {
            self.current_origin = Some(entry.origin);
            self.context_position = entry.context_position;
        } else if entry.origin == QueueOrigin::UpNext {
            self.current_origin = Some(QueueOrigin::UpNext);
        } else {
            // Only an Up Next item can go back to Up Next (musicindex ADR 0170 R-QUEUEROW-1 item 8).
            self.current_origin = Some(QueueOrigin::History);
        }
        self.resume_seconds = 0.0;
        self.queue_end = None;
        QueueResult::Play { item: entry.item }
    }
    fn next(&mut self, end_action: QueueEndAction, has_station: bool) -> QueueResult {
        if self.current.is_none() {
            return QueueResult::None;
        }
        if let Some(result) = self.play_next_item() {
            return result;
        }
        if end_action == QueueEndAction::PlayStation && has_station {
            self.queue_end = Some(QueueEnd::Finished);
            return QueueResult::PlayStation;
        }
        let Some(index) = self.first_playable_context(0) else {
            self.queue_end = Some(QueueEnd::Finished);
            return QueueResult::EndOfQueue;
        };
        let item = self.context[index as usize].clone();
        self.set_current(item.clone(), QueueOrigin::Context, index);
        if end_action == QueueEndAction::RepeatContext {
            self.queue_end = None;
            QueueResult::Play { item }
        } else {
            self.queue_end = Some(QueueEnd::Cued);
            QueueResult::Cue { item }
        }
    }
    fn first_playable_up_next(&self) -> Option<u32> {
        let index = self
            .up_next
            .iter()
            .position(|item| self.block(item).is_none())?;
        u32::try_from(index).ok()
    }
    fn first_playable_context(&self, start: u32) -> Option<u32> {
        let index = self
            .context
            .iter()
            .enumerate()
            .skip(start as usize)
            .find(|(_, item)| self.block(item).is_none())?
            .0;
        u32::try_from(index).ok()
    }
    fn play_next_item(&mut self) -> Option<QueueResult> {
        if let Some(index) = self.first_playable_up_next() {
            return Some(self.play_row(QueueSection::UpNext, index));
        }
        let start = self.context_position?.checked_add(1)?;
        let index = self.first_playable_context(start)?;
        Some(self.play_row(QueueSection::Context, index))
    }
    fn set_resume_seconds(&mut self, seconds: f64) {
        self.resume_seconds = seconds;
        if self.queue_end == Some(QueueEnd::Cued) && seconds > 0.0 {
            self.queue_end = None;
        }
    }
    fn record_current(&mut self) {
        if let (Some(item), Some(origin)) = (&self.current, self.current_origin) {
            self.history_entries.insert(
                0,
                HistoryEntry {
                    serial: self.next_history_serial,
                    item: item.clone(),
                    origin,
                    context_position: self.context_position,
                    context_id: self.context_id,
                },
            );
            self.next_history_serial = self
                .next_history_serial
                .checked_add(1)
                .expect("History serial limit");
            self.history_entries.truncate(50);
        }
    }
    fn clear_up_next(&mut self) -> Vec<IndexedQueueItem> {
        std::mem::take(&mut self.up_next)
            .into_iter()
            .enumerate()
            .filter_map(|(i, item)| {
                u32::try_from(i)
                    .ok()
                    .map(|index| IndexedQueueItem { index, item })
            })
            .collect()
    }
    fn remove(&mut self, at: &BTreeSet<u32>) -> Vec<IndexedQueueItem> {
        let mut removed = Vec::new();
        self.up_next = std::mem::take(&mut self.up_next)
            .into_iter()
            .enumerate()
            .filter_map(|(i, item)| {
                if let Ok(index) = u32::try_from(i)
                    && at.contains(&index)
                {
                    removed.push(IndexedQueueItem { index, item });
                    return None;
                }
                Some(item)
            })
            .collect();
        removed
    }
}

/// The last source that the listener started (Rainbrook ADR 0034 §Persistence)
///
/// The app keeps it in `last-source.json`, next to `queue.json`, so the bytes of
/// the queue file do not change. A missing or bad file gives [`LastSource::Queue`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum LastSource {
    /// The queue played last.
    #[default]
    Queue,
    /// The station with this ID played last.
    Station { id: String },
    /// The live item with this ID played last.
    LiveItem { id: String },
}

impl LastSource {
    /// Reads the stored bytes. `None`, bad bytes and an unknown kind give the queue.
    ///
    /// The read accepts the Swift form `{"station":{"id":"s1"}}` and the Android
    /// form `{"kind":"station","id":"s1"}` of the first app copies.
    #[must_use]
    pub fn read(bytes: Option<&[u8]>) -> Self {
        let Some(serde_json::Value::Object(map)) =
            bytes.and_then(|b| serde_json::from_slice::<serde_json::Value>(b).ok())
        else {
            return Self::Queue;
        };
        let id_of = |value: Option<&serde_json::Value>| {
            value.and_then(serde_json::Value::as_str).map(str::to_owned)
        };
        if let Some(kind) = map.get("kind").and_then(serde_json::Value::as_str) {
            return match kind {
                "station" => id_of(map.get("id")).map_or(Self::Queue, |id| Self::Station { id }),
                "live" => id_of(map.get("id")).map_or(Self::Queue, |id| Self::LiveItem { id }),
                _ => Self::Queue,
            };
        }
        if map.len() != 1 {
            return Self::Queue;
        }
        match map.iter().next() {
            Some((key, serde_json::Value::Object(payload))) => match key.as_str() {
                "station" => {
                    id_of(payload.get("id")).map_or(Self::Queue, |id| Self::Station { id })
                }
                "liveItem" => {
                    id_of(payload.get("id")).map_or(Self::Queue, |id| Self::LiveItem { id })
                }
                _ => Self::Queue,
            },
            _ => Self::Queue,
        }
    }

    /// Writes the Swift form of the first Rainbrook copy.
    #[must_use]
    pub fn to_json(&self) -> Vec<u8> {
        let value = match self {
            Self::Queue => serde_json::json!({ "queue": {} }),
            Self::Station { id } => serde_json::json!({ "station": { "id": id } }),
            Self::LiveItem { id } => serde_json::json!({ "liveItem": { "id": id } }),
        };
        value.to_string().into_bytes()
    }
}

/// What the player shows after a start of the app. Playback does not start by
/// itself (Rainbrook ADR 0034 §Persistence).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LaunchShown {
    /// The stored station.
    Station { id: String },
    /// The stored live item, which is live now.
    LiveItem { id: String },
    /// The current queue item.
    QueueItem,
    /// No item: the queue is empty.
    Nothing,
    /// The stored live item waits for the first read of the live rows. The app
    /// decides what it shows while it waits, and then asks again.
    WaitForLive,
}

/// Gives the start state from the stored last source (Rainbrook ADR 0034 §Persistence).
///
/// `station_ids` are the stations that the app can play. `live_now_ids` are the
/// live items that the app can play, or `None` before the first read of the live
/// rows. A station that is not in the list, or a live item that is not live now,
/// gives the queue item. An empty queue gives [`LaunchShown::Nothing`].
#[must_use]
pub fn launch_shown(
    stored: &LastSource,
    station_ids: &[String],
    live_now_ids: Option<&[String]>,
    queue_has_current: bool,
) -> LaunchShown {
    match stored {
        LastSource::Station { id } if station_ids.contains(id) => {
            return LaunchShown::Station { id: id.clone() };
        }
        LastSource::LiveItem { id } => match live_now_ids {
            None => return LaunchShown::WaitForLive,
            Some(ids) if ids.contains(id) => return LaunchShown::LiveItem { id: id.clone() },
            Some(_) => {}
        },
        _ => {}
    }
    if queue_has_current {
        LaunchShown::QueueItem
    } else {
        LaunchShown::Nothing
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn shuffle_uses_the_artist_of_the_current_item() {
        let item = |id: &str, artist: &str| -> QueueItem {
            serde_json::from_value(json!({
                "id": id, "title": id, "trackGuid": id, "feedGuid": "feed",
                "artist": artist, "audioURL": "https://example.com/track.mp3"
            }))
            .unwrap()
        };
        let mut up_next: Vec<_> = (0..20)
            .map(|id| item(&id.to_string(), "artist a"))
            .collect();
        up_next.push(item("other", "Artist B"));
        for origin in [
            QueueOrigin::Context,
            QueueOrigin::UpNext,
            QueueOrigin::History,
        ] {
            let queue = PlaybackQueue {
                context: vec![item("context", "Artist B")],
                context_position: Some(0),
                current: Some(item("current", " Artist A ")),
                current_origin: Some(origin),
                up_next: up_next.clone(),
                ..PlaybackQueue::new()
            };
            for seed in 0..128 {
                let mut queue = queue.clone();
                assert_eq!(
                    queue.update(QueueEvent::ShuffleUpNext { seed }),
                    QueueResult::None
                );
                assert_eq!(queue.up_next[0].id, "other");
            }
        }
    }
}

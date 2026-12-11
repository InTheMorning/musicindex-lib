//! The playback queue (Rainbrook ADRs 0034 and 0035).

use super::QueueEndAction;
use crate::FeedPageItem;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// An item that the app can play
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueItem {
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
    /// The app plays this audio URL.
    #[serde(rename = "audioURL")]
    pub audio_url: String,
    /// The app uses this duration when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_seconds: Option<f64>,
}

/// Gives a queue item with the identity that the app supplies
#[must_use]
#[expect(
    clippy::cast_precision_loss,
    reason = "The queue duration uses the Swift Double representation"
)]
pub fn queue_item(item: &FeedPageItem, id: String) -> QueueItem {
    QueueItem {
        id,
        feed_guid: item.feed_guid.clone(),
        track_guid: item.track_guid.clone(),
        title: item.title.clone(),
        artist: item.artist.clone(),
        image_url: item.image_url.clone(),
        audio_url: item.audio_url.clone(),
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
}

/// An operation that the app sends to the queue
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum QueueEvent {
    /// The app starts a context and keeps Up Next.
    StartContext {
        /// The app supplies the context items in order.
        items: Vec<QueueItem>,
        /// The app selects this context index.
        index: u32,
        /// The app supplies the context title when present.
        title: Option<String>,
    },
    /// The app puts these items first in Up Next.
    PlayNext {
        /// The app supplies items in playback order.
        items: Vec<QueueItem>,
    },
    /// The app puts these items last in Up Next.
    AddToQueue {
        /// The app supplies items in playback order.
        items: Vec<QueueItem>,
    },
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
}

/// The operation that the app performs after a queue event
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum QueueResult {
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
    /// The app stops playback at the end of the queue.
    EndOfQueue,
}

/// The complete queue state that the app shows
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QueueView {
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
    /// The app plays this item when present.
    pub current: Option<QueueItem>,
    /// The app identifies the current queue part with this value.
    pub current_origin: Option<QueueOrigin>,
    /// The app resumes playback at this audio position.
    pub resume_seconds: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct HistoryEntry {
    item: QueueItem,
    origin: QueueOrigin,
    #[serde(skip_serializing_if = "Option::is_none")]
    context_position: Option<u32>,
    #[serde(rename = "contextID")]
    context_id: i64,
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
#[serde(rename_all = "camelCase")]
pub struct PlaybackQueue {
    context: Vec<QueueItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    context_title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    context_position: Option<u32>,
    #[serde(rename = "contextID")]
    context_id: i64,
    up_next: Vec<QueueItem>,
    history_entries: Vec<HistoryEntry>,
    #[serde(skip_serializing_if = "Option::is_none")]
    current: Option<QueueItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    current_origin: Option<QueueOrigin>,
    resume_seconds: f64,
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
        serde_json::from_slice(bytes).map_err(QueueReadError)
    }
    /// Gives the JSON bytes that the app writes to its queue file
    #[must_use]
    pub fn to_json(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_default()
    }
    /// Gives the complete queue view for the app
    #[must_use]
    pub fn view(&self) -> QueueView {
        QueueView {
            context: self.context.clone(),
            context_title: self.context_title.clone(),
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
    /// Applies an app event and gives the next app operation
    pub fn update(&mut self, event: QueueEvent) -> QueueResult {
        match event {
            QueueEvent::StartContext {
                items,
                index,
                title,
            } => {
                self.record_current();
                self.context = items;
                self.context_title = title;
                self.context_id = self.context_id.wrapping_add(1);
                self.current = self.context.get(index as usize).cloned();
                self.context_position = self.current.as_ref().map(|_| index);
                self.current_origin = self.current.as_ref().map(|_| QueueOrigin::Context);
                self.resume_seconds = 0.0;
            }
            QueueEvent::PlayNext { items } => {
                self.up_next.splice(0..0, items);
            }
            QueueEvent::AddToQueue { items } => self.up_next.extend(items),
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
                    items: std::mem::take(&mut self.up_next)
                        .into_iter()
                        .enumerate()
                        .filter_map(|(i, item)| {
                            u32::try_from(i)
                                .ok()
                                .map(|index| IndexedQueueItem { index, item })
                        })
                        .collect(),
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
            QueueEvent::SetResumeSeconds { seconds } => self.resume_seconds = seconds,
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
    fn previous(&mut self, position_seconds: f64) -> QueueResult {
        if self.current.is_none() {
            return QueueResult::None;
        }
        if position_seconds.is_nan()
            || position_seconds > super::RESTART_THRESHOLD_SECONDS
            || self.history_entries.is_empty()
        {
            return QueueResult::Restart;
        }
        let entry = self.history_entries.remove(0);
        if self.current_origin == Some(QueueOrigin::UpNext)
            && let Some(current) = self.current.take()
        {
            self.up_next.insert(0, current);
        }
        self.current = Some(entry.item.clone());
        if entry.context_id == self.context_id {
            self.current_origin = Some(entry.origin);
            self.context_position = entry.context_position;
        } else {
            self.current_origin = Some(QueueOrigin::UpNext);
        }
        self.resume_seconds = 0.0;
        QueueResult::Play { item: entry.item }
    }
    fn next(&mut self, end_action: QueueEndAction, has_station: bool) -> QueueResult {
        if self.current.is_none() {
            return QueueResult::None;
        }
        if !self.up_next.is_empty() {
            self.record_current();
            let item = self.up_next.remove(0);
            self.current = Some(item.clone());
            self.current_origin = Some(QueueOrigin::UpNext);
            self.resume_seconds = 0.0;
            return QueueResult::Play { item };
        }
        if let Some(index) = self.context_position.and_then(|v| v.checked_add(1))
            && let Some(item) = self.context.get(index as usize).cloned()
        {
            self.record_current();
            self.context_position = Some(index);
            self.current = Some(item.clone());
            self.current_origin = Some(QueueOrigin::Context);
            self.resume_seconds = 0.0;
            return QueueResult::Play { item };
        }
        match end_action {
            QueueEndAction::PlayStation if has_station => return QueueResult::PlayStation,
            QueueEndAction::RepeatContext => {
                if let Some(item) = self.context.first().cloned() {
                    self.record_current();
                    self.context_position = Some(0);
                    self.current = Some(item.clone());
                    self.current_origin = Some(QueueOrigin::Context);
                    self.resume_seconds = 0.0;
                    return QueueResult::Play { item };
                }
            }
            QueueEndAction::Stop | QueueEndAction::PlayStation => {}
        }
        QueueResult::EndOfQueue
    }
    fn record_current(&mut self) {
        if let (Some(item), Some(origin)) = (&self.current, self.current_origin) {
            self.history_entries.insert(
                0,
                HistoryEntry {
                    item: item.clone(),
                    origin,
                    context_position: self.context_position,
                    context_id: self.context_id,
                },
            );
            self.history_entries.truncate(50);
        }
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

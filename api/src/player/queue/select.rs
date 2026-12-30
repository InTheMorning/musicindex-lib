//! Queue row identities and batch actions (musicindex ADR 0171).

use super::{
    PlaybackQueue, QueueEvent, QueueHistory, QueueItem, QueueResult, QueueSection, QueueToolReason,
};
use crate::UpNextPlace;
use crate::download::{LibraryItemState, TrackRowAction};
use musicindex_language::{Language, Message, Value};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap, HashSet};

/// A row in the queue
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QueueRow {
    /// The app keeps this identity while the row stays in its section.
    pub id: String,
    /// The section of the row.
    pub section: QueueSection,
    /// The index that the app supplies to `PlayRow`.
    pub index: u32,
    /// The item of the row.
    pub item: QueueItem,
    /// The reason that the row cannot play or download.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub play_block: Option<crate::PlayBlock>,
}

/// The identity and `LibraryItemState` of a selected row
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QueueSelectedRow {
    /// The identity from the queue row.
    pub id: String,
    /// The current `LibraryItemState` of the track.
    pub state: LibraryItemState,
}

/// An operation for the selected queue rows
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueueBatchAction {
    Remove,
    PlayNext,
    AddToQueue,
    AddToPlaylist,
    AddToLibrary,
    Download,
}

/// The label and availability of a batch operation
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueBatchItem {
    /// The app sends this operation on selection.
    pub action: QueueBatchAction,
    /// The app shows this label.
    pub label: String,
    /// The app enables the operation when this value is `true`.
    pub active: bool,
}

/// The current selection and its actions
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueSelection {
    /// The app keeps these row identities as the current selection.
    pub rows: Vec<String>,
    /// The app shows this count.
    pub count_text: String,
    /// The app shows this Remove button.
    pub remove: QueueBatchItem,
    /// The app shows these operations in menu sequence.
    pub actions: Vec<QueueBatchItem>,
    /// The app enables the Actions button when this value is `true`.
    pub actions_active: bool,
}

struct Row<'a> {
    id: String,
    section: QueueSection,
    index: u32,
    item: &'a QueueItem,
    play_block: Option<crate::PlayBlock>,
}

impl From<Row<'_>> for QueueRow {
    fn from(row: Row<'_>) -> Self {
        Self {
            id: row.id,
            section: row.section,
            index: row.index,
            item: row.item.clone(),
            play_block: row.play_block,
        }
    }
}

impl QueueBatchAction {
    fn item(self, language: Language, active: bool) -> QueueBatchItem {
        let action = match self {
            Self::Remove => TrackRowAction::RemoveFromUpNext,
            Self::PlayNext => TrackRowAction::PlayNext,
            Self::AddToQueue => TrackRowAction::AddToQueue,
            Self::AddToPlaylist => TrackRowAction::AddToPlaylist,
            Self::AddToLibrary => TrackRowAction::AddToLibrary,
            Self::Download => TrackRowAction::Download,
        };
        QueueBatchItem {
            action: self,
            label: action.item(language).label,
            active,
        }
    }

    fn accepts(self, row: &Row<'_>, state: &LibraryItemState) -> bool {
        match self {
            Self::Remove => row.section == QueueSection::UpNext,
            Self::AddToLibrary => state.can_add_to_library(),
            Self::Download => row.play_block.is_none() && state.can_download(),
            Self::PlayNext | Self::AddToQueue => row.play_block.is_none(),
            Self::AddToPlaylist => true,
        }
    }
}

impl PlaybackQueue {
    /// Gives the selectable queue rows in the sequence of the screen
    ///
    /// A selection with a duplicate Up Next identity uses the first row.
    ///
    /// # Examples
    /// ```
    /// use musicindex_api::player::PlaybackQueue;
    /// assert!(PlaybackQueue::new().rows().is_empty());
    /// ```
    #[must_use]
    pub fn rows(&self) -> Vec<QueueRow> {
        self.screen_rows().map(Into::into).collect()
    }

    /// Gives the history rows, newest first, or the cause of empty history
    ///
    /// Use this method again after each queue change.
    ///
    /// # Examples
    /// ```
    /// use musicindex_api::player::{PlaybackQueue, QueueHistory, QueueToolReason};
    /// assert_eq!(
    ///     PlaybackQueue::new().history(),
    ///     QueueHistory::NotAvailable { reason: QueueToolReason::HistoryEmpty }
    /// );
    /// ```
    #[must_use]
    pub fn history(&self) -> QueueHistory {
        let rows: Vec<_> = self
            .screen_rows()
            .filter(|row| row.section == QueueSection::History)
            .map(Into::into)
            .collect();
        if rows.is_empty() {
            QueueHistory::NotAvailable {
                reason: QueueToolReason::HistoryEmpty,
            }
        } else {
            QueueHistory::Available { rows }
        }
    }

    /// Gives the current selection and its actions in the requested language
    ///
    /// # Examples
    /// ```
    /// use musicindex_api::player::PlaybackQueue;
    /// use musicindex_language::Language;
    /// let selection = PlaybackQueue::new().selection(&[], Language::En);
    /// assert!(!selection.actions_active);
    /// ```
    #[must_use]
    pub fn selection(&self, rows: &[QueueSelectedRow], language: Language) -> QueueSelection {
        use QueueBatchAction::{
            AddToLibrary, AddToPlaylist, AddToQueue, Download, PlayNext, Remove,
        };

        let selected = self.selected_rows(rows);
        let menu_item = |action: QueueBatchAction| {
            action.item(
                language,
                selected
                    .iter()
                    .any(|(row, state)| action.accepts(row, state)),
            )
        };
        QueueSelection {
            count_text: language.text(
                Message::QueueSelectedCount,
                &[(
                    "count",
                    Value::Count(i64::try_from(selected.len()).unwrap_or(i64::MAX)),
                )],
            ),
            remove: menu_item(Remove),
            actions: [PlayNext, AddToQueue, AddToPlaylist, AddToLibrary, Download]
                .map(menu_item)
                .into(),
            actions_active: !selected.is_empty(),
            rows: selected.into_iter().map(|(row, _)| row.id).collect(),
        }
    }

    pub(super) fn batch(
        &mut self,
        action: QueueBatchAction,
        rows: &[QueueSelectedRow],
        copy_id: &str,
    ) -> QueueResult {
        use QueueBatchAction::{
            AddToLibrary, AddToPlaylist, AddToQueue, Download, PlayNext, Remove,
        };

        let selected: Vec<_> = self
            .selected_rows(rows)
            .into_iter()
            .filter_map(|(row, state)| action.accepts(&row, state).then_some(row))
            .collect();
        if selected.is_empty() {
            return QueueResult::None;
        }
        match action {
            Remove => {
                let indices: BTreeSet<_> = selected.into_iter().map(|row| row.index).collect();
                QueueResult::Removed {
                    items: self.remove(&indices),
                }
            }
            PlayNext | AddToQueue => {
                let tracks = u32::try_from(selected.len()).unwrap_or(u32::MAX);
                let items: Vec<_> = selected
                    .into_iter()
                    .enumerate()
                    .map(|(index, row)| {
                        let mut item = row.item.clone();
                        item.id = format!("{copy_id}-{}", index + 1);
                        item
                    })
                    .collect();
                let ids = items.iter().map(|item| item.id.clone()).collect();
                let (event, place) = if action == PlayNext {
                    (
                        QueueEvent::PlayNext {
                            items,
                            start_if_idle: None,
                        },
                        UpNextPlace::Next,
                    )
                } else {
                    (
                        QueueEvent::AddToQueue {
                            items,
                            start_if_idle: None,
                        },
                        UpNextPlace::End,
                    )
                };
                self.update(event);
                QueueResult::Copied { place, tracks, ids }
            }
            AddToPlaylist | AddToLibrary | Download => {
                let mut tracks = HashSet::new();
                let items = selected
                    .into_iter()
                    .map(|row| row.item)
                    .filter(|item| {
                        action == AddToPlaylist
                            || tracks.insert((&item.feed_guid, &item.track_guid))
                    })
                    .cloned()
                    .collect();
                QueueResult::RunBatch { action, items }
            }
        }
    }

    fn selected_rows<'queue, 'input>(
        &'queue self,
        rows: &'input [QueueSelectedRow],
    ) -> Vec<(Row<'queue>, &'input LibraryItemState)> {
        let mut states = HashMap::new();
        for row in rows {
            states.entry(row.id.as_str()).or_insert(&row.state);
        }
        let mut selected = Vec::new();
        for row in self.screen_rows() {
            if states.is_empty() {
                break;
            }
            if let Some(state) = states.remove(row.id.as_str()) {
                selected.push((row, state));
            }
        }
        selected
    }

    fn screen_rows(&self) -> impl Iterator<Item = Row<'_>> {
        let context_start = self
            .context_position
            .map_or(0, |index| (index as usize).saturating_add(1));
        let up_next = self.up_next.iter().enumerate().map(|(index, item)| {
            (
                format!("up_next:{}", item.id),
                QueueSection::UpNext,
                index,
                item,
            )
        });
        let context = self
            .context
            .iter()
            .enumerate()
            .skip(context_start)
            .map(|(index, item)| {
                (
                    format!("context:{}:{index}", self.context_id),
                    QueueSection::Context,
                    index,
                    item,
                )
            });
        let history = self
            .history_entries
            .iter()
            .enumerate()
            .map(|(index, entry)| {
                (
                    format!("history:{}", entry.serial),
                    QueueSection::History,
                    index,
                    &entry.item,
                )
            });
        up_next
            .chain(context)
            .chain(history)
            .filter_map(|(id, section, index, item)| {
                Some(Row {
                    id,
                    section,
                    index: u32::try_from(index).ok()?,
                    item,
                    play_block: self.block(item),
                })
            })
    }
}

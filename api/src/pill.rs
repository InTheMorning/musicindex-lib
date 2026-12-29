//! The pill texts and undo state (musicindex ADR 0174 R-NOTICE-2, R-NOTICE-4 and R-NOTICE-6).

use musicindex_language::{Language, Message, Value};
use serde::{Deserialize, Serialize};

/// The usual time of an undo pill, in milliseconds
pub const UNDO_PILL_MS: u64 = 10_000;
/// The time of a short pill, in milliseconds
pub const SHORT_PILL_MS: u64 = 3_000;

/// The type of a removed item
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RemovedItem {
    Track,
    Release,
    Artist,
    Download,
    Playlist,
    Station,
    AllDownloads,
    Heard,
}

/// The removed items that the app can put back
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Removal {
    /// The type of the removed items.
    pub item: RemovedItem,
    /// The item title, used only when the count is 1.
    pub title: String,
    /// The number of removed items.
    pub count: u32,
}

impl Removal {
    /// Gives the removal text without a period at its end
    #[must_use]
    pub fn text(&self, language: Language) -> String {
        let message = match self.item {
            RemovedItem::Track => Message::PillRemoveTrack,
            RemovedItem::Release => Message::PillRemoveRelease,
            RemovedItem::Artist => Message::PillRemoveArtist,
            RemovedItem::Download => Message::PillRemoveDownload,
            RemovedItem::Playlist => Message::PillRemovePlaylist,
            RemovedItem::Station => Message::PillRemoveStation,
            RemovedItem::AllDownloads => return String::new(),
            RemovedItem::Heard => return language.text(Message::PillHeard, &[]),
        };
        language.text(
            message,
            &[
                ("count", Value::Count(i64::from(self.count))),
                ("title", Value::Text(&self.title)),
            ],
        )
    }
}

/// The time that the accessibility settings require for an undo pill
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum UndoPillTime {
    /// 10 seconds.
    Usual,
    /// The larger value of 10 seconds and `ms`, for the accessibility settings of Android.
    AtLeast { ms: u64 },
    /// No end time, for a screen reader.
    UntilNextAction,
}

impl UndoPillTime {
    fn ends_at_ms(self, now_ms: u64) -> Option<u64> {
        let duration = match self {
            Self::Usual => UNDO_PILL_MS,
            Self::AtLeast { ms } => ms.max(UNDO_PILL_MS),
            Self::UntilNextAction => return None,
        };
        Some(now_ms.saturating_add(duration))
    }
}

/// The position of added tracks in Up Next
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UpNextPlace {
    /// **Play Next**.
    Next,
    /// **Add to Queue**.
    End,
}

impl UpNextPlace {
    /// Gives the pill text for Play Next or Add to Queue
    #[must_use]
    pub fn text(self, tracks: u32, language: Language) -> String {
        let message = match self {
            Self::Next => Message::PillUpNextPlay,
            Self::End => Message::PillUpNextAdd,
        };
        language.text(message, &[("count", Value::Count(i64::from(tracks)))])
    }
}

/// The destination of added items
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AddedTo {
    LibraryTracks,
    LibraryReleases,
    Playlist {
        title: String,
    },
    Downloads,
    UpNext {
        place: UpNextPlace,
    },
    /// An album that **Add a Random Album** added to **Queue**.
    /// The pill always shows with its undo, also for an album with one track.
    UpNextAlbum {
        title: String,
    },
}

/// The items that one action of the person added
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Addition {
    pub to: AddedTo,
    /// The number of selected items. With 1, only `UpNext` and `UpNextAlbum` show a pill.
    pub selected: u32,
    /// The number of added items. With 0, the current pill does not change. `UpNextAlbum` does not show it in its text.
    pub added: u32,
}

impl Addition {
    /// Gives the addition text without a period at its end
    #[must_use]
    pub fn text(&self, language: Language) -> String {
        let count = ("count", Value::Count(i64::from(self.added)));
        let message = match &self.to {
            AddedTo::LibraryTracks => Message::PillAddTracks,
            AddedTo::LibraryReleases => Message::PillAddReleases,
            AddedTo::Downloads => Message::PillAddDownloads,
            AddedTo::Playlist { title } => {
                return language.text(
                    Message::PillAddPlaylist,
                    &[count, ("title", Value::Text(title))],
                );
            }
            AddedTo::UpNext { place } => return place.text(self.added, language),
            AddedTo::UpNextAlbum { title } => {
                return language.text(Message::PillAddAlbum, &[("title", Value::Text(title))]);
            }
        };
        language.text(message, &[count])
    }
}

/// An app event with times from one app clock, in milliseconds
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PillEvent {
    /// A removal. The app gives a different `undo` number to each removal.
    Removed {
        undo: u64,
        removal: Removal,
        time: UndoPillTime,
        now_ms: u64,
    },
    /// An addition. The app gives each addition and removal a different undo number.
    Added {
        undo: u64,
        addition: Addition,
        time: UndoPillTime,
        now_ms: u64,
    },
    /// The app sends it at `ends_at_ms` of the pill.
    Clock { now_ms: u64 },
    /// Closes a pill that has no end time.
    Action,
    /// **Undo** in the pill or from the system.
    Undo { undo: u64, now_ms: u64 },
    /// The app goes to the background. The undo ends.
    Background,
}

/// The app operation that ends a pending undo
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum UndoEnd {
    /// The app reverses the action with this undo number.
    PutBack { undo: u64 },
    /// The app deletes the data and the files of a removed download.
    Discard { undo: u64 },
    /// The added items stay. The app deletes no file.
    KeepAddition { undo: u64 },
}

/// A pill that the app shows and announces one time for its number
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pill {
    /// The pill number, kept when a covered pill comes back.
    pub number: u64,
    /// The result text without a period at its end.
    pub text: String,
    /// The undo number of the pill on the screen, if it has one.
    pub undo: Option<u64>,
    /// The text on the undo button, if the pill has one.
    pub undo_word: Option<String>,
    /// The end time, or `None` until the next action.
    pub ends_at_ms: Option<u64>,
}

/// The pill on the screen and the pending undo, also after the pill leaves
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PillView {
    /// The pill on the screen, if one exists.
    pub pill: Option<Pill>,
    /// System undo uses the addition undo while its pill shows.
    /// With no addition pill, it uses the pending removal undo.
    pub undo: Option<u64>,
}

#[derive(Debug)]
enum PillContent {
    Removed {
        removal: Removal,
        undo: u64,
    },
    Added {
        addition: Addition,
        undo: Option<u64>,
    },
}

#[derive(Debug)]
struct PendingPill {
    number: u64,
    content: PillContent,
    ends_at_ms: Option<u64>,
}

impl PendingPill {
    fn view(&self, language: Language) -> Pill {
        let (text, undo, undo_word) = match &self.content {
            PillContent::Removed { removal, undo } => {
                let label = match removal.item {
                    RemovedItem::AllDownloads => Message::PillUndoRemoveAll,
                    _ => Message::PillUndo,
                };
                (
                    removal.text(language),
                    Some(*undo),
                    Some(language.text(label, &[])),
                )
            }
            PillContent::Added { addition, undo } => (
                addition.text(language),
                *undo,
                undo.map(|_| language.text(Message::PillUndo, &[])),
            ),
        };
        Pill {
            number: self.number,
            text,
            undo,
            undo_word,
            ends_at_ms: self.ends_at_ms,
        }
    }
}

#[derive(Debug)]
struct CoveredPill {
    pill: PendingPill,
    remaining_ms: Option<u64>,
}

#[derive(Debug)]
struct PendingUndo {
    undo: u64,
    covered: Option<CoveredPill>,
}

#[derive(Debug, Default)]
enum State {
    #[default]
    Empty,
    Undo {
        undo: u64,
        pill: Option<PendingPill>,
    },
    Overlay {
        pill: PendingPill,
        pending: Option<PendingUndo>,
    },
}

impl State {
    fn pill(&self) -> Option<&PendingPill> {
        match self {
            Self::Empty => None,
            Self::Undo { pill, .. } => pill.as_ref(),
            Self::Overlay { pill, .. } => Some(pill),
        }
    }

    fn addition_undo(&self) -> Option<u64> {
        match self.pill()?.content {
            PillContent::Added { undo, .. } => undo,
            PillContent::Removed { .. } => None,
        }
    }

    fn removal_undo(&self) -> Option<u64> {
        match self {
            Self::Empty => None,
            Self::Undo { undo, .. } => Some(*undo),
            Self::Overlay { pending, .. } => pending.as_ref().map(|pending| pending.undo),
        }
    }
}

/// The pill model with the pending removal undo
///
/// # Examples
/// ```
/// use musicindex_api::{PillEvent, PillModel};
/// use musicindex_language::Language;
/// let mut model = PillModel::new();
/// assert!(model.update(PillEvent::Background).is_empty());
/// assert_eq!(model.view(Language::En).undo, None);
/// ```
#[derive(Debug, Default)]
pub struct PillModel {
    state: State,
    number: u64,
}

impl PillModel {
    /// Makes an empty model
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Applies an event and gives the app operations for the undos that end
    pub fn update(&mut self, event: PillEvent) -> Vec<UndoEnd> {
        let mut results = Vec::new();
        let keep_addition = self
            .state
            .addition_undo()
            .map(|undo| UndoEnd::KeepAddition { undo });
        match event {
            PillEvent::Removed {
                undo,
                removal,
                time,
                now_ms,
            } => {
                results.extend(keep_addition);
                results.extend(
                    self.state
                        .removal_undo()
                        .map(|undo| UndoEnd::Discard { undo }),
                );
                let pill = self.pill(
                    PillContent::Removed { removal, undo },
                    time.ends_at_ms(now_ms),
                );
                self.state = State::Undo {
                    undo,
                    pill: Some(pill),
                };
            }
            PillEvent::Added {
                undo,
                addition,
                time,
                now_ms,
            } if addition.added > 0 => {
                let (undo, end) = if addition.selected > 1
                    || matches!(addition.to, AddedTo::UpNextAlbum { .. })
                {
                    (Some(undo), time.ends_at_ms(now_ms))
                } else if matches!(addition.to, AddedTo::UpNext { .. }) {
                    (None, Some(now_ms.saturating_add(SHORT_PILL_MS)))
                } else {
                    return results;
                };
                results.extend(keep_addition);
                self.show_overlay(PillContent::Added { addition, undo }, end, now_ms);
            }
            PillEvent::Clock { now_ms } => {
                if self
                    .state
                    .pill()
                    .and_then(|pill| pill.ends_at_ms)
                    .is_some_and(|end| now_ms >= end)
                {
                    results.extend(keep_addition);
                    self.finish_pill(Some(now_ms));
                }
            }
            PillEvent::Action => {
                if self
                    .state
                    .pill()
                    .is_some_and(|pill| pill.ends_at_ms.is_none())
                {
                    results.extend(keep_addition);
                    self.finish_pill(None);
                }
            }
            PillEvent::Undo { undo, .. } if self.state.removal_undo() == Some(undo) => {
                self.state = match std::mem::take(&mut self.state) {
                    State::Overlay { pill, .. } => State::Overlay {
                        pill,
                        pending: None,
                    },
                    _ => State::Empty,
                };
                results.push(UndoEnd::PutBack { undo });
            }
            PillEvent::Undo { undo, now_ms } if self.state.addition_undo() == Some(undo) => {
                self.finish_pill(Some(now_ms));
                results.push(UndoEnd::PutBack { undo });
            }
            PillEvent::Added { .. } | PillEvent::Undo { .. } => {}
            PillEvent::Background => {
                results.extend(keep_addition);
                results.extend(
                    self.state
                        .removal_undo()
                        .map(|undo| UndoEnd::Discard { undo }),
                );
                self.state = State::Empty;
            }
        }
        results
    }

    /// Gives the complete view
    #[must_use]
    pub fn view(&self, language: Language) -> PillView {
        PillView {
            pill: self.state.pill().map(|pill| pill.view(language)),
            undo: self
                .state
                .addition_undo()
                .or_else(|| self.state.removal_undo()),
        }
    }

    fn show_overlay(&mut self, content: PillContent, ends_at_ms: Option<u64>, now_ms: u64) {
        let pending = match std::mem::take(&mut self.state) {
            State::Empty => None,
            State::Overlay { pending, .. } => pending,
            State::Undo { undo, pill } => Some(PendingUndo {
                undo,
                covered: pill.and_then(|pill| {
                    let remaining_ms = pill.ends_at_ms.map(|end| end.saturating_sub(now_ms));
                    (remaining_ms != Some(0)).then_some(CoveredPill { pill, remaining_ms })
                }),
            }),
        };
        let pill = self.pill(content, ends_at_ms);
        self.state = State::Overlay { pill, pending };
    }

    fn finish_pill(&mut self, now_ms: Option<u64>) {
        self.state = match std::mem::take(&mut self.state) {
            State::Overlay {
                pending: Some(PendingUndo { undo, covered }),
                ..
            } => State::Undo {
                undo,
                pill: covered.map(
                    |CoveredPill {
                         mut pill,
                         remaining_ms,
                     }| {
                        pill.ends_at_ms = match (remaining_ms, now_ms) {
                            (Some(ms), Some(now_ms)) => Some(now_ms.saturating_add(ms)),
                            (None, _) => None,
                            (Some(_), None) => pill.ends_at_ms,
                        };
                        pill
                    },
                ),
            },
            State::Undo { undo, .. } => State::Undo { undo, pill: None },
            State::Empty | State::Overlay { pending: None, .. } => State::Empty,
        };
    }

    fn pill(&mut self, content: PillContent, ends_at_ms: Option<u64>) -> PendingPill {
        self.number = self.number.saturating_add(1);
        PendingPill {
            number: self.number,
            content,
            ends_at_ms,
        }
    }
}

//! One pending undo and the pill texts (musicindex ADR 0139 R-NOTICE-2 and R-NOTICE-4).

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
    /// Gives the Up Next text without a period at its end
    #[must_use]
    pub fn text(self, tracks: u32, language: Language) -> String {
        let message = match self {
            Self::Next => Message::PillUpNextPlay,
            Self::End => Message::PillUpNextAdd,
        };
        language.text(message, &[("count", Value::Count(i64::from(tracks)))])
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
    /// **Play Next** or **Add to Queue**. It does not end the undo.
    AddedToUpNext {
        place: UpNextPlace,
        tracks: u32,
        now_ms: u64,
    },
    /// The app sends it at `ends_at_ms` of the pill.
    Clock { now_ms: u64 },
    /// An action that is not a removal, an addition to Up Next or an undo.
    Action,
    /// **Undo** in the pill, or the system undo after the pill leaves.
    Undo { undo: u64 },
    /// The app goes to the background. The undo ends.
    Background,
}

/// The app operation that ends a pending undo
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum UndoEnd {
    /// The app puts back the data and keeps the files.
    PutBack { undo: u64 },
    /// The app deletes the data and the files of a removed download.
    Discard { undo: u64 },
}

/// A pill that the app shows and announces one time for its number
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pill {
    /// The pill number, kept when a covered pill comes back.
    pub number: u64,
    /// The result text without a period at its end.
    pub text: String,
    /// The removal number, or `None` for a short pill.
    pub undo: Option<u64>,
    /// The text on the undo button, or `None` for a short pill.
    pub undo_word: Option<String>,
    /// The end time, or `None` until the next action.
    pub ends_at_ms: Option<u64>,
}

/// The pill on the screen and the pending undo, also after the pill leaves
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PillView {
    /// The pill on the screen, if one exists.
    pub pill: Option<Pill>,
    /// The pending undo, also after its pill leaves.
    pub undo: Option<u64>,
}

#[derive(Debug)]
enum PillContent {
    Removed { removal: Removal, undo: u64 },
    AddedToUpNext { place: UpNextPlace, tracks: u32 },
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
            PillContent::AddedToUpNext { place, tracks } => {
                (place.text(*tracks, language), None, None)
            }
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
    Short {
        pill: PendingPill,
        pending: Option<PendingUndo>,
    },
}

impl State {
    fn pill(&self) -> Option<&PendingPill> {
        match self {
            Self::Empty => None,
            Self::Undo { pill, .. } => pill.as_ref(),
            Self::Short { pill, .. } => Some(pill),
        }
    }

    fn undo(&self) -> Option<u64> {
        match self {
            Self::Empty => None,
            Self::Undo { undo, .. } => Some(*undo),
            Self::Short { pending, .. } => pending.as_ref().map(|pending| pending.undo),
        }
    }
}

/// The state of one pending undo, with no clock or timer
///
/// # Examples
/// ```
/// use musicindex_api::{PillEvent, PillModel};
/// use musicindex_language::Language;
/// let mut model = PillModel::new();
/// assert_eq!(model.update(PillEvent::Background), None);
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

    /// Applies an event and gives the app operation for an undo that ends
    pub fn update(&mut self, event: PillEvent) -> Option<UndoEnd> {
        match event {
            PillEvent::Removed {
                undo,
                removal,
                time,
                now_ms,
            } => {
                let result = self.state.undo().map(|undo| UndoEnd::Discard { undo });
                let duration = match time {
                    UndoPillTime::Usual => Some(UNDO_PILL_MS),
                    UndoPillTime::AtLeast { ms } => Some(ms.max(UNDO_PILL_MS)),
                    UndoPillTime::UntilNextAction => None,
                };
                let pill = self.pill(
                    PillContent::Removed { removal, undo },
                    duration.map(|ms| now_ms.saturating_add(ms)),
                );
                self.state = State::Undo {
                    undo,
                    pill: Some(pill),
                };
                return result;
            }
            PillEvent::AddedToUpNext {
                place,
                tracks,
                now_ms,
            } => {
                let pending = match std::mem::take(&mut self.state) {
                    State::Empty => None,
                    State::Short { pending, .. } => pending,
                    State::Undo { undo, pill } => Some(PendingUndo {
                        undo,
                        covered: pill.and_then(|pill| {
                            let remaining_ms =
                                pill.ends_at_ms.map(|end| end.saturating_sub(now_ms));
                            (remaining_ms != Some(0)).then_some(CoveredPill { pill, remaining_ms })
                        }),
                    }),
                };
                let pill = self.pill(
                    PillContent::AddedToUpNext { place, tracks },
                    Some(now_ms.saturating_add(SHORT_PILL_MS)),
                );
                self.state = State::Short { pill, pending };
            }
            PillEvent::Clock { now_ms } => {
                if self
                    .state
                    .pill()
                    .and_then(|pill| pill.ends_at_ms)
                    .is_some_and(|end| now_ms >= end)
                {
                    self.state = match std::mem::take(&mut self.state) {
                        State::Short {
                            pending: Some(PendingUndo { undo, covered }),
                            ..
                        } => State::Undo {
                            undo,
                            pill: covered.map(|CoveredPill { pill, remaining_ms }| PendingPill {
                                ends_at_ms: remaining_ms.map(|ms| now_ms.saturating_add(ms)),
                                ..pill
                            }),
                        },
                        State::Undo { undo, .. } => State::Undo { undo, pill: None },
                        State::Empty | State::Short { pending: None, .. } => State::Empty,
                    };
                }
            }
            PillEvent::Action => {
                if let State::Undo { pill, .. } = &mut self.state {
                    pill.take_if(|pill| pill.ends_at_ms.is_none());
                }
            }
            PillEvent::Undo { undo } if self.state.undo() == Some(undo) => {
                self.state = match std::mem::take(&mut self.state) {
                    State::Short { pill, .. } => State::Short {
                        pill,
                        pending: None,
                    },
                    _ => State::Empty,
                };
                return Some(UndoEnd::PutBack { undo });
            }
            PillEvent::Undo { .. } => {}
            PillEvent::Background => {
                let result = self.state.undo().map(|undo| UndoEnd::Discard { undo });
                self.state = State::Empty;
                return result;
            }
        }
        None
    }

    /// Gives the complete view
    #[must_use]
    pub fn view(&self, language: Language) -> PillView {
        PillView {
            pill: self.state.pill().map(|pill| pill.view(language)),
            undo: self.state.undo(),
        }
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

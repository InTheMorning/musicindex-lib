//! One pending undo and the pill texts (musicindex ADR 0139 R-NOTICE-2 and R-NOTICE-4).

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
    pub fn text(&self) -> String {
        let (verb, word) = match self.item {
            RemovedItem::Track => ("Removed", "tracks"),
            RemovedItem::Release => ("Removed", "releases"),
            RemovedItem::Artist => ("Removed", "artists"),
            RemovedItem::Download => ("Removed", "downloads"),
            RemovedItem::Playlist => ("Deleted", "playlists"),
            RemovedItem::Station => ("Deleted", "stations"),
            RemovedItem::AllDownloads => return String::new(),
            RemovedItem::Heard => return "Marked as heard".into(),
        };
        if self.count == 1 {
            let prefix = if self.item == RemovedItem::Download {
                "the download of "
            } else {
                ""
            };
            return format!("{verb} {prefix}\"{}\"", self.title);
        }
        format!("{verb} {} {word}", self.count)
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
    pub fn text(self, tracks: u32) -> String {
        match (self, tracks) {
            (Self::Next, 1) => "Plays next".into(),
            (Self::Next, _) => format!("{tracks} tracks play next"),
            (Self::End, 1) => "Added to Up Next".into(),
            (Self::End, _) => format!("Added {tracks} tracks to Up Next"),
        }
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
struct CoveredPill {
    pill: Pill,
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
        pill: Option<Pill>,
    },
    Short {
        pill: Pill,
        pending: Option<PendingUndo>,
    },
}

impl State {
    fn pill(&self) -> Option<&Pill> {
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
/// let mut model = PillModel::new();
/// assert_eq!(model.update(PillEvent::Background), None);
/// assert_eq!(model.view().undo, None);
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
                let undo_word = match removal.item {
                    RemovedItem::AllDownloads => "Undo remove all",
                    _ => "Undo",
                };
                let pill = self.pill(
                    removal.text(),
                    Some(undo),
                    Some(undo_word.into()),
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
                    place.text(tracks),
                    None,
                    None,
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
                            pill: covered.map(|CoveredPill { pill, remaining_ms }| Pill {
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
    pub fn view(&self) -> PillView {
        PillView {
            pill: self.state.pill().cloned(),
            undo: self.state.undo(),
        }
    }

    fn pill(
        &mut self,
        text: String,
        undo: Option<u64>,
        undo_word: Option<String>,
        ends_at_ms: Option<u64>,
    ) -> Pill {
        self.number = self.number.saturating_add(1);
        Pill {
            number: self.number,
            text,
            undo,
            undo_word,
            ends_at_ms,
        }
    }
}

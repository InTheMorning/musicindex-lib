//! The pause limit, the offline drop limits and the stall budget (Rainbrook ADR 0053 and ADR 0021).
//!
//! The model has no clock and no timer (musicindex ADR 0121). The app gives each event with
//! its time in seconds. The clock of the app must continue during a suspension. The view gives
//! the next deadline and its action, and the app runs the timer. A late time is correct: before
//! the model applies an event, it gives the action of each deadline that the time passed.
//!
//! # Examples
//!
//! ```
//! use musicindex_api::player::{LimitsAction, LimitsEvent, PlaybackLimits};
//!
//! let mut limits = PlaybackLimits::new();
//! limits.update(LimitsEvent::Pause { at: 0.0 });
//! assert_eq!(limits.view().next_deadline, Some(300.0));
//! assert_eq!(
//!     limits.update(LimitsEvent::Time { at: 300.0 }),
//!     vec![LimitsAction::ReleaseAtPauseLimit]
//! );
//! ```
use serde::{Deserialize, Serialize};

/// The pause limit in seconds on the clock (Rainbrook ADR 0053 §The pause limit item 1)
pub const PAUSE_LIMIT_SECONDS: f64 = 300.0;
/// The time in seconds that a drop lasts before its chime starts (Rainbrook ADR 0021 §The chime)
pub const CHIME_DELAY_SECONDS: f64 = 3.0;
/// The time in seconds that the chime of one drop plays (Rainbrook ADR 0053 §The offline drop limit item 1)
pub const CHIME_LIMIT_SECONDS: f64 = 30.0;
/// The total drop limit in seconds on the clock (Rainbrook ADR 0053 §The offline drop limit item 2)
pub const DROP_LIMIT_SECONDS: f64 = 300.0;
/// The stall budget in seconds with a satisfied network path (Rainbrook ADR 0021 §The stall budget)
pub const STALL_BUDGET_SECONDS: u32 = 60;
/// The error text at the total drop limit (Rainbrook ADR 0053 §The offline drop limit item 3)
pub const DROP_LIMIT_MESSAGE: &str =
    "The network did not come back within 5 minutes. Tap Play to continue.";
/// The error text at the end of the stall budget (Rainbrook ADR 0021 §The stall budget)
pub const STALL_BUDGET_MESSAGE: &str =
    "The stream did not respond within 60 seconds. Check your connection, then tap Play.";

/// An event that the app sends with its time in seconds
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum LimitsEvent {
    /// The listener paused a source that has Pause. A drop ends.
    Pause {
        /// The app supplies the time in seconds.
        at: f64,
    },
    /// The listener tapped Play. Each limit ends.
    Play {
        /// The app supplies the time in seconds.
        at: f64,
    },
    /// The listener tapped Stop. Each limit ends.
    Stop {
        /// The app supplies the time in seconds.
        at: f64,
    },
    /// The listener moved the position. A pause limit starts again from 0.
    Seek {
        /// The app supplies the time in seconds.
        at: f64,
    },
    /// The app starts a new source. Each limit ends.
    SourceChange {
        /// The app supplies the time in seconds.
        at: f64,
    },
    /// A drop in the played phase started. A drop that runs continues.
    DropStart {
        /// The app supplies the time in seconds.
        at: f64,
    },
    /// The audio played again, so the drop ended.
    DropEnd {
        /// The app supplies the time in seconds.
        at: f64,
    },
    /// One second of a drop ended. A second with a satisfied path counts for the stall budget.
    Second {
        /// The app supplies the time in seconds.
        at: f64,
        /// The app supplies true when the network path is satisfied.
        path_satisfied: bool,
    },
    /// The timer of the app fired, or the app runs again after a suspension.
    Time {
        /// The app supplies the time in seconds.
        at: f64,
    },
}

/// An action that the app does when a limit ends
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum LimitsAction {
    /// The app starts the chime of the drop, if the chime setting is on.
    StartChime,
    /// The app stops the chime of the drop. It does not start again in the same drop.
    StopChime,
    /// The app releases the item, the relay clients and the audio session, as at Stop.
    /// It keeps the source, the queue and the position, and it sets `PlaybackState::Released`.
    ReleaseAtPauseLimit,
    /// The app stops and keeps the position, as at the pause limit, and shows the message
    /// as the error of a failed stream. An Icecast station stops as at Stop.
    StopAtDropLimit {
        /// The app shows this error text.
        message: String,
    },
    /// The app fails the stream with the message, as before the drop limit.
    FailAtStallBudget {
        /// The app shows this error text.
        message: String,
    },
}

/// The limit that runs
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LimitsPhase {
    /// No limit runs.
    None,
    /// The pause limit runs.
    Paused,
    /// The pause limit ended. The app treats the player as stopped and keeps the position.
    Released,
    /// A drop runs with its chime limit, its total limit and the stall budget.
    Drop,
    /// A drop limit or the stall budget ended. Only Play, Stop or a new source changes it.
    Failed,
}

/// The complete limits view for the app
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LimitsView {
    /// The app receives the limit that runs.
    pub phase: LimitsPhase,
    /// The app runs a timer to this time, if present, and then sends `LimitsEvent::Time`.
    pub next_deadline: Option<f64>,
    /// The app receives the action at the next deadline, if present.
    pub deadline_action: Option<LimitsAction>,
    /// The app receives the seconds that the stall budget counted in this drop.
    pub counted_seconds: u32,
    /// The app plays the chime of a drop only when this value is true.
    pub chime_allowed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Chime {
    Waiting { start: f64 },
    Playing { stop: f64 },
    Ended,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Phase {
    #[default]
    None,
    Paused {
        deadline: f64,
    },
    Released,
    Drop {
        chime: Chime,
        deadline: f64,
        counted: u32,
    },
    Failed,
}

/// The countdown model of the pause limit and the drop limits
///
/// # Examples
/// ```
/// use musicindex_api::player::{LimitsPhase, PlaybackLimits};
/// assert_eq!(PlaybackLimits::new().view().phase, LimitsPhase::None);
/// ```
#[derive(Debug, Default)]
pub struct PlaybackLimits {
    phase: Phase,
}
impl PlaybackLimits {
    /// Makes a model with no limit that runs
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Applies an event and gives the actions, in deadline order.
    ///
    /// The model ignores an event with a time that is not finite.
    pub fn update(&mut self, event: LimitsEvent) -> Vec<LimitsAction> {
        let at = event.at();
        if !at.is_finite() {
            return Vec::new();
        }
        let mut actions = self.due(at);
        match event {
            LimitsEvent::Pause { .. } => {
                // A second Pause keeps the deadline. Only a seek starts the limit again.
                if matches!(self.phase, Phase::None | Phase::Drop { .. }) {
                    self.phase = Phase::Paused {
                        deadline: at + PAUSE_LIMIT_SECONDS,
                    };
                }
            }
            LimitsEvent::Play { .. }
            | LimitsEvent::Stop { .. }
            | LimitsEvent::SourceChange { .. } => self.phase = Phase::None,
            LimitsEvent::Seek { .. } => {
                if let Phase::Paused { deadline } = &mut self.phase {
                    *deadline = at + PAUSE_LIMIT_SECONDS;
                }
            }
            LimitsEvent::DropStart { .. } => {
                if self.phase == Phase::None {
                    self.phase = Phase::Drop {
                        chime: Chime::Waiting {
                            start: at + CHIME_DELAY_SECONDS,
                        },
                        deadline: at + DROP_LIMIT_SECONDS,
                        counted: 0,
                    };
                }
            }
            LimitsEvent::DropEnd { .. } => {
                if matches!(self.phase, Phase::Drop { .. }) {
                    self.phase = Phase::None;
                }
            }
            LimitsEvent::Second { path_satisfied, .. } => {
                if let Phase::Drop { counted, .. } = &mut self.phase {
                    if path_satisfied {
                        *counted += 1;
                    }
                    if *counted >= STALL_BUDGET_SECONDS {
                        self.phase = Phase::Failed;
                        actions.push(LimitsAction::FailAtStallBudget {
                            message: STALL_BUDGET_MESSAGE.to_owned(),
                        });
                    }
                }
            }
            LimitsEvent::Time { .. } => {}
        }
        actions
    }
    /// Gives the complete view for the app
    #[must_use]
    pub fn view(&self) -> LimitsView {
        let (phase, next) = match self.phase {
            Phase::None => (LimitsPhase::None, None),
            Phase::Paused { deadline } => (
                LimitsPhase::Paused,
                Some((deadline, LimitsAction::ReleaseAtPauseLimit)),
            ),
            Phase::Released => (LimitsPhase::Released, None),
            Phase::Drop {
                chime, deadline, ..
            } => (
                LimitsPhase::Drop,
                Some(match chime {
                    Chime::Waiting { start } => (start, LimitsAction::StartChime),
                    Chime::Playing { stop } => (stop, LimitsAction::StopChime),
                    Chime::Ended => (deadline, drop_limit_action()),
                }),
            ),
            Phase::Failed => (LimitsPhase::Failed, None),
        };
        let (counted_seconds, chime_allowed) = match self.phase {
            Phase::Drop { chime, counted, .. } => (counted, matches!(chime, Chime::Playing { .. })),
            _ => (0, false),
        };
        let (next_deadline, deadline_action) = next.unzip();
        LimitsView {
            phase,
            next_deadline,
            deadline_action,
            counted_seconds,
            chime_allowed,
        }
    }
    /// Applies each deadline that the time reached and gives its action.
    fn due(&mut self, at: f64) -> Vec<LimitsAction> {
        let mut actions = Vec::new();
        match &mut self.phase {
            Phase::Paused { deadline } if at >= *deadline => {
                self.phase = Phase::Released;
                actions.push(LimitsAction::ReleaseAtPauseLimit);
            }
            Phase::Drop {
                chime, deadline, ..
            } => {
                if let Chime::Waiting { start } = *chime {
                    if at >= start + CHIME_LIMIT_SECONDS {
                        // The chime time passed during a suspension, so the chime does not start.
                        *chime = Chime::Ended;
                    } else if at >= start {
                        *chime = Chime::Playing {
                            stop: start + CHIME_LIMIT_SECONDS,
                        };
                        actions.push(LimitsAction::StartChime);
                    }
                }
                if let Chime::Playing { stop } = *chime
                    && at >= stop
                {
                    *chime = Chime::Ended;
                    actions.push(LimitsAction::StopChime);
                }
                if at >= *deadline {
                    self.phase = Phase::Failed;
                    actions.push(drop_limit_action());
                }
            }
            _ => {}
        }
        actions
    }
}
impl LimitsEvent {
    fn at(&self) -> f64 {
        match self {
            Self::Pause { at }
            | Self::Play { at }
            | Self::Stop { at }
            | Self::Seek { at }
            | Self::SourceChange { at }
            | Self::DropStart { at }
            | Self::DropEnd { at }
            | Self::Second { at, .. }
            | Self::Time { at } => *at,
        }
    }
}
fn drop_limit_action() -> LimitsAction {
    LimitsAction::StopAtDropLimit {
        message: DROP_LIMIT_MESSAGE.to_owned(),
    }
}

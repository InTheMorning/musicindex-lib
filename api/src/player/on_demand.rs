//! Played audio without a clock (Rainbrook ADR 0047).

use serde::{Deserialize, Serialize};

/// A play moment that the app uses when an item leaves
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

/// The current play that the app shows or uses for a boost
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

/// The complete play count view for the app
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OnDemandView {
    /// The app receives the current play, if one exists.
    pub current: Option<CurrentPlay>,
}

/// An audio event that the app sends to the play counter
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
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

/// The result that the app receives after an audio event
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OnDemandResult {
    /// The app has no play moment to apply.
    None,
    /// The app applies this final play moment.
    Left {
        /// The app receives the play that ended or was replaced.
        moment: PlayMoment,
    },
    /// The app can boost this play once.
    BoostMoment,
}

/// Gives the boost threshold from the duration and the app setting
#[must_use]
#[expect(
    clippy::cast_precision_loss,
    reason = "The Swift threshold uses Double seconds"
)]
pub fn boost_threshold_seconds(duration_seconds: Option<f64>, minimum_play_seconds: i64) -> f64 {
    let minimum = minimum_play_seconds.max(0) as f64;
    duration_seconds
        .filter(|v| v.is_finite())
        .map_or(minimum, |v| minimum.min(v.max(0.0)))
}

/// The play counter that the app updates with audio positions
///
/// # Examples
/// ```
/// use musicindex_api::player::OnDemandPlays;
/// assert!(OnDemandPlays::new().view().current.is_none());
/// ```
#[derive(Debug, Default)]
pub struct OnDemandPlays {
    current: Option<CurrentPlay>,
    last_position: Option<f64>,
    is_playing: bool,
}
impl OnDemandPlays {
    /// Makes an empty counter for the app
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Gives the complete counter view for the app
    #[must_use]
    pub fn view(&self) -> OnDemandView {
        OnDemandView {
            current: self.current.clone(),
        }
    }
    /// Applies an audio event and gives a play or boost moment
    pub fn update(&mut self, event: OnDemandEvent) -> OnDemandResult {
        match event {
            OnDemandEvent::Start {
                item_id,
                play_id,
                duration_seconds,
                position,
            } => {
                let result = if self.current.as_ref().is_some_and(|v| v.item_id == item_id) {
                    OnDemandResult::None
                } else {
                    let result = self.leave(false);
                    self.current = Some(CurrentPlay {
                        play_id,
                        item_id,
                        duration_seconds,
                        played_seconds: 0.0,
                        boosted: false,
                    });
                    result
                };
                if position.is_finite() {
                    self.last_position = Some(position);
                    self.is_playing = true;
                }
                return result;
            }
            OnDemandEvent::Played { position } => {
                if self.current.is_some() && position.is_finite() {
                    if self.is_playing {
                        self.add_step(position);
                    }
                    self.last_position = Some(position);
                }
            }
            OnDemandEvent::Pause => {
                self.is_playing = false;
                self.last_position = None;
            }
            OnDemandEvent::Seek { position } => {
                if self.current.is_some() && self.is_playing && position.is_finite() {
                    self.last_position = Some(position);
                }
            }
            OnDemandEvent::Leave { ended } => return self.leave(ended),
            OnDemandEvent::TakeBoostMoment {
                minimum_play_seconds,
            } => {
                if let Some(current) = &mut self.current
                    && !current.boosted
                    && current.played_seconds
                        >= boost_threshold_seconds(current.duration_seconds, minimum_play_seconds)
                {
                    current.boosted = true;
                    return OnDemandResult::BoostMoment;
                }
            }
        }
        OnDemandResult::None
    }
    fn add_step(&mut self, position: f64) {
        if let (Some(last), Some(current)) = (self.last_position, &mut self.current) {
            let step = position - last;
            if step > 0.0 && step <= 5.0 {
                current.played_seconds += step;
            }
        }
    }
    fn leave(&mut self, ended: bool) -> OnDemandResult {
        if ended
            && self.is_playing
            && let Some(duration) = self
                .current
                .as_ref()
                .and_then(|v| v.duration_seconds)
                .filter(|v| v.is_finite())
        {
            self.add_step(duration);
        }
        self.is_playing = false;
        self.last_position = None;
        self.current
            .take()
            .map_or(OnDemandResult::None, |v| OnDemandResult::Left {
                moment: PlayMoment {
                    play_id: v.play_id,
                    item_id: v.item_id,
                    played_seconds: v.played_seconds,
                    duration_seconds: v.duration_seconds,
                },
            })
    }
}

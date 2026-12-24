//! Heart fill, accessibility text, and failed result marks (Rainbrook ADR 0047).
use super::{
    noun,
    overrides::{AutoBoostAmount, BoostOverrideTarget},
    status_text::{BoostResult, boost_status_text},
};
use musicindex_language::Language;
use serde::{Deserialize, Serialize};
/// The fill and text of the Boost heart
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AutoBoostHeart {
    /// The heart fill from zero to one.
    pub fill: f64,
    /// The selected amount in sats.
    pub amount: Option<i64>,
    /// The auto-boost text for accessibility when one applies.
    pub accessibility_value: Option<String>,
}
impl AutoBoostHeart {
    /// The empty heart before a candidate or play exists
    pub const NONE: Self = Self {
        fill: 0.0,
        amount: None,
        accessibility_value: None,
    };
}
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "the finite rounded value is checked against the Swift Int range"
)]
fn remaining(played: f64, threshold: f64) -> Option<i64> {
    let seconds = (threshold - played).ceil();
    (played < threshold && seconds.is_finite() && seconds >= 0.0 && seconds < i64::MAX as f64)
        .then_some(seconds as i64)
}
/// Gives the auto-boost line before the boost moment
#[must_use]
pub fn auto_boost_line_before(
    enabled: bool,
    amount: &AutoBoostAmount,
    has_value: Option<bool>,
    played_seconds: f64,
    threshold_seconds: f64,
) -> Option<String> {
    if !enabled {
        return Some("Auto-boost is off".into());
    }
    let sats = match amount {
        AutoBoostAmount::NotPermitted => return None,
        AutoBoostAmount::Never { target } => {
            return Some(format!(
                "Auto-boost is off for this {}",
                match target {
                    BoostOverrideTarget::Release { .. } => "release",
                    BoostOverrideTarget::Station { .. } => "station",
                }
            ));
        }
        AutoBoostAmount::Amount { sats } => sats,
    };
    if !has_value? {
        return Some("No auto-boost. This track has no recipient.".into());
    }
    let text = format!("{sats} {} when this song ends", noun(*sats, "sat", "sats"));
    Some(remaining(played_seconds, threshold_seconds).map_or_else(
        || text.clone(),
        |s| format!("{text}, after {}:{:02} more", s / 60, s % 60),
    ))
}
/// Gives the heart from counted audio and the selected amount
#[must_use]
pub fn auto_boost_heart(
    enabled: bool,
    amount: &AutoBoostAmount,
    has_value: Option<bool>,
    played_seconds: f64,
    threshold_seconds: f64,
    reduce_motion: bool,
) -> AutoBoostHeart {
    if let AutoBoostAmount::Amount { sats } = amount
        && enabled
        && has_value == Some(true)
    {
        let fraction = if threshold_seconds <= 0.0 {
            1.0
        } else {
            (played_seconds / threshold_seconds)
                .max(0.0)
                .clamp(0.0, 1.0)
        };
        let fill = if reduce_motion {
            (fraction * 4.0).floor() / 4.0
        } else {
            fraction
        };
        let text = format!(
            "Auto-boost sends {sats} {} when this song ends",
            noun(*sats, "sat", "sats")
        );
        let accessibility_value =
            match remaining(played_seconds, threshold_seconds).filter(|s| *s > 0) {
                Some(seconds) => format!(
                    "{text}, after {seconds} more {}.",
                    if seconds == 1 { "second" } else { "seconds" }
                ),
                None => format!("{text}."),
            };
        return AutoBoostHeart {
            fill,
            amount: Some(*sats),
            accessibility_value: Some(accessibility_value),
        };
    }
    AutoBoostHeart {
        fill: 0.0,
        amount: None,
        accessibility_value: auto_boost_line_before(
            enabled,
            amount,
            has_value,
            played_seconds,
            threshold_seconds,
        ),
    }
}
/// Gives the result line with optional recipient names
#[must_use]
pub fn auto_boost_line_after(
    title: &str,
    amount_sats: i64,
    recipients: &[String],
    result: &BoostResult,
) -> String {
    let names = if recipients.is_empty() {
        String::new()
    } else {
        format!(" to {}", recipients.join(", "))
    };
    format!(
        "{title}, {amount_sats} {}{names}. {}",
        noun(amount_sats, "sat", "sats"),
        boost_status_text(result, Language::En)
    )
}
/// The failed mark for the play after a boosted play
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AutoBoostHeartMark {
    failed: bool,
    boosted_play_id: Option<String>,
    play_id: Option<String>,
}
impl AutoBoostHeartMark {
    /// Makes an empty mark
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Records a result before or after the next play starts
    pub fn record(
        &mut self,
        failed: bool,
        boosted_play_id: Option<String>,
        current_play_id: Option<String>,
    ) {
        self.play_id = if current_play_id == boosted_play_id {
            None
        } else {
            current_play_id
        };
        self.failed = failed;
        self.boosted_play_id = boosted_play_id;
    }
    /// Retains the mark for the next play and clears it for a later play
    pub fn play_started(&mut self, id: String) {
        if self.boosted_play_id.as_ref() == Some(&id) {
            return;
        }
        if let Some(play_id) = &self.play_id {
            if *play_id != id {
                self.failed = false;
            }
        } else {
            self.play_id = Some(id);
        }
    }
    /// States if the mark shows
    #[must_use]
    pub fn is_shown(&self) -> bool {
        self.failed
    }
}

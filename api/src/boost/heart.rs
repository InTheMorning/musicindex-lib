//! Heart fill, accessibility text, and failed result marks (Rainbrook ADR 0047).
use super::{
    overrides::{AutoBoostAmount, BoostOverrideTarget},
    status_text::{BoostResult, boost_status_text},
};
use musicindex_language::{Language, Message, Value};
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
    language: Language,
) -> Option<String> {
    if !enabled {
        return Some(language.text(Message::BoostHeartOff, &[]));
    }
    let sats = match amount {
        AutoBoostAmount::NotPermitted => return None,
        AutoBoostAmount::Never { target } => {
            let message = match target {
                BoostOverrideTarget::Release { .. } => Message::BoostHeartOffRelease,
                BoostOverrideTarget::Station { .. } => Message::BoostHeartOffStation,
            };
            return Some(language.text(message, &[]));
        }
        AutoBoostAmount::Amount { sats } => Value::Count(*sats),
    };
    if !has_value? {
        return Some(language.text(Message::BoostHeartNoRecipient, &[]));
    }
    Some(match remaining(played_seconds, threshold_seconds) {
        Some(seconds) => language.text(
            Message::BoostHeartBeforeWithTime,
            &[
                ("sats", sats),
                ("minutes", Value::Count(seconds / 60)),
                ("seconds", Value::Text(&format!("{:02}", seconds % 60))),
            ],
        ),
        None => language.text(Message::BoostHeartBefore, &[("sats", sats)]),
    })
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
    language: Language,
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
        let amount = Value::Count(*sats);
        let accessibility_value =
            match remaining(played_seconds, threshold_seconds).filter(|s| *s > 0) {
                Some(seconds) => language.text(
                    Message::BoostHeartAccessibilityWithTime,
                    &[("sats", amount), ("seconds", Value::Count(seconds))],
                ),
                None => language.text(Message::BoostHeartAccessibility, &[("sats", amount)]),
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
            language,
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
    language: Language,
) -> String {
    let status = boost_status_text(result, language);
    let values = [
        ("title", Value::Text(title)),
        ("sats", Value::Count(amount_sats)),
        ("status", Value::Text(&status)),
    ];
    if recipients.is_empty() {
        language.text(Message::BoostHeartAfter, &values)
    } else {
        let [title, sats, status] = values;
        language.text(
            Message::BoostHeartAfterWithRecipients,
            &[
                title,
                sats,
                status,
                ("recipients", Value::Text(&recipients.join(", "))),
            ],
        )
    }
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

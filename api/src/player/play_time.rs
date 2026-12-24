//! Duration text (musicindex ADR 0085 R-DATE-1).
//!
//! Each function rounds down to whole seconds.
//! A negative or nonfinite input gives zero seconds.
//!
//! # Examples
//!
//! ```
//! use musicindex_api::player::play_time;
//! use musicindex_language::Language;
//!
//! assert_eq!(play_time::text(65.9), "1:05");
//! assert_eq!(play_time::spoken(65.9, Language::En), "1 minute 5 seconds");
//! ```
use musicindex_language::{Language, Message, Value};
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "The finite duration is limited before the conversion"
)]
fn total(seconds: f64) -> u64 {
    if seconds.is_finite() && seconds >= 0.0 {
        seconds.floor().min(9_000_000_000_000_000_000.0) as u64
    } else {
        0
    }
}
/// Gives the duration in hours, minutes and seconds
#[must_use]
pub fn text(seconds: f64) -> String {
    let total = total(seconds);
    if total >= 3600 {
        format!(
            "{}:{:02}:{:02}",
            total / 3600,
            total % 3600 / 60,
            total % 60
        )
    } else {
        format!("{}:{:02}", total / 60, total % 60)
    }
}
/// Gives the duration behind live
#[must_use]
pub fn behind_live(seconds: f64, language: Language) -> String {
    language.text(
        Message::PlayerBehindLive,
        &[("duration", Value::Text(&text(seconds)))],
    )
}
/// Gives the spoken duration
#[must_use]
pub fn spoken(seconds: f64, language: Language) -> String {
    spoken_duration(seconds, false, language)
}

/// Gives the spoken time behind the live position
pub(super) fn spoken_behind_live(seconds: f64, language: Language) -> String {
    spoken_duration(seconds, true, language)
}

fn spoken_duration(seconds: f64, behind_live: bool, language: Language) -> String {
    let total = total(seconds);
    let hours = total / 3600;
    let minutes = total % 3600 / 60;
    let seconds = total % 60;
    let message = match (hours > 0, minutes > 0, seconds > 0, behind_live) {
        (false, false, _, false) => Message::PlayerSpokenSeconds,
        (false, false, _, true) => Message::PlayerSpokenSecondsBehindLive,
        (false, true, false, false) => Message::PlayerSpokenMinutes,
        (false, true, false, true) => Message::PlayerSpokenMinutesBehindLive,
        (false, true, true, false) => Message::PlayerSpokenMinutesSeconds,
        (false, true, true, true) => Message::PlayerSpokenMinutesSecondsBehindLive,
        (true, false, false, false) => Message::PlayerSpokenHours,
        (true, false, false, true) => Message::PlayerSpokenHoursBehindLive,
        (true, false, true, false) => Message::PlayerSpokenHoursSeconds,
        (true, false, true, true) => Message::PlayerSpokenHoursSecondsBehindLive,
        (true, true, false, false) => Message::PlayerSpokenHoursMinutes,
        (true, true, false, true) => Message::PlayerSpokenHoursMinutesBehindLive,
        (true, true, true, false) => Message::PlayerSpokenHoursMinutesSeconds,
        (true, true, true, true) => Message::PlayerSpokenHoursMinutesSecondsBehindLive,
    };
    language.text(
        message,
        &[
            (
                "hours",
                Value::Count(i64::try_from(hours).unwrap_or(i64::MAX)),
            ),
            ("minutes", Value::Count(i64::try_from(minutes).unwrap_or(0))),
            ("seconds", Value::Count(i64::try_from(seconds).unwrap_or(0))),
        ],
    )
}

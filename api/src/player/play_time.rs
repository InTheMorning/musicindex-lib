//! Duration text (musicindex ADR 0085 R-DATE-1).
//!
//! Each function rounds down to whole seconds.
//! A negative or nonfinite input gives zero seconds.
//!
//! # Examples
//!
//! ```
//! use musicindex_api::player::play_time;
//!
//! assert_eq!(play_time::text(65.9), "1:05");
//! assert_eq!(play_time::spoken(65.9), "1 minute 5 seconds");
//! ```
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
pub fn behind_live(seconds: f64) -> String {
    format!("{} behind live", text(seconds))
}
/// Gives the spoken duration
#[must_use]
pub fn spoken(seconds: f64) -> String {
    let total = total(seconds);
    let mut parts = Vec::new();
    for (number, word) in [
        (total / 3600, "hour"),
        (total % 3600 / 60, "minute"),
        (total % 60, "second"),
    ] {
        if number > 0 || (word == "second" && parts.is_empty()) {
            parts.push(format!(
                "{number} {word}{}",
                if number == 1 { "" } else { "s" }
            ));
        }
    }
    parts.join(" ")
}

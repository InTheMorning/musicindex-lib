//! The text for a row of **Starting soon** (musicindex ADR 0172 R-PUSH-11 item 2).

use musicindex_language::{Language, Message, Value};
use serde::Deserialize;

/// The times, UTC offsets and formatted text for a row of **Starting soon**
#[derive(Debug, Deserialize)]
pub struct StartTime {
    /// The start time in Unix seconds.
    pub start_unix: i64,
    /// The current time in Unix seconds.
    pub now_unix: i64,
    /// The local offset from UTC at the start time, in seconds.
    pub start_offset_seconds: i32,
    /// The local offset from UTC at the current time, in seconds.
    pub now_offset_seconds: i32,
    /// The local start time in the language of the app.
    pub clock: String,
    /// The local start date in the language of the app.
    pub date: String,
}

/// Gives the text for a row of **Starting soon**
///
/// The app formats the clock and date in the language of its labels.
#[must_use]
pub fn start_time_text(start: &StartTime, language: Language) -> String {
    let start_day = local_day(start.start_unix, start.start_offset_seconds);
    let now_day = local_day(start.now_unix, start.now_offset_seconds);
    let clock = ("clock", Value::Text(&start.clock));
    match start_day - now_day {
        0 => {
            let remaining = start.start_unix.saturating_sub(start.now_unix);
            let minutes = if (1..3600).contains(&remaining) {
                Value::Count((remaining / 60).max(1))
            } else {
                Value::Text("omit")
            };
            language.text(Message::StartTimeToday, &[clock, ("minutes", minutes)])
        }
        1 => language.text(Message::StartTimeTomorrow, &[clock]),
        _ => language.text(
            Message::StartTimeDate,
            &[("date", Value::Text(&start.date)), clock],
        ),
    }
}

fn local_day(unix: i64, offset_seconds: i32) -> i64 {
    unix.saturating_add(i64::from(offset_seconds))
        .div_euclid(86_400)
}

//! Boost settings and field edit results (Rainbrook ADR 0047 and ADR 0048 item 18).
//!
//! The app keeps the store and its keys. These functions have no clock or store.
//! Text lengths use extended grapheme clusters. A valid edit keeps the supplied text.
//! The app cuts text before storage.
//!
//! # Examples
//! ```
//! use musicindex_api::boost::settings::{FieldEdit, cut_name, edit_amount};
//! assert_eq!(edit_amount(" 250 ", 100), FieldEdit::Valid(250));
//! assert_eq!(cut_name("My app"), "My app");
//! ```
use super::{
    limit,
    number::grouped,
    overrides::AMOUNT_RANGE,
    record::{DEFAULT_APP_NAME, is_space},
    status_text::noun,
};
use std::ops::RangeInclusive;
use unicode_segmentation::UnicodeSegmentation;

/// The default boost amount in sats.
pub const DEFAULT_AMOUNT_SATS: i64 = 100;
/// The maximum message length in characters.
pub const MAX_MESSAGE_LENGTH: usize = 200;
/// The maximum name length in characters.
pub const MAX_NAME_LENGTH: usize = 64;
/// The minimum play time range in seconds. Zero turns off the check.
pub const MINIMUM_PLAY_SECONDS_RANGE: RangeInclusive<i64> = 0..=600;
/// The default minimum play time in seconds.
pub const DEFAULT_MINIMUM_PLAY_SECONDS: i64 = 60;
/// The default auto-boost switch value.
pub const DEFAULT_ENABLED: bool = false;
/// The default scope for stations and live items.
pub const DEFAULT_STATIONS_AND_LIVE_ITEMS: bool = true;
/// The default daily song check value.
pub const DEFAULT_ONCE_PER_SONG_EACH_DAY: bool = true;
/// The default scope for episodes without songs.
pub const DEFAULT_EPISODES_WITHOUT_SONGS: bool = false;

/// A valid field value or an error text without a value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FieldEdit<T> {
    Valid(T),
    Invalid(String),
}

fn parse_number(text: &str, range: &RangeInclusive<i64>) -> Option<i64> {
    text.trim_matches(is_space)
        .parse::<i64>()
        .ok()
        .filter(|v| range.contains(v))
}

/// Reads an amount in the boost amount range.
#[must_use]
pub fn parse_amount(text: &str) -> Option<i64> {
    parse_number(text, &AMOUNT_RANGE)
}

/// Reads a minimum play time in seconds.
#[must_use]
pub fn parse_minimum_play_seconds(text: &str) -> Option<i64> {
    parse_number(text, &MINIMUM_PLAY_SECONDS_RANGE)
}

fn edit_number(
    text: &str,
    stored: i64,
    range: &RangeInclusive<i64>,
    unit: (&str, &str),
    subject: &str,
) -> FieldEdit<i64> {
    parse_number(text, range).map_or_else(
        || {
            FieldEdit::Invalid(format!(
                "Enter {} to {} {}. The {subject} stays {} {}.",
                grouped(*range.start()),
                grouped(*range.end()),
                unit.1,
                grouped(stored),
                noun(stored, unit.0, unit.1)
            ))
        },
        FieldEdit::Valid,
    )
}

/// Gives the amount edit result.
#[must_use]
pub fn edit_amount(text: &str, stored: i64) -> FieldEdit<i64> {
    edit_number(text, stored, &AMOUNT_RANGE, ("sat", "sats"), "amount")
}
/// Gives the minimum play time edit result.
#[must_use]
pub fn edit_minimum_play_seconds(text: &str, stored: i64) -> FieldEdit<i64> {
    edit_number(
        text,
        stored,
        &MINIMUM_PLAY_SECONDS_RANGE,
        ("second", "seconds"),
        "time",
    )
}
/// Gives the daily limit edit result (Rainbrook ADR 0039).
#[must_use]
pub fn edit_daily_limit(text: &str, stored: i64) -> FieldEdit<i64> {
    edit_number(text, stored, &limit::CUSTOM_RANGE, ("sat", "sats"), "limit")
}
fn edit_text(text: &str, maximum: usize) -> FieldEdit<String> {
    if text.graphemes(true).count() <= maximum {
        FieldEdit::Valid(text.into())
    } else {
        FieldEdit::Invalid(format!("Use a maximum of {maximum} characters."))
    }
}
/// Gives the message edit result without a trim or cut.
#[must_use]
pub fn edit_message(text: &str) -> FieldEdit<String> {
    edit_text(text, MAX_MESSAGE_LENGTH)
}
/// Gives the sender name edit result without a trim or cut.
#[must_use]
pub fn edit_sender_name(text: &str) -> FieldEdit<String> {
    edit_text(text, MAX_NAME_LENGTH)
}
/// Gives the app name edit result without a trim or cut.
#[must_use]
#[deprecated(
    note = "musicindex ADR 0145 R-ABOUT-6 removes the App name setting. The apps stop this call, and then musicindex-lib removes this function. A boost uses DEFAULT_APP_NAME."
)]
pub fn edit_app_name(text: &str) -> FieldEdit<String> {
    edit_text(text, MAX_NAME_LENGTH)
}
/// Gives the stored amount or the default for an invalid value.
#[must_use]
pub fn stored_amount_sats(stored: Option<i64>) -> i64 {
    stored
        .filter(|v| AMOUNT_RANGE.contains(v))
        .unwrap_or(DEFAULT_AMOUNT_SATS)
}
/// Gives the stored play time or the default for an invalid value.
#[must_use]
pub fn stored_minimum_play_seconds(stored: Option<i64>) -> i64 {
    stored
        .filter(|v| MINIMUM_PLAY_SECONDS_RANGE.contains(v))
        .unwrap_or(DEFAULT_MINIMUM_PLAY_SECONDS)
}
/// Cuts a message to its maximum character count.
#[must_use]
pub fn cut_message(text: &str) -> String {
    text.graphemes(true).take(MAX_MESSAGE_LENGTH).collect()
}
/// Cuts a name to its maximum character count.
#[must_use]
pub fn cut_name(text: &str) -> String {
    text.graphemes(true).take(MAX_NAME_LENGTH).collect()
}
/// Gives the stored app name text for the field.
#[must_use]
#[deprecated(
    note = "musicindex ADR 0145 R-ABOUT-6 removes the App name setting. The apps stop this call, and then musicindex-lib removes this function. A boost uses DEFAULT_APP_NAME."
)]
pub fn stored_app_name(stored: Option<&str>) -> String {
    stored.unwrap_or(DEFAULT_APP_NAME).into()
}
/// Gives the app name for a boost, with no outer white space.
#[must_use]
#[deprecated(
    note = "musicindex ADR 0145 R-ABOUT-6 removes the App name setting. The apps stop this call, and then musicindex-lib removes this function. A boost uses DEFAULT_APP_NAME."
)]
pub fn app_name(stored: Option<&str>) -> String {
    #[expect(
        deprecated,
        reason = "app_name goes with stored_app_name (musicindex ADR 0145 R-ABOUT-6)"
    )]
    let value = stored_app_name(stored);
    let trimmed = value.trim_matches(is_space);
    if trimmed.is_empty() {
        DEFAULT_APP_NAME.into()
    } else {
        trimmed.into()
    }
}

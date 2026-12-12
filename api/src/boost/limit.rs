//! Daily limit rules without a calendar or store (Rainbrook ADR 0039).
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;
/// The custom daily amount range in sats
pub const CUSTOM_RANGE: RangeInclusive<i64> = 1..=1_000_000;
/// The daily limit for a store with no value
pub const DEFAULT_DAILY_LIMIT: DailyLimit = DailyLimit::NoLimit;
/// The amount used when a stored amount is invalid
pub const FALLBACK_DAILY_SATS: i64 = 1000;
/// The fixed daily amount choices in sats
pub const CHOICES: [i64; 6] = [100, 500, 1000, 2500, 5000, 10000];
/// A daily amount or no limit
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DailyLimit {
    Sats { sats: i64 },
    NoLimit,
}
/// The limit and the amount spent on its recorded local day
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SpendingLimit {
    /// The daily amount or no limit.
    pub daily: DailyLimit,
    /// The spent amount for the recorded day.
    pub spent_sats: i64,
    /// The local day key supplied by the app.
    pub day: String,
}
impl SpendingLimit {
    /// Gives the remaining amount, or no amount when no limit applies
    #[must_use]
    pub fn remaining(&self, day: &str) -> Option<i64> {
        match self.daily {
            DailyLimit::NoLimit => None,
            DailyLimit::Sats { sats } => Some(
                sats.saturating_sub(if day == self.day { self.spent_sats } else { 0 })
                    .max(0),
            ),
        }
    }
    /// Permits a positive amount that fits the daily limit
    #[must_use]
    pub fn permits(&self, amount: i64, day: &str) -> bool {
        amount > 0 && self.remaining(day).is_none_or(|v| amount <= v)
    }
    /// Adds spending and starts a new total when the day changes
    #[must_use]
    pub fn recording(&self, amount: i64, day: &str) -> Self {
        Self {
            daily: self.daily.clone(),
            spent_sats: if day == self.day {
                self.spent_sats.saturating_add(amount)
            } else {
                amount
            },
            day: day.into(),
        }
    }
}
/// Formats date parts from the local calendar of the app
#[must_use]
pub fn day_key(year: i32, month: i32, day: i32) -> String {
    format!("{year:04}-{month:02}-{day:02}")
}
/// Reads the stored daily amount with the Swift fallback rule
#[must_use]
pub fn stored_daily_sats(stored: Option<i64>) -> i64 {
    stored
        .filter(|v| CUSTOM_RANGE.contains(v))
        .unwrap_or(FALLBACK_DAILY_SATS)
}
/// Reads a spending limit from values that the app supplies
///
/// `daily_sats` is `None` only when the store has no daily amount key.
/// When the key exists but its value is not an integer, the app gives a
/// value outside `CUSTOM_RANGE`, for example `Some(0)`. The result is then
/// `FALLBACK_DAILY_SATS`, as in the Swift store.
#[must_use]
pub fn spending_limit_from_stored(
    daily_sats: Option<i64>,
    limit_off: bool,
    spent_sats: Option<i64>,
    spent_day: Option<String>,
    today: String,
) -> SpendingLimit {
    let daily = if limit_off {
        DailyLimit::NoLimit
    } else if daily_sats.is_some() {
        DailyLimit::Sats {
            sats: stored_daily_sats(daily_sats),
        }
    } else {
        DEFAULT_DAILY_LIMIT
    };
    SpendingLimit {
        daily,
        spent_sats: spent_sats.unwrap_or(0),
        day: spent_day.unwrap_or(today),
    }
}

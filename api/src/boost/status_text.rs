//! Boost result counts and status text (Rainbrook ADR 0047).
use super::{overrides::BoostOverrideTarget, plan::BoostSkipReason};
use musicindex_language::{Language, Message, Value};
use serde::{Deserialize, Serialize};

/// The result counts that the status text and heart mark use
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct BoostResult {
    /// The confirmed amount in millisats.
    pub paid_msat: i64,
    /// The amount with an unknown result in millisats.
    pub unknown_msat: i64,
    /// The number of confirmed parts.
    pub paid_parts: i64,
    /// The number of parts with an unknown result.
    pub unknown_parts: i64,
    /// The total number of attempted parts.
    pub total_parts: i64,
}
/// Gives full sats from a signed millisat amount with a minimum of zero
#[must_use]
pub(super) fn sats(msat: i64) -> i64 {
    i64::try_from(musicindex_value::amount::whole_sats(
        u64::try_from(msat).unwrap_or(0),
    ))
    .expect("division by 1000 fits i64")
}
impl BoostResult {
    /// Gives the full sats of confirmed parts
    #[must_use]
    pub fn paid_sats(&self) -> i64 {
        sats(self.paid_msat)
    }
    /// Gives the full sats of unknown parts
    #[must_use]
    pub fn unknown_sats(&self) -> i64 {
        sats(self.unknown_msat)
    }
    /// Gives the sats that the daily limit records (Rainbrook ADR 0047 §The limits)
    ///
    /// The amount is the confirmed millisats plus the unknown millisats,
    /// rounded to the next full sat. A negative amount counts as zero.
    ///
    /// # Examples
    /// ```
    /// use musicindex_api::boost::status_text::BoostResult;
    /// let result = BoostResult { paid_msat: 1000, unknown_msat: 1, ..BoostResult::default() };
    /// assert_eq!(result.spent_sats(), 2);
    /// ```
    #[must_use]
    pub fn spent_sats(&self) -> i64 {
        let paid = u64::try_from(self.paid_msat).unwrap_or(0);
        let unknown = u64::try_from(self.unknown_msat).unwrap_or(0);
        // A u64 divided by 1000 always fits i64.
        i64::try_from(paid.saturating_add(unknown).div_ceil(1000)).unwrap_or(i64::MAX)
    }
    /// States if no part succeeded or one part failed
    #[must_use]
    pub fn failed(&self) -> bool {
        (self.paid_parts == 0 && self.unknown_parts == 0)
            || i128::from(self.total_parts)
                > i128::from(self.paid_parts) + i128::from(self.unknown_parts)
    }
}
/// The unit of a count
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CountUnit {
    /// Sats.
    Sat,
    /// Tracks.
    Track,
    /// Releases.
    Release,
    /// Artists.
    Artist,
}

/// Formats a count with its unit in the selected language
///
/// # Examples
/// ```
/// use musicindex_api::boost::status_text::{CountUnit, count_text};
/// use musicindex_language::Language;
/// assert_eq!(count_text(5000, CountUnit::Sat, Language::En), "5,000 sats");
/// ```
#[must_use]
pub fn count_text(count: i64, unit: CountUnit, language: Language) -> String {
    let message = match unit {
        CountUnit::Sat => Message::CountSat,
        CountUnit::Track => Message::CountTrack,
        CountUnit::Release => Message::CountRelease,
        CountUnit::Artist => Message::CountArtist,
    };
    language.text(message, &[("count", Value::Count(count))])
}

fn join(first: &str, second: &str, language: Language) -> String {
    language.text(
        Message::Sentences,
        &[
            ("first", Value::Text(first)),
            ("second", Value::Text(second)),
        ],
    )
}

/// Gives the text for an absent wallet
#[must_use]
pub fn boost_no_wallet_text(language: Language) -> String {
    join(
        &language.text(Message::BoostNoBoost, &[]),
        &language.text(Message::BoostConnectWallet, &[]),
        language,
    )
}

/// Gives the status text for the result counts
#[must_use]
pub fn boost_status_text(result: &BoostResult, language: Language) -> String {
    if result.paid_parts <= 0 && result.unknown_parts <= 0 {
        return join(
            &language.text(Message::BoostFailed, &[]),
            &language.text(Message::BoostNoPayment, &[]),
            language,
        );
    }
    let mut sentences = Vec::new();
    if result.paid_parts > 0 {
        sentences.push(language.text(
            Message::BoostPaid,
            &[("count", Value::Count(result.paid_sats()))],
        ));
    }
    let failed = i128::from(result.total_parts)
        - i128::from(result.paid_parts)
        - i128::from(result.unknown_parts);
    if failed > 0 {
        sentences.push(language.text(
            Message::BoostPaymentsFailed,
            &[
                (
                    "failed",
                    Value::Count(i64::try_from(failed).unwrap_or(i64::MAX)),
                ),
                ("total", Value::Count(result.total_parts)),
            ],
        ));
    }
    if result.unknown_parts > 0 {
        sentences.push(language.text(
            Message::BoostPaymentsUnknown,
            &[("count", Value::Count(result.unknown_parts))],
        ));
    }
    sentences
        .into_iter()
        .reduce(|first, second| join(&first, &second, language))
        .unwrap_or_default()
}

/// Gives the status text for a retry
#[must_use]
pub fn boost_retry_text(result: &BoostResult, language: Language) -> String {
    language.text(
        Message::BoostRetry,
        &[("status", Value::Text(&boost_status_text(result, language)))],
    )
}

/// Gives a skip message when the reason needs one
#[must_use]
pub fn boost_skip_text(reason: &BoostSkipReason, language: Language) -> Option<String> {
    let detail = match reason {
        BoostSkipReason::OverDailyLimit { remaining_sats } => language.text(
            Message::BoostLimit,
            &[("count", Value::Count(*remaining_sats))],
        ),
        BoostSkipReason::NothingToPay => language.text(Message::BoostNoRecipient, &[]),
        BoostSkipReason::TooShort { minimum_seconds } => language.text(
            Message::BoostTooShort,
            &[("count", Value::Count(*minimum_seconds))],
        ),
        BoostSkipReason::Never { target } => {
            let message = match target {
                BoostOverrideTarget::Release { .. } => Message::BoostNeverRelease,
                BoostOverrideTarget::Station { .. } => Message::BoostNeverStation,
            };
            language.text(message, &[])
        }
        BoostSkipReason::SongPaidToday => language.text(Message::BoostSongPaidToday, &[]),
        BoostSkipReason::Disabled
        | BoostSkipReason::OutOfScope
        | BoostSkipReason::NoTrack
        | BoostSkipReason::NoPayload
        | BoostSkipReason::AlreadyPaid => return None,
    };
    Some(join(
        &language.text(Message::BoostNoBoost, &[]),
        &detail,
        language,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_groups_each_count() {
        let result = BoostResult {
            paid_msat: 5_000_000,
            paid_parts: 1,
            unknown_parts: 2_000,
            total_parts: 5_001,
            ..BoostResult::default()
        };
        assert_eq!(
            boost_status_text(&result, Language::En),
            "Boosted 5,000 sats. 3,000 of 5,001 payments failed. The result of 2,000 payments is not known."
        );
    }

    #[test]
    fn count_units_use_their_messages() {
        for (unit, single, many) in [
            (CountUnit::Sat, "1 sat", "2 sats"),
            (CountUnit::Track, "1 track", "2 tracks"),
            (CountUnit::Release, "1 release", "2 releases"),
            (CountUnit::Artist, "1 artist", "2 artists"),
        ] {
            assert_eq!(count_text(1, unit, Language::En), single);
            assert_eq!(count_text(2, unit, Language::En), many);
        }
    }
}

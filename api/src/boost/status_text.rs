//! Boost result counts and status text (Rainbrook ADR 0047).
use super::{overrides::BoostOverrideTarget, plan::BoostSkipReason};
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
            || self.total_parts > self.paid_parts + self.unknown_parts
    }
}
/// Gives the singular word for a count of 1, else the plural word
pub(crate) fn noun<'a>(count: i64, singular: &'a str, plural: &'a str) -> &'a str {
    if count == 1 { singular } else { plural }
}
/// Gives the count with the `en_US` group comma and the singular or plural word
///
/// # Examples
/// ```
/// use musicindex_api::boost::status_text::count_text;
/// assert_eq!(count_text(1, "sat", "sats"), "1 sat");
/// assert_eq!(count_text(5000, "sat", "sats"), "5,000 sats");
/// ```
#[must_use]
pub fn count_text(count: i64, singular: &str, plural: &str) -> String {
    format!(
        "{} {}",
        super::number::grouped(count),
        noun(count, singular, plural)
    )
}
/// The text for an absent wallet
pub const NO_WALLET_TEXT: &str = "No boost. Connect a wallet.";
/// Gives the status text for the result counts
#[must_use]
pub fn boost_status_text(result: &BoostResult) -> String {
    if result.paid_parts <= 0 && result.unknown_parts <= 0 {
        return "The boost failed. No payment was sent.".into();
    }
    let mut sentences = Vec::new();
    if result.paid_parts > 0 {
        let paid = result.paid_sats();
        sentences.push(format!("Boosted {paid} {}.", noun(paid, "sat", "sats")));
    }
    let failed = result.total_parts - result.paid_parts - result.unknown_parts;
    if failed > 0 {
        sentences.push(format!(
            "{failed} of {} {} failed.",
            result.total_parts,
            noun(result.total_parts, "payment", "payments")
        ));
    }
    if result.unknown_parts > 0 {
        sentences.push(format!(
            "The result of {} {} is not known.",
            result.unknown_parts,
            noun(result.unknown_parts, "payment", "payments")
        ));
    }
    sentences.join(" ")
}
/// Gives the result text with the retry prefix
#[must_use]
pub fn boost_retry_text(result: &BoostResult) -> String {
    format!("Retry: {}", boost_status_text(result))
}
/// Gives a skip message when the reason needs one
#[must_use]
pub fn boost_skip_text(reason: &BoostSkipReason) -> Option<String> {
    Some(match reason {
        BoostSkipReason::OverDailyLimit { remaining_sats } => {
            if *remaining_sats == 1 {
                "No boost. Only 1 sat of the daily limit remains.".into()
            } else {
                format!("No boost. Only {remaining_sats} sats of the daily limit remain.")
            }
        }
        BoostSkipReason::NothingToPay => "No boost. The track has no recipient.".into(),
        BoostSkipReason::TooShort { minimum_seconds } => {
            format!(
                "No boost. The track played for less than {minimum_seconds} {}.",
                noun(*minimum_seconds, "second", "seconds")
            )
        }
        BoostSkipReason::Never { target } => format!(
            "No boost. Auto-boost is off for this {}.",
            target_word(target)
        ),
        BoostSkipReason::SongPaidToday => "No boost. This song got an auto-boost today.".into(),
        BoostSkipReason::Disabled
        | BoostSkipReason::OutOfScope
        | BoostSkipReason::NoTrack
        | BoostSkipReason::NoPayload
        | BoostSkipReason::AlreadyPaid => return None,
    })
}
pub(super) fn target_word(target: &BoostOverrideTarget) -> &'static str {
    match target {
        BoostOverrideTarget::Release { .. } => "release",
        BoostOverrideTarget::Station { .. } => "station",
    }
}

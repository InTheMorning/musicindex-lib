//! The part of each recipient entry of one payment, in millisats (musicindex
//! ADR 0114).
//!
//! [`split_amount`] applies R-AMOUNT-1 to R-AMOUNT-5. It uses the shares rule of
//! [`crate::percentages`] through one function, so the crate has one copy of
//! that arithmetic. The case file `value/cases/amounts.json` gives each example
//! of ADR 0114. Each app that sends a payment passes it.
//!
//! The function calculates each pool from its parent pool, and rounds each pool
//! and each part down to a full millisat. It never calculates a pool from the
//! parts that it subtracts. Thus the amount that the rounding removes goes to no
//! recipient (R-AMOUNT-1 item 5).

use crate::fractions;

/// The data of one payment that [`split_amount`] divides.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Payment {
    /// The full amount of the payment, in millisats.
    pub amount_msat: u64,
    /// The percent of each app recipient, from 0 to 100 (R-AMOUNT-2). The feed
    /// does not give these recipients.
    pub app_percents: Vec<f64>,
    /// The recipient entries of the `podcast:value` block of the episode.
    pub episode: Vec<Entry>,
    /// The song blocks that a `podcast:valueTimeSplit` gives for this payment.
    /// Usually there is zero or one.
    pub songs: Vec<SongBlock>,
}

/// One recipient entry of a value block.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Entry {
    /// The share of the entry, as [`crate::parse_share`] reads the `split`
    /// text. `None` is a share that is not valid.
    pub share: Option<f64>,
    /// `true` for `fee="true"`.
    pub fee: bool,
}

/// The value block of a song that a `podcast:valueTimeSplit` gives.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SongBlock {
    /// The `remotePercentage` of the split, from 0 to 100. `None` is an
    /// attribute that the feed does not give, and it is 100.
    pub remote_percentage: Option<f64>,
    /// The recipient entries of the value block of the song.
    pub entries: Vec<Entry>,
}

/// The part of each entry of a [`Payment`], in millisats. Each list has one
/// item for each entry, in the same sequence. Two entries with the same address
/// keep two parts (R-AMOUNT-5).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Parts {
    /// The part of each app recipient.
    pub app: Vec<u64>,
    /// The part of each entry of the episode block.
    pub episode: Vec<u64>,
    /// The part of each entry of each song block.
    pub songs: Vec<Vec<u64>>,
}

/// The cause of a [`Payment`] that [`split_amount`] cannot divide.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AmountError {
    /// An app percent is not finite or is below 0, or the app percents total
    /// more than 100.
    AppPercent,
    /// A `remotePercentage` is not finite, is below 0 or is above 100, or the
    /// song blocks total more than 100.
    RemotePercentage,
}

impl std::fmt::Display for AmountError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            AmountError::AppPercent => "the app percents are not from 0 to 100",
            AmountError::RemotePercentage => "the remote percentages are not from 0 to 100",
        })
    }
}

impl std::error::Error for AmountError {}

/// The part of each entry of `payment`, in millisats (musicindex ADR 0114).
///
/// These are the steps:
///
/// 1. Each app recipient gets its percent of the full amount. The feed pool is
///    the full amount less the total app percent (R-AMOUNT-2).
/// 2. Each fee entry of the episode block gets its share of the feed pool with
///    the shares method (R-AMOUNT-3, R-AMOUNT-4 item 1). The remainder is the
///    feed pool less the fee shares.
/// 3. Each song block gets its `remotePercentage` of the remainder. Each entry
///    of the song, fee or not, gets its share of the song part (R-AMOUNT-4
///    items 2 and 3).
/// 4. The other entries of the episode block divide the rest of the remainder
///    by their shares.
///
/// When the episode block has no valid share total, no fee takes a part, and
/// the song blocks get their percent of the feed pool. No episode entry gets a
/// part.
///
/// Each pool and each part is rounded down to a full millisat (R-AMOUNT-1). No
/// entry gets a minimum. The total of the parts is not more than the amount.
/// The arithmetic is exact while the amount in millisats times a share is below
/// 2^53.
///
/// The routing fee is not an input, and the parts do not change for it. The
/// caller pays each routing fee on top of the boost (R-AMOUNT-6, R-VALUE-4
/// item 11).
///
/// # Errors
///
/// [`AmountError`] when an app percent or a `remotePercentage` is not valid.
pub fn split_amount(payment: &Payment) -> Result<Parts, AmountError> {
    let app_total = percent_total(&payment.app_percents).ok_or(AmountError::AppPercent)?;
    let remote: Vec<f64> = payment
        .songs
        .iter()
        .map(|song| song.remote_percentage.unwrap_or(100.0))
        .collect();
    let remote_total = percent_total(&remote).ok_or(AmountError::RemotePercentage)?;

    let amount = payment.amount_msat;
    let app = payment
        .app_percents
        .iter()
        .map(|percent| take(amount, *percent, 100.0))
        .collect();
    let feed = take(amount, 100.0 - app_total, 100.0);

    let shares: Vec<Option<f64>> = payment.episode.iter().map(|entry| entry.share).collect();
    let episode_fractions = fractions(&shares);
    let total = episode_fractions
        .iter()
        .flatten()
        .map(|(_, total)| *total)
        .next();
    let fee_total: f64 = payment
        .episode
        .iter()
        .zip(&episode_fractions)
        .filter(|(entry, _)| entry.fee)
        .filter_map(|(_, fraction)| fraction.map(|(n, _)| n))
        .sum();
    let remainder = total.map_or(feed, |total| take(feed, total - fee_total, total));
    let rest = take(remainder, 100.0 - remote_total, 100.0);
    let episode = payment
        .episode
        .iter()
        .zip(&episode_fractions)
        .map(|(entry, fraction)| match fraction {
            Some((n, total)) if entry.fee => take(feed, *n, *total),
            Some((n, total)) => take(rest, *n, total - fee_total),
            None => 0,
        })
        .collect();

    let songs = payment
        .songs
        .iter()
        .zip(&remote)
        .map(|(song, percent)| {
            let part = take(remainder, *percent, 100.0);
            let shares: Vec<Option<f64>> = song.entries.iter().map(|entry| entry.share).collect();
            fractions(&shares)
                .into_iter()
                .map(|fraction| fraction.map_or(0, |(n, total)| take(part, n, total)))
                .collect()
        })
        .collect();

    Ok(Parts {
        app,
        episode,
        songs,
    })
}

/// The part of a payment method with no millisats: `msat` rounded down to a
/// full sat (musicindex ADR 0114 R-AMOUNT-1 item 3). A part below 1 sat gives
/// 0, and the app sends no payment for it.
#[must_use]
pub fn whole_sats(msat: u64) -> u64 {
    msat / 1_000
}

/// The total of `percents`, or `None` when a percent is not finite, a percent
/// is below 0 or above 100, or the total is above 100.
fn percent_total(percents: &[f64]) -> Option<f64> {
    let valid = percents
        .iter()
        .all(|percent| percent.is_finite() && (0.0..=100.0).contains(percent));
    let total: f64 = percents.iter().sum();
    (valid && total <= 100.0).then_some(total)
}

/// `pool` × `n` / `total`, rounded down to a full millisat. The function
/// multiplies first, so an integer share gives an exact result. The result is
/// not more than `pool` when `n` is not more than `total`.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a millisat amount below 2^53 is exact in f64, and the floor is 0 or more"
)]
fn take(pool: u64, n: f64, total: f64) -> u64 {
    if total <= 0.0 || n <= 0.0 {
        return 0;
    }
    let part = (pool as f64 * n / total).floor() as u64;
    part.min(pool)
}

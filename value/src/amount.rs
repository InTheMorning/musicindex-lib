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

pub(crate) const PERCENT_TOLERANCE: f64 = 1e-9;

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

/// A payment method for a song part (musicindex ADR 0114 R-AMOUNT-9).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SongMethod {
    /// Give the show fees first, then calculate the song part.
    FeesFirst,
    /// Calculate the song part first and treat fees as regular shares.
    SongPartFirst,
    /// Give the full boost to the show and treat fees as regular shares.
    NoSongPayments,
}

/// The result for one recipient.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
pub struct RecipientResult {
    /// The percent of the full boost before rounding.
    pub percent: f64,
    /// The minimum boost in full sats that gives this recipient 1,000 millisats.
    pub smallest_boost_sats: Option<u64>,
}

/// The result for the song and the show recipients.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct SongPartResult {
    /// The percent of the full boost that goes to the song before rounding.
    pub song_percent: f64,
    /// The minimum boost in full sats that gives the song 1,000 millisats.
    pub song_smallest_boost_sats: Option<u64>,
    /// The result for each show recipient in input order.
    pub recipients: Vec<RecipientResult>,
    /// The sum of the show recipient percents before rounding.
    pub show_percent: f64,
}

/// The percents of a time split in input sequence.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct TimeSplitPercents {
    /// The percent of each show recipient.
    pub show: Vec<f64>,
    /// The percent of each recipient of the time split.
    pub block: Vec<f64>,
}

/// The result for a time split with its own recipients.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct OwnRecipientsResult {
    /// The result for each recipient of the time split in input sequence.
    pub own: Vec<RecipientResult>,
    /// The sum of the time split recipient percents before rounding.
    pub own_percent: f64,
    /// The result for each show recipient in input sequence.
    pub show: Vec<RecipientResult>,
    /// The sum of the show recipient percents before rounding.
    pub show_percent: f64,
    /// The app must prevent a write of these recipients when this flag is set.
    pub fees_take_all: bool,
}

struct SplitParts<T> {
    app: Vec<T>,
    episode: Vec<T>,
    songs: Vec<Vec<T>>,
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
/// Each app recipient gets its percent of the payment. The feed pool is
/// the remaining percent of the payment (R-AMOUNT-2).
///
/// When an episode entry has a fraction, these steps apply.
///
/// 1. Each fee entry of the episode block gets its share of the feed pool with
///    the shares method (R-AMOUNT-3, R-AMOUNT-4 item 1). The remainder is the
///    feed pool less the fee shares.
/// 2. Each song block gets its `remotePercentage` of the remainder. Each entry
///    of the song, fee or not, gets its share of the song part (R-AMOUNT-4
///    items 2 and 3).
/// 3. The other episode entries divide the remaining percent of the remainder
///    by their shares.
///
/// When no episode entry has a fraction, the song blocks divide the
/// full feed pool by weight. Each block uses its `remotePercentage` as its
/// weight. A song block with no fraction for its entries has a weight of 0.
/// If the total weight is 0, each song block with a fraction gets a weight of 1.
/// Each song entry gets its share of its block's part. Each episode entry gets 0.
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
    let parts = split(payment, payment.amount_msat, take)?;
    Ok(Parts {
        app: parts.app,
        episode: parts.episode,
        songs: parts.songs,
    })
}

/// Give the boost percents and minimum boosts for a song part (musicindex ADR
/// 0114 R-AMOUNT-8 and R-AMOUNT-9).
///
/// The percents exclude app recipients. The minimum boost uses the same
/// millisat rounding as [`split_amount`]. It is `None` for a zero percent
/// or when the boost must be more than 2^53 millisats.
///
/// [`SongMethod::SongPartFirst`] and [`SongMethod::NoSongPayments`] describe
/// other apps. Suite apps use [`SongMethod::FeesFirst`] for payments.
/// For a spoken chapter with no time split, use 0 and [`SongMethod::NoSongPayments`].
///
/// # Examples
///
/// A show has shares of 50, 49 and 1. The recipient with share 1 is a fee.
/// With a song part of 99, the song gets 98.01 % of the boost.
///
/// ```
/// use musicindex_value::amount::{Entry, SongMethod, song_part_result};
///
/// let recipients = [
///     Entry { share: Some(50.0), fee: false },
///     Entry { share: Some(49.0), fee: false },
///     Entry { share: Some(1.0), fee: true },
/// ];
/// let result = song_part_result(&recipients, 99.0, SongMethod::FeesFirst)?;
/// assert!((result.song_percent - 98.01).abs() <= 1e-9);
/// let boosts: Vec<_> = result.recipients.iter().map(|r| r.smallest_boost_sats).collect();
/// assert_eq!(boosts, [Some(200), Some(205), Some(100)]);
/// # Ok::<(), musicindex_value::amount::AmountError>(())
/// ```
///
/// # Errors
///
/// [`AmountError::RemotePercentage`] if `song_part` is below 0, above 100
/// or not finite.
pub fn song_part_result(
    recipients: &[Entry],
    song_part: f64,
    method: SongMethod,
) -> Result<SongPartResult, AmountError> {
    if !(0.0..=100.0).contains(&song_part) {
        return Err(AmountError::RemotePercentage);
    }

    let mut payment = Payment {
        episode: recipients.to_vec(),
        ..Payment::default()
    };
    match method {
        SongMethod::FeesFirst => {}
        SongMethod::SongPartFirst | SongMethod::NoSongPayments => {
            for entry in &mut payment.episode {
                entry.fee = false;
            }
        }
    }
    if method != SongMethod::NoSongPayments {
        payment.songs.push(SongBlock {
            remote_percentage: Some(song_part),
            entries: vec![Entry::default()],
        });
    }

    let parts = split(&payment, 100.0, take_percent)?;
    let show_percent = parts.episode.iter().sum();
    let recipients = recipient_results(&mut payment, parts.episode, |parts, index| {
        parts.episode[index]
    })?;
    let song_percent = parts.songs.into_iter().flatten().sum();
    let song_smallest_boost_sats = if song_percent == 0.0 {
        None
    } else {
        smallest_boost_sats(&mut payment, |parts| parts.songs[0][0])?
    };

    Ok(SongPartResult {
        song_percent,
        song_smallest_boost_sats,
        recipients,
        show_percent,
    })
}

/// Gives the unrounded percents for a song time split.
///
/// The shares have the rule of [`percentages`](crate::percentages): one recipient alone gets the full part of its block,
/// whatever its share. In a longer list, an entry with an invalid share gets 0.
///
/// A song with no usable share leaves its part unpaid (musicindex ADR 0114 R-AMOUNT-12). The function does not scale the percents.
/// The total is then below 100 percent if the song part is positive.
/// An app divides the full boost by the shares of a live list.
/// Do not publish a live list with a total below 100 percent.
///
/// # Errors
///
/// [`AmountError::RemotePercentage`] if `remote_percentage` is below 0, above 100 or not finite.
pub fn song_merge_percents(
    show: &[Entry],
    song: &[Entry],
    remote_percentage: f64,
) -> Result<TimeSplitPercents, AmountError> {
    let payment = time_split_payment(show, song, remote_percentage);
    let mut parts = split(&payment, 100.0, take_percent)?;
    Ok(TimeSplitPercents {
        show: parts.episode,
        block: parts.songs.pop().unwrap_or_default(),
    })
}

/// Gives the unrounded percents for a time split with its own recipients.
///
/// The time split uses 100 percent as its `remotePercentage`.
/// The rules for unpaid parts and live lists in [`song_merge_percents`] apply.
#[must_use]
#[expect(
    clippy::missing_panics_doc,
    reason = "A split of 100 percent is valid."
)]
pub fn own_recipients_percents(show: &[Entry], own: &[Entry]) -> TimeSplitPercents {
    song_merge_percents(show, own, 100.0).expect("Valid time split of 100 percent")
}

/// Give the boost percents and minimum boosts for a time split with its own recipients
/// (musicindex ADR 0114 R-AMOUNT-11 and R-AMOUNT-12).
///
/// Show fees come from the full boost. The recipients of the time split divide the remainder.
/// The `fee` flag of a time split recipient has no effect. No test of an app covers this flag.
/// If the show block has no valid share, the time split recipients divide the full boost.
///
/// The result is for payable recipients only. `musicindex_api::boost::track_value::read_track_value` removes a
/// recipient that is not payable, for example because its address is not valid. The others divide the remainder.
/// If no recipient of the time split is payable, the boost pays only the show fees.
/// The remainder stays unpaid.
/// `episode_songs::EpisodeSongs::boost` and `plan::boost_shares` in `musicindex_api::boost` give the parts that an app pays.
///
/// # Examples
///
/// ```
/// use musicindex_value::amount::{Entry, own_recipients_result};
///
/// let result = own_recipients_result(&[], &[Entry::default()]);
/// assert_eq!(result.own[0].smallest_boost_sats, Some(1));
/// ```
#[must_use]
#[expect(
    clippy::missing_panics_doc,
    reason = "A time split of 100 percent with no app cut always passes percent validation."
)]
pub fn own_recipients_result(show: &[Entry], own: &[Entry]) -> OwnRecipientsResult {
    let mut payment = time_split_payment(show, own, 100.0);
    let percents = own_recipients_percents(show, own);
    let own_percent = percents.block.iter().sum();
    let show_percent = percents.show.iter().sum();
    let own = recipient_results(&mut payment, percents.block, |parts, index| {
        parts.songs[0][index]
    })
    .expect("Valid time split of 100 percent");
    let show_results = recipient_results(&mut payment, percents.show, |parts, index| {
        parts.episode[index]
    })
    .expect("Valid time split of 100 percent");
    OwnRecipientsResult {
        own,
        own_percent,
        show: show_results,
        show_percent,
        fees_take_all: fees_take_all(show),
    }
}

pub(crate) fn fees_take_all(show: &[Entry]) -> bool {
    show.iter().any(|entry| entry.fee) && {
        let payment = time_split_payment(show, &[Entry::default()], 100.0);
        let parts = split(&payment, 100.0, take_percent).expect("Valid time split of 100 percent");
        parts.songs[0][0] <= PERCENT_TOLERANCE
    }
}

fn time_split_payment(show: &[Entry], block: &[Entry], remote_percentage: f64) -> Payment {
    Payment {
        episode: show.to_vec(),
        songs: vec![SongBlock {
            remote_percentage: Some(remote_percentage),
            entries: block.to_vec(),
        }],
        ..Payment::default()
    }
}

fn recipient_results(
    payment: &mut Payment,
    percents: Vec<f64>,
    select: impl Fn(&Parts, usize) -> u64,
) -> Result<Vec<RecipientResult>, AmountError> {
    percents
        .into_iter()
        .enumerate()
        .map(|(index, percent)| {
            let smallest_boost_sats = if percent == 0.0 {
                None
            } else {
                smallest_boost_sats(payment, |parts| select(parts, index))?
            };
            Ok(RecipientResult {
                percent,
                smallest_boost_sats,
            })
        })
        .collect()
}

fn smallest_boost_sats(
    payment: &mut Payment,
    select: impl Fn(&Parts) -> u64,
) -> Result<Option<u64>, AmountError> {
    const MSATS_PER_SAT: u64 = 1_000;
    const MAX_BOOST_SATS: u64 = (1_u64 << 53) / MSATS_PER_SAT;

    let mut pays_one_sat = |sats| {
        payment.amount_msat = sats * MSATS_PER_SAT;
        split_amount(payment).map(|parts| select(&parts) >= MSATS_PER_SAT)
    };

    let mut low = 0;
    let mut high = 1;
    while !pays_one_sat(high)? {
        if high == MAX_BOOST_SATS {
            return Ok(None);
        }
        low = high;
        high = (2 * high).min(MAX_BOOST_SATS);
    }

    while high - low > 1 {
        let mid = u64::midpoint(low, high);
        if pays_one_sat(mid)? {
            high = mid;
        } else {
            low = mid;
        }
    }
    Ok(Some(high))
}

fn split<T: Copy + Default>(
    payment: &Payment,
    amount: T,
    take: impl Fn(T, f64, f64) -> T,
) -> Result<SplitParts<T>, AmountError> {
    let app_total = percent_total(&payment.app_percents).ok_or(AmountError::AppPercent)?;
    let remote: Vec<f64> = payment
        .songs
        .iter()
        .map(|song| song.remote_percentage.unwrap_or(100.0))
        .collect();
    let remote_total = percent_total(&remote).ok_or(AmountError::RemotePercentage)?;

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
            None => T::default(),
        })
        .collect();

    let mut song_weights: Vec<_> = payment
        .songs
        .iter()
        .zip(&remote)
        .map(|(song, percent)| {
            let shares: Vec<Option<f64>> = song.entries.iter().map(|entry| entry.share).collect();
            let song_fractions = fractions(&shares);
            let weight = if song_fractions.iter().any(Option::is_some) {
                *percent
            } else {
                0.0
            };
            (weight, song_fractions)
        })
        .collect();
    let mut song_weight_total = if total.is_some() {
        100.0
    } else {
        song_weights.iter().map(|(weight, _)| weight).sum()
    };
    if song_weight_total == 0.0 {
        for (weight, song_fractions) in &mut song_weights {
            if song_fractions.iter().any(Option::is_some) {
                *weight = 1.0;
                song_weight_total += *weight;
            }
        }
    }
    let songs = song_weights
        .into_iter()
        .map(|(weight, song_fractions)| {
            let part = take(remainder, weight, song_weight_total);
            song_fractions
                .into_iter()
                .map(|fraction| fraction.map_or_else(T::default, |(n, total)| take(part, n, total)))
                .collect()
        })
        .collect();

    Ok(SplitParts {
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

fn take_percent(pool: f64, n: f64, total: f64) -> f64 {
    if total <= 0.0 || n <= 0.0 {
        return 0.0;
    }
    (pool * (n / total)).min(pool)
}

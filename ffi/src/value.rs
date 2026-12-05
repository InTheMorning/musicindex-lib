//! The value subject: the crate `musicindex-value` (musicindex ADR 0075 and
//! ADR 0114).
//!
//! Each share is the text of a `split` attribute. The binding reads it with
//! `musicindex_value::parse_share`, so an app does not keep a copy of that
//! rule.

use musicindex_value::amount::{self, AmountError, Entry, Payment, SongBlock};
use musicindex_value::parse_share;

/// One recipient entry of a value block.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ValueEntry {
    /// The text of the `split` attribute.
    pub share: String,
    /// `true` for `fee="true"`.
    pub fee: bool,
}

/// The value block of one song that a `podcast:valueTimeSplit` gives.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ValueSongBlock {
    /// The `remotePercentage`, from 0 to 100. `None` is an attribute that the
    /// feed does not give, and it is 100.
    pub remote_percentage: Option<f64>,
    /// The recipient entries of the value block of the song.
    pub entries: Vec<ValueEntry>,
}

/// The data of one payment that [`split_amount`] divides.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ValuePayment {
    /// The full amount of the payment, in millisats.
    pub amount_msat: u64,
    /// The percent of each app recipient, from 0 to 100.
    pub app_percents: Vec<f64>,
    /// The recipient entries of the `podcast:value` block of the episode.
    pub episode: Vec<ValueEntry>,
    /// The song blocks of the payment.
    pub songs: Vec<ValueSongBlock>,
}

/// The part of each entry of a [`ValuePayment`], in millisats. Each list has
/// one item for each entry, in the same sequence.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ValueParts {
    /// The part of each app recipient.
    pub app: Vec<u64>,
    /// The part of each entry of the episode block.
    pub episode: Vec<u64>,
    /// The part of each entry of each song block.
    pub songs: Vec<Vec<u64>>,
}

/// The cause of a payment that [`split_amount`] cannot divide.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Error)]
pub enum ValueAmountError {
    /// An app percent is not valid, or the app percents total more than 100.
    AppPercent,
    /// A `remotePercentage` is not valid, or the song blocks total more than
    /// 100.
    RemotePercentage,
}

impl From<AmountError> for ValueAmountError {
    fn from(error: AmountError) -> Self {
        match error {
            AmountError::AppPercent => Self::AppPercent,
            AmountError::RemotePercentage => Self::RemotePercentage,
        }
    }
}

impl From<ValueAmountError> for AmountError {
    fn from(error: ValueAmountError) -> Self {
        match error {
            ValueAmountError::AppPercent => Self::AppPercent,
            ValueAmountError::RemotePercentage => Self::RemotePercentage,
        }
    }
}

impl std::fmt::Display for ValueAmountError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        AmountError::from(*self).fmt(f)
    }
}

impl std::error::Error for ValueAmountError {}

fn entries(entries: Vec<ValueEntry>) -> Vec<Entry> {
    entries
        .into_iter()
        .map(|entry| Entry {
            share: parse_share(&entry.share),
            fee: entry.fee,
        })
        .collect()
}

/// The part of each recipient entry of `payment`, in millisats. The crate
/// function `musicindex_value::amount::split_amount` gives the rules
/// (musicindex ADR 0114).
///
/// # Errors
///
/// [`ValueAmountError`] when an app percent or a `remotePercentage` is not
/// valid.
#[uniffi::export]
pub fn split_amount(payment: ValuePayment) -> Result<ValueParts, ValueAmountError> {
    let payment = Payment {
        amount_msat: payment.amount_msat,
        app_percents: payment.app_percents,
        episode: entries(payment.episode),
        songs: payment
            .songs
            .into_iter()
            .map(|song| SongBlock {
                remote_percentage: song.remote_percentage,
                entries: entries(song.entries),
            })
            .collect(),
    };
    let parts = amount::split_amount(&payment)?;
    Ok(ValueParts {
        app: parts.app,
        episode: parts.episode,
        songs: parts.songs,
    })
}

/// The percentage of each recipient of one value block, from the text of each
/// `split` attribute. The crate function `musicindex_value::percentages`
/// gives the rules (musicindex ADR 0075 R-VALUE-5). `None` is a share that is
/// not valid, or a block with a share total of 0.
#[uniffi::export]
#[must_use]
pub fn percentages(shares: Vec<String>) -> Vec<Option<f64>> {
    let shares: Vec<Option<f64>> = shares.into_iter().map(|text| parse_share(&text)).collect();
    musicindex_value::percentages(&shares)
}

/// The part `msat` rounded down to a full sat, for a payment method with no
/// millisats. A part below 1 sat gives 0. The crate function
/// `musicindex_value::amount::whole_sats` gives the rule (musicindex ADR 0114
/// R-AMOUNT-1 item 3).
#[uniffi::export]
#[must_use]
pub fn whole_sats(msat: u64) -> u64 {
    amount::whole_sats(msat)
}

/// The short form of a node address or a Nostr public key, for a recipient
/// row. The crate function `musicindex_value::short_address` gives the rule
/// (musicindex ADR 0076 R-ADDRESS-2).
#[uniffi::export]
#[must_use]
pub fn short_address(text: &str) -> String {
    musicindex_value::short_address(text)
}

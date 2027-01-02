//! The rows that compare song part settings (musicindex ADR 0114).
//!
//! Each row gives the results of the payment methods for its context.
//! The preset rows use the fee rules of R-AMOUNT-10.

use crate::amount::{AmountError, Entry, SongMethod, SongPartResult, song_part_result};
use serde::Serialize;
use std::cmp::{Ordering, Reverse};

const PERCENT_TOLERANCE: f64 = 1e-9;
const MAX_PRESET_FEE_PERCENT: f64 = 5.0;
const PRESETS: [(OptionId, f64, bool); 5] = [
    (OptionId::Song99, 99.0, false),
    (OptionId::Song99Fee, 99.0, true),
    (OptionId::Song100Fee, 100.0, true),
    (OptionId::Song95, 95.0, false),
    (OptionId::Song95Fee, 95.0, true),
];

/// The type of show for the preview.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SongContext {
    Episode,
    Live,
}

impl SongContext {
    /// Gives the key for this context.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Episode => "episode",
            Self::Live => "live",
        }
    }

    fn groups(self) -> &'static [AppGroup] {
        match self {
            Self::Episode => &[
                AppGroup::FeesFirst,
                AppGroup::SongPartFirst,
                AppGroup::NoSongPayments,
            ],
            Self::Live => &[AppGroup::FeesFirst, AppGroup::NoSongPayments],
        }
    }
}

/// A group of apps with the same payment method.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AppGroup {
    FeesFirst,
    SongPartFirst,
    NoSongPayments,
}

impl AppGroup {
    /// Gives the key for this group.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::FeesFirst => "fees-first",
            Self::SongPartFirst => "song-part-first",
            Self::NoSongPayments => "no-song-payments",
        }
    }

    fn method(self) -> SongMethod {
        match self {
            Self::FeesFirst => SongMethod::FeesFirst,
            Self::SongPartFirst => SongMethod::SongPartFirst,
            Self::NoSongPayments => SongMethod::NoSongPayments,
        }
    }
}

/// The identifier of a row.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum OptionId {
    InUse,
    #[serde(rename = "song-99")]
    Song99,
    #[serde(rename = "song-99-fee")]
    Song99Fee,
    #[serde(rename = "song-100-fee")]
    Song100Fee,
    #[serde(rename = "song-95")]
    Song95,
    #[serde(rename = "song-95-fee")]
    Song95Fee,
    Other,
}

impl OptionId {
    /// Gives the key for this row.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::InUse => "in-use",
            Self::Song99 => "song-99",
            Self::Song99Fee => "song-99-fee",
            Self::Song100Fee => "song-100-fee",
            Self::Song95 => "song-95",
            Self::Song95Fee => "song-95-fee",
            Self::Other => "other",
        }
    }
}

/// The results of one payment method.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GroupResult {
    pub group: AppGroup,
    pub result: SongPartResult,
    /// Set when the song percent differs from the first group's song percent.
    pub song_differs: bool,
    /// Set for each recipient with a different percent, in input sequence.
    pub recipients_differ: Vec<bool>,
    /// The input position of the tracker that needs the largest boost.
    pub largest_tracker: Option<usize>,
}

/// One row of song part settings and results.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SongOption {
    pub id: OptionId,
    pub song_part: f64,
    /// One fee flag for each recipient, in input sequence.
    pub fees: Vec<bool>,
    /// One tracker flag for each recipient, in input sequence.
    pub tracks: Vec<bool>,
    /// Set when the row has the current settings.
    pub in_use: bool,
    /// Set when the fees take the full boost. The app must prevent a write of these settings.
    pub fees_take_all: bool,
    /// The first group gives the primary result of the row.
    pub groups: Vec<GroupResult>,
}

/// The values to put in the editor.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SongSettings {
    pub song_part: f64,
    pub fees: Vec<bool>,
}

impl SongOption {
    /// Gives the song part and fee flags of this row.
    #[must_use]
    pub fn settings(&self) -> SongSettings {
        SongSettings {
            song_part: self.song_part,
            fees: self.fees.clone(),
        }
    }
}

/// Gives the current row and the available preset rows.
///
/// The tracker positions refer to the input recipients. If none refer to a recipient, each recipient is a tracker.
///
/// # Errors
///
/// Gives [`AmountError::RemotePercentage`] when `song_part` is below 0, above 100 or is not finite.
pub fn song_options(
    recipients: &[Entry],
    song_part: f64,
    trackers: &[usize],
    context: SongContext,
) -> Result<Vec<SongOption>, AmountError> {
    let tracks = tracker_flags(recipients.len(), trackers);
    let mut current = build_row(OptionId::InUse, recipients, song_part, &tracks, context)?;
    let fee_index = preset_fee(recipients, &tracks);
    let mut rows = Vec::with_capacity(1 + PRESETS.len());
    let mut entries = recipients.to_vec();
    for (id, part, with_fee) in PRESETS {
        let fee = if with_fee {
            let Some(index) = fee_index else { continue };
            Some(index)
        } else {
            None
        };
        for (index, entry) in entries.iter_mut().enumerate() {
            entry.fee = fee == Some(index);
        }
        if matches_settings(&current, &entries, part) {
            current.id = id;
        } else {
            rows.push(build_row(id, &entries, part, &tracks, context)?);
        }
    }
    rows.insert(0, current);
    Ok(rows)
}

/// Gives a preview of the settings that the user enters.
///
/// # Errors
///
/// Gives [`AmountError::RemotePercentage`] when `song_part` is below 0, above 100 or is not finite.
pub fn song_option(
    recipients: &[Entry],
    song_part: f64,
    trackers: &[usize],
    context: SongContext,
) -> Result<SongOption, AmountError> {
    let tracks = tracker_flags(recipients.len(), trackers);
    build_row(OptionId::Other, recipients, song_part, &tracks, context)
}

#[allow(
    clippy::float_cmp,
    reason = "the current song part must equal the preset exactly"
)]
fn matches_settings(row: &SongOption, recipients: &[Entry], song_part: f64) -> bool {
    row.song_part == song_part
        && row
            .fees
            .iter()
            .copied()
            .eq(recipients.iter().map(|r| r.fee))
}

fn tracker_flags(len: usize, trackers: &[usize]) -> Vec<bool> {
    let mut tracks = vec![false; len];
    for &index in trackers {
        if let Some(track) = tracks.get_mut(index) {
            *track = true;
        }
    }
    if !tracks.contains(&true) {
        tracks.fill(true);
    }
    tracks
}

fn preset_fee(recipients: &[Entry], tracks: &[bool]) -> Option<usize> {
    let mut smallest = f64::INFINITY;
    let mut selected = None;
    for (index, (entry, tracks)) in recipients.iter().zip(tracks).enumerate() {
        let Some(share) = entry
            .share
            .filter(|share| share.is_finite() && *share > 0.0)
        else {
            continue;
        };
        if *tracks {
            match share.total_cmp(&smallest) {
                Ordering::Less => {
                    smallest = share;
                    selected = Some(index);
                }
                Ordering::Equal => selected = None,
                Ordering::Greater => {}
            }
        }
    }
    let index = selected?;
    let shares: Vec<_> = recipients.iter().map(|entry| entry.share).collect();
    crate::percentages(&shares)[index]
        .filter(|percent| *percent <= MAX_PRESET_FEE_PERCENT)
        .map(|_| index)
}

fn build_row(
    id: OptionId,
    recipients: &[Entry],
    song_part: f64,
    tracks: &[bool],
    context: SongContext,
) -> Result<SongOption, AmountError> {
    let mut groups: Vec<GroupResult> = Vec::new();
    for &group in context.groups() {
        let result = song_part_result(recipients, song_part, group.method())?;
        let largest_tracker = result
            .recipients
            .iter()
            .zip(tracks)
            .enumerate()
            .filter(|(_, (_, tracks))| **tracks)
            .min_by_key(|(_, (recipient, _))| {
                let boost = recipient.smallest_boost_sats;
                (boost.is_some(), Reverse(boost))
            })
            .map(|(index, _)| index);
        let main = groups.first();
        let song_differs =
            main.is_some_and(|first| differs(result.song_percent, first.result.song_percent));
        let recipients_differ = result
            .recipients
            .iter()
            .enumerate()
            .map(|(i, recipient)| {
                main.is_some_and(|first| {
                    differs(recipient.percent, first.result.recipients[i].percent)
                })
            })
            .collect();
        groups.push(GroupResult {
            group,
            result,
            song_differs,
            recipients_differ,
            largest_tracker,
        });
    }
    let fees_take_all = recipients.iter().any(|entry| entry.fee)
        && !differs(
            song_part_result(recipients, 100.0, SongMethod::FeesFirst)?.song_percent,
            0.0,
        );
    Ok(SongOption {
        id,
        song_part,
        fees: recipients.iter().map(|entry| entry.fee).collect(),
        tracks: tracks.to_vec(),
        in_use: id == OptionId::InUse,
        fees_take_all,
        groups,
    })
}

fn differs(left: f64, right: f64) -> bool {
    (left - right).abs() > PERCENT_TOLERANCE
}

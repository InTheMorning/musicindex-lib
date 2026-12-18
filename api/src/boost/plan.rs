//! Split amounts and boost decisions (Rainbrook ADR 0047).
use super::{
    limit::SpendingLimit,
    overrides::{AutoBoostAmount, BoostOverrideTarget},
    pairing::BoostPairing,
    song_record::{DailySongRecord, song_identity},
    status_text::sats,
};
use crate::player::{PlayMoment, boost_threshold_seconds};
use musicindex_relay_client::{
    live_value::{DestinationKind, LiveValueDestination, LiveValuePayload},
    track_display::TrackDisplay,
};
use musicindex_value::{
    amount::{Entry, Payment, split_amount, whole_sats},
    parse_share, percentages,
};
use serde::{Deserialize, Serialize};
/// One part that the app pays
#[derive(Clone, Debug, PartialEq)]
pub struct BoostPart {
    /// The payable destination from the value payload.
    pub destination: LiveValueDestination,
    /// The paid amount in millisats.
    pub msat: i64,
}
impl BoostPart {
    /// Gives the full sats of this part
    #[must_use]
    pub fn sats(&self) -> i64 {
        sats(self.msat)
    }
}
/// One recipient with its percentage and paid amount
#[derive(Clone, Debug, PartialEq)]
pub struct BoostShare {
    /// The payable destination from the value payload.
    pub destination: LiveValueDestination,
    /// The percentage from the shares method.
    pub percent: f64,
    /// The paid amount in millisats.
    pub msat: i64,
}
impl BoostShare {
    /// Gives the full sats of this share
    #[must_use]
    pub fn sats(&self) -> i64 {
        sats(self.msat)
    }
}
/// Divides the amount with the shared value functions
#[must_use]
#[expect(
    clippy::missing_panics_doc,
    reason = "each part is bounded by the checked signed payment amount"
)]
pub fn boost_shares(amount_sats: i64, destinations: &[LiveValueDestination]) -> Vec<BoostShare> {
    let Some(amount) = amount_sats
        .checked_mul(1000)
        .filter(|v| *v > 0)
        .and_then(|v| u64::try_from(v).ok())
    else {
        return Vec::new();
    };
    let shares: Vec<_> = destinations
        .iter()
        .map(|d| parse_share(&d.split.to_string()))
        .collect();
    let payment = Payment {
        amount_msat: amount,
        episode: destinations
            .iter()
            .zip(&shares)
            .map(|(d, share)| Entry {
                share: *share,
                fee: d.fee,
            })
            .collect(),
        ..Payment::default()
    };
    let Ok(divided) = split_amount(&payment) else {
        return Vec::new();
    };
    destinations
        .iter()
        .zip(divided.episode)
        .zip(percentages(&shares))
        .map(|((d, msat), percent)| {
            let paid = match d.kind {
                DestinationKind::Node { .. } => msat,
                DestinationKind::LightningAddress { .. } => whole_sats(msat) * 1000,
            };
            BoostShare {
                destination: d.clone(),
                percent: percent.unwrap_or(0.0),
                msat: i64::try_from(paid).expect("a part does not exceed the signed amount"),
            }
        })
        .collect()
}
/// Gives only the parts with a positive paid amount
#[must_use]
pub fn boost_parts(amount_sats: i64, destinations: &[LiveValueDestination]) -> Vec<BoostPart> {
    boost_shares(amount_sats, destinations)
        .into_iter()
        .filter(|v| v.msat > 0)
        .map(|v| BoostPart {
            destination: v.destination,
            msat: v.msat,
        })
        .collect()
}
/// The reason that a boost does not pay
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BoostSkipReason {
    Disabled,
    OutOfScope,
    NoTrack,
    NoPayload,
    AlreadyPaid,
    SongPaidToday,
    Never { target: BoostOverrideTarget },
    TooShort { minimum_seconds: i64 },
    OverDailyLimit { remaining_sats: i64 },
    NothingToPay,
}
/// A payload and parts to pay, or a skip reason
#[derive(Clone, Debug, PartialEq)]
#[expect(
    clippy::large_enum_variant,
    reason = "a decision is a short return value, and a box would change the public type"
)]
pub enum BoostDecision {
    Pay {
        payload: LiveValuePayload,
        parts: Vec<BoostPart>,
    },
    Skip(BoostSkipReason),
}
/// The current manual target supplied by the app
#[derive(Clone, Debug, PartialEq)]
pub enum ManualBoostTarget {
    Station(TrackDisplay),
    OnDemand {
        title: String,
        artist: String,
        payload: LiveValuePayload,
    },
}
/// Decides a station boost in the Swift rule sequence
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "the task preserves the Swift decision arguments"
)]
pub fn decide(
    enabled: bool,
    amount_sats: i64,
    track: Option<&TrackDisplay>,
    pairing: &BoostPairing,
    paid_blocks: &[String],
    limit: &SpendingLimit,
    day: &str,
    played_seconds: f64,
    minimum_play_seconds: i64,
    in_scope: bool,
    paid_songs: Option<&DailySongRecord>,
) -> BoostDecision {
    if !enabled {
        return BoostDecision::Skip(BoostSkipReason::Disabled);
    }
    if !in_scope {
        return BoostDecision::Skip(BoostSkipReason::OutOfScope);
    }
    let Some(track) = track else {
        return BoostDecision::Skip(BoostSkipReason::NoTrack);
    };
    let Some(payload) = pairing.payload(track) else {
        return BoostDecision::Skip(BoostSkipReason::NoPayload);
    };
    if let Some(reason) = paid_reason(&payload, paid_blocks, paid_songs, day) {
        return BoostDecision::Skip(reason);
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "the Swift comparison uses Double seconds"
    )]
    let minimum = minimum_play_seconds as f64;
    if minimum_play_seconds > 0
        && played_seconds
            .partial_cmp(&minimum)
            .is_none_or(std::cmp::Ordering::is_lt)
    {
        return BoostDecision::Skip(BoostSkipReason::TooShort {
            minimum_seconds: minimum_play_seconds,
        });
    }
    automatic_payment(amount_sats, payload, limit, day)
}
/// Decides an on-demand boost with the shared play threshold
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "the task preserves the Swift decision arguments"
)]
pub fn decide_on_demand(
    enabled: bool,
    amount: &AutoBoostAmount,
    payload: Option<&LiveValuePayload>,
    paid_blocks: &[String],
    limit: &SpendingLimit,
    day: &str,
    moment: &PlayMoment,
    minimum_play_seconds: i64,
    paid_songs: Option<&DailySongRecord>,
) -> BoostDecision {
    if !enabled {
        return BoostDecision::Skip(BoostSkipReason::Disabled);
    }
    let amount_sats = match amount {
        AutoBoostAmount::NotPermitted => return BoostDecision::Skip(BoostSkipReason::OutOfScope),
        AutoBoostAmount::Never { target } => {
            return BoostDecision::Skip(BoostSkipReason::Never {
                target: target.clone(),
            });
        }
        AutoBoostAmount::Amount { sats } => *sats,
    };
    let Some(payload) = payload else {
        return BoostDecision::Skip(BoostSkipReason::NoPayload);
    };
    if let Some(reason) = paid_reason(payload, paid_blocks, paid_songs, day) {
        return BoostDecision::Skip(reason);
    }
    let threshold = boost_threshold_seconds(moment.duration_seconds, minimum_play_seconds);
    if moment
        .played_seconds
        .partial_cmp(&threshold)
        .is_none_or(std::cmp::Ordering::is_lt)
    {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the threshold is nonnegative and comes from an i64 setting"
        )]
        let minimum_seconds = threshold.ceil() as i64;
        return BoostDecision::Skip(BoostSkipReason::TooShort { minimum_seconds });
    }
    automatic_payment(amount_sats, payload.clone(), limit, day)
}
fn paid_reason(
    payload: &LiveValuePayload,
    paid_blocks: &[String],
    paid_songs: Option<&DailySongRecord>,
    day: &str,
) -> Option<BoostSkipReason> {
    if paid_blocks.contains(&payload.block_guid) {
        return Some(BoostSkipReason::AlreadyPaid);
    }
    if paid_songs
        .zip(song_identity(payload))
        .is_some_and(|(record, id)| record.contains(&id, day))
    {
        return Some(BoostSkipReason::SongPaidToday);
    }
    None
}
fn automatic_payment(
    amount: i64,
    payload: LiveValuePayload,
    limit: &SpendingLimit,
    day: &str,
) -> BoostDecision {
    if !limit.permits(amount, day)
        && let Some(remaining_sats) = limit.remaining(day)
    {
        return BoostDecision::Skip(BoostSkipReason::OverDailyLimit { remaining_sats });
    }
    payment(amount, payload)
}
fn payment(amount: i64, payload: LiveValuePayload) -> BoostDecision {
    let parts = boost_parts(amount, &payload.destinations);
    if parts.is_empty() {
        BoostDecision::Skip(BoostSkipReason::NothingToPay)
    } else {
        BoostDecision::Pay { payload, parts }
    }
}
/// Decides a manual boost without automatic limits or paid records
#[must_use]
pub fn decide_manual(
    amount_sats: i64,
    target: Option<&ManualBoostTarget>,
    pairing: &BoostPairing,
) -> BoostDecision {
    let payload = match target {
        None => return BoostDecision::Skip(BoostSkipReason::NoTrack),
        Some(ManualBoostTarget::Station(track)) => pairing.payload(track),
        Some(ManualBoostTarget::OnDemand { payload, .. }) => {
            payload.is_payable.then(|| payload.clone())
        }
    };
    payload.map_or(BoostDecision::Skip(BoostSkipReason::NoPayload), |p| {
        payment(amount_sats, p)
    })
}

//! Boost preview, fee estimate and sheet texts (Rainbrook ADR 0047 and ADR 0048).
//!
//! The preview uses the shared split amounts. The app draws the sheet and pays the parts.
use super::{
    history::CAPACITY,
    overrides::{AMOUNT_RANGE, BoostOverrideChoice, BoostOverrideTarget},
    plan::{BoostPart, BoostShare, ManualBoostTarget, boost_shares},
};
use musicindex_language::{
    Language, Message, Value,
    number::{Rounding, decimal},
};
use musicindex_relay_client::live_value::{EpisodePart, LiveValueDestination};

/// Gives the routing fee estimate of the paid parts in sats
#[must_use]
pub fn routing_fee_sats(parts: &[BoostPart]) -> i64 {
    let fee_msat = parts.iter().filter(|p| p.msat > 0).fold(0_u128, |sum, p| {
        sum.saturating_add(1000 + u128::try_from(p.msat / 1_000_000).unwrap_or(0))
    });
    i64::try_from(fee_msat.div_ceil(1000)).unwrap_or(i64::MAX)
}
/// The shares and routing fee estimate before Send
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ManualBoostPreview {
    pub shares: Vec<BoostShare>,
    pub routing_fee_sats: i64,
}
impl ManualBoostPreview {
    /// Makes the preview for one amount and its destinations
    ///
    /// # Examples
    /// ```
    /// use musicindex_api::boost::ManualBoostPreview;
    /// let preview = ManualBoostPreview::new(100, &[], None);
    /// assert!(preview.shares.is_empty());
    /// assert_eq!(preview.routing_fee_sats, 0);
    /// ```
    #[must_use]
    pub fn new(
        amount_sats: i64,
        destinations: &[LiveValueDestination],
        episode_part: Option<&EpisodePart>,
    ) -> Self {
        let shares = boost_shares(amount_sats, destinations, episode_part);
        let parts: Vec<_> = shares
            .iter()
            .filter(|s| s.msat > 0)
            .map(|s| BoostPart {
                destination: s.destination.clone(),
                msat: s.msat,
            })
            .collect();
        Self {
            routing_fee_sats: routing_fee_sats(&parts),
            shares,
        }
    }
}
/// Gives the Send button text
#[must_use]
pub fn send_button(amount_sats: i64, language: Language) -> String {
    language.text(
        Message::BoostSendButton,
        &[("sats", Value::Count(amount_sats))],
    )
}
/// Gives the routing fee estimate text
#[must_use]
pub fn routing_fee_estimate(preview: &ManualBoostPreview, language: Language) -> String {
    let count =
        i64::try_from(preview.shares.iter().filter(|s| s.msat > 0).count()).unwrap_or(i64::MAX);
    language.text(
        Message::BoostRoutingFeeEstimate,
        &[
            ("fee", Value::Count(preview.routing_fee_sats)),
            ("count", Value::Count(count)),
        ],
    )
}
/// Gives the payment list footer
#[must_use]
pub fn payments_footer(target: &ManualBoostTarget, amount_sats: i64, language: Language) -> String {
    let name = match target {
        ManualBoostTarget::Station(track) => track
            .album
            .as_deref()
            .filter(|a| !a.is_empty())
            .unwrap_or(&track.title),
        ManualBoostTarget::OnDemand { title, .. } => title,
    };
    language.text(
        Message::BoostPaymentsFooter,
        &[
            ("name", Value::Text(name)),
            ("sats", Value::Count(amount_sats)),
        ],
    )
}
/// Gives the auto-boost settings value
#[must_use]
pub fn auto_boost_settings_value(enabled: bool, amount_sats: i64, language: Language) -> String {
    if enabled {
        language.text(
            Message::BoostSettingsOn,
            &[("sats", Value::Count(amount_sats))],
        )
    } else {
        language.text(Message::BoostSettingsOff, &[])
    }
}
/// Gives the override title for the target
#[must_use]
pub fn override_title(target: &BoostOverrideTarget, language: Language) -> String {
    let message = match target {
        BoostOverrideTarget::Release { .. } => Message::BoostOverrideRelease,
        BoostOverrideTarget::Station { .. } => Message::BoostOverrideStation,
    };
    language.text(message, &[])
}
/// Gives the override choice text
#[must_use]
pub fn override_value(choice: Option<&BoostOverrideChoice>, language: Language) -> String {
    match choice {
        Some(BoostOverrideChoice::Amount { sats }) => {
            language.text(Message::CountSat, &[("count", Value::Count(*sats))])
        }
        Some(BoostOverrideChoice::Never) => language.text(Message::BoostOverrideNever, &[]),
        None => language.text(Message::BoostOverrideDefault, &[]),
    }
}
/// Gives the auto-boost settings footer
#[must_use]
pub fn auto_boost_footer(language: Language) -> String {
    language.text(Message::BoostAutoBoostFooter, &[])
}
/// Gives the boost history footer
#[must_use]
pub fn history_footer(language: Language) -> String {
    language.text(
        Message::BoostHistoryFooter,
        &[(
            "count",
            Value::Count(i64::try_from(CAPACITY).unwrap_or(i64::MAX)),
        )],
    )
}
/// Gives the error text for an invalid amount
#[must_use]
pub fn amount_range_text(language: Language) -> String {
    language.text(
        Message::BoostAmountRange,
        &[
            ("minimum", Value::Count(*AMOUNT_RANGE.start())),
            ("maximum", Value::Count(*AMOUNT_RANGE.end())),
        ],
    )
}

#[expect(
    clippy::cast_precision_loss,
    reason = "the iPhone converts millisats to Double before division"
)]
fn fractional_sats(msat: i64) -> f64 {
    msat as f64 / 1000.0
}

/// Formats a millisat value in sats with up to three decimal digits
pub(crate) fn sats_number(msat: i64, language: Language) -> String {
    decimal(fractional_sats(msat), 0, 3, Rounding::HalfEven, language)
}
/// Formats a millisat value in sats with its unit
///
/// # Examples
/// ```
/// use musicindex_api::boost::sheet::sats_label;
/// use musicindex_language::Language;
/// assert_eq!(sats_label(1000, Language::En), "1 sat");
/// assert_eq!(sats_label(42_750, Language::En), "42.75 sats");
/// ```
#[must_use]
pub fn sats_label(msat: i64, language: Language) -> String {
    language.text(
        Message::CountSat,
        &[(
            "count",
            Value::Decimal {
                value: fractional_sats(msat),
                minimum: 0,
                maximum: 3,
                rounding: Rounding::HalfEven,
            },
        )],
    )
}

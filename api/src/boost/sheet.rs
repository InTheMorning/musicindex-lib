//! Boost preview, fee estimate and sheet texts (Rainbrook ADR 0047 and ADR 0048).
//!
//! The preview uses the shared split amounts. The app draws the sheet and pays the parts.
use super::{
    noun,
    overrides::{AMOUNT_RANGE, BoostOverrideChoice, BoostOverrideTarget},
    plan::{BoostPart, BoostShare, ManualBoostTarget, boost_shares},
};
use musicindex_language::{
    Language,
    number::{Rounding, decimal, grouped},
};
use musicindex_relay_client::live_value::LiveValueDestination;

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
    /// let preview = ManualBoostPreview::new(100, &[]);
    /// assert!(preview.shares.is_empty());
    /// assert_eq!(preview.routing_fee_sats, 0);
    /// ```
    #[must_use]
    pub fn new(amount_sats: i64, destinations: &[LiveValueDestination]) -> Self {
        let shares = boost_shares(amount_sats, destinations);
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
pub fn send_button(amount_sats: i64) -> String {
    format!("Send {amount_sats} {}", noun(amount_sats, "sat", "sats"))
}
/// Gives the routing fee estimate text
#[must_use]
pub fn routing_fee_estimate(preview: &ManualBoostPreview) -> String {
    let count =
        i64::try_from(preview.shares.iter().filter(|s| s.msat > 0).count()).unwrap_or(i64::MAX);
    let fee = preview.routing_fee_sats;
    format!(
        "Routing fees are extra: about {fee} {} for {count} {}.",
        noun(fee, "sat", "sats"),
        noun(count, "payment", "payments")
    )
}
/// Gives the payment list footer
#[must_use]
pub fn payments_footer(target: &ManualBoostTarget, amount_sats: i64) -> String {
    let name = match target {
        ManualBoostTarget::Station(track) => track
            .album
            .as_deref()
            .filter(|a| !a.is_empty())
            .unwrap_or(&track.title),
        ManualBoostTarget::OnDemand { title, .. } => title,
    };
    format!(
        "The split of {name} for {amount_sats} {}.",
        noun(amount_sats, "sat", "sats")
    )
}
/// Gives the auto-boost settings value
#[must_use]
pub fn auto_boost_settings_value(enabled: bool, amount_sats: i64) -> String {
    if enabled {
        format!("On, {amount_sats} {}", noun(amount_sats, "sat", "sats"))
    } else {
        "Off".into()
    }
}
/// Gives the override title for the target
#[must_use]
pub fn override_title(target: &BoostOverrideTarget) -> &'static str {
    match target {
        BoostOverrideTarget::Release { .. } => "For this release",
        BoostOverrideTarget::Station { .. } => "For this station",
    }
}
/// Gives the override choice text
#[must_use]
pub fn override_value(choice: Option<&BoostOverrideChoice>) -> String {
    match choice {
        Some(BoostOverrideChoice::Amount { sats }) => {
            format!("{sats} {}", noun(*sats, "sat", "sats"))
        }
        Some(BoostOverrideChoice::Never) => "Never".into(),
        None => "Default".into(),
    }
}
/// The auto-boost settings footer
pub const AUTO_BOOST_FOOTER: &str =
    "The amount, the daily limit and the minimum play time are in Auto-boost settings.";
/// The boost history footer
pub const HISTORY_FOOTER: &str =
    "The app keeps the last 200 boosts. A tap on a boost shows each payment.";
/// Gives the error text for an invalid amount
#[must_use]
pub fn amount_range_text() -> String {
    format!(
        "Enter {} to {} sats.",
        grouped(*AMOUNT_RANGE.start(), Language::En),
        grouped(*AMOUNT_RANGE.end(), Language::En)
    )
}
/// Gives the sats of a millisat amount with 0 to 3 decimals, in the `en_US` form
#[expect(
    clippy::cast_precision_loss,
    reason = "the iPhone converts millisats to Double before division"
)]
pub(crate) fn sats_number(msat: i64) -> String {
    decimal(msat as f64 / 1000.0, 0, 3, Rounding::HalfEven, Language::En)
}
/// Gives the sats of a millisat amount with its word: "1 sat", "42.75 sats" or "5,000 sats"
///
/// Only 1000 msat gives the singular word.
///
/// # Examples
/// ```
/// use musicindex_api::boost::sheet::sats_label;
/// assert_eq!(sats_label(1000), "1 sat");
/// assert_eq!(sats_label(42_750), "42.75 sats");
/// ```
#[must_use]
pub fn sats_label(msat: i64) -> String {
    format!(
        "{} {}",
        sats_number(msat),
        if msat == 1000 { "sat" } else { "sats" }
    )
}

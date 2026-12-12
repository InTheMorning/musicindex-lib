//! Override choices and edits (Rainbrook ADR 0047).
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

/// The accepted boost amount in sats
pub const AMOUNT_RANGE: RangeInclusive<i64> = 1..=100_000;
/// An override target supplied by the app
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BoostOverrideTarget {
    Release { feed_guid: String },
    Station { id: String },
}
/// The choice for one target
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BoostOverrideChoice {
    Amount { sats: i64 },
    Never,
}
/// One stored override
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BoostOverride {
    /// The override target supplied by the app.
    pub target: BoostOverrideTarget,
    /// The target name supplied by the app.
    pub name: String,
    /// The selected override amount or Never.
    pub choice: BoostOverrideChoice,
}
/// The selected amount or the reason that prevents it
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AutoBoostAmount {
    Amount { sats: i64 },
    NotPermitted,
    Never { target: BoostOverrideTarget },
}
/// Keeps only overrides with a valid amount
#[must_use]
pub fn valid_overrides(overrides: &[BoostOverride]) -> Vec<BoostOverride> {
    overrides
        .iter()
        .filter(|v| match v.choice {
            BoostOverrideChoice::Amount { sats } => AMOUNT_RANGE.contains(&sats),
            BoostOverrideChoice::Never => true,
        })
        .cloned()
        .collect()
}
/// Edits the first matching target and preserves its list position
#[must_use]
pub fn set_override(
    overrides: &[BoostOverride],
    choice: Option<BoostOverrideChoice>,
    target: BoostOverrideTarget,
    name: String,
) -> Option<Vec<BoostOverride>> {
    if let Some(BoostOverrideChoice::Amount { sats }) = &choice
        && !AMOUNT_RANGE.contains(sats)
    {
        return None;
    }
    let mut values = valid_overrides(overrides);
    if let Some(index) = values.iter().position(|v| v.target == target) {
        if let Some(choice) = choice {
            values[index] = BoostOverride {
                target,
                name,
                choice,
            };
        } else {
            values.remove(index);
        }
    } else if let Some(choice) = choice {
        values.push(BoostOverride {
            target,
            name,
            choice,
        });
    }
    Some(values)
}
/// Selects the release override, station override, or default amount
#[must_use]
pub fn override_amount(
    overrides: &[BoostOverride],
    permitted: bool,
    release: Option<&BoostOverrideTarget>,
    station: Option<&BoostOverrideTarget>,
    default_amount: i64,
) -> AutoBoostAmount {
    if !permitted {
        return AutoBoostAmount::NotPermitted;
    }
    let values = valid_overrides(overrides);
    for target in [
        release.filter(|v| matches!(v, BoostOverrideTarget::Release { .. })),
        station.filter(|v| matches!(v, BoostOverrideTarget::Station { .. })),
    ]
    .into_iter()
    .flatten()
    {
        if let Some(v) = values.iter().find(|v| &v.target == target) {
            return match v.choice {
                BoostOverrideChoice::Amount { sats } => AutoBoostAmount::Amount { sats },
                BoostOverrideChoice::Never => AutoBoostAmount::Never {
                    target: target.clone(),
                },
            };
        }
    }
    AutoBoostAmount::Amount {
        sats: default_amount,
    }
}
/// Gives the release target of an on-demand item
#[must_use]
pub fn on_demand_target(feed_guid: String) -> BoostOverrideTarget {
    BoostOverrideTarget::Release { feed_guid }
}

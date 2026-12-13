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
/// The accepted stored overrides and the need to write the list again.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct StoredOverrides {
    /// The accepted overrides in their stored sequence.
    pub overrides: Vec<BoostOverride>,
    /// The flag is set if the read removed an element.
    pub rewrite: bool,
}

#[derive(Serialize)]
struct StoredOverride {
    target: StoredTarget,
    name: String,
    choice: StoredChoice,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
enum StoredTarget {
    Release {
        #[serde(rename = "feedGuid")]
        feed_guid: String,
    },
    Station {
        id: String,
    },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
enum StoredChoice {
    Amount { _0: i64 },
    Never {},
}

fn station_uuid(id: &str) -> Option<String> {
    (id.len() == 36
        && id.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        }))
    .then(|| id.to_ascii_uppercase())
}

/// Reads a JSON number as `JSONDecoder` reads an `Int64`: an integer, or a
/// fraction or exponent form with a whole value in the range of `i64`.
fn stored_integer(value: &serde_json::Value) -> Option<i64> {
    const LIMIT: f64 = 9_223_372_036_854_775_808.0;
    value.as_i64().or_else(|| {
        let number = value.as_f64()?;
        (number.fract() == 0.0 && (-LIMIT..LIMIT).contains(&number)).then(|| {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "the value is whole and in the range of i64"
            )]
            let whole = number as i64;
            whole
        })
    })
}

fn read_override(value: &serde_json::Value) -> Option<BoostOverride> {
    let object = value.as_object()?;
    let target = object.get("target")?.as_object()?;
    let target = match (target.get("release"), target.get("station")) {
        (Some(release), None) => BoostOverrideTarget::Release {
            feed_guid: release.as_object()?.get("feedGuid")?.as_str()?.into(),
        },
        (None, Some(station)) => BoostOverrideTarget::Station {
            id: station_uuid(station.as_object()?.get("id")?.as_str()?)?,
        },
        _ => return None,
    };
    let choice = object.get("choice")?.as_object()?;
    let choice = match (choice.get("amount"), choice.get("never")) {
        (Some(amount), None) => BoostOverrideChoice::Amount {
            sats: stored_integer(amount.as_object()?.get("_0")?)?,
        },
        (None, Some(never)) if never.is_object() => BoostOverrideChoice::Never,
        _ => return None,
    };
    Some(BoostOverride {
        target,
        name: object.get("name")?.as_str()?.into(),
        choice,
    })
}

/// Reads the iPhone JSON format (Rainbrook ADR 0047 §Overrides and ADR 0048 item 29).
#[must_use]
pub fn read_overrides(bytes: &[u8]) -> StoredOverrides {
    let Ok(serde_json::Value::Array(elements)) = serde_json::from_slice(bytes) else {
        return StoredOverrides::default();
    };
    let decoded: Vec<_> = elements.iter().filter_map(read_override).collect();
    let overrides = valid_overrides(&decoded);
    StoredOverrides {
        rewrite: overrides.len() != elements.len(),
        overrides,
    }
}

/// Writes the iPhone JSON format, or gives None for an invalid station UUID.
#[must_use]
pub fn write_overrides(overrides: &[BoostOverride]) -> Option<Vec<u8>> {
    let stored = overrides
        .iter()
        .map(|value| {
            Some(StoredOverride {
                target: match &value.target {
                    BoostOverrideTarget::Release { feed_guid } => StoredTarget::Release {
                        feed_guid: feed_guid.clone(),
                    },
                    BoostOverrideTarget::Station { id } => StoredTarget::Station {
                        id: station_uuid(id)?,
                    },
                },
                name: value.name.clone(),
                choice: match value.choice {
                    BoostOverrideChoice::Amount { sats } => StoredChoice::Amount { _0: sats },
                    BoostOverrideChoice::Never => StoredChoice::Never {},
                },
            })
        })
        .collect::<Option<Vec<_>>>()?;
    serde_json::to_vec(&stored).ok()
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

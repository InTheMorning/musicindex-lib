//! Boost route rows and segments (Rainbrook ADR 0048 and musicindex ADR 0082).
//!
//! Groups keep zero payments. Segments use positive percentages and put fees after recipients.
//! Number texts use the `en_US` form.
use super::{plan::BoostShare, record::nonblank, sheet::sats_number};
use musicindex_language::{
    Language,
    number::{Rounding, decimal},
};
use musicindex_relay_client::live_value::DestinationKind;
use std::cmp::Ordering;

/// One route with its address and texts
#[derive(Clone, Debug, PartialEq)]
pub struct RouteRow {
    pub share: BoostShare,
    pub name: String,
    pub full_address: String,
    pub short_address: String,
    pub type_text: String,
    pub shares_text: String,
    pub fee: bool,
    pub fraction: f64,
    pub percentage_text: String,
    pub sats_text: String,
    pub fee_text: Option<String>,
}
fn percentage(value: f64) -> String {
    format!(
        "{}\u{a0}%",
        decimal(value, 1, 1, Rounding::HalfUp, Language::En)
    )
}
impl RouteRow {
    fn new(share: &BoostShare, total: f64) -> Self {
        let (full_address, short_address, type_text) = match &share.destination.kind {
            DestinationKind::Node { pubkey } => (
                pubkey.clone(),
                musicindex_value::short_address(pubkey),
                "Lightning node",
            ),
            DestinationKind::LightningAddress { name, host } => {
                let address = format!("{name}@{host}");
                (address.clone(), address, "Lightning address")
            }
        };
        let name = share
            .destination
            .name
            .as_deref()
            .and_then(nonblank)
            .unwrap_or(&full_address)
            .into();
        let percentage_text = percentage(share.percent);
        Self {
            share: share.clone(),
            name,
            full_address,
            short_address,
            type_text: type_text.into(),
            shares_text: format!(
                "Shares: {} of {}",
                decimal(
                    share.destination.split,
                    0,
                    2,
                    Rounding::HalfEven,
                    Language::En
                ),
                decimal(total, 0, 2, Rounding::HalfEven, Language::En)
            ),
            fee: share.destination.fee,
            fraction: share.percent / 100.0,
            fee_text: share
                .destination
                .fee
                .then(|| format!("{percentage_text} of the total")),
            percentage_text,
            sats_text: sats_number(share.msat),
        }
    }
}
/// One bar segment with its route rows
#[derive(Clone, Debug, PartialEq)]
pub struct RouteSegment {
    pub name: String,
    pub rows: Vec<RouteRow>,
    pub is_other: bool,
    pub fraction: f64,
    pub fee: bool,
}
impl RouteSegment {
    fn new(name: String, rows: Vec<RouteRow>, is_other: bool) -> Self {
        Self {
            name,
            fraction: rows.iter().fold(0.0, |sum, row| sum + row.fraction),
            fee: !is_other && rows.first().is_some_and(|r| r.fee),
            rows,
            is_other,
        }
    }
}
/// One route group with its empty text
#[derive(Clone, Debug, PartialEq)]
pub struct RouteGroup {
    pub title: String,
    pub rows: Vec<RouteRow>,
    pub empty_text: String,
}
/// The route model of one boost sheet
#[derive(Clone, Debug, PartialEq)]
pub struct BoostRoutes {
    pub segments: Vec<RouteSegment>,
    pub accessibility_name: String,
    pub names_line: String,
    pub groups: Vec<RouteGroup>,
}
impl BoostRoutes {
    /// Makes the route model from the initial shares
    ///
    /// # Examples
    /// ```
    /// use musicindex_api::boost::BoostRoutes;
    /// let routes = BoostRoutes::new(&[]);
    /// assert!(routes.segments.is_empty());
    /// assert_eq!(routes.groups[0].empty_text, "No recipients.");
    /// ```
    #[must_use]
    pub fn new(shares: &[BoostShare]) -> Self {
        let total = shares.iter().fold(0.0, |sum, s| sum + s.destination.split);
        let rows: Vec<_> = shares.iter().map(|s| RouteRow::new(s, total)).collect();
        let mut by_share: Vec<_> = rows.iter().collect();
        by_share.sort_by(|a, b| larger_first(a.share.destination.split, b.share.destination.split));
        let groups = [
            ("Recipients", false, "No recipients."),
            ("Fees", true, "No fees."),
        ]
        .into_iter()
        .map(|(title, fee, empty)| RouteGroup {
            title: title.into(),
            rows: by_share
                .iter()
                .filter(|r| r.fee == fee)
                .map(|r| (*r).clone())
                .collect(),
            empty_text: empty.into(),
        })
        .collect();
        let positive: Vec<_> = rows
            .iter()
            .enumerate()
            .filter(|(_, r)| r.share.percent > 0.0)
            .map(|(i, _)| i)
            .collect();
        let mut largest = positive.clone();
        largest.sort_by(|a, b| larger_first(rows[*a].share.percent, rows[*b].share.percent));
        let ordered: Vec<_> = largest
            .iter()
            .filter(|i| !rows[**i].fee)
            .chain(largest.iter().filter(|i| rows[**i].fee))
            .copied()
            .collect();
        let mut named = Vec::new();
        let mut rest = positive
            .iter()
            .fold(0.0, |sum, i| sum + rows[*i].share.percent);
        for i in &largest {
            if named.len() == 20 || (rest <= 10.0 && rows[*i].share.percent < 5.0) {
                break;
            }
            named.push(*i);
            rest -= rows[*i].share.percent;
        }
        if positive.len() - named.len() == 1 {
            named.clone_from(&positive);
        }
        let mut segments: Vec<_> = ordered
            .iter()
            .filter(|i| named.contains(i))
            .map(|i| RouteSegment::new(rows[*i].name.clone(), vec![rows[*i].clone()], false))
            .collect();
        let other: Vec<_> = ordered
            .iter()
            .filter(|i| !named.contains(i))
            .map(|i| rows[*i].clone())
            .collect();
        if !other.is_empty() {
            segments.push(RouteSegment::new("Other".into(), other, true));
        }
        let accessibility_name = ordered
            .iter()
            .map(|i| {
                let row = &rows[*i];
                format!(
                    "{} {}{}",
                    row.name,
                    row.percentage_text,
                    if row.fee { " fee" } else { "" }
                )
            })
            .collect::<Vec<_>>()
            .join(" · ");
        let names_line = names_line(&rows, &largest, &named, &ordered);
        Self {
            segments,
            accessibility_name,
            names_line,
            groups,
        }
    }
}

/// Puts the larger value first, and keeps equal values in their sequence.
///
/// NaN is after each number, so that the order is total and the sort cannot panic (R-IO-3).
fn larger_first(left: f64, right: f64) -> Ordering {
    match (left.is_nan(), right.is_nan()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => right.partial_cmp(&left).unwrap_or(Ordering::Equal),
    }
}

fn names_line(rows: &[RouteRow], largest: &[usize], named: &[usize], ordered: &[usize]) -> String {
    let line_indices: Vec<_> = largest
        .iter()
        .filter(|i| named.contains(i))
        .take(3)
        .copied()
        .collect();
    let mut line: Vec<_> = ordered
        .iter()
        .filter(|i| line_indices.contains(i))
        .map(|i| {
            let row = &rows[*i];
            format!(
                "{} {}",
                row.name.split('@').next().unwrap_or(&row.name),
                row.percentage_text
            )
        })
        .collect();
    let remaining: Vec<_> = ordered
        .iter()
        .filter(|i| !line_indices.contains(i))
        .collect();
    if !remaining.is_empty() {
        let percent = remaining
            .iter()
            .fold(0.0, |sum, i| sum + rows[**i].share.percent);
        line.push(format!("{} more {}", remaining.len(), percentage(percent)));
    }
    line.join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn percent_text_cases() {
        let file: Value =
            serde_json::from_str(include_str!("../../../value/cases/percentages-cases.json"))
                .expect("the percentage cases file is JSON");
        let cases = file["percent_text_cases"]
            .as_array()
            .expect("the percent text cases are an array");
        assert!(
            !cases.is_empty(),
            "musicindex ADR 0082 R-ROUTES-4 item 4: no cases"
        );

        for case in cases {
            let expected = case["text"].as_str().expect("each case has text");
            let actual = percentage(case["percent"].as_f64().expect("each case has a percent"));
            assert_eq!(
                actual, expected,
                "musicindex ADR 0082 R-ROUTES-4 item 4: percent {}",
                case["percent"]
            );
        }
    }

    #[test]
    fn nan_splits_sort_last_without_a_panic() {
        let mut values: Vec<f64> = (0..100)
            .map(|i| match i % 5 {
                0 => f64::NAN,
                1 => f64::NEG_INFINITY,
                _ => f64::from(i % 7),
            })
            .collect();
        values.sort_by(|a, b| larger_first(*a, *b));
        let numbers = values.iter().take_while(|v| !v.is_nan()).count();
        assert!(values[numbers..].iter().all(|v| v.is_nan()));
        assert!(values[..numbers].windows(2).all(|w| w[0] >= w[1]));
        assert!(values[numbers - 1].is_infinite() && values[numbers - 1].is_sign_negative());
    }
}

//! Boost route rows and segments (Rainbrook ADR 0048 and musicindex ADR 0082).
//!
//! Groups keep zero payments. Segments use positive percentages and put fees after recipients.
use super::{plan::BoostShare, record::nonblank, sheet::sats_number};
use musicindex_language::{Language, Message, Rounding, Value, number::percent};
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
impl RouteRow {
    fn new(share: &BoostShare, total: f64, language: Language) -> Self {
        let (full_address, short_address, type_text) = match &share.destination.kind {
            DestinationKind::Node { pubkey } => (
                pubkey.clone(),
                musicindex_value::short_address(pubkey),
                Message::BoostRouteNode,
            ),
            DestinationKind::LightningAddress { name, host } => {
                let address = format!("{name}@{host}");
                (address.clone(), address, Message::BoostRouteAddress)
            }
        };
        let name = share
            .destination
            .name
            .as_deref()
            .and_then(nonblank)
            .unwrap_or(&full_address)
            .into();
        let percentage_text = percent(share.percent, language);
        Self {
            share: share.clone(),
            name,
            full_address,
            short_address,
            type_text: language.text(type_text, &[]),
            shares_text: shares_text(share.destination.split, total, language),
            fee: share.destination.fee,
            fraction: share.percent / 100.0,
            fee_text: share.destination.fee.then(|| {
                language.text(
                    Message::BoostRouteFeeText,
                    &[("percent", Value::Text(&percentage_text))],
                )
            }),
            percentage_text,
            sats_text: sats_number(share.msat, language),
        }
    }
}
/// One bar segment with its route rows
#[derive(Clone, Debug, PartialEq)]
pub struct RouteSegment<R = RouteRow> {
    pub name: String,
    pub rows: Vec<R>,
    pub is_other: bool,
    pub fraction: f64,
    pub fee: bool,
}
impl<R: Clone> RouteSegment<R> {
    fn new(name: String, entries: &[&RouteEntry<R>], is_other: bool) -> Self {
        Self {
            name,
            fraction: entries
                .iter()
                .fold(0.0, |sum, row| sum + row.percent / 100.0),
            fee: !is_other && entries.first().is_some_and(|r| r.fee),
            rows: entries.iter().map(|entry| entry.row.clone()).collect(),
            is_other,
        }
    }
}
/// One route group with its empty text
#[derive(Clone, Debug, PartialEq)]
pub struct RouteGroup<R = RouteRow> {
    pub title: String,
    pub rows: Vec<R>,
    pub empty_text: String,
}
pub(crate) struct RoutePresentation<R> {
    pub segments: Vec<RouteSegment<R>>,
    pub accessibility_name: String,
    pub names_line: String,
    pub groups: Vec<RouteGroup<R>>,
}
/// The route model of one boost sheet
#[derive(Clone, Debug, PartialEq)]
pub struct BoostRoutes {
    pub segments: Vec<RouteSegment>,
    pub accessibility_name: String,
    pub names_line: String,
    pub groups: Vec<RouteGroup>,
}

pub(crate) struct RouteEntry<R> {
    pub(crate) row: R,
    pub(crate) name: String,
    pub(crate) fee: bool,
    pub(crate) split: f64,
    pub(crate) percent: f64,
    pub(crate) percentage_text: String,
}

pub(crate) fn shares_text(shares: f64, total: f64, language: Language) -> String {
    let count = |value| Value::Decimal {
        value,
        minimum: 0,
        maximum: 2,
        rounding: Rounding::HalfEven,
    };
    language.text(
        Message::BoostRouteShares,
        &[("shares", count(shares)), ("total", count(total))],
    )
}

impl BoostRoutes {
    /// Makes the route model from the initial shares
    ///
    /// # Examples
    /// ```
    /// use musicindex_api::boost::BoostRoutes;
    /// use musicindex_language::Language;
    /// let routes = BoostRoutes::new(&[], Language::En);
    /// assert!(routes.segments.is_empty());
    /// assert_eq!(routes.groups[0].empty_text, "No recipients.");
    /// ```
    #[must_use]
    pub fn new(shares: &[BoostShare], language: Language) -> Self {
        let total = shares.iter().fold(0.0, |sum, s| sum + s.destination.split);
        let rows: Vec<_> = shares
            .iter()
            .map(|share| {
                let row = RouteRow::new(share, total, language);
                RouteEntry {
                    name: row.name.clone(),
                    fee: row.fee,
                    split: share.destination.split,
                    percent: share.percent,
                    percentage_text: row.percentage_text.clone(),
                    row,
                }
            })
            .collect();
        let RoutePresentation {
            segments,
            accessibility_name,
            names_line,
            groups,
        } = RoutePresentation::from_entries(&rows, language);
        Self {
            segments,
            accessibility_name,
            names_line,
            groups,
        }
    }
}

impl<R: Clone> RoutePresentation<R> {
    pub(crate) fn from_entries(rows: &[RouteEntry<R>], language: Language) -> Self {
        let mut by_share: Vec<_> = rows.iter().collect();
        by_share.sort_by(|a, b| larger_first(a.split, b.split));
        let groups = [
            (
                Message::BoostRouteRecipients,
                false,
                Message::BoostRouteNoRecipients,
            ),
            (Message::BoostRouteFees, true, Message::BoostRouteNoFees),
        ]
        .into_iter()
        .map(|(title, fee, empty)| RouteGroup {
            title: language.text(title, &[]),
            rows: by_share
                .iter()
                .filter(|r| r.fee == fee)
                .map(|r| r.row.clone())
                .collect(),
            empty_text: language.text(empty, &[]),
        })
        .collect();
        let positive: Vec<_> = rows
            .iter()
            .enumerate()
            .filter(|(_, r)| r.percent > 0.0)
            .map(|(i, _)| i)
            .collect();
        let mut largest = positive.clone();
        largest.sort_by(|a, b| larger_first(rows[*a].percent, rows[*b].percent));
        let ordered: Vec<_> = largest
            .iter()
            .filter(|i| !rows[**i].fee)
            .chain(largest.iter().filter(|i| rows[**i].fee))
            .copied()
            .collect();
        let mut named = Vec::new();
        let mut rest = positive.iter().fold(0.0, |sum, i| sum + rows[*i].percent);
        for i in &largest {
            if named.len() == 20 || (rest <= 10.0 && rows[*i].percent < 5.0) {
                break;
            }
            named.push(*i);
            rest -= rows[*i].percent;
        }
        if positive.len() - named.len() == 1 {
            named.clone_from(&positive);
        }
        let mut segments: Vec<_> = ordered
            .iter()
            .filter(|i| named.contains(i))
            .map(|i| RouteSegment::new(rows[*i].name.clone(), &[&rows[*i]], false))
            .collect();
        let other: Vec<_> = ordered
            .iter()
            .filter(|i| !named.contains(i))
            .map(|i| &rows[*i])
            .collect();
        if !other.is_empty() {
            segments.push(RouteSegment::new(
                language.text(Message::BoostRouteOther, &[]),
                &other,
                true,
            ));
        }
        let accessibility_name = ordered
            .iter()
            .map(|i| {
                let row = &rows[*i];
                let message = if row.fee {
                    Message::BoostRouteFeeName
                } else {
                    Message::BoostRouteName
                };
                language.text(
                    message,
                    &[
                        ("name", Value::Text(&row.name)),
                        ("percent", Value::Text(&row.percentage_text)),
                    ],
                )
            })
            .collect::<Vec<_>>()
            .join(" · ");
        let names_line = names_line(rows, &largest, &named, &ordered, language);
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

fn names_line<R>(
    rows: &[RouteEntry<R>],
    largest: &[usize],
    named: &[usize],
    ordered: &[usize],
    language: Language,
) -> String {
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
            language.text(
                Message::BoostRouteName,
                &[
                    (
                        "name",
                        Value::Text(row.name.split('@').next().unwrap_or(&row.name)),
                    ),
                    ("percent", Value::Text(&row.percentage_text)),
                ],
            )
        })
        .collect();
    let remaining: Vec<_> = ordered
        .iter()
        .filter(|i| !line_indices.contains(i))
        .collect();
    if !remaining.is_empty() {
        let total_percent = remaining.iter().fold(0.0, |sum, i| sum + rows[**i].percent);
        line.push(language.text(
            Message::BoostRouteMore,
            &[
                (
                    "count",
                    Value::Count(i64::try_from(remaining.len()).unwrap_or(i64::MAX)),
                ),
                ("percent", Value::Text(&percent(total_percent, language))),
            ],
        ));
    }
    line.join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn check_percent_text_cases(key: &str, language: impl Fn(&Value) -> Language) {
        let file: Value =
            serde_json::from_str(include_str!("../../../value/cases/percentages-cases.json"))
                .expect("the percentage cases file is JSON");
        let cases = file[key]
            .as_array()
            .expect("the percent text cases are an array");
        assert!(
            !cases.is_empty(),
            "musicindex ADR 0082 R-ROUTES-4 item 4: no cases"
        );

        for case in cases {
            let expected = case["text"].as_str().expect("each case has text");
            let actual = percent(
                case["percent"].as_f64().expect("each case has a percent"),
                language(case),
            );
            assert_eq!(
                actual, expected,
                "musicindex ADR 0082 R-ROUTES-4 item 4: {key} {case}"
            );
        }
    }

    #[test]
    fn percent_text_cases() {
        check_percent_text_cases("percent_text_cases", |_| Language::En);
    }

    #[test]
    fn percent_text_language_cases() {
        check_percent_text_cases("percent_text_language_cases", |case| match case["language"]
            .as_str()
        {
            Some("en") => Language::En,
            Some("fr") => Language::Fr,
            tag => panic!("Unexpected language tag: {tag:?}"),
        });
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

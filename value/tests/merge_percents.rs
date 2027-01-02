//! Checks the unrounded percents for time splits.

use musicindex_value::amount::{AmountError, Entry, own_recipients_percents, song_merge_percents};
use serde::Deserialize;

#[derive(Deserialize)]
struct CaseFile {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    show: Vec<CaseEntry>,
    block: Vec<CaseEntry>,
    remote_percentage: Option<f64>,
    expected_show: Vec<f64>,
    expected_block: Vec<f64>,
}

#[derive(Deserialize)]
struct CaseEntry {
    share: Option<f64>,
    fee: bool,
}

impl From<CaseEntry> for Entry {
    fn from(entry: CaseEntry) -> Self {
        Self {
            share: entry.share,
            fee: entry.fee,
        }
    }
}

#[test]
fn merge_percents_cases() {
    let file: CaseFile = serde_json::from_str(include_str!("../cases/merge-percents.json"))
        .expect("valid case file");
    assert!(!file.cases.is_empty());
    for case in file.cases {
        let show: Vec<_> = case.show.into_iter().map(Entry::from).collect();
        let block: Vec<_> = case.block.into_iter().map(Entry::from).collect();
        let result = match case.remote_percentage {
            Some(percent) => song_merge_percents(&show, &block, percent).expect(&case.name),
            None => own_recipients_percents(&show, &block),
        };
        assert_percents(&result.show, &case.expected_show, &case.name, "show");
        assert_percents(&result.block, &case.expected_block, &case.name, "block");
    }
}

fn assert_percents(actual: &[f64], expected: &[f64], name: &str, group: &str) {
    assert_eq!(actual.len(), expected.len(), "{name}: {group} length");
    for (index, (actual, expected)) in actual.iter().zip(expected).enumerate() {
        assert!(
            (actual - expected).abs() <= 1e-9,
            "{name}: {group} entry {index} gets {actual} percent, expected {expected}"
        );
    }
}

#[test]
fn song_merge_rejects_invalid_remote_percentages() {
    for percent in [-1.0, 101.0, f64::NAN] {
        assert_eq!(
            song_merge_percents(&[], &[], percent),
            Err(AmountError::RemotePercentage)
        );
    }
}

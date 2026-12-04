//! Runs the case file `cases/amounts.json` against the crate (musicindex ADR
//! 0114 R-AMOUNT-1 to R-AMOUNT-5 and R-VALUE-4 item 8).
//!
//! Rainbrook passes a copy of the same file with the same bytes (R-VALUE-4
//! item 9). A difference is a defect. Correct the crate, or change the case with
//! the ADR that owns the rule.

use std::fs;
use std::path::Path;

use musicindex_value::amount::{
    AmountError, Entry, Parts, Payment, SongBlock, split_amount, whole_sats,
};
use musicindex_value::parse_share;
use serde_json::Value;

const ADR: &str = "musicindex ADR 0114";

fn case_file() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("cases/amounts.json");
    let text = fs::read_to_string(path).expect("the case file reads");
    serde_json::from_str(&text).expect("the case file is JSON")
}

fn entry(value: &Value) -> Entry {
    let object = value.as_object().expect("an entry is an object");
    for key in object.keys() {
        assert!(
            ["share", "fee", "address"].contains(&key.as_str()),
            "{ADR}: an entry has the unknown key {key:?}. Use share, fee and address."
        );
    }
    Entry {
        share: parse_share(
            value["share"]
                .as_str()
                .expect("a share is the text of a split"),
        ),
        fee: value["fee"].as_bool().expect("fee is a bool"),
    }
}

fn entries(value: &Value) -> Vec<Entry> {
    value
        .as_array()
        .expect("entries are a list")
        .iter()
        .map(entry)
        .collect()
}

fn payment(case: &Value) -> Payment {
    Payment {
        amount_msat: case["amount_msat"]
            .as_u64()
            .expect("amount_msat is a number"),
        app_percents: case["app_percents"]
            .as_array()
            .expect("app_percents is a list")
            .iter()
            .map(|percent| percent.as_f64().expect("an app percent is a number"))
            .collect(),
        episode: entries(&case["episode"]),
        songs: case["songs"]
            .as_array()
            .expect("songs is a list")
            .iter()
            .map(|song| SongBlock {
                remote_percentage: song["remote_percentage"].as_f64(),
                entries: entries(&song["entries"]),
            })
            .collect(),
    }
}

fn numbers(value: &Value) -> Vec<u64> {
    value
        .as_array()
        .expect("parts are a list")
        .iter()
        .map(|part| part.as_u64().expect("a part is a number of msat"))
        .collect()
}

fn expected_parts(value: &Value) -> Parts {
    Parts {
        app: numbers(&value["app"]),
        episode: numbers(&value["episode"]),
        songs: value["songs"]
            .as_array()
            .expect("the song parts are a list")
            .iter()
            .map(numbers)
            .collect(),
    }
}

fn error_word(error: AmountError) -> &'static str {
    match error {
        AmountError::AppPercent => "app_percent",
        AmountError::RemotePercentage => "remote_percentage",
    }
}

#[test]
fn adr_0114_the_crate_gives_each_part_of_the_case_file() {
    let file = case_file();
    let cases = file["cases"].as_array().expect("the file has cases");
    assert!(!cases.is_empty());
    let mut differences = Vec::new();
    for case in cases {
        let name = case["name"].as_str().expect("a case has a name");
        let payment = payment(case);
        let actual = split_amount(&payment);
        let matches = match (&actual, case.get("error")) {
            (Err(error), Some(word)) => word.as_str() == Some(error_word(*error)),
            (Ok(parts), None) => {
                let total: u64 = parts.app.iter().sum::<u64>()
                    + parts.episode.iter().sum::<u64>()
                    + parts.songs.iter().flatten().sum::<u64>();
                assert!(
                    total <= payment.amount_msat,
                    "{ADR} R-AMOUNT-1: the parts of {name:?} total more than the amount."
                );
                *parts == expected_parts(&case["parts_msat"])
            }
            _ => false,
        };
        if !matches {
            differences.push(format!("{name}\n  crate: {actual:?}"));
        }
    }
    assert!(
        differences.is_empty(),
        "{ADR}: {} of {} cases differ. Correct amount::split_amount, or change the case with \
         the ADR that owns the rule.\n{}",
        differences.len(),
        cases.len(),
        differences.join("\n")
    );
}

/// The file holds each example of ADR 0114 (R-VALUE-4 item 8).
#[test]
fn adr_0114_r_value_4_item_8_the_file_holds_each_example() {
    let file = case_file();
    let cases = file["cases"].as_array().expect("the file has cases");
    for rule in [
        "R-AMOUNT-1",
        "R-AMOUNT-2 item 3",
        "R-AMOUNT-3 item 3",
        "R-AMOUNT-4 item 4",
        "R-AMOUNT-5",
    ] {
        assert!(
            cases.iter().any(|case| case["name"]
                .as_str()
                .is_some_and(|name| name.starts_with(rule))),
            "{ADR} R-VALUE-4 item 8: add a case for {rule} to cases/amounts.json."
        );
    }
}

/// R-AMOUNT-1 item 3: a payment method with no millisats rounds each part down
/// to a full sat.
#[test]
fn adr_0114_r_amount_1_item_3_whole_sats_round_down() {
    assert_eq!(whole_sats(0), 0);
    assert_eq!(whole_sats(999), 0);
    assert_eq!(whole_sats(1_000), 1);
    assert_eq!(whole_sats(42_750), 42);
    assert_eq!(whole_sats(812_250), 812);
}

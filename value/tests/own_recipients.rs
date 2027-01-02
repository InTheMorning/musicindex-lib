//! Checks the payment results for a time split with its own recipients.

use musicindex_value::{
    amount::{
        Entry, Parts, Payment, RecipientResult, SongBlock, own_recipients_result, split_amount,
    },
    parse_share,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct CaseFile {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    show: Vec<CaseEntry>,
    own: Vec<CaseEntry>,
    show_percent: f64,
    own_percent: f64,
    fees_take_all: bool,
    expected_show: Vec<ExpectedRecipient>,
    expected_own: Vec<ExpectedRecipient>,
}

#[derive(Deserialize)]
struct CaseEntry {
    share: Option<String>,
    fee: bool,
}

impl From<CaseEntry> for Entry {
    fn from(entry: CaseEntry) -> Self {
        Self {
            share: entry.share.as_deref().and_then(parse_share),
            fee: entry.fee,
        }
    }
}

#[derive(Deserialize)]
struct ExpectedRecipient {
    percent: f64,
    smallest_boost_sats: Option<u64>,
}

#[test]
fn own_recipients_cases() {
    let file: CaseFile = serde_json::from_str(include_str!("../cases/own-recipients.json"))
        .expect("valid case file");
    assert!(!file.cases.is_empty());
    for case in file.cases {
        let show: Vec<Entry> = case.show.into_iter().map(Entry::from).collect();
        let own: Vec<Entry> = case.own.into_iter().map(Entry::from).collect();
        let result = own_recipients_result(&show, &own);
        let name = &case.name;
        assert!(
            (result.show_percent - case.show_percent).abs() <= 1e-9,
            "{name}: show percent"
        );
        assert!(
            (result.own_percent - case.own_percent).abs() <= 1e-9,
            "{name}: own percent"
        );
        assert_eq!(result.fees_take_all, case.fees_take_all, "{name}: fees");

        let mut payment = Payment {
            episode: show,
            songs: vec![SongBlock {
                remote_percentage: Some(100.0),
                entries: own,
            }],
            ..Payment::default()
        };
        check_recipients(
            &result.show,
            &case.expected_show,
            &mut payment,
            name,
            |parts, index| parts.episode[index],
        );
        check_recipients(
            &result.own,
            &case.expected_own,
            &mut payment,
            name,
            |parts, index| parts.songs[0][index],
        );
    }
}

fn check_recipients(
    actual: &[RecipientResult],
    expected: &[ExpectedRecipient],
    payment: &mut Payment,
    name: &str,
    select: impl Fn(Parts, usize) -> u64,
) {
    assert_eq!(actual.len(), expected.len(), "{name}: number of recipients");
    for (index, (actual, expected)) in actual.iter().zip(expected).enumerate() {
        assert!(
            (actual.percent - expected.percent).abs() <= 1e-9,
            "{name}: recipient {index} gets {} percent, expected {}",
            actual.percent,
            expected.percent
        );
        assert_eq!(
            actual.smallest_boost_sats, expected.smallest_boost_sats,
            "{name}: recipient {index}"
        );
        if let Some(boost) = actual.smallest_boost_sats {
            payment.amount_msat = boost * 1_000;
            let part = select(split_amount(payment).expect("valid payment"), index);
            assert!(
                part >= 1_000,
                "{name}: recipient {index} gets {part} millisats"
            );
            payment.amount_msat -= 1_000;
            let part = select(split_amount(payment).expect("valid payment"), index);
            assert!(
                part < 1_000,
                "{name}: recipient {index} gets {part} millisats at 1 sat less"
            );
        }
    }
}

//! The percentages of the shares method of musicindex ADR 0075 R-VALUE-5.

use musicindex_value::{
    amount::{Entry, Payment, SongBlock, split_amount},
    parse_share, percentages,
};
use serde_json::Value;

/// Compare each percentage with `expected` to 1e-9.
fn assert_near(shares: &[Option<f64>], expected: &[Option<f64>], why: &str) {
    let got = percentages(shares);
    assert_eq!(got.len(), expected.len(), "{why}: {got:?}");
    for (g, e) in got.iter().zip(expected) {
        match (g, e) {
            (Some(g), Some(e)) => assert!((g - e).abs() < 1e-9, "{why}: {got:?}"),
            (None, None) => {}
            _ => panic!("{why}: {got:?}, expected {expected:?}"),
        }
    }
}

#[test]
fn percentages_cases() {
    let file: Value = serde_json::from_str(include_str!("../cases/percentages-cases.json"))
        .expect("the percentage cases file is JSON");
    let cases = file["percentages_cases"]
        .as_array()
        .expect("the percentage cases are an array");
    assert!(!cases.is_empty(), "musicindex ADR 0075 R-VALUE-5: no cases");

    for case in cases {
        let name = case["name"].as_str().expect("each case has a name");
        let shares = case["shares"]
            .as_array()
            .expect("each case has shares")
            .iter()
            .map(|share| parse_share(share.as_str().expect("each share is text")))
            .collect::<Vec<_>>();
        let expected = case["percentages"]
            .as_array()
            .expect("each case has percentages");
        let actual = percentages(&shares);
        assert_eq!(
            actual.len(),
            expected.len(),
            "{name}: musicindex ADR 0075 R-VALUE-5"
        );
        for (actual, expected) in actual.iter().zip(expected) {
            match (actual, expected.as_f64()) {
                (Some(actual), Some(expected)) => assert!(
                    (actual - expected).abs() < 1e-9,
                    "{name}: musicindex ADR 0075 R-VALUE-5: {actual} differs from {expected}"
                ),
                (None, None) => {}
                _ => panic!(
                    "{name}: musicindex ADR 0075 R-VALUE-5: {actual:?} differs from {expected}"
                ),
            }
        }
    }
}

#[test]
fn one_recipient_gets_100_whatever_its_share() {
    for share in [Some(10.0), None, Some(f64::NAN), Some(-1.0), Some(0.0)] {
        assert_eq!(
            percentages(&[share]),
            [Some(100.0)],
            "musicindex ADR 0075 R-VALUE-5 item 5: one recipient gets 100 % (value.md lines 173 to 176), share {share:?}"
        );
    }
}

#[test]
fn a_share_that_is_not_valid_gives_no_percentage_and_counts_as_0() {
    for bad in [
        None,
        Some(f64::NAN),
        Some(-1.0),
        Some(f64::INFINITY),
        Some(f64::NEG_INFINITY),
    ] {
        assert_near(
            &[Some(1.0), Some(3.0), bad],
            &[Some(25.0), Some(75.0), None],
            "musicindex ADR 0075 R-VALUE-5 item 3: a share that is not valid counts as 0",
        );
    }
}

#[test]
fn a_total_of_0_gives_no_percentage() {
    assert_eq!(
        percentages(&[Some(0.0), Some(0.0), None]),
        [None, None, None],
        "musicindex ADR 0075 R-VALUE-5 item 4: when S is 0, each item is None"
    );
    assert_eq!(percentages(&[]), Vec::<Option<f64>>::new());
}

#[test]
fn the_text_of_a_split_gives_a_share_as_studio_reads_it() {
    assert_eq!(parse_share("12.5"), Some(12.5));
    assert_eq!(parse_share(" 7 "), Some(7.0));
    assert_eq!(parse_share("   "), Some(0.0));
    assert_eq!(parse_share(""), None);
    assert_eq!(parse_share("x"), None);
}

#[test]
fn a_share_that_is_not_finite_is_invalid() {
    for text in ["NaN", "inf", "-inf", "1e999"] {
        let share = parse_share(text);
        assert_eq!(share, None, "{text}");
        assert_eq!(percentages(&[share, Some(1.0)]), [None, Some(100.0)]);
        let parts = split_amount(&Payment {
            amount_msat: 1_000,
            episode: vec![
                Entry { share, fee: true },
                Entry {
                    share: Some(1.0),
                    fee: false,
                },
            ],
            ..Payment::default()
        })
        .unwrap();
        assert_eq!(parts.episode, [0, 1_000]);
    }
}

#[test]
fn a_total_that_is_not_finite_gives_no_percentage_or_part() {
    let shares = ["1e308", "1e308"].map(parse_share);
    assert_eq!(percentages(&shares), [None, None]);
    let entries = shares.map(|share| Entry { share, fee: false });
    let parts = split_amount(&Payment {
        amount_msat: 1_000,
        episode: entries.to_vec(),
        songs: vec![SongBlock {
            remote_percentage: None,
            entries: entries.to_vec(),
        }],
        ..Payment::default()
    })
    .unwrap();
    assert_eq!(parts.episode, [0, 0]);
    assert_eq!(parts.songs, [vec![0, 0]]);
}

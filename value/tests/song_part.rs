//! Checks song part results and minimum boosts against the test data.

use musicindex_value::amount::{
    AmountError, Entry, Parts, Payment, SongBlock, SongMethod, song_part_result, split_amount,
};
use musicindex_value::parse_share;
use serde_json::Value;

#[test]
fn song_part_cases() {
    let file: Value =
        serde_json::from_str(include_str!("../cases/song-part.json")).expect("valid case file");
    let cases = file["cases"].as_array().expect("case list");
    assert_ne!(cases.len(), 0);
    for case in cases {
        let name = case["name"].as_str().expect("case name");
        let recipients: Vec<_> = case["recipients"]
            .as_array()
            .expect("recipient list")
            .iter()
            .map(|entry| Entry {
                share: match &entry["share"] {
                    Value::Null => None,
                    Value::String(share) => parse_share(share),
                    value => panic!("Invalid share in {name}: {value}"),
                },
                fee: entry["fee"].as_bool().expect("fee flag"),
            })
            .collect();
        let song_part = case["song_part"].as_f64().expect("song part");
        let method = match case["method"].as_str().expect("song method") {
            "fees_first" => SongMethod::FeesFirst,
            "song_part_first" => SongMethod::SongPartFirst,
            "no_song_payments" => SongMethod::NoSongPayments,
            method => panic!("Invalid song method in {name}: {method}"),
        };

        let result = song_part_result(&recipients, song_part, method).expect("valid song part");
        let expected_song = case["song_percent"].as_f64().expect("song percent");
        assert!(
            (result.song_percent - expected_song).abs() <= 1e-9,
            "{name}: song percent {} differs from {expected_song}",
            result.song_percent
        );
        let expected_show = case["show_percent"].as_f64().expect("show percent");
        assert!(
            (result.show_percent - expected_show).abs() <= 1e-9,
            "{name}: show percent {} differs from {expected_show}",
            result.show_percent
        );
        let boost = &case["song_smallest_boost_sats"];
        let boost = (!boost.is_null()).then(|| boost.as_u64().expect("minimum song boost"));
        assert_eq!(result.song_smallest_boost_sats, boost, "{name}: song");
        let mut payment = payment(&recipients, song_part, method);
        if let Some(boost) = boost {
            check_minimum_boost(&mut payment, boost, name, |parts| parts.songs[0][0]);
        }
        let expected = case["expected"]
            .as_array()
            .expect("expected recipient results");
        assert_eq!(result.recipients.len(), expected.len(), "{name}");
        for (index, (actual, expected)) in result.recipients.iter().zip(expected).enumerate() {
            let percent = expected["percent"].as_f64().expect("recipient percent");
            assert!(
                (actual.percent - percent).abs() <= 1e-9,
                "{name}: recipient {index} percent {} differs from {percent}",
                actual.percent
            );
            let boost = &expected["smallest_boost_sats"];
            let boost = (!boost.is_null()).then(|| boost.as_u64().expect("minimum boost"));
            assert_eq!(
                actual.smallest_boost_sats, boost,
                "{name}: recipient {index}"
            );
            if let Some(boost) = actual.smallest_boost_sats {
                check_minimum_boost(&mut payment, boost, name, |parts| parts.episode[index]);
            }
        }
    }
}

fn payment(recipients: &[Entry], song_part: f64, method: SongMethod) -> Payment {
    Payment {
        episode: recipients
            .iter()
            .map(|entry| Entry {
                fee: method == SongMethod::FeesFirst && entry.fee,
                ..*entry
            })
            .collect(),
        songs: (method != SongMethod::NoSongPayments)
            .then(|| SongBlock {
                remote_percentage: Some(song_part),
                entries: vec![Entry::default()],
            })
            .into_iter()
            .collect(),
        ..Payment::default()
    }
}

fn check_minimum_boost(
    payment: &mut Payment,
    boost: u64,
    name: &str,
    select: impl Fn(Parts) -> u64,
) {
    payment.amount_msat = boost * 1_000;
    let part = select(split_amount(payment).expect("valid payment"));
    assert!(part >= 1_000, "{name}: payment of {part} millisats");
    payment.amount_msat -= 1_000;
    let part = select(split_amount(payment).expect("valid payment"));
    assert!(
        part < 1_000,
        "{name}: payment of {part} millisats at 1 sat less"
    );
}

#[test]
fn rejects_invalid_song_parts_for_each_method() {
    for method in [
        SongMethod::FeesFirst,
        SongMethod::SongPartFirst,
        SongMethod::NoSongPayments,
    ] {
        for song_part in [-1.0, 101.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(
                song_part_result(&[Entry::default()], song_part, method),
                Err(AmountError::RemotePercentage),
                "{method:?}: {song_part}"
            );
        }
    }
}

#[test]
fn minimum_boost_includes_rounding_of_the_fee_remainder() {
    let recipients = [
        Entry {
            share: Some(1.0),
            fee: false,
        },
        Entry {
            share: Some(2.0),
            fee: true,
        },
    ];
    let result = song_part_result(&recipients, 25.0, SongMethod::FeesFirst).unwrap();
    assert_eq!(result.recipients[0].smallest_boost_sats, Some(5));
    let mut payment = payment(&recipients, 25.0, SongMethod::FeesFirst);
    check_minimum_boost(&mut payment, 5, "Rounding of the fee remainder", |parts| {
        parts.episode[0]
    });
}

#[test]
fn minimum_boost_respects_the_millisat_limit() {
    let mut recipients = [
        Entry {
            share: Some(1_000.0),
            fee: false,
        },
        Entry {
            share: Some(9_007_199_254_739_000.0),
            fee: false,
        },
    ];
    let result = song_part_result(&recipients, 0.0, SongMethod::FeesFirst).unwrap();
    let max_boost = (1_u64 << 53) / 1_000;
    assert_eq!(result.recipients[0].smallest_boost_sats, Some(max_boost));
    let mut payment = payment(&recipients, 0.0, SongMethod::FeesFirst);
    check_minimum_boost(&mut payment, max_boost, "Millisat limit", |parts| {
        parts.episode[0]
    });

    recipients[1].share = Some(9_007_199_254_740_000.0);
    let result = song_part_result(&recipients, 0.0, SongMethod::FeesFirst).unwrap();
    assert!(result.recipients[0].percent > 0.0);
    assert_eq!(result.recipients[0].smallest_boost_sats, None);
}

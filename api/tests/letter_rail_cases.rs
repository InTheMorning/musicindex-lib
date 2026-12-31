//! Runs the letter rail cases of Rainbrook ADR 0050 items 22, 23, 26, 27 and 29.
use musicindex_api::{rail_letter_at, rail_letter_step, rail_letters, rail_marked_letter};
use serde_json::json;

#[test]
fn cases() {
    let document: serde_json::Value =
        serde_json::from_str(include_str!("../cases/letter-rail-cases.json")).expect("case file");
    for key in ["letters", "at", "marked", "step"] {
        let cases = document[key].as_array().expect("cases");
        assert_ne!(cases.len(), 0);
        for case in cases {
            assert_ne!(case["owner"].as_str().expect("owner").len(), 0);
            let positions = || {
                u32::try_from(case["positions"].as_u64().expect("positions")).expect("positions")
            };
            let letter = || case["letter"].as_str().expect("letter");
            let reverse = case["reverse"].as_bool().unwrap_or_default();
            let actual = match key {
                "letters" => json!(
                    rail_letters(positions(), reverse)
                        .iter()
                        .map(char::to_string)
                        .collect::<Vec<_>>()
                ),
                "at" => {
                    let fraction = match case["fraction"].as_str() {
                        Some("nan") => f64::NAN,
                        Some("infinity") => f64::INFINITY,
                        Some("-infinity") => f64::NEG_INFINITY,
                        _ => case["fraction"].as_f64().expect("fraction"),
                    };
                    json!(rail_letter_at(fraction, reverse).to_string())
                }
                "marked" => json!(
                    rail_marked_letter(letter(), positions(), reverse)
                        .map(|letter| letter.to_string())
                ),
                "step" => json!(
                    rail_letter_step(
                        letter(),
                        i32::try_from(case["offset"].as_i64().expect("offset")).expect("offset"),
                        reverse,
                    )
                    .to_string()
                ),
                _ => unreachable!(),
            };
            assert_eq!(
                actual, case["expected"],
                "{}: {}",
                case["owner"], case["name"]
            );
        }
    }
}

//! Runs the start time cases of musicindex ADR 0172 R-PUSH-11 item 2.

use musicindex_api::{StartTime, start_time_text};
use musicindex_language::Language;
use serde::Deserialize;

#[derive(Deserialize)]
struct Cases {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    language: String,
    start: StartTime,
    expected: String,
}

#[test]
fn start_time_cases() {
    let cases: Cases =
        serde_json::from_str(include_str!("../cases/start-time-cases.json")).unwrap();
    assert!(!cases.cases.is_empty());
    for case in cases.cases {
        let language = Language::from_tag(&case.language);
        assert_eq!(
            start_time_text(&case.start, language),
            case.expected,
            "{}",
            case.name
        );
    }
}

//! Runs the start time cases of musicindex ADR 0172 R-PUSH-11 item 2.

use musicindex_api::{
    StartTime, start_time_text, station_live_now_text, station_next_text, station_stream_text,
};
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
    start: Option<StartTime>,
    text: Option<String>,
    expected: String,
}

#[test]
fn start_time_cases() {
    let cases: Cases =
        serde_json::from_str(include_str!("../cases/start-time-cases.json")).unwrap();
    assert!(!cases.cases.is_empty());
    for case in cases.cases {
        let language = Language::from_tag(&case.language);
        let actual = match case.text.as_deref() {
            Some("next") => station_next_text(&case.start.unwrap(), language),
            Some("live_now") => station_live_now_text(language),
            Some("stream") => station_stream_text(language),
            None => start_time_text(&case.start.unwrap(), language),
            Some(text) => panic!("Unknown text: {text}"),
        };
        assert_eq!(actual, case.expected, "{}", case.name);
    }
}

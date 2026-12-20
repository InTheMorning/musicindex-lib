//! Runs the entity artwork cases through the Rust API.

use musicindex_api::entity_artwork;
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct CaseFile {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    own_image: Option<String>,
    covers: Vec<Option<String>>,
    expected: Value,
}

#[test]
fn cases() {
    let file: CaseFile =
        serde_json::from_str(include_str!("../cases/artwork-cases.json")).expect("case file");
    assert!(!file.cases.is_empty());
    for case in file.cases {
        let artwork = entity_artwork(case.own_image.as_deref(), &case.covers);
        assert_eq!(
            serde_json::to_value(artwork).expect("artwork"),
            case.expected,
            "{}",
            case.name
        );
    }
}

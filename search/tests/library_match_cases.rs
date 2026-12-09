//! Runs `cases/library-match-cases.json` against the crate (musicindex ADR 0117
//! R-CORE-1, design B item P-9). The Swift and Kotlin bindings run the same file.

use std::fs;
use std::path::Path;

use musicindex_search::library_match::{LibraryItem, library_match};
use musicindex_search::query::SearchQuery;
use serde_json::Value;

fn text(value: &Value, key: &str) -> String {
    value[key]
        .as_str()
        .unwrap_or_else(|| panic!("the field {key} is a text"))
        .to_owned()
}

#[test]
fn adr_0117_r_core_1_the_crate_gives_each_library_match_case() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("cases/library-match-cases.json");
    let file: Value = serde_json::from_str(&fs::read_to_string(path).expect("the case file reads"))
        .expect("the case file is JSON");
    let items: Vec<LibraryItem> = file["items"]
        .as_array()
        .expect("items is a list")
        .iter()
        .map(|item| LibraryItem {
            id: text(item, "id"),
            title: text(item, "title"),
            artist: text(item, "artist"),
            release_title: text(item, "release_title"),
            ..LibraryItem::default()
        })
        .collect();
    let cases = file["cases"].as_array().expect("cases is a list");
    assert!(!cases.is_empty(), "the case file has cases");
    let mut differences = Vec::new();
    for case in cases {
        let query_text = text(case, "text");
        let expected: Vec<String> = case["ids"]
            .as_array()
            .expect("ids is a list")
            .iter()
            .map(|id| id.as_str().expect("an id is a text").to_owned())
            .collect();
        let ids = library_match(&SearchQuery::parse(&query_text), &items);
        if ids != expected {
            differences.push(format!("{query_text:?}: crate {ids:?}, case {expected:?}"));
        }
    }
    assert!(
        differences.is_empty(),
        "musicindex ADR 0117 R-CORE-1: correct the crate, or change the case with \
         docs/tasks/search-task-004.md.\n{}",
        differences.join("\n")
    );
}

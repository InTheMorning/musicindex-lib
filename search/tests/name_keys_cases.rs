//! The crate and the browser module use the same test data (musicindex ADR 0117 R-CORE-5).

use musicindex_search::library_match::fold_match_text;
use musicindex_search::name_order::{heading_letter, order_key};
use serde_json::Value;

fn text<'a>(case: &'a Value, field: &str) -> &'a str {
    case[field].as_str().expect("the field contains text")
}

fn names<'a>(case: &'a Value, field: &str) -> Vec<&'a str> {
    case[field]
        .as_array()
        .expect("the field contains a list")
        .iter()
        .map(|name| name.as_str().expect("the name contains text"))
        .collect()
}

#[test]
fn the_crate_gives_each_name_key_case() {
    let file: Value = serde_json::from_str(include_str!("../cases/name-keys-cases.json"))
        .expect("the case file contains JSON");
    let cases = |field: &str| {
        let list = file[field].as_array().expect("the field contains cases");
        assert!(!list.is_empty(), "the list {field} has no cases");
        list
    };

    for case in cases("fold_match_cases") {
        assert_eq!(
            fold_match_text(text(case, "text")),
            text(case, "expected"),
            "{}",
            text(case, "name")
        );
    }
    for case in cases("heading_cases") {
        assert_eq!(
            heading_letter(&order_key(text(case, "text"))).to_string(),
            text(case, "expected"),
            "{}",
            text(case, "name")
        );
    }
    for case in cases("sequence_cases") {
        let mut sorted = names(case, "names");
        sorted.sort_by_cached_key(|name| (order_key(name), *name));
        assert_eq!(sorted, names(case, "expected"), "{}", text(case, "name"));
    }
}

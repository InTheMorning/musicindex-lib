//! Runs the saved filter cases of musicindex ADR 0128.

use musicindex_search::plan::IndexFilters;
use musicindex_search::query::SearchQuery;
use musicindex_search::request::index_filter_pairs;
use musicindex_search::saved_filter::{FilteredRequest, SavedFilter, apply_saved_filter};
use serde_json::{Value, json};

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().expect("text")
}
fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .expect("strings")
        .iter()
        .map(|value| value.as_str().expect("string").into())
        .collect()
}
#[test]
fn saved_filter_cases() {
    let file: Value =
        serde_json::from_str(include_str!("../cases/saved-filter-cases.json")).expect("JSON");
    for case in file["check_cases"].as_array().expect("checks") {
        let (errors, warnings) = match SavedFilter::parse(text(case, "text")) {
            Ok(filter) => (
                Vec::new(),
                filter
                    .warnings()
                    .iter()
                    .map(musicindex_search::saved_filter::SavedFilterWarning::message)
                    .collect(),
            ),
            Err(errors) => (
                errors
                    .iter()
                    .map(musicindex_search::saved_filter::SavedFilterError::message)
                    .collect(),
                Vec::new(),
            ),
        };
        assert_eq!(errors, strings(&case["errors"]), "{case}");
        assert_eq!(warnings, strings(&case["warnings"]), "{case}");
    }
    for case in file["merge_cases"].as_array().expect("merges") {
        let request =
            IndexFilters::from_query(&SearchQuery::parse(text(case, "request"))).expect("request");
        let saved = SavedFilter::parse(text(case, "saved")).expect("saved filter");
        let fields = case.get("fields").map_or_else(
            || {
                file["capabilities"]["search_filters"]
                    .as_object()
                    .expect("search")
                    .values()
                    .flat_map(strings)
                    .collect::<Vec<_>>()
            },
            strings,
        );
        let fields = fields.iter().map(String::as_str).collect();
        match apply_saved_filter(&request, &saved, &fields) {
            FilteredRequest::Send { filters, missing } => {
                assert_eq!(text(case, "result"), "send", "{case}");
                assert_eq!(
                    json!(index_filter_pairs(&filters)),
                    case["params"],
                    "{case}"
                );
                assert_eq!(missing, strings(&case["missing"]), "{case}");
            }
            FilteredRequest::NoRow => assert_eq!(text(case, "result"), "no_row", "{case}"),
            FilteredRequest::TooManyExclusions => {
                assert_eq!(text(case, "result"), "too_many_exclusions", "{case}");
            }
        }
    }
}

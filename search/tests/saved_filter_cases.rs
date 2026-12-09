//! Runs the saved filter cases of musicindex ADR 0128.

use musicindex_search::kind::ReleaseKind;
use musicindex_search::library_match::LibraryItem;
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
fn items(file: &Value) -> Vec<LibraryItem> {
    file["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|row| LibraryItem {
            id: text(row, "id").into(),
            title: text(row, "title").into(),
            artist: text(row, "artist").into(),
            release_title: text(row, "release_title").into(),
            feed_host: row["feed_host"].as_str().map(str::to_owned),
            kind: row["kind"].as_str().map(|kind| match kind {
                "album" => ReleaseKind::Album,
                "single" => ReleaseKind::Single,
                "ep" => ReleaseKind::Ep,
                _ => panic!("kind"),
            }),
            release_date: row["release_date"].as_i64(),
            duration_secs: row["duration_secs"]
                .as_u64()
                .map(|n| u32::try_from(n).expect("duration")),
        })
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
    let items = items(&file);
    for case in file["library_cases"].as_array().expect("library") {
        let filter = SavedFilter::parse(text(case, "text")).unwrap_or_default();
        let ids: Vec<_> = items
            .iter()
            .filter(|row| filter.keeps_library_row(row))
            .map(|row| row.id.clone())
            .collect();
        assert_eq!(ids, strings(&case["ids"]), "{case}");
        assert_eq!(
            filter.library_missing(),
            strings(&case["missing"]),
            "{case}"
        );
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

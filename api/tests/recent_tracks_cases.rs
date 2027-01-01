//! Runs the newest tracks cases of Rainbrook ADR 0050 items 16 to 20 through the Rust API.

#[path = "common/row_lines.rs"]
mod row_lines;

use row_lines::row_line_json;
mod common;
use common::{body, document, effect, state};
use musicindex_api::{
    FilterState, ListFilter, RecentTrackRow, RecentTracksEvent, RecentTracksList, RecentTracksView,
    RowTarget,
};
use musicindex_language::Language;
use musicindex_search::saved_filter::{FilterFields, SavedFilter};
use serde_json::{Value, json};

fn event(value: &Value) -> RecentTracksEvent {
    let number = |key: &str| value[key].as_u64().expect("number");
    match value["type"].as_str().expect("type") {
        "filter" => RecentTracksEvent::Filter {
            filter: value["text"].as_str().map(|text| ListFilter {
                show_explicit: value["show_explicit"].as_bool().unwrap_or(false),
                saved: SavedFilter::parse(text).expect("filter"),
                fields: FilterFields::from_capabilities(&value["capabilities"]),
            }),
        },
        "open" => RecentTracksEvent::Open,
        "load_more" => RecentTracksEvent::LoadMore,
        "response" => RecentTracksEvent::Response {
            request: number("request"),
            status: u16::try_from(number("status")).expect("status"),
            retry_after: value["retry_after"].as_str().map(str::to_owned),
            body: body(value),
            now_ms: number("now_ms"),
        },
        "network_failed" => RecentTracksEvent::NetworkFailed {
            request: number("request"),
        },
        "clock" => RecentTracksEvent::Clock {
            now_ms: number("now_ms"),
        },
        "closed" => RecentTracksEvent::Closed,
        "app_paused" => RecentTracksEvent::AppPaused,
        "app_resumed" => RecentTracksEvent::AppResumed {
            now_ms: number("now_ms"),
        },
        other => panic!("unknown event {other}"),
    }
}

fn row(row: &RecentTrackRow) -> Value {
    let RowTarget::Release { feed_guid, title } = &row.target else {
        panic!("unexpected target {:?}", row.target);
    };
    json!({
        "id": row.id, "feed_guid": row.feed_guid, "track_guid": row.track_guid, "title": row.title,
        "image_url": row.image_url,
        "target": {"kind": "release", "feed_guid": feed_guid, "title": title},
    })
}

fn view(view: &RecentTracksView, expected: &Value) -> Value {
    let rows: Vec<_> = view
        .rows
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let mut actual = row(item);
            if expected["rows"][index].get("lines").is_some() {
                actual["lines"] = Value::Array(item.lines.iter().map(row_line_json).collect());
            }
            actual
        })
        .collect();
    let filter = match view.filter {
        FilterState::Off => "off",
        FilterState::Full => "full",
        FilterState::Partial { .. } => "partial",
        FilterState::NoRow => "no_row",
        FilterState::TooManyExclusions => "too_many_exclusions",
    };
    json!({
        "filter": filter,
        "rows": rows,
        "state": state(&view.state),
        "has_more": view.has_more,
        "can_load_more": view.can_load_more,
    })
}

#[test]
fn cases() {
    let document = document("recent-tracks");
    let base = document["base_url"].as_str().expect("base_url");
    for case in document["cases"].as_array().expect("cases") {
        let mut list = RecentTracksList::new(base);
        for (index, step) in case["steps"].as_array().expect("steps").iter().enumerate() {
            let label = format!("{}: {} step {index}", case["owner"], case["name"]);
            let effects: Vec<_> = list
                .update(event(&step["event"]))
                .iter()
                .map(effect)
                .collect();
            assert_eq!(json!(effects), step["effects"], "{label} effects");
            assert_eq!(
                view(&list.view(Language::En), &step["view"]),
                step["view"],
                "{label} view"
            );
            for check in step["needs"].as_array().into_iter().flatten() {
                let row = check["row"].as_str();
                assert_eq!(check["edge"], "end");
                let actual = list.needs_more(row);
                assert_eq!(
                    actual,
                    check["expected"].as_bool().expect("expected"),
                    "{} step {index} needs {check}",
                    case["name"]
                );
            }
        }
    }
}

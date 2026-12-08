//! Runs `api/cases/search-list-cases.json` (musicindex ADR 0125 §How This
//! Decision Is Checked). The Swift and Kotlin runners of `ffi/tests` run the
//! same file. A difference is a defect: correct the crate, or change the case
//! with the record that its "owner" names.

use musicindex_api::{
    RowTarget, ScopeState, SearchList, SearchListEffect, SearchListEvent, SearchListOptions,
    SearchListRow, SearchListView, SearchScope,
};
use musicindex_publisher::row_text::SearchEntity;
use musicindex_search::plan::PlanOptions;
use serde_json::{Map, Value, json};

const SCOPES: [(&str, SearchScope); 4] = [
    ("releases", SearchScope::Releases),
    ("tracks", SearchScope::Tracks),
    ("artists", SearchScope::Artists),
    ("labels", SearchScope::Labels),
];

fn flag(value: &Value, key: &str) -> bool {
    value.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn number(value: &Value, key: &str) -> u64 {
    value[key]
        .as_u64()
        .unwrap_or_else(|| panic!("{key} is not a number"))
}

fn scope(name: &str) -> SearchScope {
    SCOPES
        .iter()
        .find(|(key, _)| *key == name)
        .map_or_else(|| panic!("unknown scope {name}"), |(_, scope)| *scope)
}

fn event(value: &Value) -> SearchListEvent {
    match value["type"].as_str().expect("type") {
        "open" => SearchListEvent::Open {
            text: value["text"].as_str().expect("text").to_owned(),
        },
        "load_more" => SearchListEvent::LoadMore {
            scope: scope(value["scope"].as_str().expect("scope")),
        },
        "response" => SearchListEvent::Response {
            request: number(value, "request"),
            status: u16::try_from(number(value, "status")).expect("status"),
            retry_after: value["retry_after"].as_str().map(str::to_owned),
            body: match value.get("body") {
                Some(body) => body.to_string().into_bytes(),
                None => value["body_text"]
                    .as_str()
                    .expect("body_text")
                    .as_bytes()
                    .to_vec(),
            },
            now_ms: number(value, "now_ms"),
        },
        "network_failed" => SearchListEvent::NetworkFailed {
            request: number(value, "request"),
        },
        "clock" => SearchListEvent::Clock {
            now_ms: number(value, "now_ms"),
        },
        "closed" => SearchListEvent::Closed,
        "app_paused" => SearchListEvent::AppPaused,
        "app_resumed" => SearchListEvent::AppResumed {
            now_ms: number(value, "now_ms"),
        },
        other => panic!("unknown event {other}"),
    }
}

fn effect(effect: &SearchListEffect) -> Value {
    match effect {
        SearchListEffect::Send { request, url } => {
            json!({ "type": "send", "request": request, "url": url })
        }
        SearchListEffect::WakeAt { at_ms } => json!({ "type": "wake_at", "at_ms": at_ms }),
    }
}

fn state(state: &ScopeState) -> String {
    match state {
        ScopeState::Idle => "idle".to_owned(),
        ScopeState::Loading => "loading".to_owned(),
        ScopeState::Paused { until_ms } => format!("paused:{until_ms}"),
        ScopeState::Failed { text } => format!("failed:{text}"),
    }
}

fn row(row: &SearchListRow) -> Value {
    let target = match &row.target {
        RowTarget::Release { feed_guid, title } => {
            json!({ "kind": "release", "feed_guid": feed_guid, "title": title })
        }
        RowTarget::Playlist { feed_guid, title } => {
            json!({ "kind": "playlist", "feed_guid": feed_guid, "title": title })
        }
        RowTarget::Curator { feed_guid, name } => {
            json!({ "kind": "curator", "feed_guid": feed_guid, "name": name })
        }
        RowTarget::ArtistPublisher { feed_guid, name } => {
            json!({ "kind": "artist_publisher", "feed_guid": feed_guid, "name": name })
        }
    };
    let entity = match row.entity {
        SearchEntity::Feed => "feed",
        SearchEntity::Track => "track",
        SearchEntity::Publisher => "publisher",
    };
    json!({
        "entity": entity,
        "entity_id": row.entity_id,
        "feed_guid": row.feed_guid,
        "feed_title": row.feed_title,
        "title": row.title,
        "type_word": row.type_word,
        "dot": row.dot.token(),
        "hollow": row.hollow,
        "subtitle": row.subtitle,
        "subtitle_is_fallback": row.subtitle_is_fallback,
        "image_url": row.image_url,
        "pub_date": row.pub_date,
        "duration_secs": row.duration_secs,
        "target": target,
    })
}

/// The view in the form of the case file, with each default.
fn actual_view(view: &SearchListView) -> Value {
    let mut scopes = Map::new();
    for (key, value) in SCOPES {
        let scope = view
            .scopes
            .iter()
            .find(|scope| scope.scope == value)
            .expect("each scope is in the view");
        let note = scope
            .note
            .as_ref()
            .map(|note| json!({ "title": note.title, "text": note.text }));
        scopes.insert(
            key.to_owned(),
            json!({
                "rows": scope.rows.iter().map(|row| row.id.clone()).collect::<Vec<_>>(),
                "state": state(&scope.state),
                "has_more": scope.has_more,
                "can_load_more": scope.can_load_more,
                "note": note,
            }),
        );
    }
    let publishers: Vec<_> = view.publishers.iter().map(|row| row.id.clone()).collect();
    json!({ "scopes": scopes, "publishers": publishers })
}

/// The expected view of a step, with each default.
fn expected_view(step: &Value) -> Value {
    let mut scopes = Map::new();
    for (key, _) in SCOPES {
        let given = step["view"].get(key).cloned().unwrap_or_else(|| json!({}));
        let mut scope = json!({
            "rows": [], "state": "idle", "has_more": false, "can_load_more": false, "note": null,
        });
        for (name, value) in given.as_object().expect("a scope is an object") {
            assert!(scope.get(name).is_some(), "unknown scope key {name}");
            scope[name] = value.clone();
        }
        scopes.insert(key.to_owned(), scope);
    }
    let publishers = step.get("publishers").cloned().unwrap_or_else(|| json!([]));
    json!({ "scopes": scopes, "publishers": publishers })
}

#[test]
fn search_list_cases() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/cases/search-list-cases.json");
    let document: Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("the case file")).expect("JSON");
    let base_url = document["base_url"].as_str().expect("base_url");
    let cases = document["cases"].as_array().expect("cases");
    assert!(!cases.is_empty(), "the case list is empty");
    let mut differences = Vec::new();
    for case in cases {
        for key in ["name", "owner", "source"] {
            assert!(!case[key].as_str().unwrap_or_default().is_empty(), "{key}");
        }
        let label = format!("{}: {}", case["owner"], case["name"]);
        let given = case.get("options").cloned().unwrap_or_else(|| json!({}));
        let options = SearchListOptions {
            plan: PlanOptions {
                send_exclusions_only: flag(&given, "send_exclusions_only"),
                search_medium: flag(&given, "search_medium"),
                search_role_filter: flag(&given, "search_role_filter"),
            },
            playlist_links: flag(&given, "playlist_links"),
        };
        let expected_rows = case.get("expected_rows").and_then(Value::as_object);
        let mut rows_seen = Vec::new();
        let mut list = SearchList::new(base_url, options);
        for (index, step) in case["steps"].as_array().expect("steps").iter().enumerate() {
            let effects: Vec<Value> = list
                .update(event(&step["event"]))
                .iter()
                .map(effect)
                .collect();
            if Value::Array(effects.clone()) != step["effects"] {
                differences.push(format!(
                    "{label} step {index}: effects {} != {}",
                    Value::Array(effects),
                    step["effects"]
                ));
            }
            let view = list.view();
            let actual = actual_view(&view);
            let expected = expected_view(step);
            if actual != expected {
                differences.push(format!("{label} step {index}: view {actual} != {expected}"));
            }
            let shown = view
                .scopes
                .iter()
                .flat_map(|scope| &scope.rows)
                .chain(&view.publishers);
            for shown_row in shown {
                if let Some(expected_row) = expected_rows.and_then(|rows| rows.get(&shown_row.id)) {
                    rows_seen.push(shown_row.id.clone());
                    if &row(shown_row) != expected_row {
                        differences.push(format!(
                            "{label} step {index}: row {} {} != {expected_row}",
                            shown_row.id,
                            row(shown_row)
                        ));
                    }
                }
            }
        }
        for id in expected_rows.into_iter().flat_map(Map::keys) {
            if !rows_seen.contains(id) {
                differences.push(format!("{label}: the row {id} never shows"));
            }
        }
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

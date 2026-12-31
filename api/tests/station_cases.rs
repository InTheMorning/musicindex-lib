//! Runs the station cases through the Rust API.
#[expect(
    dead_code,
    reason = "The station cases do not use the list state helper."
)]
mod common;
use common::{body, document, effect};
use musicindex_api::station::*;
use musicindex_language::Language;
use serde_json::{Value, json};

fn text(v: &Value, key: &str) -> String {
    v[key].as_str().unwrap_or_default().into()
}
fn group(v: &Value) -> MediumGroup {
    if v == "podcast" {
        MediumGroup::Podcast
    } else {
        MediumGroup::Music
    }
}
fn event(v: &Value, deletion: Option<&StationDeletion>) -> StationEvent {
    let id = text(v, "id");
    let now_ms = v["now_ms"].as_u64().unwrap_or_default();
    let unix_secs = v["unix_secs"].as_i64().unwrap_or_default();
    match v["type"].as_str().expect("event type") {
        "add_feed" => StationEvent::AddFeed {
            id,
            feed_guid: text(v, "feed_guid"),
            group: group(&v["group"]),
            live_item_guid: text(v, "live_item_guid"),
            title: text(v, "title"),
            image_url: v["image_url"].as_str().map(str::to_owned),
        },
        "add_typed" => StationEvent::AddTyped {
            id,
            name: text(v, "name"),
            stream: text(v, "stream"),
            alternate_stream: text(v, "alternate_stream"),
            track_info: text(v, "track_info"),
        },
        "update_typed" => StationEvent::UpdateTyped {
            id,
            name: text(v, "name"),
            stream: text(v, "stream"),
            alternate_stream: text(v, "alternate_stream"),
            track_info: text(v, "track_info"),
        },
        "delete" => StationEvent::Delete { id },
        "select" => StationEvent::Select { id },
        "select_quality" => StationEvent::SelectQuality {
            id,
            bandwidth: v["bandwidth"].as_i64(),
        },
        "select_stream" => StationEvent::SelectStream {
            id,
            candidate: serde_json::from_value(v["candidate"].clone()).expect("candidate"),
        },
        "restore" => StationEvent::Restore {
            deletion: deletion.cloned().expect("deletion"),
        },
        "open" => StationEvent::Open { now_ms, unix_secs },
        "play" => StationEvent::Play {
            id,
            now_ms,
            unix_secs,
        },
        "clock" => StationEvent::Clock { now_ms, unix_secs },
        "close" => StationEvent::Close,
        "network_failed" => StationEvent::NetworkFailed {
            request: v["request"].as_u64().expect("request"),
        },
        "response" => StationEvent::Response {
            request: v["request"].as_u64().expect("request"),
            status: u16::try_from(v["status"].as_u64().expect("status")).expect("status"),
            retry_after: v["retry_after"].as_str().map(str::to_owned),
            body: body(v),
            now_ms,
        },
        other => panic!("unknown event {other}"),
    }
}
fn values(v: &[musicindex_relay_client::live_item::LiveValueTag]) -> Value {
    json!(
        v.iter()
            .map(|v| json!({"uri":v.uri,"protocol":v.protocol}))
            .collect::<Vec<_>>()
    )
}
fn state(v: &StationState) -> Value {
    match v {
        StationState::Unread => json!({"type":"unread"}),
        StationState::Loading => json!({"type":"loading"}),
        StationState::OffAir => json!({"type":"off_air"}),
        StationState::Failed { text, failure } => {
            json!({"type":"failed","text":text,"failure":common::failure_name(*failure)})
        }
        StationState::Ready {
            live_item_guid,
            status,
        } => json!({"type":"ready","live_item_guid":live_item_guid,"status":status}),
    }
}
fn view(v: &StationListView) -> Value {
    json!({"selected":v.selected,"feed_guids":v.feed_guids,"is_full":v.is_full,"rows":v.rows.iter().map(|r| {
        let kind = match &r.kind { StationKind::Typed => json!({"type":"typed"}), StationKind::Feed { group, feed_guid } => json!({"type":"feed","group":group,"feed_guid":feed_guid}) };
        json!({"id":r.id,"kind":kind,"name":r.name,"image_url":r.image_url,"state":state(&r.state),"row_state":r.row_state,"live_item_guid":r.live_item_guid,"candidates":r.candidates,"versions":r.versions,"live_values":values(&r.live_values),"stream":r.stream,"alternate_stream":r.alternate_stream,"track_info":r.track_info,"can_play":r.can_play,"shows_live_dot":r.shows_live_dot})
    }).collect::<Vec<_>>()})
}
fn station(s: &Station) -> Value {
    let mut list = StationList::new("");
    list.update(StationEvent::Restore {
        deletion: StationDeletion {
            station: s.clone(),
            index: 0,
            was_selected: false,
        },
    });
    serde_json::from_str::<Value>(&list.to_json()).expect("stored station")[0].clone()
}
fn result(v: &StationResult) -> Value {
    json!({"changed":v.changed,"error":v.error.as_ref().map(|e| station_error_text(e, Language::En)),
        "deletion":v.deletion.as_ref().map(|d| json!({"station":station(&d.station),"index":d.index,"was_selected":d.was_selected})),
        "play":v.play.as_ref().map(|p| json!({"id":p.id,"candidates":p.candidates,"live_values":values(&p.live_values),"track_info":p.track_info,"selected_bandwidth":p.selected_bandwidth})),
        "effects":v.effects.iter().map(effect).collect::<Vec<_>>()})
}
fn subset(actual: &Value, expected: &Value, context: &str) {
    if let Some(object) = expected.as_object() {
        for (key, value) in object {
            assert!(actual.get(key).is_some(), "{context}: missing {key}");
            subset(&actual[key], value, &format!("{context}.{key}"));
        }
    } else if let Some(rows) = expected.as_array() {
        assert_eq!(
            actual.as_array().map(Vec::len),
            Some(rows.len()),
            "{context}"
        );
        for (i, row) in rows.iter().enumerate() {
            subset(&actual[i], row, &format!("{context}[{i}]"));
        }
    } else {
        assert_eq!(actual, expected, "{context}");
    }
}
#[test]
fn cases() {
    let doc = document("station");
    for case in doc["cases"].as_array().expect("cases") {
        let base = doc["base_url"].as_str().expect("base");
        let stored = case["json"].as_str().map_or_else(
            || case.get("stored").unwrap_or(&json!([])).to_string(),
            str::to_owned,
        );
        let list = StationList::read(base, &stored, case["selected"].as_str().map(str::to_owned));
        if case["read_error"] == true {
            assert!(list.is_err(), "{}", case["name"]);
            continue;
        }
        let mut list = list.expect("stored list");
        let mut deletion = None;
        let mut deletions = std::collections::HashMap::new();
        if let Some(expected) = case.get("view") {
            subset(
                &view(&list.view(Language::En)),
                expected,
                case["name"].as_str().expect("name"),
            );
        }
        for (i, step) in case["steps"].as_array().expect("steps").iter().enumerate() {
            if step["reload"] == true {
                list = StationList::read(base, &list.to_json(), list.view(Language::En).selected)
                    .expect("saved list");
            }
            let used = step["event"]["deletion"]
                .as_str()
                .and_then(|key| deletions.get(key))
                .cloned()
                .or_else(|| deletion.clone());
            if let Some(guid) = step["feed_station_check"].as_str() {
                let feed = serde_json::from_value(step["event"]["body"]["data"].clone()).unwrap();
                assert_eq!(
                    json!(feed_station_state(guid, &feed).candidates),
                    step["expect"]["result"]["play"]["candidates"],
                    "{} step {i} feed station candidates",
                    case["name"]
                );
            }
            let r = list.update(event(&step["event"], used.as_ref()));
            if let Some(key) = step["save_deletion"].as_str() {
                deletions.insert(key.to_owned(), r.deletion.clone().expect("saved deletion"));
            }
            if r.deletion.is_some() {
                deletion = r.deletion.clone();
            }
            let actual = json!({"result":result(&r),"view":view(&list.view(Language::En)),"stored":serde_json::from_str::<Value>(&list.to_json()).expect("stored")});
            if let Some(expected) = step["expect"].get("stored") {
                assert_eq!(
                    &actual["stored"], expected,
                    "{} step {i} stored",
                    case["name"]
                );
            }
            subset(
                &actual,
                &step["expect"],
                &format!("{} step {i}", case["name"]),
            );
        }
    }
}

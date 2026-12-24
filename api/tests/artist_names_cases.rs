//! Runs the artist-names cases through the Rust API.
mod common;
use common::{body, document, effect, state};
use musicindex_api::{ArtistNamesEvent, ArtistNamesList};
use musicindex_language::Language;
use serde_json::{Value, json};
fn event(value: &Value) -> ArtistNamesEvent {
    match value["type"].as_str().expect("type") {
        "open" => ArtistNamesEvent::Open {
            prefix: value["prefix"].as_str().expect("prefix").into(),
        },
        "response" => ArtistNamesEvent::Response {
            request: value["request"].as_u64().expect("request"),
            status: u16::try_from(value["status"].as_u64().expect("status")).expect("status"),
            retry_after: value["retry_after"].as_str().map(str::to_owned),
            body: body(value),
            now_ms: value["now_ms"].as_u64().expect("now_ms"),
        },
        "network_failed" => ArtistNamesEvent::NetworkFailed {
            request: value["request"].as_u64().expect("request"),
        },
        "clock" => ArtistNamesEvent::Clock {
            now_ms: value["now_ms"].as_u64().expect("now_ms"),
        },
        "closed" => ArtistNamesEvent::Closed,
        "app_paused" => ArtistNamesEvent::AppPaused,
        "app_resumed" => ArtistNamesEvent::AppResumed {
            now_ms: value["now_ms"].as_u64().expect("now_ms"),
        },
        other => panic!("unknown event {other}"),
    }
}
#[test]
fn cases() {
    let document = document("artist-names");
    for case in document["cases"].as_array().expect("cases") {
        let base = document["base_url"].as_str().expect("base_url");
        let mut list = match case["list"].as_str() {
            None => ArtistNamesList::new(base),
            Some("releases") => ArtistNamesList::releases(base),
            Some("hosts") => ArtistNamesList::hosts(base),
            Some(other) => panic!("unknown list {other}"),
        };
        for (index, step) in case["steps"].as_array().expect("steps").iter().enumerate() {
            let effects: Vec<_> = list
                .update(event(&step["event"]))
                .iter()
                .map(effect)
                .collect();
            assert_eq!(
                json!(effects),
                step["effects"],
                "{} step {index} effects",
                case["name"]
            );
            let view = list.view(Language::En);
            let rows: Vec<_> = view.rows.iter().map(|row| json!({
                "id": row.id, "name": row.name, "feed_guid": row.feed_guid, "image_url": row.image_url,
            })).collect();
            let actual = json!({"rows": rows, "state": state(&view.state)});
            assert_eq!(actual, step["view"], "{} step {index} view", case["name"]);
        }
    }
}

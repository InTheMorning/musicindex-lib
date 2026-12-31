//! Runs the node options cases through the Rust API.
mod common;

use common::{body, document, effect, state};
use musicindex_api::{
    ListState, NodeOptions, NodeOptionsEvent, NodeOptionsRead, NodeOptionsState, node_options,
    node_options_url,
};
use musicindex_language::Language;
use serde_json::{Value, json};

fn options_view(value: &NodeOptions) -> Value {
    json!({
        "list": {
            "send_exclusions_only": value.list.plan.send_exclusions_only,
            "search_medium": value.list.plan.search_medium,
            "search_role_filter": value.list.plan.search_role_filter,
            "search_agreed_role_other_than": value.list.search_agreed_role_other_than,
            "playlist_links": value.list.playlist_links,
        },
        "track_batch": value.track_batch,
        "link_facts": value.link_facts,
        "artist_newest": value.artist_newest,
        "sort": value.sort,
        "recent_tracks": value.recent_tracks,
        "host_list": value.host_list,
        "browse_agreed_role_other_than": value.browse_agreed_role_other_than,
    })
}

fn status(event: &Value) -> u16 {
    u16::try_from(event["status"].as_u64().expect("status")).expect("status")
}

#[test]
fn cases() {
    let document = document("node-options");
    let base = document["base_url"].as_str().expect("base_url");
    for case in document["cases"].as_array().expect("cases") {
        if case["model"] == "node_options_read" {
            read_case(base, case);
            continue;
        }
        for step in case["steps"].as_array().expect("steps") {
            let event = &step["event"];
            let mut actual = options_view(&node_options(status(event), &body(event)));
            actual["url"] = json!(node_options_url(base));
            let mut expected = step["view"].clone();
            if expected["list"]
                .get("search_agreed_role_other_than")
                .is_none()
            {
                expected["list"]["search_agreed_role_other_than"] = json!(false);
            }
            if expected.get("browse_agreed_role_other_than").is_none() {
                expected["browse_agreed_role_other_than"] = json!(false);
            }
            assert_eq!(actual, expected, "{}", case["name"]);
            assert_eq!(step["effects"], json!([]));
        }
    }
}

fn read_event(event: &Value) -> NodeOptionsEvent {
    let request = || event["request"].as_u64().expect("request");
    let now_ms = || event["now_ms"].as_u64().expect("now_ms");
    match event["type"].as_str().expect("event type") {
        "open" => NodeOptionsEvent::Open,
        "refresh" => NodeOptionsEvent::Refresh,
        "response" => NodeOptionsEvent::Response {
            request: request(),
            status: status(event),
            retry_after: event["retry_after"].as_str().map(str::to_owned),
            body: body(event),
            now_ms: now_ms(),
        },
        "network_failed" => NodeOptionsEvent::NetworkFailed { request: request() },
        "clock" => NodeOptionsEvent::Clock { now_ms: now_ms() },
        "app_paused" => NodeOptionsEvent::AppPaused,
        "app_resumed" => NodeOptionsEvent::AppResumed { now_ms: now_ms() },
        "closed" => NodeOptionsEvent::Closed,
        kind => panic!("Unknown node options event {kind}."),
    }
}

fn read_case(base: &str, case: &Value) {
    let mut read = NodeOptionsRead::new(base);
    for (index, step) in case["steps"].as_array().expect("steps").iter().enumerate() {
        let effects = read.update(read_event(&step["event"]));
        let view = read.view(Language::En);
        let state = match view.state {
            NodeOptionsState::Idle => json!("idle"),
            NodeOptionsState::Loading => json!("loading"),
            NodeOptionsState::Known => json!("known"),
            NodeOptionsState::Failed { text, failure } => {
                state(&ListState::Failed { text, failure })
            }
        };
        let options = view.options.map(|value| {
            let mut options = options_view(&value);
            options["list"]["podcasts"] = json!(value.list.podcasts);
            options["filter_fields"] = json!({
                "search": value.filter_fields.search,
                "lists": value.filter_fields.lists,
            });
            options
        });
        assert_eq!(
            json!(effects.iter().map(effect).collect::<Vec<_>>()),
            step["effects"],
            "{} step {index} effects",
            case["name"],
        );
        assert_eq!(
            json!({"state": state, "options": options, "is_reading": view.is_reading}),
            step["view"],
            "{} step {index} view",
            case["name"],
        );
    }
}

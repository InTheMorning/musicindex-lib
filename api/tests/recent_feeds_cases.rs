//! Runs the recent-feeds cases through the Rust API.
mod common;
use common::{body, document, effect, state};
use musicindex_api::{
    ListFilter, MediumGroup, PublisherLink, RecentFeedsEvent, RecentFeedsList, RecentFeedsQuery,
};
use musicindex_language::Language;
use musicindex_search::saved_filter::{FilterFields, SavedFilter};
use serde_json::{Value, json};
fn event(value: &Value) -> RecentFeedsEvent {
    match value["type"].as_str().expect("type") {
        "filter" => RecentFeedsEvent::Filter {
            filter: value["text"].as_str().map(|text| ListFilter {
                show_explicit: value["show_explicit"].as_bool().unwrap_or(false),
                saved: SavedFilter::parse(text).expect("filter"),
                fields: FilterFields::from_capabilities(&value["capabilities"]),
            }),
        },
        "open" => RecentFeedsEvent::Open {
            query: RecentFeedsQuery {
                artist_key: value["query"]["artist_key"].as_str().map(str::to_owned),
                medium: value["query"]["medium"].as_str().map(str::to_owned),
                limit: value["query"]["limit"]
                    .as_u64()
                    .map(|value| u32::try_from(value).expect("limit")),
                group: match value["query"]["group"].as_str() {
                    None | Some("music") => MediumGroup::Music,
                    Some("podcast") => MediumGroup::Podcast,
                    Some(other) => panic!("unknown group {other}"),
                },
            },
        },
        "load_more" => RecentFeedsEvent::LoadMore,
        "response" => RecentFeedsEvent::Response {
            request: value["request"].as_u64().expect("request"),
            status: u16::try_from(value["status"].as_u64().expect("status")).expect("status"),
            retry_after: value["retry_after"].as_str().map(str::to_owned),
            body: body(value),
            now_ms: value["now_ms"].as_u64().expect("now_ms"),
        },
        "network_failed" => RecentFeedsEvent::NetworkFailed {
            request: value["request"].as_u64().expect("request"),
        },
        "clock" => RecentFeedsEvent::Clock {
            now_ms: value["now_ms"].as_u64().expect("now_ms"),
        },
        "closed" => RecentFeedsEvent::Closed,
        "app_paused" => RecentFeedsEvent::AppPaused,
        "app_resumed" => RecentFeedsEvent::AppResumed {
            now_ms: value["now_ms"].as_u64().expect("now_ms"),
        },
        other => panic!("unknown event {other}"),
    }
}
#[test]
fn cases() {
    let document = document("recent-feeds");
    for case in document["cases"].as_array().expect("cases") {
        let mut list = RecentFeedsList::new(document["base_url"].as_str().expect("base_url"));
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

            let rows: Vec<_> = view.rows.iter().map(|row| json!({
                "id": row.id, "feed_guid": row.feed_guid, "title": row.title, "image_url": row.image_url,
                "release_date": row.release_date, "subtitle": row.subtitle, "subtitle_is_fallback": row.subtitle_is_fallback,
                "confirmed_publisher": row.confirmed_publisher.as_ref().map(link),
                "unconfirmed_publisher": row.unconfirmed_publisher.as_ref().map(link),
                "type_word": row.type_word,
            })).collect();
            let mut actual = json!({"rows": rows, "state": state(&view.state), "has_more": view.has_more, "can_load_more": view.can_load_more});
            // A view with no note leaves out the key.
            if let Some(note) = &view.note {
                actual["note"] = json!(note);
            }
            if step["view"].get("explicit_unknown").is_some() {
                actual["explicit_unknown"] = json!(view.explicit_unknown);
            }
            if step["view"].get("marks").is_some() {
                actual["marks"] = json!(
                    view.rows
                        .iter()
                        .map(|row| row.is_explicit)
                        .collect::<Vec<_>>()
                );
            }
            assert_eq!(actual, step["view"], "{} step {index} view", case["name"]);
        }
    }
}
fn link(link: &PublisherLink) -> Value {
    json!({"feed_guid": link.feed_guid, "title": link.title, "role": link.role, "role_agreement": link.role_agreement, "is_explicit": link.is_explicit})
}

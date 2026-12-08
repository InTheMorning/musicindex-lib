//! Runs the Live tab cases through the Rust API.
mod common;
use common::{body, document, effect, state};
use musicindex_api::{
    LiveTabEvent, LiveTabList, LiveTabRow, LiveTabSection, PublisherLink, RecentFeedRow,
};
use serde_json::{Value, json};

fn event(value: &Value) -> LiveTabEvent {
    let now_ms = value["now_ms"].as_u64().unwrap_or_default();
    let unix_secs = value["unix_secs"].as_i64().unwrap_or_default();
    match value["type"].as_str().expect("type") {
        "open" | "follows" => {
            let feeds = value["feeds"]
                .as_array()
                .expect("feeds")
                .iter()
                .map(|v| v.as_str().expect("feed").to_owned())
                .collect();
            let artist_keys = value["artist_keys"]
                .as_array()
                .expect("artist_keys")
                .iter()
                .map(|v| v.as_str().expect("key").to_owned())
                .collect();
            if value["type"] == "open" {
                LiveTabEvent::Open {
                    feeds,
                    artist_keys,
                    now_ms,
                    unix_secs,
                }
            } else {
                LiveTabEvent::Follows {
                    feeds,
                    artist_keys,
                    now_ms,
                    unix_secs,
                }
            }
        }
        "response" => LiveTabEvent::Response {
            request: value["request"].as_u64().expect("request"),
            status: u16::try_from(value["status"].as_u64().expect("status")).expect("status"),
            retry_after: value["retry_after"].as_str().map(str::to_owned),
            body: body(value),
            now_ms,
        },
        "network_failed" => LiveTabEvent::NetworkFailed {
            request: value["request"].as_u64().expect("request"),
        },
        "clock" => LiveTabEvent::Clock { now_ms, unix_secs },
        "app_resumed" => LiveTabEvent::AppResumed { now_ms, unix_secs },
        "closed" => LiveTabEvent::Closed,
        "app_paused" => LiveTabEvent::AppPaused,
        other => panic!("unknown event {other}"),
    }
}
fn row(r: &LiveTabRow) -> Value {
    let section = match r.section {
        LiveTabSection::LiveNow => "live_now",
        LiveTabSection::StartingSoon => "starting_soon",
        LiveTabSection::RecentlyLive => "recently_live",
    };
    json!({"id":r.id,"section":section,"feed_guid":r.feed_guid,"title":r.title,"feed_title":r.feed_title,
        "image_url":r.image_url,"scheduled_start":r.scheduled_start,"scheduled_end":r.scheduled_end,
        "stream_url":r.stream_url,"live_values":r.live_values.iter().map(|v| json!({"uri":v.uri,"protocol":v.protocol})).collect::<Vec<_>>(),
        "shows_live_dot":r.shows_live_dot,"can_play":r.can_play})
}
fn release(r: &RecentFeedRow) -> Value {
    json!({"id":r.id,"feed_guid":r.feed_guid,"title":r.title,"image_url":r.image_url,
        "release_date":r.release_date,"subtitle":r.subtitle,"subtitle_is_fallback":r.subtitle_is_fallback,
        "confirmed_publisher":r.confirmed_publisher.as_ref().map(link),
        "unconfirmed_publisher":r.unconfirmed_publisher.as_ref().map(link)})
}
fn link(link: &PublisherLink) -> Value {
    json!({"feed_guid":link.feed_guid,"title":link.title,"role":link.role,"role_agreement":link.role_agreement})
}
#[test]
fn cases() {
    let doc = document("live-tab");
    for case in doc["cases"].as_array().expect("cases") {
        let mut list = LiveTabList::new(doc["base_url"].as_str().expect("base_url"));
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
            let v = list.view();
            let actual = json!({"live_now":v.live_now.iter().map(row).collect::<Vec<_>>(),
                "starting_soon":v.starting_soon.iter().map(row).collect::<Vec<_>>(),
                "recently_live":v.recently_live.iter().map(row).collect::<Vec<_>>(),
                "new_releases":v.new_releases.iter().map(release).collect::<Vec<_>>(),
                "state":state(&v.state),"read_at_ms":v.read_at_ms});
            assert_eq!(actual, step["view"], "{} step {index} view", case["name"]);
        }
    }
}

//! Runs the Live tab cases through the Rust API.
mod common;
use common::{body, document, effect, state};
use musicindex_api::{
    LiveSegment, LiveSegmentView, LiveTabEvent, LiveTabList, LiveTabRow, LiveTabSection,
    PublisherLink, RecentFeedRow,
};
use serde_json::{Value, json};

fn event(value: &Value) -> LiveTabEvent {
    let now_ms = value["now_ms"].as_u64().unwrap_or_default();
    let unix_secs = value["unix_secs"].as_i64().unwrap_or_default();
    match value["type"].as_str().expect("type") {
        "segment" => LiveTabEvent::Segment {
            segment: segment(value["segment"].as_str().expect("segment")),
            now_ms,
            unix_secs,
        },
        "stations" => LiveTabEvent::Stations {
            feed_guids: serde_json::from_value(value["feed_guids"].clone()).expect("GUIDs"),
        },
        "filter" => LiveTabEvent::Filter {
            filter: value["text"]
                .as_str()
                .map(|text| musicindex_api::ListFilter {
                    saved: musicindex_search::saved_filter::SavedFilter::parse(text)
                        .expect("saved filter"),
                    fields: musicindex_search::saved_filter::FilterFields::from_capabilities(
                        &value["capabilities"],
                    ),
                }),
        },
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
    json!({"group":r.group,"status":r.status,"added":r.added,"id":r.id,"section":section,"feed_guid":r.feed_guid,"title":r.title,"feed_title":r.feed_title,
        "image_url":r.image_url,"scheduled_start":r.scheduled_start,"scheduled_end":r.scheduled_end,
        "stream_url":r.stream_url,"candidates":r.candidates,"live_values":r.live_values.iter().map(|v| json!({"uri":v.uri,"protocol":v.protocol})).collect::<Vec<_>>(),
        "shows_live_dot":r.shows_live_dot,"can_play":r.can_play})
}
fn release(r: &RecentFeedRow) -> Value {
    json!({"id":r.id,"feed_guid":r.feed_guid,"title":r.title,"image_url":r.image_url,
        "release_date":r.release_date,"subtitle":r.subtitle,"subtitle_is_fallback":r.subtitle_is_fallback,
        "confirmed_publisher":r.confirmed_publisher.as_ref().map(link),
        "unconfirmed_publisher":r.unconfirmed_publisher.as_ref().map(link),
        "type_word":r.type_word})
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
            let actual = json!({"segments":v.segments.iter().copied().map(segment_text).collect::<Vec<_>>(),"segment":segment_text(v.segment),"music":catalog(&v.music),"podcasts":catalog(&v.podcasts),"filter":filter(&v.filter),"live_now":v.live_now.iter().map(row).collect::<Vec<_>>(),
                "starting_soon":v.starting_soon.iter().map(row).collect::<Vec<_>>(),
                "recently_live":v.recently_live.iter().map(row).collect::<Vec<_>>(),
                "new_releases":v.new_releases.iter().map(release).collect::<Vec<_>>(),
                "state":state(&v.state),"read_at_ms":v.read_at_ms});
            if let Some(expected) = step.get("expect") {
                subset(&actual, expected, &format!("{} step {index}", case["name"]));
            } else {
                let mut expected = step["view"].clone();
                expected
                    .as_object_mut()
                    .expect("view")
                    .entry("filter")
                    .or_insert(json!("off"));
                assert_eq!(actual, expected, "{} step {index} view", case["name"]);
            }
        }
    }
}

fn segment(value: &str) -> LiveSegment {
    match value {
        "my_stations" => LiveSegment::MyStations,
        "music" => LiveSegment::Music,
        "podcasts" => LiveSegment::Podcasts,
        _ => panic!("segment"),
    }
}
fn segment_text(value: LiveSegment) -> &'static str {
    match value {
        LiveSegment::MyStations => "my_stations",
        LiveSegment::Music => "music",
        LiveSegment::Podcasts => "podcasts",
    }
}
fn filter(value: &musicindex_api::FilterState) -> &'static str {
    match value {
        musicindex_api::FilterState::Off => "off",
        musicindex_api::FilterState::Full => "full",
        musicindex_api::FilterState::Partial { .. } => "partial",
        musicindex_api::FilterState::NoRow => "no_row",
        musicindex_api::FilterState::TooManyExclusions { .. } => "too_many_exclusions",
    }
}
fn catalog(v: &LiveSegmentView) -> Value {
    let value = json!({"filter":filter(&v.filter),"missing": match &v.filter { musicindex_api::FilterState::Partial { missing, .. } => missing.clone(), _ => vec![] },"live_now":v.live_now.iter().map(row).collect::<Vec<_>>(),"starting_soon":v.starting_soon.iter().map(row).collect::<Vec<_>>(),"state":state(&v.state),"read_at_ms":v.read_at_ms});
    // A view with no note leaves out the key.
    let mut value = value;
    if let Some(note) = &v.note {
        value["note"] = json!(note);
    }
    value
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

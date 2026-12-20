//! Runs the play feed cases through the Rust API (api task 058).
use musicindex_api::{MediumGroup, play_feed_url, read_play_feed};
use serde_json::{Value, json};

fn text<'a>(event: &'a Value, key: &str) -> &'a str {
    event[key].as_str().expect(key)
}

fn step(event: &Value) -> Value {
    match text(event, "op") {
        "url" => json!(play_feed_url(
            text(event, "base"),
            text(event, "feed_guid"),
            serde_json::from_value::<MediumGroup>(event["group"].clone()).unwrap_or_default(),
        )),
        "read" => read_play_feed(text(event, "bytes").as_bytes()).map_or(Value::Null, |feed| {
            json!({"title": feed.title, "website_url": feed.website_url,
                "npub": feed.npub, "feed_url": feed.feed_url})
        }),
        other => panic!("Unknown op: {other}"),
    }
}

#[test]
fn cases() {
    let document: Value =
        serde_json::from_str(include_str!("../cases/play-feed-cases.json")).expect("JSON");
    let cases = document["cases"].as_array().expect("cases");
    assert_ne!(cases.len(), 0);
    for case in cases {
        for (index, s) in case["steps"].as_array().expect("steps").iter().enumerate() {
            assert_eq!(
                step(&s["event"]),
                s["expected"],
                "{} step {index}",
                case["name"]
            );
        }
    }
}

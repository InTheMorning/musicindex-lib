//! Runs the shared player line cases (musicindex ADR 0173).

use musicindex_api::player::{
    PlayerLinesInput, QueueItem, player_lines, player_song_feed, player_song_track,
};
use musicindex_api::{PlayFeed, read_play_feed};
use musicindex_relay_client::live_value::decode_live_value;
use serde_json::{Value, json};

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().expect(key)
}

fn feed_json(feed: &PlayFeed) -> Value {
    let artist = feed
        .artist
        .as_ref()
        .map(|artist| json!({"route": artist.route, "names": artist.names}));
    json!({
        "title": feed.title, "website_url": feed.website_url, "npub": feed.npub,
        "feed_url": feed.feed_url, "feed_guid": feed.feed_guid, "artist": artist,
    })
}

#[test]
fn cases() {
    let document: Value =
        serde_json::from_str(include_str!("../cases/player-line-cases.json")).expect("JSON");
    let cases = document["cases"].as_array().expect("cases");
    assert_ne!(cases.len(), 0);
    for case in cases {
        let name = text(case, "name");
        let queue = case["queue"].is_object().then(|| {
            let queue = &case["queue"];
            QueueItem {
                feed_guid: text(queue, "feed_guid").into(),
                group: serde_json::from_value(queue["group"].clone()).expect("group"),
                track_guid: text(queue, "track_guid").into(),
                title: text(queue, "title").into(),
                id: "id".into(),
                is_explicit: false,
                artist: None,
                image_url: None,
                audio_url: String::new(),
                candidates: Vec::new(),
                versions: Vec::new(),
                duration_seconds: None,
            }
        });
        let payload = case["payload"].is_object().then(|| {
            decode_live_value(&serde_json::to_vec(&case["payload"]).expect("payload JSON"))
                .expect("valid payload")
                .expect("payload")
        });
        let song = player_song_feed(queue.as_ref(), payload.as_ref());
        let actual_song = song
            .as_ref()
            .map(|song| json!({"feed_guid": song.feed_guid, "group": song.group}));
        assert_eq!(json!(actual_song), case["expected_song"], "{name}");

        let track_guid = player_song_track(queue.as_ref(), payload.as_ref());
        assert_eq!(json!(track_guid), case["expected_track"], "{name}");

        let feed = case["feed_body"]
            .is_object()
            .then(|| read_play_feed(&serde_json::to_vec(&case["feed_body"]).expect("feed JSON")))
            .flatten();
        if let Some(expected) = case.get("expected_feed") {
            assert_eq!(
                feed.as_ref().map_or(Value::Null, feed_json),
                *expected,
                "{name}"
            );
        }
        let lines = player_lines(&PlayerLinesInput {
            song,
            title: text(case, "title").into(),
            artist_text: text(case, "artist_text").into(),
            is_live_stream: case["is_live_stream"].as_bool().expect("is_live_stream"),
            feed,
            track_guid,
        });
        let release = lines.release.map(|release| {
            json!({
                "feed_guid": release.feed_guid, "title": release.title, "group": release.group,
            })
        });
        assert_eq!(
            json!({"title": lines.title, "title_accent": lines.title_accent,
                "artist": lines.artist, "artist_accent": lines.artist_accent,
                "release": release, "release_accent": lines.release_accent,
                "show_title": lines.show_title}),
            case["expected_lines"],
            "{name}",
        );
    }
}

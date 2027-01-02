//! Runs the info menu cases through the Rust API (api tasks 059, 060, 062 and 063).
use musicindex_api::player::QueueItem;
use musicindex_api::{
    InfoMenuAction, InfoMenuInput, InfoMenuStation, MediumGroup, PlayFeed, TrackSong,
    info_menu_state, info_menu_support_links, payload_group, track_song_select,
};
use musicindex_language::Language;
use musicindex_relay_client::live_value::LiveValuePayload;
use musicindex_relay_client::track_display::{SupportLink, TrackDisplay};
use serde_json::{Value, json};

fn text(value: &Value, key: &str) -> String {
    value[key].as_str().expect(key).to_owned()
}

fn optional(value: &Value, key: &str) -> Option<String> {
    value[key].as_str().map(str::to_owned)
}

fn group(value: &Value) -> MediumGroup {
    serde_json::from_value(value.clone()).expect("group")
}

fn song_json(song: &TrackSong) -> Value {
    json!({"feed_guid": song.feed_guid, "item_guid": song.item_guid, "title": song.title,
        "group": song.group})
}

fn song(event: &Value) -> Value {
    let queue = event["queue"].as_object().map(|queue| QueueItem {
        is_explicit: false,
        group: group(&queue["group"]),
        id: "id".into(),
        feed_guid: queue["feed_guid"].as_str().expect("feed_guid").into(),
        track_guid: queue["track_guid"].as_str().expect("track_guid").into(),
        title: queue["title"].as_str().expect("title").into(),
        artist: None,
        image_url: None,
        audio_url: String::new(),
        candidates: Vec::new(),
        versions: Vec::new(),
        duration_seconds: None,
    });
    let payload = event["payload"]
        .is_object()
        .then(|| payload(&event["payload"]));
    track_song_select(queue.as_ref(), &text(event, "title"), payload.as_ref())
        .as_ref()
        .map_or(Value::Null, song_json)
}

fn payload(value: &Value) -> LiveValuePayload {
    LiveValuePayload {
        episode_part: None,
        title: String::new(),
        event_guid: String::new(),
        block_guid: String::new(),
        feed_guid: optional(value, "feed_guid"),
        item_guid: optional(value, "item_guid"),
        destinations: Vec::new(),
        podcast_name: None,
        image: None,
        is_dead_block: value["is_dead_block"].as_bool().expect("dead"),
        is_payable: true,
        payload_type: None,
        group: optional(value, "group"),
    }
}

fn action(action: InfoMenuAction) -> Value {
    match action {
        InfoMenuAction::OpenUrl { url } => json!({"kind": "open_url", "url": url}),
        InfoMenuAction::CopyText { text } => json!({"kind": "copy_text", "text": text}),
        InfoMenuAction::OpenRelease {
            feed_guid,
            title,
            group,
        } => json!({"kind": "open_release", "feed_guid": feed_guid, "title": title,
            "group": group}),
        InfoMenuAction::EditStation => json!({"kind": "edit_station"}),
    }
}

fn menu(event: &Value) -> Value {
    let input = InfoMenuInput {
        group: event.get("group").map_or(MediumGroup::Music, group),
        song: event["song"].as_object().map(|song| TrackSong {
            feed_guid: song["feed_guid"].as_str().expect("feed_guid").into(),
            item_guid: song["item_guid"].as_str().expect("item_guid").into(),
            title: song["title"].as_str().expect("title").into(),
            group: group(&song["group"]),
        }),
        track_title: text(event, "track_title"),
        feed_guid: optional(event, "feed_guid"),
        feed: event["feed"].is_object().then(|| PlayFeed {
            title: optional(&event["feed"], "title"),
            website_url: optional(&event["feed"], "website_url"),
            npub: optional(&event["feed"], "npub"),
            feed_url: optional(&event["feed"], "feed_url"),
            ..PlayFeed::default()
        }),
        support_links: event["support_links"]
            .as_array()
            .expect("support_links")
            .iter()
            .map(|link| SupportLink {
                url: text(link, "url"),
                label: optional(link, "label"),
                shown_text: String::new(),
            })
            .collect(),
        station: event["station"].is_object().then(|| InfoMenuStation {
            name: text(&event["station"], "name"),
            typed: text(&event["station"], "kind") == "typed",
            stream_url: optional(&event["station"], "stream_url"),
        }),
    };
    let state = info_menu_state(&input, Language::En);
    let groups: Vec<Value> = state
        .groups
        .into_iter()
        .map(|group| {
            let entries: Vec<Value> = group
                .entries
                .into_iter()
                .map(|entry| json!({"label": entry.label, "action": action(entry.action)}))
                .collect();
            json!({"title": group.title, "entries": entries})
        })
        .collect();
    json!({"active": state.active, "groups": groups})
}

fn links(event: &Value) -> Value {
    let track = event["track"].is_object().then(|| TrackDisplay {
        artist: String::new(),
        title: String::new(),
        artwork: None,
        value: None,
        album: None,
        song_line: None,
        play_id: None,
        funding: event["track"]["funding"]
            .as_array()
            .expect("funding")
            .iter()
            .map(|link| SupportLink {
                url: text(link, "url"),
                label: optional(link, "label"),
                shown_text: text(link, "shown_text"),
            })
            .collect(),
        pub_date: None,
        kind: None,
    });
    let links = info_menu_support_links(
        event["queue_play"].as_bool().expect("queue_play"),
        track.as_ref(),
        event["value_ended"].as_bool().expect("value_ended"),
    );
    links
        .into_iter()
        .map(|link| json!({"url": link.url, "label": link.label, "shown_text": link.shown_text}))
        .collect()
}

#[test]
fn cases() {
    let document: Value =
        serde_json::from_str(include_str!("../cases/info-menu-cases.json")).expect("JSON");
    let cases = document["cases"].as_array().expect("cases");
    assert_ne!(cases.len(), 0);
    for case in cases {
        for (index, s) in case["steps"].as_array().expect("steps").iter().enumerate() {
            let event = &s["event"];
            let actual = match event["op"].as_str().expect("op") {
                "song" => song(event),
                "menu" => menu(event),
                "links" => links(event),
                "payload_group" => json!(payload_group(&payload(&event["payload"]))),
                other => panic!("Unknown op: {other}"),
            };
            assert_eq!(actual, s["expected"], "{} step {index}", case["name"]);
        }
    }
}

//! Runs the player cases against complete results and views.

#[expect(dead_code, reason = "This runner uses only the menu serializer.")]
#[path = "common/phone_lists.rs"]
mod phone_lists;
use phone_lists::menu_json;

#[path = "common/queue_tool.rs"]
mod queue_tool;

use musicindex_api::player::{
    LastSource, LaunchShown, OnDemandEvent, OnDemandPlays, PlaybackLog, PlaybackQueue,
    QueueEndAction, QueueEvent, QueueHistory, QueueSection, QueueSelectedRow, StreamStartError,
    boost_threshold_seconds, launch_shown, queue_end_action_setting,
};
use musicindex_api::{MediumGroup, StationKind};
use musicindex_language::Language;
use serde_json::{Value, json};

fn normalize(value: Value) -> Value {
    match value {
        Value::Number(n) => json!(n.as_f64().unwrap()),
        Value::Array(values) => Value::Array(values.into_iter().map(normalize).collect()),
        Value::Object(values) => {
            Value::Object(values.into_iter().map(|(k, v)| (k, normalize(v))).collect())
        }
        other => other,
    }
}
fn cases(subject: &str) -> Vec<Value> {
    let bytes = std::fs::read(format!(
        "{}/cases/player/{subject}-cases.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    serde_json::from_slice::<Value>(&bytes).unwrap()["cases"]
        .as_array()
        .unwrap()
        .clone()
}
fn bytes(event: &Value) -> Vec<u8> {
    if let Some(file) = event["file"].as_str() {
        std::fs::read(format!(
            "{}/cases/player/{file}",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap()
    } else if let Some(text) = event["body_text"].as_str() {
        text.as_bytes().to_vec()
    } else {
        serde_json::to_vec(&event["body"]).unwrap()
    }
}
#[test]
fn queue_cases() {
    run_queue_cases("queue");
}

#[test]
fn queue_select_cases() {
    run_queue_cases("queue-select");
}

fn run_queue_cases(subject: &str) {
    for case in cases(subject) {
        let mut model = PlaybackQueue::new();
        for (i, step) in case["steps"].as_array().unwrap().iter().enumerate() {
            let label = format!("{} step {i}", case["name"]);
            let event = &step["event"];
            let result = match event["type"].as_str().unwrap() {
                "read" => {
                    model = PlaybackQueue::read(&bytes(event)).unwrap();
                    json!({"type":"none"})
                }
                "roundtrip" => {
                    let stored = model.to_json();
                    model = PlaybackQueue::read(&stored).unwrap();
                    assert_eq!(model.to_json(), stored, "{label}: roundtrip bytes");
                    json!({"type":"none"})
                }
                "bad_read" => json!({"error":PlaybackQueue::read(&bytes(event)).is_err()}),
                _ => serde_json::to_value(
                    model.update(serde_json::from_value::<QueueEvent>(event.clone()).unwrap()),
                )
                .unwrap(),
            };
            assert_eq!(
                normalize(result),
                normalize(step["result"].clone()),
                "{label}: result"
            );
            if let Some(expected) = step.get("list_menu") {
                let selecting = step["selecting"].as_bool().unwrap_or_default();
                let language = Language::from_tag(step["language"].as_str().unwrap_or("en"));
                let menu = model.list_menu(selecting, language);
                assert_eq!(
                    json!(menu.as_ref().map(menu_json)),
                    *expected,
                    "{label}: menu"
                );
            }
            if let Some(expected) = step.get("feed_guids") {
                assert_eq!(&json!(model.feed_guids()), expected, "{label}: feed GUIDs");
            }
            if let Some(view) = step.get("view") {
                assert_eq!(
                    normalize(json!(model.view())),
                    normalize(view.clone()),
                    "{label}: view"
                );
            }
            if let Some(rows) = step.get("rows") {
                let actual: Vec<_> = model.rows().into_iter().map(|row| {
                    let mut value = json!({"id":row.id, "section":row.section, "index":row.index, "item_id":row.item.id});
                    if let Some(block) = row.play_block {
                        value["play_block"] = json!(block);
                    }
                    value
                }).collect();
                assert_eq!(json!(actual), *rows, "{label}: rows");
            }
            if let Some(expected) = step.get("history_tool") {
                match model.history() {
                    QueueHistory::Available { rows } => {
                        let ids: Vec<_> = rows.iter().map(|row| &row.id).collect();
                        assert_eq!(json!(ids), expected["rows"], "{label}: history identities");
                        let screen_rows: Vec<_> = model
                            .rows()
                            .into_iter()
                            .filter(|row| row.section == QueueSection::History)
                            .collect();
                        assert_eq!(rows, screen_rows, "{label}: history rows");
                    }
                    QueueHistory::NotAvailable { reason } => {
                        queue_tool::check_reason(reason, &expected["reason"], &label);
                    }
                }
            }
            if let Some(selection) = step.get("selection") {
                let input: Vec<QueueSelectedRow> =
                    serde_json::from_value(selection["input"].clone()).unwrap();
                let language = Language::from_tag(selection["language"].as_str().unwrap());
                assert_eq!(
                    json!(model.selection(&input, language)),
                    selection["expected"],
                    "{label}: selection"
                );
            }
            if let Some(stored) = step.get("stored") {
                let actual: Value = serde_json::from_slice(&model.to_json()).unwrap();
                assert_eq!(
                    normalize(actual),
                    normalize(stored.clone()),
                    "{label}: stored"
                );
            }
        }
    }
}
#[test]
fn end_action_cases() {
    for case in cases("end-action") {
        let result = queue_end_action_setting(
            case["stored"].as_str().map(str::to_owned),
            case["then_play_station"].as_bool().unwrap(),
        );
        assert_eq!(
            serde_json::to_value(&result).unwrap(),
            case["result"],
            "{}",
            case["name"]
        );
        assert_eq!(result.action.text(), case["text"]);
        assert_eq!(result.action.label(Language::En), case["label"]);
    }
}
#[test]
fn on_demand_cases() {
    for case in cases("on-demand") {
        let mut model = OnDemandPlays::new();
        for (i, step) in case["steps"].as_array().unwrap().iter().enumerate() {
            let event = &step["event"];
            let result = if event["type"] == "threshold" {
                json!(boost_threshold_seconds(
                    event["duration_seconds"].as_f64(),
                    event["minimum_play_seconds"].as_i64().unwrap()
                ))
            } else {
                serde_json::to_value(
                    model.update(serde_json::from_value::<OnDemandEvent>(event.clone()).unwrap()),
                )
                .unwrap()
            };
            assert_eq!(
                normalize(result),
                normalize(step["result"].clone()),
                "{} step {i} result",
                case["name"]
            );
            assert_eq!(
                normalize(serde_json::to_value(model.view()).unwrap()),
                normalize(step["view"].clone()),
                "{} step {i} view",
                case["name"]
            );
        }
    }
}
#[test]
fn log_cases() {
    for case in cases("log") {
        let mut model = PlaybackLog::new();
        for (i, step) in case["steps"].as_array().unwrap().iter().enumerate() {
            let event = &step["event"];
            match event["type"].as_str().unwrap() {
                "read" => {
                    model =
                        PlaybackLog::read(&serde_json::to_vec(&event["entries"]).unwrap()).unwrap();
                }
                "roundtrip" => model = PlaybackLog::read(&model.to_json()).unwrap(),
                _ => model.update(serde_json::from_value(event.clone()).unwrap()),
            }
            assert_eq!(Value::Null, step["result"]);
            assert_eq!(
                normalize(serde_json::to_value(model.view()).unwrap()),
                normalize(step["view"].clone()),
                "{} step {i} view",
                case["name"]
            );
            assert_eq!(model.text(), step["text"], "{} step {i} text", case["name"]);
        }
    }
}
#[test]
fn nonfinite_positions_do_not_count() {
    let mut model = OnDemandPlays::new();
    model.update(OnDemandEvent::Start {
        item_id: "a".into(),
        play_id: "one".into(),
        duration_seconds: Some(f64::NAN),
        position: 0.0,
    });
    for position in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        model.update(OnDemandEvent::Played { position });
        model.update(OnDemandEvent::Seek { position });
    }
    model.update(OnDemandEvent::Played { position: 5.0 });
    assert_eq!(model.view().current.unwrap().played_seconds, 5.0);
    assert_eq!(boost_threshold_seconds(Some(f64::NAN), 60), 60.0);
    assert_eq!(boost_threshold_seconds(Some(f64::INFINITY), 60), 60.0);
}
#[test]
fn queue_item_uses_page_fields_and_app_identity() {
    let item = musicindex_api::FeedPageItem {
        is_explicit: false,
        group: musicindex_api::MediumGroup::Music,
        feed_guid: "f".into(),
        track_guid: "t".into(),
        title: "Title".into(),
        artist: Some("Artist".into()),
        image_url: Some("https://example.com/art.jpg".into()),
        audio_url: "https://example.com/audio.mp3".into(),
        candidates: serde_json::from_value(json!([
            {"kind":"enclosure","sources":["https://example.com/audio.mp3"]},
            {"kind":"alternate","mimeType":"audio/ogg","sources":["https://example.com/audio.ogg"]}
        ]))
        .unwrap(),
        versions: Vec::new(),
        duration_secs: Some(123),
        pub_date: None,
    };
    let first = musicindex_api::player::queue_item(&item, "one".into());
    let second = musicindex_api::player::queue_item(&item, "two".into());
    assert_eq!(first.feed_guid, item.feed_guid);
    assert_eq!(first.track_guid, item.track_guid);
    assert_eq!(first.title, item.title);
    assert_eq!(first.artist, item.artist);
    assert_eq!(first.image_url, item.image_url);
    assert_eq!(first.audio_url, item.audio_url);
    assert_eq!(first.candidates, item.candidates);
    assert_eq!(first.duration_seconds, Some(123.0));
    assert_ne!(first.id, second.id);
    assert_eq!(
        musicindex_api::player::END_ACTION_KEY,
        "rainbrook.queue.endAction"
    );
    assert_eq!(
        musicindex_api::player::THEN_PLAY_STATION_KEY,
        "rainbrook.queue.thenPlayStation"
    );
    assert_eq!(QueueEndAction::Stop.text(), "stop");
}

fn screen_number(v: &Value) -> f64 {
    match v.as_str() {
        Some("NaN") => f64::NAN,
        Some("Infinity") => f64::INFINITY,
        Some("-Infinity") => f64::NEG_INFINITY,
        _ => v.as_f64().unwrap(),
    }
}
#[test]
fn play_time_cases() {
    use musicindex_api::player::play_time;
    for c in cases("play-time") {
        let n = screen_number(&c["seconds"]);
        assert_eq!(
            json!({"text":play_time::text(n),"behind_live":play_time::behind_live(n, Language::En),"spoken":play_time::spoken(n, Language::En)}),
            c["expected"],
            "{}",
            c["name"]
        );
    }
}
#[test]
fn transport_cases() {
    use musicindex_api::player::*;
    for c in cases("transport") {
        let source: TransportSource = serde_json::from_value(c["source"].clone()).unwrap();
        let state: PlaybackState = serde_json::from_value(c["state"].clone()).unwrap();
        let actual = json!({"lock_commands":source.lock_commands(),"previous_next":source.previous_next(),"seek_range":source.seek_range(),"has_window":source.has_window(),"main_control":source.main_control(&state),"status_text":state.status_text(Language::En),"can_stop":state.can_stop(),"error_message":state.error_message(Language::En),"skip_backward_seconds":SKIP_BACKWARD_SECONDS,"skip_forward_seconds":SKIP_FORWARD_SECONDS,"restart_threshold_seconds":RESTART_THRESHOLD_SECONDS});
        assert_eq!(
            normalize(actual),
            normalize(c["expected"].clone()),
            "{}",
            c["name"]
        );
    }
}
#[test]
fn screen_cases() {
    use musicindex_api::player::*;
    for c in cases("screen") {
        let actual = match c["type"].as_str().unwrap() {
            "seek_row" => serde_json::to_value(SeekRow::new(
                screen_number(&c["position"]),
                screen_number(&c["duration_seconds"]),
                Language::En,
            ))
            .unwrap(),
            "source_name" => {
                let l = &c["live_item"];
                let live = (!l.is_null()).then(|| musicindex_api::LiveTabRow {
                    lines: Vec::new(),
                    is_explicit: false,
                    group: l.get("group").map_or(MediumGroup::Music, |group| {
                        serde_json::from_value(group.clone()).unwrap()
                    }),
                    status: "live".into(),
                    added: false,
                    id: "live".into(),
                    section: musicindex_api::LiveTabSection::LiveNow,
                    feed_guid: l["feed_guid"].as_str().unwrap_or("feed").into(),
                    title: l["title"].as_str().unwrap().into(),
                    feed_title: l["feed_title"].as_str().map(str::to_owned),
                    image_url: None,
                    scheduled_start: None,
                    scheduled_end: None,
                    stream_url: None,
                    candidates: vec![],
                    versions: Vec::new(),
                    live_values: vec![],
                    shows_live_dot: true,
                    can_play: true,
                });
                let context_page: Option<QueuePage> =
                    serde_json::from_value(c["queue_context_page"].clone()).unwrap();
                let station = &c["station"];
                let station = match station["type"].as_str() {
                    Some("feed") => Some(StationKind::Feed {
                        group: serde_json::from_value(station["group"].clone()).unwrap(),
                        feed_guid: station["feed_guid"].as_str().unwrap().into(),
                    }),
                    Some("typed") => Some(StationKind::Typed),
                    None => None,
                    Some(kind) => panic!("Unknown station type: {kind}"),
                };
                serde_json::to_value(source_name(
                    live.as_ref(),
                    c["queue_context_title"].as_str(),
                    c["station_name"].as_str(),
                    c["app_name"].as_str().unwrap(),
                    context_page.as_ref(),
                    station.as_ref(),
                ))
                .unwrap()
            }
            "screen" => {
                let i = &c["input"];
                let w = &i["window"];
                let input = PlayerScreenInput {
                    state: serde_json::from_value(i["state"].clone()).unwrap(),
                    has_saved_stream: i["has_saved_stream"].as_bool().unwrap(),
                    waiting_for_network: i["waiting_for_network"].as_bool().unwrap(),
                    source: serde_json::from_value(i["source"].clone()).unwrap(),
                    window: (!w.is_null()).then(|| {
                        musicindex_stream::hls_window::HlsWindow::new(
                            screen_number(&w["start"]),
                            screen_number(&w["live_edge"]),
                            screen_number(&w["target_duration"]),
                            screen_number(&w["buffer_setting"]),
                        )
                        .unwrap()
                    }),
                    position: (!i["position"].is_null()).then(|| screen_number(&i["position"])),
                    duration_seconds: (!i["duration_seconds"].is_null())
                        .then(|| screen_number(&i["duration_seconds"])),
                };
                serde_json::to_value(player_screen(&input, Language::En)).unwrap()
            }
            other => panic!("{other}"),
        };
        assert_eq!(
            normalize(actual),
            normalize(c["expected"].clone()),
            "{}",
            c["name"]
        );
    }
}

fn last_source(value: &Value) -> LastSource {
    let id = || value["id"].as_str().unwrap().to_owned();
    match value["type"].as_str().unwrap() {
        "queue" => LastSource::Queue,
        "station" => LastSource::Station { id: id() },
        "live_item" => LastSource::LiveItem { id: id() },
        other => panic!("unknown last source {other}"),
    }
}
fn shown_value(value: &LaunchShown) -> Value {
    match value {
        LaunchShown::Station { id } => json!({"type":"station","id":id}),
        LaunchShown::LiveItem { id } => json!({"type":"live_item","id":id}),
        LaunchShown::QueueItem => json!({"type":"queue_item"}),
        LaunchShown::Nothing => json!({"type":"nothing"}),
        LaunchShown::WaitForLive => json!({"type":"wait_for_live"}),
    }
}
fn ids(value: &Value) -> Vec<String> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|id| id.as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn launch_source_cases() {
    for case in cases("launch-source") {
        let name = &case["name"];
        match case["kind"].as_str().unwrap() {
            "read" => {
                let stored = case["stored_text"].as_str().map(str::as_bytes);
                let read = LastSource::read(stored);
                assert_eq!(read, last_source(&case["last_source"]), "{name}");
                assert_eq!(LastSource::read(Some(&read.to_json())), read, "{name}");
            }
            "write" => {
                let source = last_source(&case["last_source"]);
                assert_eq!(
                    String::from_utf8(source.to_json()).unwrap(),
                    case["json_text"].as_str().unwrap(),
                    "{name}"
                );
            }
            "shown" => {
                let live = (!case["live_now_ids"].is_null()).then(|| ids(&case["live_now_ids"]));
                let shown = launch_shown(
                    &last_source(&case["stored"]),
                    &ids(&case["station_ids"]),
                    live.as_deref(),
                    case["queue_has_current"].as_bool().unwrap(),
                );
                assert_eq!(shown_value(&shown), case["shown"], "{name}");
            }
            other => panic!("unknown kind {other}"),
        }
    }
}
#[test]
fn limits_cases() {
    use musicindex_api::player::{LimitsEvent, PlaybackLimits};
    for case in cases("limits") {
        let mut model = PlaybackLimits::new();
        for (i, step) in case["steps"].as_array().unwrap().iter().enumerate() {
            let event = serde_json::from_value::<LimitsEvent>(step["event"].clone()).unwrap();
            assert_eq!(
                normalize(serde_json::to_value(model.update(event)).unwrap()),
                normalize(step["result"].clone()),
                "{} step {i} result",
                case["name"]
            );
            assert_eq!(
                normalize(serde_json::to_value(model.view()).unwrap()),
                normalize(step["view"].clone()),
                "{} step {i} view",
                case["name"]
            );
        }
    }
}
#[test]
fn stream_start_error_cases() {
    for case in cases("stream-start-error") {
        let error: StreamStartError = serde_json::from_value(case["error"].clone()).unwrap();
        let language = Language::from_tag(case["language"].as_str().unwrap());
        assert_eq!(
            error.message(language),
            case["expected"].as_str().unwrap(),
            "{}",
            case["name"]
        );
    }
}

#[test]
fn on_demand_transport_cases() {
    use musicindex_api::player::TransportSource;
    let document: Value =
        serde_json::from_str(include_str!("../cases/player/transport-cases.json")).unwrap();
    let cases = document["on_demand_cases"].as_array().unwrap();
    assert_eq!(cases.len(), 9);
    for c in cases {
        let group = match c["group"].as_str().unwrap() {
            "music" => musicindex_api::MediumGroup::Music,
            "podcast" => musicindex_api::MediumGroup::Podcast,
            other => panic!("unknown group {other}"),
        };
        let actual = TransportSource::on_demand(
            c["feed_guid"].as_str().unwrap(),
            group,
            c["private_medium"].as_str(),
            c["has_songs"].as_bool(),
        );
        let expected: TransportSource = serde_json::from_value(c["expected"].clone()).unwrap();
        assert_eq!(actual, expected, "{}", c["name"]);
    }
}

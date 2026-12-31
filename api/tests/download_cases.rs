//! Shared download cases (musicindex ADR 0117 R-CORE-5).
use musicindex_api::download::*;
use musicindex_language::Language;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::{collections::BTreeSet, path::Path};
fn read<T: DeserializeOwned>(v: &Value) -> T {
    serde_json::from_value(v.clone()).unwrap()
}
fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap()
}
fn fraction(v: &Value) -> Option<f64> {
    match v.as_str() {
        Some("nan") => Some(f64::NAN),
        Some("infinity") => Some(f64::INFINITY),
        Some("-infinity") => Some(f64::NEG_INFINITY),
        _ => v.as_f64(),
    }
}
fn bytes(v: &Value) -> Vec<u8> {
    serde_json::to_vec(v).unwrap()
}
fn effects_json(effects: Vec<DownloadEffect>) -> Value {
    let mut value = serde_json::to_value(effects).unwrap();
    for e in value.as_array_mut().unwrap() {
        if e.get("json").is_some() {
            e["json"] = serde_json::from_slice(&read::<Vec<u8>>(&e["json"])).unwrap();
        }
    }
    value
}
fn check_track_actions(c: &Value) {
    let mut input: TrackRowInput = read(&c["input"]);
    let actions = track_row_actions(&input, Language::En);
    assert_eq!(json!(actions), c["expected"]);
    if input.place == TrackRowPlace::List {
        for place in [TrackRowPlace::Context, TrackRowPlace::History] {
            input.place = place;
            let row_actions = track_row_actions(&input, Language::En);
            assert_eq!(row_actions, actions, "{place:?}");
            assert!(row_actions.trailing_full.is_none());
            assert!(!row_actions.menu.iter().any(|item| matches!(
                item.action,
                TrackRowAction::RemoveFromUpNext | TrackRowAction::RemoveFromPlaylist
            )));
        }
    }
    for (slide, full) in [
        (&actions.leading, actions.leading_full),
        (&actions.trailing, actions.trailing_full),
    ] {
        assert!(slide.iter().all(|item| actions.menu.contains(item)));
        if let Some(full) = full {
            assert_eq!(slide.first().map(|item| item.action), Some(full));
        }
    }
}
fn check_settings(c: &Value) {
    use musicindex_api::library::{LibraryAddItems, LibraryEvent, LibraryModel};
    let language = Language::from_tag(c["language"].as_str().unwrap_or("en"));
    match text(c, "op") {
        "view" => {
            let settings = c
                .get("settings")
                .map_or_else(DownloadSettings::default, read);
            let view = download_settings_view(settings, language);
            assert_eq!(json!(view), c["expected"]);
        }
        "auto" => {
            let mut model = DownloadModel::new();
            for event in c["events"].as_array().unwrap() {
                assert_eq!(model.update(read(event)), [] as [DownloadEffect; 0]);
            }
            for query in c["queries"].as_array().unwrap() {
                let items = &query["items"];
                let items = match text(items, "type") {
                    "release" => LibraryAddItems::Release {
                        release: read(&items["release"]),
                    },
                    "tracks" => LibraryAddItems::Tracks {
                        tracks: read(&items["tracks"]),
                    },
                    op => panic!("Unknown add type {op}"),
                };
                let jobs = model.auto_download_jobs(&items);
                assert_eq!(json!(jobs), query["expected"]);
            }
        }
        "podcast_guids" => {
            let mut library = LibraryModel::new();
            library.update(LibraryEvent::Load {
                library: Some(bytes(&c["library"])),
                follows: None,
            });
            assert_eq!(json!(library.podcast_track_guids()), c["expected"]);
        }
        op => panic!("Unknown operation {op}"),
    }
}

fn check_reasons(model: &DownloadModel, step: &Value) {
    if let Some(queries) = step["reasons"].as_array() {
        for query in queries {
            let language = Language::from_tag(text(query, "language"));
            let reason = if let Some(track) = query["track_guid"].as_str() {
                model.wait_reason(track, language)
            } else {
                model.release_wait_reason(&read::<Vec<String>>(&query["track_guids"]), language)
            };
            assert_eq!(json!(reason), query["expected"]);
            if let Some(word) = query["word"].as_str() {
                let state: LibraryItemState = read(&query["state"]);
                assert_eq!(state.word_with_reason(reason.as_deref(), language), word);
            }
        }
    }
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "The runner applies the shared case files"
)]
fn shared_download_cases() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("cases/download");
    for subject in [
        "queue",
        "stored",
        "file-name",
        "item-state",
        "model",
        "network",
        "settings",
        "playback",
        "track-actions",
    ] {
        let cases: Vec<Value> = serde_json::from_slice(
            &std::fs::read(root.join(format!("{subject}-cases.json"))).unwrap(),
        )
        .unwrap();
        for c in &cases {
            eprintln!("{subject}: {}", c["name"]);
            assert!(c["owner"].is_string() && c["source"].is_string());
            match subject {
                "track-actions" => check_track_actions(c),
                "settings" => check_settings(c),
                "queue" => {
                    let mut queue = DownloadQueue::new();
                    for step in c["steps"].as_array().unwrap() {
                        let now = step["now_ms"].as_u64().unwrap_or(0);
                        match text(step, "op") {
                            "enqueue" => queue.enqueue(read(&step["jobs"])),
                            "start" => assert_eq!(json!(queue.start(now)), step["started"]),
                            "finished" => queue.finished(text(step, "track_guid")),
                            "failed" => queue.failed(
                                text(step, "track_guid"),
                                read(&step["rate_limit_secs"]),
                                now,
                            ),
                            "cancel" => queue.cancel(&read(&step["track_guids"])),
                            "requeue" => queue.requeue_running(&read(&step["except_"])),
                            "roundtrip" => {
                                let written = queue.write();
                                queue = DownloadQueue::read(&written);
                                assert_eq!(
                                    serde_json::from_slice::<Value>(&queue.write()).unwrap(),
                                    serde_json::from_slice::<Value>(&written).unwrap()
                                );
                            }
                            op => panic!("Unknown operation {op}"),
                        }
                        if let Some(states) = step["states"].as_object() {
                            for (guid, state) in states {
                                assert_eq!(json!(queue.state(guid)), *state);
                            }
                        }
                        assert_eq!(json!(queue.next_start(now)), step["next_start"]);
                    }
                }
                "stored" => {
                    let input = if let Some(file) = c["file"].as_str() {
                        std::fs::read(root.join(file)).unwrap()
                    } else {
                        text(c, "bytes").as_bytes().to_vec()
                    };
                    if text(c, "op").starts_with("queue") {
                        let written = DownloadQueue::read(&input).write();
                        if c["exact_bytes"] == true {
                            assert_eq!(written, input);
                        }
                        let result: Value = serde_json::from_slice(&written).unwrap();
                        let expected = c["expected"].clone();
                        assert_eq!(result, expected);
                    } else {
                        let result = read_pending_deletions(&input);
                        let expected: BTreeSet<String> = if c.get("file").is_some() {
                            serde_json::from_slice(&input).unwrap()
                        } else {
                            read(&c["expected"])
                        };
                        assert_eq!(result, expected);
                        assert_eq!(
                            serde_json::from_slice::<Vec<String>>(&write_pending_deletions(
                                &result
                            ))
                            .unwrap(),
                            result.into_iter().collect::<Vec<_>>()
                        );
                    }
                }
                "file-name" => {
                    if text(c, "op") == "name" {
                        assert_eq!(download_file_stem(text(c, "track_guid")), text(c, "stem"));
                        assert_eq!(
                            download_file_name(text(c, "track_guid"), text(c, "audio_url")),
                            text(c, "file_name")
                        );
                    }
                    assert_eq!(
                        json!(download_track_guid(text(c, "file_name"))),
                        c["expected"]
                    );
                }
                "item-state" => match text(c, "op") {
                    "track" => assert_eq!(
                        json!(track_item_state(
                            c["in_library"].as_bool().unwrap(),
                            c["has_file"].as_bool().unwrap(),
                            read(&c["job"]),
                            fraction(&c["fraction"])
                        )),
                        c["expected"]
                    ),
                    "release" => assert_eq!(
                        json!(release_item_state(
                            c["in_library"].as_bool().unwrap(),
                            &read::<Vec<LibraryItemState>>(&c["tracks"])
                        )),
                        c["expected"]
                    ),
                    "words" => {
                        let s: LibraryItemState = read(&c["state"]);
                        assert_eq!(s.word(Language::En), text(c, "word"));
                        assert_eq!(s.page_word(Language::En), text(c, "page_word"));
                        assert_eq!(json!(s.tap()), c["tap"]);
                        assert_eq!(json!(s.player_tap()), c["player_tap"]);
                        assert_eq!(json!(s.color_role()), c["color_role"]);
                    }
                    op => panic!("Unknown operation {op}"),
                },
                "model" | "network" => {
                    let mut model = DownloadModel::new();
                    for step in c["steps"].as_array().unwrap() {
                        let mut event = step["event"].clone();
                        if event["type"] == "enqueue"
                            && let Some(tracks) = event.get("tracks")
                        {
                            let tracks: Vec<musicindex_api::library::LibraryTrack> = read(tracks);
                            event["jobs"] =
                                json!(tracks.iter().map(DownloadJob::from).collect::<Vec<_>>());
                        }
                        if event["type"] == "launch" {
                            for k in ["queue", "pending_deletions"] {
                                if !event[k].is_null() {
                                    event[k] = json!(bytes(&event[k]));
                                }
                            }
                        }
                        assert_eq!(
                            effects_json(model.update(read(&event))),
                            step["effects"],
                            "{}",
                            step["event"]
                        );
                        check_reasons(&model, step);
                        if let Some(state) = step.get("release_state") {
                            let tracks: Vec<(String, bool)> = read(&c["release_tracks"]);
                            assert_eq!(json!(model.release_state(false, &tracks)), *state);
                        }
                        if let Some(batch) = step.get("batch") {
                            let undo = batch["undo"].as_u64().unwrap();
                            assert_eq!(json!(model.batch_count(undo)), batch["count"]);
                            assert_eq!(
                                json!(model.later_downloads(undo)),
                                batch["later_downloads"]
                            );
                        }
                        if let Some(queries) = step["queries"].as_array() {
                            for query in queries {
                                let g = text(query, "track_guid");
                                let member = query["in_library"].as_bool().unwrap();
                                assert_eq!(json!(model.track_state(g, member)), query["state"]);
                                assert_eq!(
                                    json!(model.release_state(member, &[(g.into(), member)])),
                                    query["state"]
                                );
                                assert_eq!(json!(model.can_download(g)), query["can_download"]);
                                assert_eq!(json!(model.has_download(g)), query["has_download"]);
                                assert_eq!(
                                    json!(model.plays_from_file(g)),
                                    query["plays_from_file"]
                                );
                            }
                        }
                        if let Some(queries) = step["may_store"].as_array() {
                            for query in queries {
                                assert_eq!(
                                    json!(model.may_store(
                                        text(query, "track_guid"),
                                        text(query, "task_id")
                                    )),
                                    query["expected"]
                                );
                            }
                        }
                    }
                }
                "playback" => match text(c, "op") {
                    "job" => {
                        let track: musicindex_api::library::LibraryTrack = read(&c["track"]);
                        let job = DownloadJob::from(&track);
                        assert_eq!(job.id(), track.track_guid);
                        assert_eq!(json!(job), c["expected"]);
                    }
                    "source" => assert_eq!(
                        json!(playback_source(
                            &read(&c["item"]),
                            &read(&c["downloaded"]),
                            c["show_explicit"].as_bool().unwrap_or(false)
                        )),
                        c["expected"]
                    ),
                    "setting" => {
                        assert_eq!(DOWNLOAD_WHAT_YOU_ADD_KEY, text(c, "key"));
                        assert_eq!(json!(DOWNLOAD_WHAT_YOU_ADD_DEFAULT), c["default"]);
                    }
                    op => panic!("Unknown operation {op}"),
                },
                _ => unreachable!(),
            }
        }
        println!("{subject}: {} cases", cases.len());
    }
}

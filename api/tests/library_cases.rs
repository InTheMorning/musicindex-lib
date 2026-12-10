//! Runs the Library cases of Rainbrook ADR 0044 through the step function.

use musicindex_api::library::{
    FollowKind, FollowList, LibraryContents, LibraryEffect, LibraryEvent, LibraryModel,
};
use serde_json::{Value, json};
use std::path::Path;

fn file(event: &Value, key: &str) -> Option<Vec<u8>> {
    if let Some(name) = event.get(format!("{key}_fixture")).and_then(Value::as_str) {
        return Some(
            std::fs::read(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("cases/library")
                    .join(name),
            )
            .unwrap(),
        );
    }
    if let Some(text) = event.get(format!("{key}_text")) {
        return text.as_str().map(|text| text.as_bytes().to_vec());
    }
    event
        .get(key)
        .map(|value| serde_json::to_vec(value).unwrap())
}

fn event(value: &Value) -> LibraryEvent {
    let text = |key: &str| value[key].as_str().unwrap().to_owned();
    match value["type"].as_str().unwrap() {
        "load" => LibraryEvent::Load {
            library: file(value, "library"),
            follows: file(value, "follows"),
        },
        "add_release" => LibraryEvent::AddRelease {
            release: serde_json::from_value(value["release"].clone()).unwrap(),
        },
        "add_track" => LibraryEvent::AddTrack {
            track: serde_json::from_value(value["track"].clone()).unwrap(),
        },
        "remove_release" => LibraryEvent::RemoveRelease {
            feed_guid: text("feed_guid"),
        },
        "remove_track" => LibraryEvent::RemoveTrack {
            track_guid: text("track_guid"),
        },
        "set_artist_inputs" => LibraryEvent::SetArtistInputs {
            feed_guid: text("feed_guid"),
            inputs: serde_json::from_value(value["inputs"].clone()).unwrap(),
        },
        "follow" => LibraryEvent::Follow {
            follow: serde_json::from_value(value["follow"].clone()).unwrap(),
        },
        "unfollow" => LibraryEvent::Unfollow {
            kind: serde_json::from_value(value["kind"].clone()).unwrap(),
            key: text("key"),
        },
        "sort" => LibraryEvent::Sort {
            list: serde_json::from_value(value["list"].clone()).unwrap(),
            sort: serde_json::from_value(value["sort"].clone()).unwrap(),
        },
        "saved_filter" => LibraryEvent::SavedFilter { text: text("text") },
        "search" => LibraryEvent::Search { text: text("text") },
        "search_message" => LibraryEvent::SearchMessage {
            shown: value["shown"].as_bool().unwrap(),
        },
        "closed" => LibraryEvent::Closed,
        "app_paused" => LibraryEvent::AppPaused,
        "app_resumed" => LibraryEvent::AppResumed,
        other => panic!("Unknown event: {other}"),
    }
}

#[test]
fn library_cases() {
    let stored: Value = serde_json::from_str(include_str!("../cases/library-cases.json")).unwrap();
    let lists: Value =
        serde_json::from_str(include_str!("../cases/library-list-cases.json")).unwrap();
    for case in stored["cases"]
        .as_array()
        .unwrap()
        .iter()
        .chain(lists["cases"].as_array().unwrap())
    {
        let mut model = LibraryModel::new();
        for (index, step) in case["steps"].as_array().unwrap().iter().enumerate() {
            let effects: Vec<_> = model
                .update(event(&step["event"]))
                .into_iter()
                .map(|effect| {
                    let (kind, bytes) = match effect {
                        LibraryEffect::SaveLibrary { json } => ("save_library", json),
                        LibraryEffect::SaveFollows { json } => ("save_follows", json),
                    };
                    let payload: Value = serde_json::from_slice(&bytes).unwrap();
                    assert!(!bytes.contains(&b'\n'));
                    json!({"type": kind, "json": payload})
                })
                .collect();
            assert_eq!(
                json!(effects),
                step["effects"],
                "{} step {index} effects",
                case["name"]
            );
            let view = model.view();
            let mut actual = json!({"releases": view.releases, "singleTracks": view.single_tracks, "follows": view.follows, "allTracks": view.all_tracks});
            if step["view"].get("lists").is_some() {
                actual["lists"] = json!(view.lists);
            }
            assert_eq!(actual, step["view"], "{} step {index} view", case["name"]);
            for release in &view.releases {
                assert_eq!(release.id(), release.feed_guid);
                assert!(view.contains_feed(release.id()));
            }
            for track in &view.all_tracks {
                assert_eq!(track.id(), track.track_guid);
                assert!(view.contains_track(track.id()));
            }
            for follow in &view.follows {
                assert!(view.is_followed(follow.kind, &follow.key));
            }
            assert!(!view.contains_feed("absent-guid"));
            assert!(!view.contains_track("absent-guid"));
            assert!(!view.is_followed(FollowKind::Curator, "absent-guid"));
        }
    }
}

#[test]
fn iphone_files_keep_each_stored_value() {
    for name in [
        "iphone-library-current.json",
        "iphone-library-before-2026-12-07.json",
    ] {
        let bytes = std::fs::read(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("cases/library")
                .join(name),
        )
        .unwrap();
        let original: Value = serde_json::from_slice(&bytes).unwrap();
        let contents = LibraryContents::read(Some(&bytes));
        assert_eq!(
            serde_json::from_slice::<Value>(&contents.write()).unwrap(),
            original
        );
        let mut model = LibraryModel::new();
        let effects = model.update(LibraryEvent::Load {
            library: Some(bytes),
            follows: None,
        });
        let mut expected = original;
        if name.contains("before") {
            expected["releases"][0]["typeWord"] = json!("Single");
            expected["releases"][0]["tracks"][0]["typeWord"] = json!("Single");
            expected["singleTracks"][0]["typeWord"] = json!("");
            let [LibraryEffect::SaveLibrary { json }] = effects.as_slice() else {
                panic!("Expected one save")
            };
            assert_eq!(serde_json::from_slice::<Value>(json).unwrap(), expected);
        } else {
            assert!(effects.is_empty());
        }
    }
    let bytes = include_bytes!("../cases/library/iphone-follows.json");
    let follows = FollowList::read(Some(bytes));
    assert_eq!(
        serde_json::from_slice::<Value>(&follows.write()).unwrap(),
        serde_json::from_slice::<Value>(bytes).unwrap()
    );
}

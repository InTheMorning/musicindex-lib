//! Tests the stored group of queue items and Library records.

use musicindex_api::{
    LibraryEffect, LibraryEvent, LibraryModel, library::LibraryContents, player::PlaybackQueue,
};
use musicindex_language::Language;
use serde_json::{Value, json};

fn cases() -> Value {
    serde_json::from_str(include_str!("../cases/stored-group-cases.json")).unwrap()
}

fn check_written(record: &Value, case: &Value) {
    let mut expected = case["stored"].clone();
    if case["writes_group"].as_bool().unwrap() {
        expected["group"] = case["group"].clone();
    } else {
        expected.as_object_mut().unwrap().remove("group");
    }
    assert_eq!(*record, expected, "{}", case["name"]);
}

#[test]
fn stored_queue_groups() {
    for case in cases()["queue"].as_array().unwrap() {
        let stored = json!({
            "context": [case["stored"]],
            "contextID": 0,
            "upNext": [],
            "historyEntries": [],
            "resumeSeconds": 0.0
        });
        let queue = PlaybackQueue::read(&serde_json::to_vec(&stored).unwrap()).unwrap();
        assert_eq!(
            json!(queue.view().context[0].group),
            case["group"],
            "{}",
            case["name"]
        );
        let written: Value = serde_json::from_slice(&queue.to_json()).unwrap();
        check_written(&written["context"][0], case);
        let marked = case["stored"]["isExplicit"] == true;
        assert_eq!(queue.view().context[0].is_explicit, marked);
        let bytes = queue.to_json();
        let restored = PlaybackQueue::read(&bytes).unwrap();
        assert_eq!(restored.view().context[0].is_explicit, marked);
        assert_eq!(restored.to_json(), bytes);
        if let Some(legacy) = case["legacy_bytes"].as_str() {
            assert_eq!(
                PlaybackQueue::read(legacy.as_bytes()).unwrap().to_json(),
                legacy.as_bytes()
            );
        }
    }
}

#[test]
fn stored_library_groups() {
    for case in cases()["library"].as_array().unwrap() {
        let collection = case["collection"].as_str().unwrap();
        let mut stored = json!({"releases": [], "singleTracks": []});
        stored[collection] = json!([case["stored"]]);
        let library = LibraryContents::read(Some(&serde_json::to_vec(&stored).unwrap()));
        let group = if collection == "releases" {
            library.releases[0].group
        } else {
            library.single_tracks[0].group
        };
        assert_eq!(json!(group), case["group"], "{}", case["name"]);
        let written: Value = serde_json::from_slice(&library.write()).unwrap();
        check_written(&written[collection][0], case);
        if let Some(legacy) = case["legacy_bytes"].as_str() {
            assert_eq!(
                LibraryContents::read(Some(legacy.as_bytes())).write(),
                legacy.as_bytes()
            );
        }
        let mut model = LibraryModel::new();
        model.update(LibraryEvent::Load {
            library: Some(library.write()),
            follows: None,
        });
        let view = model.view(Language::En);
        let (mark, event, word) = if collection == "releases" {
            let release = &view.releases[0];
            (
                release.is_explicit,
                LibraryEvent::AddRelease {
                    release: release.clone(),
                },
                &release.type_word,
            )
        } else {
            let track = &view.single_tracks[0];
            (
                track.is_explicit,
                LibraryEvent::AddTrack {
                    track: track.clone(),
                },
                &track.type_word,
            )
        };
        assert_eq!(mark, case["stored"]["isExplicit"] == true);
        let effects = LibraryModel::new().update(event);
        let [LibraryEffect::SaveLibrary { json }] = effects.as_slice() else {
            panic!("Expected one Library save");
        };
        assert_eq!(LibraryContents::read(Some(json)).write(), *json);
        let persisted: Value = serde_json::from_slice(json).unwrap();
        assert_eq!(
            persisted[collection][0]["isExplicit"],
            case["stored"]["isExplicit"]
        );
        if let Some(expected) = case["type_word"].as_str() {
            assert_eq!(word, expected, "{}", case["name"]);
        }
    }
}

#[test]
fn library_load_corrects_the_podcast_track_word() {
    let stored = json!({
        "releases": [{
            "feedGuid": "feed",
            "title": "Show",
            "artist": "Host",
            "typeWord": "Show",
            "group": "podcast",
            "tracks": [{
                "feedGuid": "feed",
                "trackGuid": "episode",
                "title": "Episode",
                "artist": "Host",
                "releaseTitle": "Show",
                "typeWord": "Show",
                "audioURL": "https://example.com/episode.mp3",
                "group": "podcast"
            }]
        }],
        "singleTracks": []
    });
    let mut model = LibraryModel::new();
    let effects = model.update(LibraryEvent::Load {
        library: Some(serde_json::to_vec(&stored).unwrap()),
        follows: None,
    });
    let view = model.view(Language::En);
    assert_eq!(view.releases[0].type_word, "Show");
    assert_eq!(view.releases[0].tracks[0].type_word, "Episode");

    let [LibraryEffect::SaveLibrary { json }] = effects.as_slice() else {
        panic!("Expected one Library save");
    };
    let saved = LibraryContents::read(Some(json));
    assert_eq!(saved.releases[0].type_word, "Show");
    assert_eq!(saved.releases[0].tracks[0].type_word, "Episode");
}

#[test]
fn saved_items_include_feed_follows_and_track_keys() {
    let case = &cases()["saved_items"];
    let mut model = LibraryModel::new();
    model.update(LibraryEvent::Load {
        library: Some(serde_json::to_vec(&case["library"]).unwrap()),
        follows: Some(serde_json::to_vec(&case["follows"]).unwrap()),
    });
    let saved = model.saved_items();
    assert_eq!(json!(saved.feed_guids), case["feed_guids"]);
    assert_eq!(json!(saved.tracks), case["tracks"]);
}

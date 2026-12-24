//! Tests the stored group of queue items and Library records.

use musicindex_api::{LibraryEvent, LibraryModel, library::LibraryContents, player::PlaybackQueue};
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
        if let Some(expected) = case["type_word"].as_str() {
            let mut model = LibraryModel::new();
            model.update(LibraryEvent::Load {
                library: Some(serde_json::to_vec(&stored).unwrap()),
                follows: None,
            });
            let view = model.view(Language::En);
            let word = if collection == "releases" {
                &view.releases[0].type_word
            } else {
                &view.single_tracks[0].type_word
            };
            assert_eq!(word, expected, "{}", case["name"]);
        }
    }
}

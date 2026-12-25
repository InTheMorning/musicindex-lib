//! The shared source selection cases of musicindex ADR 0165.

use musicindex_api::boost::track_value::{read_track_media, read_track_value};
use musicindex_api::library::LibraryContents;
use musicindex_api::player::{
    PlaybackQueue, SelectionItem, SourceGroup, selection_start, source_selection,
};
use musicindex_feed::{MediaCandidate, MediaKind, PlayableTypes};
use musicindex_language::Language;
use serde_json::{Value, json};

fn fixture() -> Value {
    serde_json::from_str(include_str!("../cases/player/source-selection-cases.json")).unwrap()
}

fn item(value: &Value) -> SelectionItem {
    match value.as_str().unwrap() {
        "track" => SelectionItem::Track,
        "liveItem" => SelectionItem::LiveItem,
        "typedStation" => SelectionItem::TypedStation,
        other => panic!("Unknown selection item {other}."),
    }
}

fn group(value: &Value) -> SourceGroup {
    match value.as_str().unwrap() {
        "format" => SourceGroup::Format,
        "version" => SourceGroup::Version,
        other => panic!("Unknown source group {other}."),
    }
}

fn candidates(value: &Value) -> Vec<MediaCandidate> {
    serde_json::from_value(value.clone()).unwrap()
}

#[test]
fn source_selection_cases() {
    let file = fixture();
    for case in file["cases"].as_array().unwrap() {
        let playable_types =
            serde_json::from_value::<Option<Vec<String>>>(case["playable_types"].clone()).unwrap();
        let playable = playable_types.map_or(PlayableTypes::Any, PlayableTypes::Only);
        let selection = source_selection(
            item(&case["item"]),
            &candidates(&case["candidates"]),
            &candidates(&case["versions"]),
            &playable,
            case["current_url"].as_str(),
            Language::from_tag(case["language"].as_str().unwrap_or("en")),
        );
        let entries: Vec<_> = selection.entries.iter().map(|entry| json!({
            "group": match entry.group { SourceGroup::Format => "format", SourceGroup::Version => "version" },
            "kind": match entry.kind { MediaKind::Audio => "audio", MediaKind::Video => "video" },
            "label": entry.label,
            "is_current": entry.is_current,
        })).collect();
        let expected = case["entries"].as_array().unwrap();
        assert_eq!(&entries, expected, "{}", case["name"]);
        assert_eq!(
            selection.shows_control,
            expected.len() >= 2,
            "{}",
            case["name"]
        );
        let current_label = expected
            .iter()
            .find(|entry| expected.len() >= 2 && entry["is_current"] == true)
            .and_then(|entry| entry["label"].as_str());
        assert_eq!(
            selection.current_label.as_deref(),
            current_label,
            "{}",
            case["name"]
        );
        assert_eq!(selection.formats_title, file["formats_title"]);
        assert_eq!(selection.versions_title, file["versions_title"]);
    }

    for case in file["starts"].as_array().unwrap() {
        let mut kept_position = None;
        for step in case["steps"].as_array().unwrap() {
            let result = selection_start(
                item(&case["item"]),
                group(&step["group"]),
                step["position"].as_f64().unwrap(),
                kept_position,
            );
            assert_eq!(
                result.start,
                step["expected_start"].as_f64(),
                "{}",
                case["name"]
            );
            assert_eq!(
                result.kept_position,
                step["expected_kept"].as_f64(),
                "{}",
                case["name"]
            );
            kept_position = result.kept_position;
        }
    }
}

#[test]
fn track_play_media_cases() {
    let file = fixture();
    let case = &file["media"];
    let response = &case["response"];
    let bytes = serde_json::to_vec(response).unwrap();
    let media = read_track_media(&bytes).unwrap();
    assert_eq!(media.candidates, candidates(&case["candidates"]));
    assert_eq!(media.versions, candidates(&case["versions"]));
    let current_url = case["current_url"].as_str();
    let selection = source_selection(
        SelectionItem::Track,
        &media.candidates,
        &media.versions,
        &PlayableTypes::Any,
        current_url,
        Language::En,
    );
    assert_eq!(
        selection.current_label.as_deref(),
        case["current_label"].as_str()
    );

    let mut no_media = response.clone();
    no_media["data"]["source_enclosures"] = json!("invalid");
    let value_only = serde_json::to_vec(&no_media).unwrap();
    assert!(read_track_media(&value_only).is_none());
    let value = read_track_value(&bytes, "play").unwrap();
    assert_eq!(value, read_track_value(&value_only, "play").unwrap());

    let mut no_value = response.clone();
    no_value["data"]["payment_routes"] = json!("invalid");
    let media_only = serde_json::to_vec(&no_value).unwrap();
    assert!(read_track_value(&media_only, "play").is_none());
    assert_eq!(read_track_media(&media_only), Some(media));
}

#[test]
fn stored_source_records_without_versions() {
    let file = fixture();
    let case = &file["stored"];
    let library = LibraryContents::read(Some(&serde_json::to_vec(&case["library"]).unwrap()));
    assert!(
        library
            .single_tracks
            .iter()
            .all(|track| track.versions.is_empty())
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&library.write()).unwrap()["singleTracks"],
        case["library"]["singleTracks"]
    );
    let queue = PlaybackQueue::read(&serde_json::to_vec(&case["queue"]).unwrap()).unwrap();
    assert_eq!(
        queue.view().context[0].versions,
        Vec::<MediaCandidate>::new()
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&queue.to_json()).unwrap()["context"],
        case["queue"]["context"]
    );
}

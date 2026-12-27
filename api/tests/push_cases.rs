//! Runs the shared push cases (musicindex ADR 0172 R-PUSH-7).

use musicindex_api::{
    MediumGroup, PushChoices, PushEvent, PushFeed, PushInputs, StationList, push_bell_label,
    push_bell_remove_label, push_station_feeds,
};
use musicindex_language::Language;
use serde_json::{Value, json};

fn group(value: &Value) -> MediumGroup {
    serde_json::from_value(value.clone()).unwrap()
}

fn station_feeds(value: &Value) -> Vec<PushFeed> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|feed| PushFeed {
            feed_guid: feed["feed_guid"].as_str().unwrap().to_owned(),
            group: group(&feed["group"]),
        })
        .collect()
}

fn event(value: &Value, stations: &[PushFeed]) -> PushEvent {
    let on = || value["on"].as_bool().unwrap();
    match value["type"].as_str().unwrap() {
        "inputs" => PushEvent::Inputs {
            inputs: PushInputs {
                node_has_push: value["node_has_push"].as_bool().unwrap(),
                is_allowed: value["is_allowed"].as_bool().unwrap(),
                show_explicit: value["show_explicit"].as_bool().unwrap(),
                artist_feeds_known: value["artist_feeds_known"].as_bool().unwrap(),
                station_feeds: value
                    .get("station_feeds")
                    .map_or_else(|| stations.to_vec(), station_feeds),
                artist_feeds: serde_json::from_value(value["artist_feeds"].clone()).unwrap(),
            },
        },
        "set_stations" => PushEvent::SetStations { on: on() },
        "set_artists" => PushEvent::SetArtists { on: on() },
        "set_bell" => PushEvent::SetBell {
            feed_guid: value["feed_guid"].as_str().unwrap().to_owned(),
            on: on(),
            group: group(&value["group"]),
            title: value["title"].as_str().unwrap().to_owned(),
        },
        "remove_bell" => PushEvent::RemoveBell {
            feed_guid: value["feed_guid"].as_str().unwrap().to_owned(),
        },
        "undo_bell" => PushEvent::UndoBell {
            feed_guid: value["feed_guid"].as_str().unwrap().to_owned(),
        },
        other => panic!("Unknown push event: {other}"),
    }
}

fn check(model: &PushChoices, expected: &Value, name: &str) {
    let view = model.view();
    let feeds: Vec<_> = view
        .notified_feeds
        .iter()
        .map(|feed| json!({"feed_guid": feed.feed_guid, "group": feed.group}))
        .collect();
    let bells: Vec<_> = view
        .bells
        .iter()
        .map(|bell| json!({"feed_guid": bell.feed_guid, "group": bell.group, "title": bell.title}))
        .collect();
    assert_eq!(
        json!({
            "node_has_push": view.node_has_push,
            "stations_on": view.stations_on,
            "artists_on": view.artists_on,
            "feeds_known": view.feeds_known,
            "notified_feeds": feeds,
            "bells": bells,
        }),
        expected["view"],
        "{name}"
    );
    for (guid, bell) in expected["bells"].as_object().unwrap() {
        assert_eq!(json!(model.bell(guid)), *bell, "{name}: bell {guid}");
    }
    for (guid, group) in expected["groups"].as_object().unwrap() {
        assert_eq!(json!(model.group(guid)), *group, "{name}: group {guid}");
    }
    assert_eq!(
        model.to_json(),
        expected["json"].as_str().unwrap(),
        "{name}"
    );
}

#[test]
fn push_cases() {
    let file: Value = serde_json::from_str(include_str!("../cases/push-cases.json")).unwrap();
    for label in file["labels"].as_array().unwrap() {
        let language = Language::from_tag(label["language"].as_str().unwrap());
        let title = label["title"].as_str().unwrap();
        assert_eq!(json!(push_bell_label(title, language)), label["expected"]);
        assert_eq!(
            json!(push_bell_remove_label(title, language)),
            label["remove"]
        );
    }
    for case in file["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let model = case["stored"]
            .as_str()
            .map_or_else(|| Ok(PushChoices::new()), PushChoices::read);
        if case["read_error"] == true {
            assert!(model.is_err(), "{name}");
            continue;
        }
        let mut model = model.unwrap_or_else(|error| panic!("{name}: {error}"));
        let stations = case["stations"].as_str().map_or_else(Vec::new, |stored| {
            let list = StationList::read("https://node.example", stored, None).unwrap();
            push_station_feeds(&list.view(Language::En).rows)
        });
        check(&model, &case["initial"], name);
        for (index, step) in case["steps"].as_array().unwrap().iter().enumerate() {
            let name = format!("{name}, step {index}");
            assert_eq!(
                json!(model.update(event(&step["event"], &stations))),
                step["save"],
                "{name}"
            );
            check(&model, step, &name);
            if step["read_saved"] == true {
                let saved = PushChoices::read(&model.to_json()).unwrap();
                check(&saved, step, &name);
            }
        }
    }
}

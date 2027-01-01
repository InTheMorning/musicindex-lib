//! Runs the Library New cases of musicindex ADR 0155.
#[path = "common/library_revision.rs"]
mod library_revision;
#[path = "common/row_lines.rs"]
mod row_lines;
use library_revision::RevisionChecks;
use row_lines::row_line_json;

use musicindex_api::library::{
    Follow, FollowKind, FollowList, LibraryEffect, LibraryEvent, LibraryModel, LibrarySegment,
    NewView,
};
use musicindex_language::Language;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;

#[derive(Deserialize)]
struct Case {
    name: String,
    follows: Option<Value>,
    library: Option<Value>,
    steps: Vec<Step>,
    expect: Option<Value>,
    new: Option<Value>,
    saves: usize,
    #[serde(default)]
    library_saves: usize,
    #[serde(default)]
    library_releases: Vec<String>,
    #[serde(default)]
    library_tracks: Vec<String>,
    followed_feeds: Option<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Step {
    Load,
    CheckFirstSegment {
        segment: Option<LibrarySegment>,
    },
    ExplicitSetting {
        show_explicit: bool,
    },
    Read {
        now_ms: u64,
        unix_secs: i64,
        #[serde(default)]
        refresh: bool,
    },
    Response {
        url: String,
        now_ms: u64,
        status: u16,
        retry_after: Option<String>,
        body: Value,
    },
    Unfollow {
        kind: FollowKind,
        key: String,
    },
    Follow {
        follow: Follow,
    },
    Clock {
        now_ms: u64,
        unix_secs: i64,
        day_start_secs: i64,
    },
    Played {
        track_guid: String,
        played_ms: u64,
        duration_ms: Option<u64>,
    },
    AppPaused,
    AppResumed,
    MarkHeard {
        row_id: String,
    },
    UndoMarkHeard {
        row_id: String,
    },
    RemoveRelease {
        feed_guid: String,
    },
    AddRelease {
        feed_guid: String,
    },
    Check {
        new: Value,
    },
    CheckSaves {
        saves: usize,
    },
}

fn check_view(model: &LibraryModel, view: &NewView, expected: &Value, name: &str) {
    let mut actual = serde_json::to_value(view).unwrap();
    for (section, actual_section) in view
        .sections
        .iter()
        .zip(actual["sections"].as_array_mut().unwrap())
    {
        for (row, actual_row) in section
            .rows
            .iter()
            .zip(actual_section["rows"].as_array_mut().unwrap())
        {
            actual_row["lines"] = Value::Array(row.lines.iter().map(row_line_json).collect());
            actual_row["menu"] = Value::Array(
                actual_row["menu"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|item| item["action"].clone())
                    .collect(),
            );
        }
    }
    assert_eq!(&actual, expected, "{name}");
    for guid in &view.new_track_guids {
        assert!(model.is_new_track(guid), "{name}: {guid}");
    }
    assert!(!model.is_new_track("absent-guid"), "{name}");
}

fn follows_without_push(mut value: Value) -> Value {
    for follow in value["follows"].as_array_mut().unwrap() {
        follow.as_object_mut().unwrap().remove("pushFeeds");
    }
    value
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "The runner applies the case steps in one loop."
)]
fn cases() {
    let mut revisions = RevisionChecks::default();
    let document: Value =
        serde_json::from_str(include_str!("../cases/new-items-cases.json")).unwrap();
    let cases: Vec<Case> = serde_json::from_value(document["cases"].clone()).unwrap();
    for case in cases {
        let mut model = LibraryModel::with_base_url("https://node.example");
        let initial = case
            .follows
            .as_ref()
            .map(|follows| serde_json::to_vec(follows).unwrap());
        let mut stored: Value =
            serde_json::from_slice(&FollowList::read(initial.as_deref()).write()).unwrap();
        let mut stored_without_push = follows_without_push(stored.clone());
        let mut library_saves = 0;
        if case.library.is_some() || initial.is_some() {
            let load_effects = revisions.update(
                &mut model,
                &case.name,
                0,
                LibraryEvent::Load {
                    library: case
                        .library
                        .as_ref()
                        .map(|library| serde_json::to_vec(library).unwrap()),
                    follows: initial,
                },
            );
            assert_eq!(load_effects, [], "{}", case.name);
        }
        let mut requests = HashMap::new();
        let mut removed = HashMap::new();
        let mut saves = 0;
        for (index, step) in case.steps.into_iter().enumerate() {
            let event = match step {
                Step::Load => LibraryEvent::Load {
                    library: None,
                    follows: None,
                },
                Step::CheckFirstSegment { segment } => {
                    assert_eq!(model.first_segment(), segment, "{} step {index}", case.name);
                    continue;
                }
                Step::ExplicitSetting { show_explicit } => LibraryEvent::Filter {
                    filter: Some(musicindex_api::ListFilter {
                        show_explicit,
                        fields: musicindex_search::saved_filter::FilterFields::from_capabilities(
                            &serde_json::json!({"list_filters":{"feeds/by-name":{"feed":["not_explicit"]}}}),
                        ),
                        ..musicindex_api::ListFilter::default()
                    }),
                },
                Step::Read {
                    now_ms,
                    unix_secs,
                    refresh,
                } => LibraryEvent::ReadFollowedFeeds {
                    now_ms,
                    unix_secs,
                    refresh,
                },
                Step::Response {
                    url,
                    now_ms,
                    status,
                    retry_after,
                    body,
                } => {
                    let request = requests.remove(&url).unwrap_or_else(|| {
                        panic!(
                            "{} step {index} has no request for {url}. Requests: {requests:?}",
                            case.name
                        )
                    });
                    LibraryEvent::Response {
                        request,
                        now_ms,
                        status,
                        retry_after,
                        body: serde_json::to_vec(&body).unwrap(),
                    }
                }
                Step::Unfollow { kind, key } => LibraryEvent::Unfollow { kind, key },
                Step::Follow { follow } => LibraryEvent::Follow { follow },
                Step::Clock {
                    now_ms,
                    unix_secs,
                    day_start_secs,
                } => LibraryEvent::Clock {
                    now_ms,
                    unix_secs,
                    day_start_secs,
                },
                Step::Played {
                    track_guid,
                    played_ms,
                    duration_ms,
                } => LibraryEvent::Played {
                    track_guid,
                    played_ms,
                    duration_ms,
                },
                Step::AppPaused => LibraryEvent::AppPaused,
                Step::AppResumed => LibraryEvent::AppResumed,
                Step::MarkHeard { row_id } => LibraryEvent::MarkHeard { row_id },
                Step::UndoMarkHeard { row_id } => LibraryEvent::UndoMarkHeard { row_id },
                Step::RemoveRelease { feed_guid } => {
                    let release = model
                        .view(Language::En)
                        .releases
                        .into_iter()
                        .find(|r| r.feed_guid == feed_guid)
                        .unwrap();
                    removed.insert(feed_guid.clone(), release);
                    LibraryEvent::RemoveRelease { feed_guid }
                }
                Step::AddRelease { feed_guid } => LibraryEvent::AddRelease {
                    release: removed.remove(&feed_guid).unwrap(),
                },
                Step::Check { new } => {
                    check_view(
                        &model,
                        &model.view(Language::En).lists.new,
                        &new,
                        &case.name,
                    );
                    continue;
                }
                Step::CheckSaves { saves: expected } => {
                    assert_eq!(saves, expected, "{} step {index}", case.name);
                    continue;
                }
            };
            for effect in revisions.update(&mut model, &case.name, index + 1, event) {
                match effect {
                    LibraryEffect::Send { request, url } => {
                        assert!(
                            requests.insert(url, request).is_none(),
                            "{} step {index}",
                            case.name
                        );
                    }
                    LibraryEffect::SaveFollows { json } => {
                        let next: Value = serde_json::from_slice(&json).unwrap();
                        let next_without_push = follows_without_push(next.clone());
                        if stored == next || stored_without_push != next_without_push {
                            saves += 1;
                        }
                        stored = next;
                        stored_without_push = next_without_push;
                    }
                    LibraryEffect::SaveLibrary { .. } => library_saves += 1,
                    LibraryEffect::WakeAt { .. } => {}
                    LibraryEffect::Download { .. } => panic!("Unexpected download"),
                }
            }
        }
        assert!(requests.is_empty(), "{} gave {requests:?}", case.name);
        assert_eq!(saves, case.saves, "{}", case.name);
        assert_eq!(library_saves, case.library_saves, "{}", case.name);
        if let Some(expected) = case.expect {
            assert_eq!(stored_without_push, expected, "{}", case.name);
        }
        let view = model.view(Language::En);
        assert_eq!(view.lists.segments.first(), Some(&LibrarySegment::New));
        assert_eq!(
            view.releases
                .iter()
                .map(|r| &r.feed_guid)
                .collect::<Vec<_>>(),
            case.library_releases.iter().collect::<Vec<_>>(),
            "{}",
            case.name
        );
        assert_eq!(
            view.all_tracks
                .iter()
                .map(|t| &t.track_guid)
                .collect::<Vec<_>>(),
            case.library_tracks.iter().collect::<Vec<_>>(),
            "{}",
            case.name
        );
        if let Some(expected) = case.new {
            check_view(&model, &view.lists.new, &expected, &case.name);
        }
        if let Some(feeds) = case.followed_feeds {
            assert_eq!(view.followed_feeds, feeds, "{}", case.name);
        }
    }
    revisions.report();
}

#[test]
fn a_resumed_full_read_adds_a_new_track() {
    let document: Value =
        serde_json::from_str(include_str!("../cases/new-items-cases.json")).unwrap();
    let case = document["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["name"] == "play during a track page read keeps the Library add")
        .unwrap();
    let steps = case["steps"].as_array().unwrap();
    let send = |effects: Vec<LibraryEffect>| {
        effects
            .into_iter()
            .find_map(|effect| match effect {
                LibraryEffect::Send { request, url } => Some((request, url)),
                _ => None,
            })
            .expect("The model sends a request")
    };
    let mut model = LibraryModel::with_base_url("https://node.example");
    model.update(LibraryEvent::Load {
        library: None,
        follows: Some(serde_json::to_vec(&case["follows"]).unwrap()),
    });
    let (request, _) = send(model.update(LibraryEvent::ReadFollowedFeeds {
        now_ms: 2_200_000,
        unix_secs: 2200,
        refresh: false,
    }));
    let (request, _) = send(model.update(LibraryEvent::NetworkFailed { request }));
    assert_eq!(model.update(LibraryEvent::NetworkFailed { request }), []);

    let mut next = send(model.update(LibraryEvent::AppResumed));
    // The last answer gives the request of the Library add.
    for step in &steps[1..3] {
        assert_eq!(next.1, step["url"].as_str().unwrap());
        next = send(model.update(LibraryEvent::Response {
            request: next.0,
            status: 200,
            retry_after: None,
            body: serde_json::to_vec(&step["body"]).unwrap(),
            now_ms: 2_200_010,
        }));
    }
    assert_eq!(next.1, steps[3]["url"].as_str().unwrap());
}

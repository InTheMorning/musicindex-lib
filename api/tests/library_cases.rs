//! Runs the Library cases of Rainbrook ADR 0044 through the step function.

#[path = "common/row_lines.rs"]
mod row_lines;

use row_lines::row_line_json;
#[path = "common/library_revision.rs"]
mod library_revision;
use library_revision::RevisionChecks;

#[path = "common/queue_tool.rs"]
mod queue_tool;

use musicindex_api::download::{DownloadEffect, DownloadEvent, DownloadModel};
use musicindex_api::library::{
    FollowKind, FollowList, LibraryArtistKind, LibraryArtistRoute, LibraryContents, LibraryEffect,
    LibraryEvent, LibraryModel, LibraryNameField, PrivateFeedFetch, PrivateFeedResponse,
    PrivateFeedSource, PrivateFeedStep, QueueMore, RandomAlbum, queue_more_tracks,
};
use musicindex_api::player::{PlaybackQueue, QueueEvent, QueueItem, QueueSection, QueueToolReason};
use musicindex_api::{EntityArtwork, LiveTabRow, LiveTabSection, MediumGroup, entity_artwork};
use musicindex_language::Language;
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

#[expect(
    clippy::too_many_lines,
    reason = "This match reads the shared Library events."
)]
fn event(value: &Value) -> LibraryEvent {
    let text = |key: &str| value[key].as_str().unwrap().to_owned();
    match value["type"].as_str().unwrap() {
        "node_options" => LibraryEvent::NodeOptions { options: musicindex_api::node_options(200, &serde_json::to_vec(&value["body"]).unwrap()) },
        "read_artist_facts" => LibraryEvent::ReadArtistFacts { now_ms: value["now_ms"].as_u64().unwrap(), unix_secs: value["unix_secs"].as_i64().unwrap(), refresh: value["refresh"].as_bool().unwrap() },
        "read_public_data" => LibraryEvent::ReadPublicData { now_ms: value["now_ms"].as_u64().unwrap(), unix_secs: value["unix_secs"].as_i64().unwrap() },
        "filter" => LibraryEvent::Filter {
            filter: value.get("filter").filter(|v| !v.is_null()).map(|filter| musicindex_api::ListFilter {
                show_explicit: filter["show_explicit"].as_bool().unwrap_or(false),
                saved: musicindex_search::saved_filter::SavedFilter::parse(filter["text"].as_str().unwrap()).unwrap(),
                fields: musicindex_search::saved_filter::FilterFields::from_capabilities(&json!({"search_filters": filter["fields"]["search"], "list_filters": filter["fields"]["lists"]})),
            }),
        },
        "public_playlists_filter" => LibraryEvent::PublicPlaylistsFilter {
            on: value["on"].as_bool().unwrap(),
        },
        "push_artists" => LibraryEvent::PushArtists {
            on: value["on"].as_bool().unwrap(),
            now_ms: value["now_ms"].as_u64().unwrap(),
            unix_secs: value["unix_secs"].as_i64().unwrap(),
        },
        "auto_download_podcasts" => LibraryEvent::AutoDownloadPodcasts {
            on: value["on"].as_bool().unwrap(),
            now_ms: value["now_ms"].as_u64().unwrap(),
            unix_secs: value["unix_secs"].as_i64().unwrap(),
        },
        "read_followed_feeds" => LibraryEvent::ReadFollowedFeeds {
            now_ms: value["now_ms"].as_u64().unwrap(),
            unix_secs: value["unix_secs"].as_i64().unwrap(),
            refresh: value["refresh"].as_bool().unwrap(),
        },
        "response" => LibraryEvent::Response {
            request: value["request"].as_u64().unwrap(),
            status: value["status"].as_u64().unwrap().try_into().unwrap(),
            retry_after: value["retry_after"].as_str().map(str::to_owned),
            body: serde_json::to_vec(&value["body"]).unwrap(),
            now_ms: value["now_ms"].as_u64().unwrap(),
        },
        "network_failed" => LibraryEvent::NetworkFailed {
            request: value["request"].as_u64().unwrap(),
        },
        "clock" => LibraryEvent::Clock {
            now_ms: value["now_ms"].as_u64().unwrap(),
            unix_secs: value["unix_secs"].as_i64().unwrap(),
            day_start_secs: value["day_start_secs"].as_i64().unwrap_or_default(),
        },
        "add" => LibraryEvent::Add {
            items: add_items(&value["items"]),
        },
        "add_batch" => LibraryEvent::AddBatch {
            undo: value["undo"].as_u64().unwrap(),
            items: value["items"].as_array().unwrap().iter().map(add_items).collect(),
        },
        "undo_add_batch" => LibraryEvent::UndoAddBatch {
            undo: value["undo"].as_u64().unwrap(),
            later_downloads: serde_json::from_value(value["later_downloads"].clone()).unwrap(),
        },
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
        "restore_episodes" => LibraryEvent::RestoreEpisodes {
            release: serde_json::from_value(value["release"].clone()).unwrap(),
            track_guids: serde_json::from_value(value["track_guids"].clone()).unwrap(),
        },
        "private_fetch" => private_fetch(value),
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
        "podcast_view" => LibraryEvent::PodcastView {
            view: serde_json::from_value(value["view"].clone()).unwrap(),
        },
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

fn private_fetch(value: &Value) -> LibraryEvent {
    let now_ms = value["now_ms"].as_u64().unwrap();
    let url = "https://example.org/private.xml".to_owned();
    let release_id = value["release_id"].as_str();
    let step = if release_id.is_some() {
        PrivateFeedFetch::add(url, now_ms)
    } else {
        PrivateFeedFetch::refresh(
            PrivateFeedSource {
                url,
                etag: None,
                last_modified: None,
                last_fetch: value["previous_fetch"].as_f64(),
                last_result: None,
            },
            now_ms,
        )
    };
    let outcome = match step {
        PrivateFeedStep::Done(outcome) => outcome,
        PrivateFeedStep::Request(request) => PrivateFeedFetch::finish(
            request,
            PrivateFeedResponse::Http {
                status: value["status"].as_u64().unwrap_or(200).try_into().unwrap(),
                etag: None,
                last_modified: None,
                body: value["body"]
                    .as_str()
                    .unwrap_or_default()
                    .as_bytes()
                    .to_vec(),
            },
        ),
    };
    let track_ids = serde_json::from_value(value["track_ids"].clone()).unwrap();
    if let Some(release_id) = release_id {
        LibraryEvent::AddPrivateFeed {
            feed: outcome.feed.unwrap(),
            source: outcome.source,
            release_id: release_id.into(),
            track_ids,
        }
    } else {
        LibraryEvent::ApplyPrivateFeed {
            feed_guid: "private:show".into(),
            outcome,
            downloaded_track_keys: value.get("downloaded").map_or_else(Vec::new, |keys| {
                serde_json::from_value(keys.clone()).unwrap()
            }),
            track_ids,
        }
    }
}

fn show_state(payload: &Value) -> Value {
    let releases: Vec<_> = payload["releases"].as_array().unwrap().iter().map(|release| {
        let tracks: Vec<_> = release["tracks"].as_array().unwrap().iter().map(|track| &track["trackGuid"]).collect();
        json!({"feed": release["feedGuid"], "tracks": tracks, "removed": release.get("removedEpisodes").cloned().unwrap_or(json!([]))})
    }).collect();
    let singles: Vec<_> = payload["singleTracks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|track| &track["trackGuid"])
        .collect();
    json!({"releases": releases, "singles": singles})
}

fn live_tab_row(row: &Value) -> LiveTabRow {
    let section = match row["section"].as_str().unwrap() {
        "live_now" => LiveTabSection::LiveNow,
        "starting_soon" => LiveTabSection::StartingSoon,
        other => panic!("Unknown section: {other}"),
    };
    LiveTabRow {
        lines: Vec::new(),
        is_explicit: false,
        group: MediumGroup::Podcast,
        status: String::new(),
        added: false,
        id: row["id"].as_str().unwrap().to_owned(),
        section,
        feed_guid: row["feed_guid"].as_str().unwrap().to_owned(),
        title: String::new(),
        feed_title: None,
        image_url: None,
        scheduled_start: None,
        scheduled_end: None,
        stream_url: None,
        candidates: Vec::new(),
        versions: Vec::new(),
        live_values: Vec::new(),
        shows_live_dot: false,
        can_play: false,
    }
}

#[test]
fn library_live_row_cases() {
    let mut revisions = RevisionChecks::default();
    let file: Value =
        serde_json::from_str(include_str!("../cases/library/live-row-cases.json")).unwrap();
    let rows = |key| {
        file[key]
            .as_array()
            .unwrap()
            .iter()
            .map(live_tab_row)
            .collect()
    };
    let mut model = LibraryModel::with_base_url("https://node.example");
    for case in file["cases"].as_array().unwrap() {
        if let Some(events) = case["events"].as_array() {
            for (index, input) in events.iter().enumerate() {
                revisions.update(
                    &mut model,
                    case["name"].as_str().unwrap(),
                    index,
                    event(input),
                );
            }
        }
        let follow = &case["follow"];
        let kind = serde_json::from_value(follow["kind"].clone()).unwrap();
        let key = follow["key"].as_str().unwrap();
        let actual = model.live_rows(kind, key, rows("live_now"), rows("starting_soon"));
        let ids: Vec<_> = actual.iter().map(|row| &row.id).collect();
        assert_eq!(json!(ids), case["expected"], "{}", case["name"]);
    }
    revisions.report();
}

#[test]
fn library_name_cases() {
    let mut revisions = RevisionChecks::default();
    let file: Value =
        serde_json::from_str(include_str!("../cases/library-name-cases.json")).unwrap();
    for case in file["cases"].as_array().unwrap() {
        for key in ["owner", "source"] {
            assert_ne!(case[key].as_str().unwrap(), "");
        }
        let mut model = LibraryModel::default();
        revisions.update(
            &mut model,
            case["name"].as_str().unwrap(),
            0,
            LibraryEvent::Load {
                library: Some(serde_json::to_vec(&case["library"]).unwrap()),
                follows: None,
            },
        );
        for query in case["queries"].as_array().unwrap() {
            let field: LibraryNameField = serde_json::from_value(query["field"].clone()).unwrap();
            let prefix = query["prefix"].as_str().unwrap();
            assert_eq!(
                json!(model.field_names(field, prefix)),
                query["expected"],
                "{}: {field:?} {prefix:?}",
                case["name"]
            );
        }
    }
    revisions.report();
}

fn remove_download(guid: &str) {
    let mut downloads = DownloadModel::new();
    downloads.update(DownloadEvent::Launch {
        queue: None,
        pending_deletions: None,
        downloaded: vec![guid.into()],
        podcast_guids: vec![guid.into()],
    });
    assert!(downloads.has_download(guid));
    let effects = downloads.update(DownloadEvent::CancelAndDelete {
        track_guids: vec![guid.into()],
        now_ms: 0,
    });
    assert!(effects.contains(&DownloadEffect::DeleteFiles {
        track_guids: vec![guid.into()]
    }));
    assert!(!downloads.has_download(guid));
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "This test runs the shared Library cases."
)]
fn library_cases() {
    let mut revisions = RevisionChecks::default();
    let stored: Value = serde_json::from_str(include_str!("../cases/library-cases.json")).unwrap();
    let lists: Value =
        serde_json::from_str(include_str!("../cases/library-list-cases.json")).unwrap();
    let reads: Value =
        serde_json::from_str(include_str!("../cases/library-read-add-cases.json")).unwrap();
    let public: Value =
        serde_json::from_str(include_str!("../cases/library-public-cases.json")).unwrap();
    let podcasts: Value =
        serde_json::from_str(include_str!("../cases/library-podcast-cases.json")).unwrap();
    let shows: Value =
        serde_json::from_str(include_str!("../cases/saved-show-cases.json")).unwrap();
    for case in stored["cases"]
        .as_array()
        .unwrap()
        .iter()
        .chain(lists["cases"].as_array().unwrap())
        .chain(reads["cases"].as_array().unwrap())
        .chain(public["cases"].as_array().unwrap())
        .chain(podcasts["cases"].as_array().unwrap())
        .chain(shows["cases"].as_array().unwrap())
    {
        let mut model = LibraryModel::with_base_url("https://node.example");
        let mut previous = None;
        for (index, step) in case["steps"].as_array().unwrap().iter().enumerate() {
            if let Some(guid) = step["remove_download"].as_str() {
                remove_download(guid);
            }
            let effects: Vec<_> = revisions
                .update(
                    &mut model,
                    case["name"].as_str().unwrap(),
                    index,
                    event(&step["event"]),
                )
                .into_iter()
                .map(|effect| {
                    let (kind, bytes) = match effect {
                        LibraryEffect::Send { request, url } => {
                            return json!({"type": "send", "request": request, "url": url});
                        }
                        LibraryEffect::WakeAt { at_ms } => {
                            return json!({"type": "wake_at", "at_ms": at_ms});
                        }
                        LibraryEffect::SaveLibrary { json } => ("save_library", json),
                        LibraryEffect::SaveFollows { json } => ("save_follows", json),
                        LibraryEffect::Download { tracks } => {
                            let guids: Vec<_> =
                                tracks.iter().map(|track| &track.track_guid).collect();
                            return json!({"type": "download", "tracks": guids});
                        }
                    };
                    let mut payload: Value = serde_json::from_slice(&bytes).unwrap();
                    if kind == "save_library" && step["show_state"] == true {
                        payload = show_state(&payload);
                    }
                    if kind == "save_follows" && step["view"].get("artist_push_feeds").is_none() {
                        for follow in payload["follows"].as_array_mut().unwrap() {
                            follow.as_object_mut().unwrap().remove("pushFeeds");
                        }
                    }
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
            let view = model.view(Language::En);
            if let Some(count) = step.get("new_count") {
                assert_eq!(json!(view.lists.new.count), *count, "step {index}");
            }
            if step.get("view").is_none() {
                continue;
            }
            let mut actual = json!({"releases": view.releases, "singleTracks": view.single_tracks, "follows": view.follows, "allTracks": view.all_tracks});
            if let Some(expected) = step.get("public_marks") {
                assert!(!view.explicit_unknown);
                assert_eq!(
                    json!(
                        view.lists
                            .public_rows
                            .iter()
                            .map(|row| (&row.id, row.is_explicit))
                            .collect::<Vec<_>>()
                    ),
                    *expected,
                    "step {index}"
                );
            }
            let saved = (
                actual.clone(),
                view.lists
                    .public_rows
                    .iter()
                    .filter(|row| row.is_followed)
                    .cloned()
                    .collect::<Vec<_>>(),
                view.followed_feeds.clone(),
                view.lists.new.clone(),
            );
            if step["keep_saved"] == true {
                assert_eq!(Some(&saved), previous.as_ref(), "step {index}");
            }
            previous = Some(saved);
            if step["view"].get("followed_feeds").is_some() {
                actual["followed_feeds"] = json!(view.followed_feeds);
                actual["followed_feeds_state"] = state(&view.followed_feeds_state);
                actual["followed_feeds_read_at"] = json!(view.followed_feeds_read_at);
                actual["followed_feeds_is_due"] = json!(view.followed_feeds_is_due);
            }
            if step["view"].get("followed_feeds_by_follow").is_some() {
                actual["followed_feeds_by_follow"] = json!(view.followed_feeds_by_follow);
            }
            if step["view"].get("artist_push_feeds").is_some() {
                actual["artist_push_feeds"] = json!(view.artist_push_feeds);
            }
            if step["view"].get("artist_push_feeds_known").is_some() {
                actual["artist_push_feeds_known"] = json!(view.artist_push_feeds_known);
            }
            if step["view"].get("has_artist_facts").is_some() {
                actual["has_artist_facts"] = json!(view.has_artist_facts);
                actual["artist_facts_read_at"] = json!(view.artist_facts_read_at);
                actual["artist_facts_state"] = state(&view.artist_facts_state);
                actual["has_public_data"] = json!(view.has_public_data);
                actual["public_filter"] = filter_state(&view.public_filter);
            }
            let mut expected = step["view"].clone();
            if expected.get("lists").is_some() {
                check_artist_covers(&view.lists.artists, &mut expected["lists"]["artists"]);
                actual["lists"] = json!(view.lists);
                let lists = actual["lists"].as_object_mut().unwrap();
                lists.remove("segments");
                lists.remove("new");
                lists.remove("podcasts");
                add_row_lines(
                    lists.get_mut("artists").unwrap(),
                    &expected["lists"]["artists"],
                    view.lists.artists.iter().map(|row| row.lines.as_slice()),
                );
                add_row_lines(
                    lists.get_mut("public_rows").unwrap(),
                    &expected["lists"]["public_rows"],
                    view.lists
                        .public_rows
                        .iter()
                        .map(|row| row.lines.as_slice()),
                );
                for row in lists
                    .get_mut("public_rows")
                    .unwrap()
                    .as_array_mut()
                    .unwrap()
                {
                    row.as_object_mut().unwrap().remove("is_explicit");
                }
            }
            if step["view"].get("podcasts").is_some() {
                actual["podcasts"] = podcasts_view(&model, &view);
                if let Some(shows) = expected["podcasts"]["oldest_episode_order"].as_object() {
                    use musicindex_api::{
                        ListLayout, ListSelections, PhoneList, library_episodes_list,
                    };
                    let mut selections = ListSelections::read(None, ListLayout::Rows);
                    selections.select_sort(
                        PhoneList::Episodes,
                        musicindex_api::library::ListSort::Oldest,
                    );
                    let orders: serde_json::Map<String, Value> = shows
                        .keys()
                        .map(|guid| {
                            let tracks = model.show_episodes(guid);
                            let order =
                                library_episodes_list(&tracks, &selections, Language::En).order;
                            (guid.clone(), json!(order))
                        })
                        .collect();
                    actual["podcasts"]["oldest_episode_order"] = json!(orders);
                }
            }
            assert_eq!(actual, expected, "{} step {index} view", case["name"]);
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
    revisions.report();
}

fn saved_release(guid: &str, artist: &str) -> Value {
    json!({"feedGuid": guid, "title": guid, "artist": artist, "typeWord": "Album", "tracks": []})
}

#[test]
fn saved_artist_name_gives_way_to_confirmed_publisher() {
    let mut model = LibraryModel::new();
    let effects = model.update(event(&json!({
        "type": "load",
        "library": {"releases": [saved_release("release", "The Band")], "singleTracks": []}
    })));
    assert_eq!(effects, Vec::<LibraryEffect>::new());
    let view = model.view(Language::En);
    assert!(view.releases[0].artist_inputs.is_none());
    assert_eq!(view.lists.missing_feed_guids, ["release"]);
    let [row] = view.lists.artists.as_slice() else {
        panic!("The release must give one artist row.");
    };
    assert_eq!(row.title, "The Band");
    assert_eq!(row.release_ids, ["release"]);
    assert_eq!(
        row.route,
        Some(LibraryArtistRoute::Name {
            key: musicindex_search::name_order::sort_key("The Band"),
            name: "The Band".into(),
        })
    );

    model.update(event(&json!({
        "type": "set_artist_inputs",
        "feed_guid": "release",
        "inputs": {"publishers": [{
            "direction": "music_to_publisher",
            "publisher_feed_guid": "publisher",
            "remote_feed_title": "Official Band",
            "two_way_validated": true,
            "role_agreement": "both",
            "publisher_rel": "artist"
        }]}
    })));
    let view = model.view(Language::En);
    assert_eq!(view.lists.missing_feed_guids, Vec::<String>::new());
    let [row] = view.lists.artists.as_slice() else {
        panic!("The release must give one publisher row.");
    };
    assert_eq!(row.id, "publisher:publisher");
    assert_eq!(row.release_ids, ["release"]);
}

#[test]
fn saved_artist_names_join_rows_and_cover_public_music() {
    let mut model = LibraryModel::new();
    let mut with_inputs = saved_release("with-inputs", "Other name");
    with_inputs["artistInputs"] = json!({"releaseArtist": "band", "publishers": []});
    let mut private = saved_release("private", "Private artist");
    private["source"] = json!({"privateFeed": {"url": "https://example.org/private.xml"}});
    let mut podcast = saved_release("podcast", "Podcast author");
    podcast["group"] = json!("podcast");
    let single = |feed, track, artist| {
        json!({
            "feedGuid": feed, "trackGuid": track, "title": track, "artist": artist,
            "releaseTitle": feed, "typeWord": "Album", "audioURL": "https://example.org/track"
        })
    };
    model.update(event(&json!({
        "type": "load",
        "library": {
            "releases": [saved_release("without-inputs", "Band"), with_inputs,
                         saved_release("unknown", ""), private, podcast],
            "singleTracks": [single("without-inputs", "album-track", "Track credit"),
                             single("single", "single-track", "Zulu artist")]
        }
    })));
    let before_follow = model.view(Language::En);
    model.update(event(&json!({
        "type": "follow",
        "follow": {"kind": "artistName", "key": "band", "name": "BAND"}
    })));
    let view = model.view(Language::En);
    assert!(view.is_followed(FollowKind::ArtistName, "band"));
    assert_eq!(view.lists.artists, before_follow.lists.artists);
    assert_eq!(view.releases.len(), 5);
    assert_eq!(
        view.lists.missing_feed_guids,
        ["without-inputs", "unknown", "single"]
    );
    let [band, solo, unknown] = view.lists.artists.as_slice() else {
        panic!("The Library must give three artist rows.");
    };
    assert_eq!(band.title, "Band");
    assert_eq!(band.release_ids, ["without-inputs", "with-inputs"]);
    assert_eq!(band.single_track_ids, ["album-track"]);
    assert_eq!(solo.title, "Zulu artist");
    assert_eq!(solo.single_track_ids, ["single-track"]);
    assert_eq!(solo.release_ids, Vec::<String>::new());
    assert_eq!(unknown.kind, LibraryArtistKind::NoArtist);
    assert_eq!(unknown.title, "Unknown artist");
    assert_eq!(unknown.release_ids, ["unknown"]);
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "The runner checks queue state and both menu items."
)]
fn queue_more_cases() {
    let mut revisions = RevisionChecks::default();
    let data: Value =
        serde_json::from_str(include_str!("../cases/library-list-cases.json")).unwrap();
    let fixture = &data["queue_more"];
    let releases = fixture["releases"].as_array().unwrap();
    let load = |revisions: &mut RevisionChecks, name: &str, saved: &[Value]| {
        let releases: Vec<_> = releases
            .iter()
            .filter(|release| saved.contains(&release["feedGuid"]))
            .collect();
        let mut model = LibraryModel::new();
        revisions.update(
            &mut model,
            name,
            0,
            event(&json!({
                "type": "load",
                "library": {"releases": releases, "singleTracks": []}
            })),
        );
        model
    };
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut model = if case["load"] == false {
            LibraryModel::new()
        } else {
            load(&mut revisions, name, case["saved"].as_array().unwrap())
        };
        let show = case["show_explicit"].as_bool().unwrap_or_default();
        revisions.update(
            &mut model,
            name,
            1,
            event(&json!({"type":"filter","filter":{"text":"","show_explicit":show}})),
        );
        let mut queue = PlaybackQueue::new();
        queue.update(QueueEvent::ExplicitItems {
            show,
            playing: false,
        });
        queue.update(QueueEvent::StartContext {
            items: serde_json::from_value(case["context"].clone()).unwrap(),
            index: case
                .get("context_index")
                .map_or(0, |index| serde_json::from_value(index.clone()).unwrap()),
            title: None,
            clear_up_next: false,
            page: None,
        });
        queue.update(QueueEvent::AddToQueue {
            items: serde_json::from_value(case["up_next"].clone()).unwrap(),
            start_if_idle: None,
        });
        if case["play_up_next"] == true {
            queue.update(QueueEvent::PlayRow {
                section: QueueSection::UpNext,
                index: 0,
            });
        }

        let expected = &case["expected"];
        let (album, artist_release) = match model.queue_more(&queue, case["album_title"].as_str()) {
            QueueMore::Album {
                album,
                artist_release,
            } => (Some(*album), artist_release),
            QueueMore::Artist { release } => (None, Some(release)),
            QueueMore::NotAvailable { reason } => {
                queue_tool::check_reason(reason, &case["reason"], name);
                (None, None)
            }
        };
        assert_eq!(
            album.is_none() && artist_release.is_none(),
            case["reason"].is_string(),
            "{name}"
        );
        let album = album.map(|album| {
            let record = json!({
                "feed_guid": album.feed_guid,
                "title": album.title,
                "in_library": album.release.is_some()
            });
            if let Some(expected) = expected.get("album_tracks") {
                assert_eq!(
                    json!(
                        album
                            .release
                            .as_ref()
                            .unwrap()
                            .tracks
                            .iter()
                            .map(|track| &track.track_guid)
                            .collect::<Vec<_>>()
                    ),
                    *expected,
                    "{name}"
                );
            }
            let release = if case["read_album"] == true {
                load(&mut revisions, name, &[json!(album.feed_guid)])
                    .view(Language::from_tag("en"))
                    .releases
                    .pop()
            } else {
                album.release
            };
            let tracks: Vec<_> = release
                .into_iter()
                .flat_map(|release| queue_more_tracks(release.tracks, &queue))
                .map(|track| track.track_guid)
                .collect();
            assert_eq!(json!(tracks), expected["other_tracks"], "{name}");
            record
        });
        assert_eq!(json!(album), expected["album"], "{name}");
        if let Some(expected) = expected.get("artist_tracks") {
            assert_eq!(
                json!(
                    artist_release
                        .as_ref()
                        .unwrap()
                        .tracks
                        .iter()
                        .map(|track| &track.track_guid)
                        .collect::<Vec<_>>()
                ),
                *expected,
                "{name}"
            );
        }
        assert_eq!(
            json!(artist_release.map(|release| release.feed_guid)),
            expected["artist_release"],
            "{name}"
        );
    }
    revisions.report();
}

#[test]
fn a_second_album_tap_has_no_album_item() {
    let data: Value =
        serde_json::from_str(include_str!("../cases/library-list-cases.json")).unwrap();
    let release = data["queue_more"]["releases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|release| release["feedGuid"] == "read")
        .unwrap();
    let mut model = LibraryModel::new();
    model.update(event(&json!({
        "type": "load",
        "library": {"releases": [release], "singleTracks": []}
    })));
    let mut queue = PlaybackQueue::new();
    let start_track = |track| QueueEvent::StartContext {
        items: vec![queue_more_item("read", track)],
        index: 0,
        title: None,
        clear_up_next: false,
        page: None,
    };
    queue.update(start_track("read1"));
    queue.update(start_track("read2"));
    assert_eq!(queue.view().history[0].track_guid, "read1");
    let QueueMore::Album { album, .. } = model.queue_more(&queue, None) else {
        panic!("The first tap must give an album.");
    };
    let tracks = queue_more_tracks(album.release.unwrap().tracks, &queue);
    assert_eq!(
        tracks
            .iter()
            .map(|track| track.track_guid.as_str())
            .collect::<Vec<_>>(),
        ["read1", "read3"]
    );
    queue.update(QueueEvent::AddToQueue {
        items: tracks
            .iter()
            .map(|track| queue_more_item(&track.feed_guid, &track.track_guid))
            .collect(),
        start_if_idle: None,
    });
    assert_eq!(
        model.queue_more(&queue, None),
        QueueMore::NotAvailable {
            reason: QueueToolReason::AlbumInQueue
        }
    );
}

fn queue_more_item(feed: &str, track: &str) -> QueueItem {
    serde_json::from_value(json!({
        "id": track, "feedGuid": feed, "trackGuid": track, "title": track,
        "artist": "Artist", "audioURL": "https://example.com/track.mp3"
    }))
    .unwrap()
}

#[test]
fn the_next_tap_gives_the_next_artist_release() {
    let data: Value =
        serde_json::from_str(include_str!("../cases/library-list-cases.json")).unwrap();
    let releases: Vec<_> = data["queue_more"]["releases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|release| ["one", "b", "d"].contains(&release["feedGuid"].as_str().unwrap()))
        .collect();
    let mut model = LibraryModel::new();
    model.update(event(&json!({
        "type": "load",
        "library": {"releases": releases, "singleTracks": []}
    })));
    let mut queue = PlaybackQueue::new();
    queue.update(QueueEvent::StartContext {
        items: vec![queue_more_item("one", "one1")],
        index: 0,
        title: None,
        clear_up_next: false,
        page: None,
    });
    let mut taps = Vec::new();
    while let QueueMore::Album {
        artist_release: Some(release),
        ..
    }
    | QueueMore::Artist { release } = model.queue_more(&queue, None)
    {
        let tracks: Vec<_> = release.tracks.into_iter().map(|t| t.track_guid).collect();
        queue.update(QueueEvent::AddToQueue {
            items: tracks
                .iter()
                .map(|track| queue_more_item(&release.feed_guid, track))
                .collect(),
            start_if_idle: None,
        });
        taps.push((release.feed_guid, tracks));
    }
    assert_eq!(json!(taps), json!([["b", ["b1", "b2"]], ["d", ["d1"]]]));
    assert_eq!(
        model.queue_more(&queue, None),
        QueueMore::NotAvailable {
            reason: QueueToolReason::ArtistReleasesInQueue
        }
    );
}

#[test]
fn random_album_cases() {
    use std::collections::BTreeSet;

    let mut revisions = RevisionChecks::default();

    let data: Value =
        serde_json::from_str(include_str!("../cases/library-list-cases.json")).unwrap();
    let cases = &data["random_album"];
    for case in cases["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let saved = case["saved"].as_array().unwrap();
        let releases: Vec<_> = cases["releases"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|release| saved.contains(&release["feedGuid"]))
            .collect();
        let mut model = LibraryModel::new();
        if case["load"] != false {
            revisions.update(
                &mut model,
                name,
                0,
                LibraryEvent::Load {
                    library: Some(
                        serde_json::to_vec(&json!({"releases": releases, "singleTracks": []}))
                            .unwrap(),
                    ),
                    follows: None,
                },
            );
        }
        let queued: Vec<String> = serde_json::from_value(case["queued"].clone()).unwrap();
        let show_explicit = case["show_explicit"].as_bool().unwrap_or_default();
        revisions.update(
            &mut model,
            name,
            1,
            event(&json!({
                "type": "filter",
                "filter": {"text": "", "show_explicit": show_explicit}
            })),
        );
        let selected = model.random_album(&queued, 0);
        assert_eq!(selected, model.random_album(&queued, 0), "{name}");
        let eligible: BTreeSet<String> = serde_json::from_value(case["eligible"].clone()).unwrap();
        let found: BTreeSet<_> = (0..200)
            .filter_map(|seed| match model.random_album(&queued, seed) {
                RandomAlbum::Available { release } => {
                    assert!(!eligible.is_empty(), "{name}: {seed}");
                    if seed == 0 {
                        assert_eq!(
                            Some(release.feed_guid.as_str()),
                            case["expected"].as_str(),
                            "{name}"
                        );
                    }
                    Some(release)
                }
                RandomAlbum::NotAvailable { reason } => {
                    assert!(eligible.is_empty(), "{name}: {seed}");
                    assert!(case["expected"].is_null(), "{name}: {seed}");
                    queue_tool::check_reason(reason, &case["reason"], name);
                    None
                }
            })
            .map(|release| {
                let stored = releases
                    .iter()
                    .find(|stored| stored["feedGuid"] == release.feed_guid)
                    .unwrap();
                let expected: Vec<_> = if let Some(tracks) = case["expected_tracks"].as_array() {
                    tracks.iter().map(|track| track.as_str().unwrap()).collect()
                } else {
                    stored["tracks"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .filter(|track| {
                            track["audioURL"]
                                .as_str()
                                .is_some_and(|url| !url.is_empty())
                                || track["candidates"]
                                    .as_array()
                                    .is_some_and(|v| !v.is_empty())
                        })
                        .map(|track| track["trackGuid"].as_str().unwrap())
                        .collect()
                };
                let observed: Vec<_> = release
                    .tracks
                    .iter()
                    .map(|t| t.track_guid.as_str())
                    .collect();
                assert_eq!(observed, expected, "{name}");
                release.feed_guid
            })
            .collect();
        assert_eq!(found, eligible, "{name}");
    }
    revisions.report();
}

#[test]
fn library_batch_cases() {
    let mut revisions = RevisionChecks::default();
    let data: Value =
        serde_json::from_str(include_str!("../cases/library-batch-cases.json")).unwrap();
    for case in data["cases"].as_array().unwrap() {
        let mut model = LibraryModel::new();
        for (index, step) in case["steps"].as_array().unwrap().iter().enumerate() {
            let effects = revisions.update(
                &mut model,
                case["name"].as_str().unwrap(),
                index,
                event(&step["event"]),
            );
            let view = model.view(Language::En);
            let actual = [
                (
                    "releases",
                    json!(
                        view.releases
                            .iter()
                            .map(|r| &r.feed_guid)
                            .collect::<Vec<_>>()
                    ),
                ),
                (
                    "release_titles",
                    json!(view.releases.iter().map(|r| &r.title).collect::<Vec<_>>()),
                ),
                (
                    "single_tracks",
                    json!(
                        view.single_tracks
                            .iter()
                            .map(|t| &t.track_guid)
                            .collect::<Vec<_>>()
                    ),
                ),
                (
                    "single_track_titles",
                    json!(
                        view.single_tracks
                            .iter()
                            .map(|t| &t.title)
                            .collect::<Vec<_>>()
                    ),
                ),
                (
                    "single_track_audio_urls",
                    json!(
                        view.single_tracks
                            .iter()
                            .map(|t| &t.audio_url)
                            .collect::<Vec<_>>()
                    ),
                ),
                (
                    "all_tracks",
                    json!(
                        view.all_tracks
                            .iter()
                            .map(|t| &t.track_guid)
                            .collect::<Vec<_>>()
                    ),
                ),
                (
                    "saves",
                    json!(
                        effects
                            .iter()
                            .filter(|effect| matches!(effect, LibraryEffect::SaveLibrary { .. }))
                            .count()
                    ),
                ),
            ];
            for (key, value) in actual {
                if let Some(expected) = step.get(key) {
                    assert_eq!(&value, expected, "{}: {key}", case["name"]);
                }
            }
            if let Some(batch) = step.get("batch") {
                let undo = batch["undo"].as_u64().unwrap();
                let later: Vec<String> =
                    serde_json::from_value(batch["later_downloads"].clone()).unwrap();
                assert_eq!(
                    json!(model.batch_count(undo)),
                    batch["count"],
                    "{}",
                    case["name"]
                );
                assert_eq!(
                    json!(model.batch_kept(undo, &later)),
                    batch["kept"],
                    "{}",
                    case["name"]
                );
            }
        }
    }
    revisions.report();
}

fn assert_cover_mosaic(row: &musicindex_api::library::LibraryArtistRow) {
    if row.artwork_url.is_none()
        && let Some((first, rest)) = row.cover_image_urls.split_first()
        && rest.iter().any(|cover| cover != first)
    {
        let covers = row
            .cover_image_urls
            .iter()
            .cloned()
            .map(Some)
            .collect::<Vec<_>>();
        assert!(matches!(
            entity_artwork(None, &covers),
            EntityArtwork::Mosaic { .. }
        ));
    }
}

fn add_row_lines<'a>(
    actual: &mut Value,
    expected: &Value,
    lines: impl Iterator<Item = &'a [musicindex_api::RowLine]>,
) {
    let actual = actual.as_array_mut().unwrap();
    let expected = expected.as_array().unwrap();
    for ((row, expected), lines) in actual.iter_mut().zip(expected).zip(lines) {
        if expected.get("lines").is_some() {
            row["lines"] = Value::Array(lines.iter().map(row_line_json).collect());
        }
    }
}

fn check_artist_covers(rows: &[musicindex_api::library::LibraryArtistRow], expected: &mut Value) {
    for (row, expected_row) in rows.iter().zip(expected.as_array_mut().unwrap()) {
        if expected_row.get("cover_image_urls").is_none() {
            expected_row["cover_image_urls"] = json!([]);
        }
        assert_cover_mosaic(row);
    }
}

/// Gives the compact form of the ADR 0151 lists that `library-podcast-cases.json` compares
fn podcasts_view(model: &LibraryModel, view: &musicindex_api::library::LibraryView) -> Value {
    let lists = &view.lists;
    let podcasts = &lists.podcasts;
    let guids = |tracks: &[musicindex_api::library::LibraryTrack]| -> Vec<String> {
        tracks.iter().map(|t| t.track_guid.clone()).collect()
    };
    let show_pages: serde_json::Map<String, Value> = podcasts
        .shows
        .iter()
        .map(|row| {
            let episodes = model.show_episodes(&row.feed_guid);
            (row.feed_guid.clone(), json!(guids(&episodes)))
        })
        .collect();
    json!({
        "segments": lists.segments,
        "music": {
            "releases": lists.releases.iter().map(|r| r.feed_guid.clone()).collect::<Vec<_>>(),
            "tracks": guids(&lists.tracks),
            "artists": lists.artists.iter().map(|a| a.title.clone()).collect::<Vec<_>>(),
        },
        "views": podcasts.views,
        "view": podcasts.view,
        "shows": podcasts.shows,
        "episodes": guids(&podcasts.episodes),
        "shows_empty": podcasts.shows_empty,
        "episodes_empty": podcasts.episodes_empty,
        "show_pages": show_pages,
    })
}

fn expect_legacy_track_candidate(track: &mut Value) {
    assert!(track.get("candidates").is_none());
    track["candidates"] = json!([{
        "kind": "enclosure",
        "mimeType": null,
        "sources": [track["audioURL"].as_str().unwrap()]
    }]);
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
        let mut expected: Value = serde_json::from_slice(&bytes).unwrap();
        let releases = expected["releases"].as_array_mut().unwrap();
        for release in releases {
            for track in release["tracks"].as_array_mut().unwrap() {
                expect_legacy_track_candidate(track);
            }
        }
        for track in expected["singleTracks"].as_array_mut().unwrap() {
            expect_legacy_track_candidate(track);
        }
        let contents = LibraryContents::read(Some(&bytes));
        assert_eq!(
            serde_json::from_slice::<Value>(&contents.write()).unwrap(),
            expected
        );
        let mut model = LibraryModel::new();
        let effects = model.update(LibraryEvent::Load {
            library: Some(bytes),
            follows: None,
        });
        if name.contains("before") {
            expected["releases"][0]["typeWord"] = json!("Single");
            expected["releases"][0]["tracks"][0]["typeWord"] = json!("Single");
            expected["singleTracks"][0]["typeWord"] = json!("");
            let [LibraryEffect::SaveLibrary { json }] = effects.as_slice() else {
                panic!("Expected one save")
            };
            assert_eq!(serde_json::from_slice::<Value>(json).unwrap(), expected);
        } else {
            assert_eq!(effects, [] as [musicindex_api::LibraryEffect; 0]);
        }
    }
    let bytes = include_bytes!("../cases/library/iphone-follows.json");
    let follows = FollowList::read(Some(bytes));
    assert_eq!(
        serde_json::from_slice::<Value>(&follows.write()).unwrap(),
        serde_json::from_slice::<Value>(bytes).unwrap()
    );
}

fn state(state: &musicindex_api::ListState) -> Value {
    use musicindex_api::ListState;
    match state {
        ListState::Idle => json!({"type": "idle"}),
        ListState::Loading => json!({"type": "loading"}),
        ListState::Paused { until_ms } => json!({"type": "paused", "until_ms": until_ms}),
        ListState::Failed { text, failure } => {
            json!({"type": "failed", "text": text, "failure": match failure { musicindex_api::ReadFailure::Answer => "answer", musicindex_api::ReadFailure::Transport => "transport" }})
        }
    }
}
fn add_items(value: &Value) -> musicindex_api::library::LibraryAddItems {
    use musicindex_api::library::LibraryAddItems;
    if value["type"] == "release" {
        LibraryAddItems::Release {
            release: serde_json::from_value(value["release"].clone()).unwrap(),
        }
    } else {
        LibraryAddItems::Tracks {
            tracks: serde_json::from_value(value["tracks"].clone()).unwrap(),
        }
    }
}
fn group(value: &Value) -> musicindex_api::MediumGroup {
    serde_json::from_value(value["group"].clone()).unwrap_or_default()
}
fn item(value: &Value) -> musicindex_api::FeedPageItem {
    musicindex_api::FeedPageItem {
        is_explicit: false,
        group: group(value),
        feed_guid: value["feed_guid"].as_str().unwrap().into(),
        track_guid: value["track_guid"].as_str().unwrap().into(),
        title: value["title"].as_str().unwrap().into(),
        artist: value["artist"].as_str().map(str::to_owned),
        image_url: value["image_url"].as_str().map(str::to_owned),
        audio_url: value["audio_url"].as_str().unwrap().into(),
        candidates: serde_json::from_value(value["candidates"].clone()).unwrap_or_else(|_| {
            value["audio_url"]
                .as_str()
                .and_then(musicindex_feed::MediaCandidate::from_url)
                .into_iter()
                .collect()
        }),
        versions: Vec::new(),
        duration_secs: value["duration_secs"].as_i64(),
        pub_date: value["pub_date"].as_i64(),
    }
}
fn add_page(
    case: &Value,
    script: &Value,
    open: musicindex_api::FeedPageEvent,
) -> musicindex_api::FeedPageView {
    use musicindex_api::{FeedPage, FeedPageEvent, ListState};
    let mut page = FeedPage::new("https://node.example");
    let mut effects = page.update(open);
    for response in script["responses"].as_array().unwrap() {
        let [musicindex_api::ListEffect::Send { request, url, .. }] = effects.as_slice() else {
            panic!("Expected one request: {effects:?}")
        };
        if let Some(expected_url) = response["url"].as_str() {
            assert_eq!(url, expected_url, "{}", case["name"]);
        }
        effects = page.update(FeedPageEvent::Response {
            request: *request,
            status: response["status"]
                .as_u64()
                .unwrap_or(200)
                .try_into()
                .unwrap(),
            retry_after: None,
            body: serde_json::to_vec(response.get("body").unwrap_or(response)).unwrap(),
            now_ms: 0,
            unix_secs: 0,
        });
    }
    let mut view = page.view(Language::En);
    if let Some(state) = script["end_state"].as_str() {
        let actual = match view.state {
            ListState::Loading => "loading",
            ListState::Paused { .. } => "paused",
            ListState::Idle | ListState::Failed { .. } => "ended",
        };
        assert_eq!(actual, state, "{}", case["name"]);
    } else {
        assert_eq!(effects, [] as [musicindex_api::ListEffect; 0]);
    }
    if script["replace_state_with_idle"] == true {
        view.state = ListState::Idle;
    }
    view
}

fn check_batch(
    case: &Value,
    opens: &[musicindex_api::FeedPageEvent],
    pages: &[musicindex_api::FeedPageView],
) {
    use musicindex_api::library::{
        LibraryBatchItem, library_add_tracks, library_batch_page_opens, library_batch_tracks,
    };
    let items: Vec<_> = case["queue"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| LibraryBatchItem {
            item: item(value),
            kept: serde_json::from_value(value["kept"].clone()).unwrap(),
        })
        .collect();
    if case["pages_from_target"] == true {
        assert_eq!(library_batch_page_opens(&items), opens, "{}", case["name"]);
    }
    let queue = items.iter().all(|entry| entry.kept.is_none()).then(|| {
        items
            .iter()
            .map(|entry| entry.item.clone())
            .collect::<Vec<_>>()
    });
    let result = library_batch_tracks(items, pages);
    let expected = &case["expected"];
    assert_eq!(expected["type"], "batch");
    assert_eq!(
        result.tracks,
        serde_json::from_value::<Vec<_>>(expected["tracks"].clone()).unwrap(),
        "{}",
        case["name"]
    );
    assert_eq!(
        json!(
            result
                .unused
                .iter()
                .map(|item| &item.track_guid)
                .collect::<Vec<_>>()
        ),
        expected["unused"],
        "{}",
        case["name"]
    );
    if let Some(queue) = queue.filter(|_| result.unused.is_empty()) {
        assert_eq!(result.tracks, library_add_tracks(&queue, pages).unwrap());
    }
}

#[test]
fn library_add_cases() {
    use musicindex_api::library::{
        LibraryAddError, LibraryAddItems, LibraryAddTarget, library_add_items,
        library_add_track_page_opens, library_add_tracks,
    };
    use musicindex_api::{FeedPageEvent, FeedPageKind};
    let file: Value =
        serde_json::from_str(include_str!("../cases/library-read-add-cases.json")).unwrap();
    for case in file["add_cases"].as_array().unwrap() {
        let opens: Vec<_> = case["pages"]
            .as_array()
            .unwrap()
            .iter()
            .map(|script| FeedPageEvent::Open {
                kind: FeedPageKind::Release,
                feed_guid: script["feed_guid"].as_str().unwrap().into(),
                track_guid: script["track_guid"].as_str().map(str::to_owned),
                group: group(script),
            })
            .collect();
        let pages: Vec<_> = case["pages"]
            .as_array()
            .unwrap()
            .iter()
            .zip(opens.clone())
            .filter(|(script, _)| script["omit_page"] != true)
            .map(|(script, open)| add_page(case, script, open))
            .collect();
        let target = &case["target"];
        if target["type"] == "batch" {
            check_batch(case, &opens, &pages);
            continue;
        }
        let result = if target["type"] == "queue" {
            let items: Vec<_> = case["queue"].as_array().unwrap().iter().map(item).collect();
            if case["pages_from_target"] == true {
                assert_eq!(
                    library_add_track_page_opens(&items),
                    opens,
                    "{}",
                    case["name"]
                );
            }
            library_add_tracks(&items, &pages).map(|tracks| LibraryAddItems::Tracks { tracks })
        } else {
            let target = match target["type"].as_str().unwrap() {
                "release" => LibraryAddTarget::Release {
                    release: serde_json::from_value(target["release"].clone()).unwrap(),
                },
                "tracks" => LibraryAddTarget::Tracks {
                    tracks: serde_json::from_value(target["tracks"].clone()).unwrap(),
                },
                "release_feed" => LibraryAddTarget::ReleaseFeed {
                    feed_guid: target["feed_guid"].as_str().unwrap().into(),
                    group: group(target),
                },
                "track" => LibraryAddTarget::Track {
                    feed_guid: target["feed_guid"].as_str().unwrap().into(),
                    track_guid: target["track_guid"].as_str().unwrap().into(),
                    group: group(target),
                },
                other => panic!("Unknown target: {other}"),
            };
            if case["pages_from_target"] == true {
                assert_eq!(
                    target.page_open().into_iter().collect::<Vec<_>>(),
                    opens,
                    "{}",
                    case["name"]
                );
            }
            library_add_items(target, pages.first())
        };
        match result {
            Ok(items) => assert_eq!(items, add_items(&case["expected"]), "{}", case["name"]),
            Err(error) => assert_eq!(
                match error {
                    LibraryAddError::HiddenTracks => "hidden_tracks",
                    LibraryAddError::UnplayableRelease => "unplayable_release",
                    LibraryAddError::UnresolvedTrack => "unresolved_track",
                },
                case["error"].as_str().unwrap_or("expected success"),
                "{}",
                case["name"]
            ),
        }
    }
}

fn filter_state(state: &musicindex_api::FilterState) -> Value {
    use musicindex_api::FilterState;
    match state {
        FilterState::Off => json!({"type":"off"}),
        FilterState::Full => json!({"type":"full"}),
        FilterState::Partial { missing } => {
            json!({"type":"partial", "missing":missing,"note":state.note(Language::En)})
        }
        FilterState::NoRow => json!({"type":"no_row"}),
        FilterState::TooManyExclusions => {
            json!({"type":"too_many_exclusions", "note":state.note(Language::En)})
        }
    }
}

#[test]
fn from_page_stores_the_english_release_kind() {
    use musicindex_api::library::{LibraryRelease, LibraryTrack};
    use musicindex_api::{FeedPageEvent, FeedPageKind};

    let file: Value =
        serde_json::from_str(include_str!("../cases/library-read-add-cases.json")).unwrap();
    let case = file["add_cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["name"] == "Release feed gives playable tracks")
        .unwrap();
    let script = &case["pages"][0];
    let feed_guid = script["feed_guid"].as_str().unwrap();
    let mut view = add_page(
        case,
        script,
        FeedPageEvent::Open {
            kind: FeedPageKind::Release,
            feed_guid: feed_guid.into(),
            track_guid: None,
            group: group(script),
        },
    );
    let release = view.release.as_mut().unwrap();
    assert_eq!(release.type_word.as_deref(), Some("EP"));
    release.type_word = Some("Display word".into());
    let item = view.rows.iter().find_map(|row| row.item.as_ref()).unwrap();
    assert_eq!(
        LibraryTrack::from_page(item, release).unwrap().type_word,
        "EP"
    );

    let stored = LibraryRelease::from_page(feed_guid, &view).unwrap();
    assert_eq!(stored.type_word, "EP");
    assert!(stored.tracks.iter().all(|track| track.type_word == "EP"));
}

#[test]
fn podcast_page_gives_show_and_episode_words() {
    use musicindex_api::library::{LibraryAddTarget, LibraryRelease, LibraryTrack};

    let file: Value =
        serde_json::from_str(include_str!("../cases/library-read-add-cases.json")).unwrap();
    let case = file["add_cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["name"] == "A podcast track target reads the podcast page")
        .unwrap();
    let script = &case["pages"][0];
    let feed_guid = script["feed_guid"].as_str().unwrap();
    let target = LibraryAddTarget::Track {
        feed_guid: feed_guid.into(),
        track_guid: script["track_guid"].as_str().unwrap().into(),
        group: group(script),
    };
    let view = add_page(case, script, target.page_open().unwrap());
    let release = view.release.as_ref().unwrap();
    let item = view.rows.iter().find_map(|row| row.item.as_ref()).unwrap();
    assert_eq!(
        LibraryTrack::from_page(item, release).unwrap().type_word,
        "Episode"
    );

    let stored = LibraryRelease::from_page(feed_guid, &view).unwrap();
    assert_eq!(stored.type_word, "Show");
    assert_eq!(stored.tracks[0].type_word, "Episode");
}

//! Shared cases for playlists and private feeds (api task 028).
#[path = "common/library_revision.rs"]
mod library_revision;
use library_revision::RevisionChecks;
use musicindex_api::library::*;
use musicindex_api::{RowItem, RowItemKind, RowLine, RowList, RowPart, row_lines};
use musicindex_language::Language;
use serde_json::{Value, json};
fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(format!(
        "{}/cases/library/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}
fn track() -> LibraryTrack {
    LibraryContents::read(Some(&fixture("iphone-library-current.json"))).all_tracks()[0].clone()
}
fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap().into())
        .collect()
}
fn entries(v: &Value) -> Vec<PersonalPlaylistEntry<i64>> {
    strings(v)
        .into_iter()
        .map(|id| PersonalPlaylistEntry { id, track: track() })
        .collect()
}
fn filter(name: &str) -> musicindex_api::FilterState {
    use musicindex_api::FilterState as F;
    match name {
        "off" => F::Off,
        "full" => F::Full,
        "partial" => F::Partial { missing: vec![] },
        "no_row" => F::NoRow,
        _ => F::TooManyExclusions,
    }
}
#[test]
fn playlists_cases() {
    let file: Value = serde_json::from_str(include_str!("../cases/playlists-cases.json")).unwrap();
    for c in file["cases"].as_array().unwrap() {
        let mut model = PlaylistsModel::new();
        match c["kind"].as_str().unwrap() {
            "events" => playlist_events(&mut model, c),
            "load" => {
                for json in [None, Some(b"{".to_vec()), Some(b"null".to_vec())] {
                    assert_eq!(
                        model.update(PlaylistsEvent::Load { json }),
                        [] as [musicindex_api::PlaylistsEffect; 0]
                    );
                    assert_eq!(
                        model.view().playlists,
                        [] as [musicindex_api::library::PersonalPlaylist<i64>; 0]
                    );
                }
            }
            "fixture" => {
                let bytes = fixture(c["fixture"].as_str().unwrap());
                model.update(PlaylistsEvent::Load {
                    json: Some(bytes.clone()),
                });
                assert_ne!(
                    model.view().playlists,
                    [] as [musicindex_api::library::PersonalPlaylist<i64>; 0]
                );
                let mut expected: Value = serde_json::from_slice(&bytes).unwrap();
                expected["playlists"][0]["entries"][0]["track"]["candidates"] =
                    c["stored_candidates"].clone();
                assert_eq!(
                    serde_json::from_slice::<Value>(&model.contents().write()).unwrap(),
                    expected
                );
            }
            "explicit_entry" => {
                let mut track = track();
                track.is_explicit = c["is_explicit"].as_bool().unwrap();
                let effects = model.update(PlaylistsEvent::Create {
                    id: "explicit".into(),
                    name: "Explicit tracks".into(),
                    entries: vec![PersonalPlaylistEntry {
                        id: "entry".into(),
                        track,
                    }],
                    now_ms: 0,
                });
                let [PlaylistsEffect::SavePlaylists { json }] = effects.as_slice() else {
                    panic!("Expected one playlist save");
                };
                let mut restored = PlaylistsModel::new();
                restored.update(PlaylistsEvent::Load {
                    json: Some(json.clone()),
                });
                assert_eq!(
                    restored.view().playlists[0].entries[0].track.is_explicit,
                    c["is_explicit"].as_bool().unwrap()
                );
                assert_eq!(restored.contents().write(), *json);
            }
            "sections" => {
                let state = filter(c["state"].as_str().unwrap());
                let library = LibraryView {
                    public_filter: state,
                    ..LibraryView::default()
                };
                assert_eq!(
                    serde_json::to_value(
                        playlists_sections(&model.view(), &library, ListSort::Newest).sections
                    )
                    .unwrap(),
                    c["expect"]
                );
            }
            "sort" => {
                for (id, name, ms) in [
                    ("a", "Song 10", 2000),
                    ("b", "Song 2", 1000),
                    ("c", "Z", 3000),
                ] {
                    model.update(PlaylistsEvent::Create {
                        id: id.into(),
                        name: name.into(),
                        entries: vec![],
                        now_ms: ms,
                    });
                }
                let sort: ListSort = serde_json::from_value(c["sort"].clone()).unwrap();
                let rows =
                    playlists_sections(&model.view(), &LibraryView::default(), sort).personal;
                assert_eq!(
                    json!(rows.iter().map(|p| &p.id).collect::<Vec<_>>()),
                    c["expect"],
                    "{}",
                    c["name"]
                );
            }
            _ => panic!("unknown case"),
        }
    }
}
fn playlist_events(model: &mut PlaylistsModel, c: &Value) {
    let mut snapshot = PersonalPlaylists::default();
    for step in c["steps"].as_array().unwrap() {
        let e = &step["event"];
        let text = |k: &str| e[k].as_str().unwrap().to_owned();
        if let Some(reversed) = e["reversed"].as_bool() {
            let stored = model.contents().write();
            let view = model.view();
            let entries = &view.playlists[0].entries;
            let kind = musicindex_api::PageKind::PersonalPlaylist;
            let count = u32::try_from(entries.len()).unwrap();
            let shown: Vec<_> = musicindex_api::track_order(kind, count, reversed)
                .into_iter()
                .map(|index| &entries[index as usize].id)
                .collect();
            assert_eq!(json!(shown), step["expect"]["shown"]);
            assert_eq!(
                json!(musicindex_api::can_move_rows(kind, reversed)),
                step["expect"]["can_move"]
            );
            assert_eq!(model.contents().write(), stored);
            continue;
        }
        let effects = if e["type"] == "snapshot" {
            snapshot = model.contents().clone();
            vec![]
        } else {
            model.update(match e["type"].as_str().unwrap() {
                "create" => PlaylistsEvent::Create {
                    id: text("id"),
                    name: text("name"),
                    entries: entries(&e["entries"]),
                    now_ms: e["now_ms"].as_u64().unwrap(),
                },
                "add" => PlaylistsEvent::Add {
                    playlist_id: text("playlist_id"),
                    entries: entries(&e["entries"]),
                },
                "move" => PlaylistsEvent::Move {
                    playlist_id: text("playlist_id"),
                    from: serde_json::from_value(e["from"].clone()).unwrap(),
                    to: serde_json::from_value(e["to"].clone()).unwrap(),
                },
                "remove" => PlaylistsEvent::Remove {
                    playlist_id: text("playlist_id"),
                    entry_ids: strings(&e["entry_ids"]),
                },
                "delete" => PlaylistsEvent::Delete {
                    playlist_id: text("playlist_id"),
                },
                "restore" => PlaylistsEvent::Restore {
                    before: snapshot.clone(),
                },
                _ => panic!("unknown event"),
            })
        };
        let view = model.view();
        let expected = &step["expect"];
        assert_eq!(json!(effects.len()), expected["saves"]);
        assert_eq!(
            json!(view.playlists.iter().map(|p| &p.id).collect::<Vec<_>>()),
            expected["ids"]
        );
        if let Some(ids) = expected.get("entries") {
            assert_eq!(
                json!(
                    view.playlists
                        .iter()
                        .map(|p| p.entries.iter().map(|e| &e.id).collect::<Vec<_>>())
                        .collect::<Vec<_>>()
                ),
                *ids
            );
        }
        if e["type"] == "create" && e["id"] == "p" {
            assert_eq!(view.playlists[0].name, "Example");
            assert_eq!(view.playlists[0].created, 1_800_000_000);
        }
    }
}
fn source(c: &Value) -> PrivateFeedSource {
    serde_json::from_value(c["feed_source"].clone()).unwrap()
}
fn response(c: &Value) -> PrivateFeedResponse {
    let r = &c["response"];
    if r["network"] == true {
        return PrivateFeedResponse::NetworkFailed;
    }
    PrivateFeedResponse::Http {
        status: r["status"].as_u64().unwrap().try_into().unwrap(),
        etag: r["etag"].as_str().map(str::to_owned),
        last_modified: r["last_modified"].as_str().map(str::to_owned),
        body: r.get("bytes").map_or_else(
            || r["body"].as_str().unwrap().as_bytes().to_vec(),
            |v| serde_json::from_value(v.clone()).unwrap(),
        ),
    }
}
#[test]
fn private_feed_cases() {
    let mut revisions = RevisionChecks::default();
    let file: Value =
        serde_json::from_str(include_str!("../cases/private-feed-cases.json")).unwrap();
    for c in file["cases"].as_array().unwrap() {
        match c["kind"].as_str().unwrap() {
            "fetch" => fetch_case(c),
            "fixture" => {
                let bytes = fixture(c["fixture"].as_str().unwrap());
                let contents = LibraryContents::read(Some(&bytes));
                assert_ne!(
                    contents.releases,
                    [] as [musicindex_api::library::LibraryRelease<serde_json::Number>; 0]
                );
                let mut expected: Value = serde_json::from_slice(&bytes).unwrap();
                expected["releases"][0]["tracks"][0]["candidates"] = c["stored_candidates"].clone();
                assert_eq!(
                    serde_json::from_slice::<Value>(&contents.write()).unwrap(),
                    expected
                );
            }
            "library" => library_case(&mut revisions, c),
            "artist_rows" => {
                let feed = musicindex_feed::parse_private_feed(
                    c["xml"].as_str().unwrap(),
                    "https://example.org/private.xml",
                )
                .unwrap();
                let source = PrivateFeedSource {
                    url: feed.url.clone(),
                    etag: None,
                    last_modified: None,
                    last_fetch: None,
                    last_result: None,
                };
                let mut model = LibraryModel::new();
                let expected = c["tracks"].as_array().unwrap();
                revisions.update(
                    &mut model,
                    c["name"].as_str().unwrap(),
                    0,
                    LibraryEvent::AddPrivateFeed {
                        feed,
                        source,
                        release_id: "r".into(),
                        track_ids: (0..expected.len()).map(|i| i.to_string()).collect(),
                    },
                );
                let view = model.view(Language::En);
                let release = &view.releases[0];
                assert_eq!(
                    release.is_explicit,
                    c["release_explicit"].as_bool().unwrap_or_default()
                );
                let tracks = &release.tracks;
                assert_eq!(tracks.len(), expected.len(), "{}", c["name"]);
                for (track, expected) in tracks.iter().zip(expected) {
                    check_private_artist_row(track, expected, &c["name"]);
                }
            }
            "value_rows" => value_rows(c),
            "private_key" => assert_eq!(
                musicindex_api::is_private_key(c["key"].as_str().unwrap()),
                c["expect"].as_bool().unwrap(),
                "{}",
                c["name"]
            ),
            _ => panic!("unknown case"),
        }
    }
    revisions.report();
}
fn fetch_case(c: &Value) {
    let step = if c["adding"] == true {
        PrivateFeedFetch::add(
            c["url"].as_str().unwrap().into(),
            c["now_ms"].as_u64().unwrap(),
        )
    } else {
        PrivateFeedFetch::refresh(source(c), c["now_ms"].as_u64().unwrap())
    };
    let e = &c["expect"];
    let outcome = match step {
        PrivateFeedStep::Request(r) => {
            if e["step"] == "request" {
                assert_eq!(json!(r.headers), e["headers"]);
                return;
            }
            PrivateFeedFetch::finish(r, response(c))
        }
        PrivateFeedStep::Done(o) => o,
    };
    assert_eq!(json!(outcome.error), e["error"], "{}", c["name"]);
    if let Some(text) = e.get("text") {
        assert_eq!(
            json!(outcome.error.unwrap().text(Language::En)),
            *text,
            "{}",
            c["name"]
        );
    }
    assert_eq!(json!(outcome.skipped), e["skipped"]);
    assert_eq!(
        serde_json::to_value(outcome.source.last_result).unwrap(),
        e["result"]
    );
    if let Some(has) = e.get("has_feed") {
        assert_eq!(json!(outcome.feed.is_some()), *has);
    }
    if let Some(etag) = e.get("etag") {
        assert_eq!(json!(outcome.source.etag), *etag);
    }
}
fn library_case(revisions: &mut RevisionChecks, c: &Value) {
    let name = c["name"].as_str().unwrap();
    let feed = musicindex_feed::parse_private_feed(
        c["xml"].as_str().unwrap(),
        "https://example.org/private.xml",
    )
    .unwrap();
    let source = PrivateFeedSource {
        url: feed.url.clone(),
        etag: None,
        last_modified: None,
        last_fetch: Some(800_000_000.0),
        last_result: Some(PrivateFeedFetchResult::Added),
    };
    let mut model = LibraryModel::new();
    assert_eq!(
        revisions.update(
            &mut model,
            name,
            0,
            LibraryEvent::AddPrivateFeed {
                feed: feed.clone(),
                source: source.clone(),
                release_id: "r".into(),
                track_ids: vec![]
            }
        ),
        [] as [musicindex_api::LibraryEffect; 0]
    );
    assert_eq!(
        revisions
            .update(
                &mut model,
                name,
                1,
                LibraryEvent::AddPrivateFeed {
                    feed: feed.clone(),
                    source: source.clone(),
                    release_id: "r".into(),
                    track_ids: vec!["one".into()]
                }
            )
            .len(),
        1
    );
    let mut old = model.view(Language::En).releases[0].clone();
    assert_eq!(json!(old.tracks[0].candidates), c["candidates"]);
    let mut removed = old.tracks[0].clone();
    removed.track_guid = "removed".into();
    removed.r#match = Some("removed".into());
    let mut downloaded = removed.clone();
    downloaded.track_guid = "downloaded".into();
    downloaded.r#match = Some("downloaded".into());
    old.tracks.extend([removed.clone(), downloaded]);
    let bytes = json!({"releases":[old],"singleTracks":old.tracks});
    revisions.update(
        &mut model,
        name,
        2,
        LibraryEvent::Load {
            library: Some(serde_json::to_vec(&bytes).unwrap()),
            follows: None,
        },
    );
    let outcome = PrivateFeedOutcome {
        source,
        feed: Some(
            musicindex_feed::parse_private_feed(c["refresh_xml"].as_str().unwrap(), &feed.url)
                .unwrap(),
        ),
        error: None,
        skipped: false,
    };
    assert_eq!(
        revisions
            .update(
                &mut model,
                name,
                3,
                LibraryEvent::ApplyPrivateFeed {
                    feed_guid: "private:r".into(),
                    outcome: outcome.clone(),
                    downloaded_track_keys: vec!["downloaded".into()],
                    track_ids: vec!["unused".into(), "new".into()]
                }
            )
            .len(),
        1
    );
    let v = model.view(Language::En);
    let tracks = &v.releases[0].tracks;
    let guids: Vec<_> = tracks.iter().map(|t| t.track_guid.as_str()).collect();
    assert_eq!(guids, ["private:one", "private:new", "downloaded"]);
    assert_eq!(
        v.single_tracks,
        [] as [musicindex_api::library::LibraryTrack; 0]
    );
    assert_eq!(v.private_feeds.len(), 1);
    library_outcomes(revisions, name, &mut model, &outcome, &v);
}
fn library_outcomes(
    revisions: &mut RevisionChecks,
    name: &str,
    model: &mut LibraryModel,
    outcome: &PrivateFeedOutcome,
    v: &LibraryView,
) {
    assert_eq!(
        revisions.update(
            model,
            name,
            4,
            LibraryEvent::ApplyPrivateFeed {
                feed_guid: "private:r".into(),
                outcome: outcome.clone(),
                downloaded_track_keys: vec![],
                track_ids: vec![]
            }
        ),
        [] as [musicindex_api::LibraryEffect; 0]
    );
    assert_eq!(&model.view(Language::En), v);
    let mut skipped = outcome.clone();
    skipped.skipped = true;
    skipped.source.etag = Some("ignored".into());
    assert_eq!(
        revisions.update(
            model,
            name,
            5,
            LibraryEvent::ApplyPrivateFeed {
                feed_guid: "private:r".into(),
                outcome: skipped,
                downloaded_track_keys: vec![],
                track_ids: vec![]
            }
        ),
        [] as [musicindex_api::LibraryEffect; 0]
    );
    let mut failed = outcome.clone();
    failed.feed = None;
    failed.error = Some(PrivateFeedFetchError::Network);
    failed.source.last_result = Some(PrivateFeedFetchResult::Failed);
    assert_eq!(
        revisions
            .update(
                model,
                name,
                6,
                LibraryEvent::ApplyPrivateFeed {
                    feed_guid: "private:r".into(),
                    outcome: failed,
                    downloaded_track_keys: vec![],
                    track_ids: vec![]
                }
            )
            .len(),
        1
    );
    assert_eq!(
        model.view(Language::En).private_feeds[0].source.last_result,
        Some(PrivateFeedFetchResult::Failed)
    );
    assert_eq!(
        model.view(Language::En).releases[0]
            .tracks
            .iter()
            .map(|t| &t.track_guid)
            .collect::<Vec<_>>(),
        v.releases[0]
            .tracks
            .iter()
            .map(|t| &t.track_guid)
            .collect::<Vec<_>>()
    );

    assert_eq!(
        revisions.update(
            model,
            name,
            7,
            LibraryEvent::ApplyPrivateFeed {
                feed_guid: "missing".into(),
                outcome: outcome.clone(),
                downloaded_track_keys: vec![],
                track_ids: vec![]
            }
        ),
        [] as [musicindex_api::LibraryEffect; 0]
    );
}

fn check_private_artist_row(track: &LibraryTrack, expected: &Value, name: &Value) {
    assert_eq!(
        track.is_explicit,
        expected["explicit"].as_bool().unwrap_or_default()
    );
    assert_eq!(track.artist, expected["artist"].as_str().unwrap(), "{name}");
    assert_eq!(track.release_title, expected["release_title"], "{name}");
    let lines = row_lines(
        RowList::LibraryTracks,
        &RowItem {
            credit: Some(track.artist.clone()),
            ..RowItem::new(RowItemKind::Track)
        },
        Language::En,
    );
    let artist = expected["artist"].as_str().unwrap();
    let fallback = artist.is_empty();
    let text = if fallback { "Unknown artist" } else { artist };
    assert_eq!(
        lines[0].parts,
        [RowPart::Credit {
            text: text.into(),
            fallback
        }],
        "{name}"
    );
}

fn value_rows(case: &Value) {
    for key in ["private", "public"] {
        let expected = &case["rows"][key];
        let mut model = LibraryModel::new();
        model.update(LibraryEvent::Load {
            library: Some(fixture(expected["fixture"].as_str().unwrap())),
            follows: None,
        });
        let view = model.view(Language::En);
        let release = &view.releases[0];
        let track = &release.tracks[0];
        let release_row = private_release_row(release, Language::En);
        let track_row = private_track_row(track, Language::En);
        assert_eq!(
            json!(release_row.is_private),
            expected["is_private"],
            "{key} release mark"
        );
        assert_eq!(
            json!(track_row.is_private),
            expected["is_private"],
            "{key} track mark"
        );
        assert_eq!(
            release_row.title, expected["release_title"],
            "{key} release title"
        );
        assert_eq!(
            track_row.title, expected["track_title"],
            "{key} track title"
        );
        assert_eq!(
            track.release_title, expected["release_title"],
            "{key} track release title"
        );
    }
    let contents = LibraryContents::read(Some(&fixture("iphone-library-private.json")));
    assert_eq!(release_lines(&contents.releases[0]), []);
    let mut track = contents.all_tracks()[0].clone();
    let episode = RowItem {
        feed_title: Some(track.release_title.clone()),
        ..RowItem::new(RowItemKind::Episode)
    };
    assert_eq!(
        row_lines(RowList::LibraryEpisodes, &episode, Language::En)[0].parts,
        [RowPart::FeedName {
            text: "Example show".into()
        }]
    );
    let play = private_value_play(&track, "play").unwrap();
    assert_eq!(play.destinations.len(), 1);
    assert_eq!(play.feed_guid, "");
    assert_eq!(play.item_guid, "example-item");
    let payload = private_value_payload(&track, "play").unwrap();
    assert_eq!(payload.feed_guid, None);
    assert_eq!(payload.item_guid, Some("example-item".into()));
    track.value_blocks = Some(json!([{"valueType":"other","recipients":[]}]));
    assert!(private_value_payload(&track, "play").is_none());
    track.source = None;
    assert!(private_value_play(&track, "play").is_none());
    assert!(!private_track_row(&track, Language::En).is_private);
}

fn release_lines<D>(release: &LibraryRelease<D>) -> Vec<RowLine> {
    let is_show = release.group == musicindex_api::MediumGroup::Podcast
        || (release.is_private() && release.type_word == "Show");
    let (list, kind) = if is_show {
        (RowList::LibraryShows, RowItemKind::Show)
    } else {
        (RowList::LibraryReleases, RowItemKind::Release)
    };
    row_lines(
        list,
        &RowItem {
            type_word: Some(stored_type_word_text(&release.type_word, Language::En)),
            credit: Some(release.artist.clone()),
            ..RowItem::new(kind)
        },
        Language::En,
    )
}

#[test]
fn release_lines_have_no_repeated_type_word() {
    for (medium, artist, type_word, source, credit) in [
        ("music", "HeyCitizen", "Album", Value::Null, "HeyCitizen"),
        ("music", "", "EP", Value::Null, "Unknown artist"),
        (
            "music",
            "HeyCitizen",
            "Album",
            json!({"privateFeed":{"_0":{"url":"https://example.org/a.xml"}}}),
            "HeyCitizen",
        ),
        (
            "music",
            "",
            "Album",
            json!({"privateFeed":{"_0":{"url":"https://example.org/a.xml"}}}),
            "Unknown artist",
        ),
        (
            "podcast",
            "Host",
            "Show",
            json!({"privateFeed":{"_0":{"url":"https://example.org/s.xml"}}}),
            "Host",
        ),
    ] {
        let release = serde_json::from_value::<LibraryRelease>(json!({"feedGuid":"f","title":"The Heycitizen Experience","artist":artist,"typeWord":type_word,"source":source,"medium":medium,"tracks":[]})).unwrap();
        let lines = release_lines(&release);
        let mut parts = Vec::new();
        if medium == "music" {
            parts.push(RowPart::Type {
                word: type_word.into(),
            });
        }
        parts.push(RowPart::Credit {
            text: credit.into(),
            fallback: artist.is_empty(),
        });
        assert_eq!(lines[0].parts, parts, "{medium} {artist:?} {type_word}");
    }
}

#[test]
fn a_podcast_release_with_no_author_has_no_credit() {
    let release = serde_json::from_value::<LibraryRelease>(json!({
        "group": "podcast",
        "feedGuid": "show",
        "title": "Example show",
        "artist": "",
        "typeWord": "Show",
        "tracks": []
    }))
    .unwrap();
    assert_eq!(release_lines(&release), []);
}

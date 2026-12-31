//! Runs the feed page and page action cases through the Rust API
mod common;
#[path = "common/phone_lists.rs"]
mod phone_lists;
use common::{body, document, effect, state};
use musicindex_api::library::{LibraryArtistRoute, LibraryEvent, LibraryModel};
use musicindex_api::{
    FeedPage, FeedPageEvent, FeedPageItem, FeedPageKind, FeedPageRelease, FeedPageView, LiveTabRow,
    LiveTabSection, MediumGroup, PageActions, PageButtonState, PageDownloads, PageKind,
    PageLibrary, PageMenuItem, PagePlay, PageRightIcon, PageWork, RowDatePart, RowLine, RowPart,
    RowTarget, library_track, page_actions, page_button, page_follow_word, reverse_item,
    track_order,
};
use musicindex_language::Language;
use phone_lists::{arrangement_json, menu_json};
use serde_json::{Value, json};
fn kind(text: &str) -> PageKind {
    match text {
        "artist" => PageKind::Artist,
        "release" => PageKind::Release,
        "public_playlist" => PageKind::PublicPlaylist,
        "curator" => PageKind::Curator,
        "personal_playlist" => PageKind::PersonalPlaylist,
        _ => panic!("unknown page kind"),
    }
}
fn kind_text(kind: PageKind) -> &'static str {
    match kind {
        PageKind::Artist => "artist",
        PageKind::Release => "release",
        PageKind::PublicPlaylist => "public_playlist",
        PageKind::Curator => "curator",
        PageKind::PersonalPlaylist => "personal_playlist",
    }
}
fn actions(value: &PageActions) -> Value {
    let play = match value.play {
        PagePlay::None => "none",
        PagePlay::NotAvailable => "not_available",
        PagePlay::Available => "available",
    };
    let right = value.right.map(|icon| match icon {
        PageRightIcon::Library => "library",
        PageRightIcon::Follow => "follow",
    });
    let menu: Vec<_> = value
        .menu
        .iter()
        .map(|item| match item {
            PageMenuItem::PlayNext => "play_next",
            PageMenuItem::AddToQueue => "add_to_queue",
            PageMenuItem::AddToLibrary => "add_to_library",
            PageMenuItem::Download => "download",
            PageMenuItem::StopDownloads => "stop_downloads",
            PageMenuItem::RemoveDownloads => "remove_downloads",
            PageMenuItem::AddToPlaylist => "add_to_playlist",
            PageMenuItem::Follow => "follow",
            PageMenuItem::AutoBoost => "auto_boost",
            PageMenuItem::SupportLinks => "support_links",
            PageMenuItem::Select => "select",
            PageMenuItem::ReverseOrder => "reverse_order",
            PageMenuItem::Share => "share",
            PageMenuItem::RemoveFromLibrary => "remove_from_library",
            PageMenuItem::Report => "report",
        })
        .collect();
    json!({
        "play": play,
        "right": right,
        "menu": menu,
        "download_word": value.download_word,
        "remove_downloads_word": value.remove_downloads_word,
    })
}
fn event(value: &Value) -> FeedPageEvent {
    match value["type"].as_str().expect("type") {
        "lists" => FeedPageEvent::Lists {
            selections: musicindex_api::ListSelections::read(
                value["saved_json"].as_str().map(str::as_bytes),
                musicindex_api::ListLayout::Rows,
            ),
        },
        "explicit_items" => FeedPageEvent::ExplicitItems {
            show: value["show"].as_bool().unwrap(),
            saved: musicindex_api::SavedItems {
                feed_guids: serde_json::from_value(value["feed_guids"].clone()).unwrap(),
                tracks: serde_json::from_value(value["tracks"].clone()).unwrap(),
            },
        },
        "node_options" => FeedPageEvent::NodeOptions {
            options: musicindex_api::node_options(200, &body(value)),
        },
        "open" => FeedPageEvent::Open {
            kind: match kind(value["kind"].as_str().expect("kind")) {
                PageKind::Release => FeedPageKind::Release,
                PageKind::PublicPlaylist => FeedPageKind::PublicPlaylist,
                PageKind::Artist => FeedPageKind::ArtistPublisher,
                PageKind::Curator => FeedPageKind::Curator,
                PageKind::PersonalPlaylist => panic!("unsupported feed page kind"),
            },
            feed_guid: value["feed_guid"].as_str().expect("feed_guid").into(),
            track_guid: value["track_guid"].as_str().map(str::to_owned),
            group: match value["group"].as_str() {
                None | Some("music") => MediumGroup::Music,
                Some("podcast") => MediumGroup::Podcast,
                Some(other) => panic!("unknown group {other}"),
            },
        },
        "response" => FeedPageEvent::Response {
            request: value["request"].as_u64().expect("request"),
            status: u16::try_from(value["status"].as_u64().expect("status")).expect("status"),
            retry_after: value["retry_after"].as_str().map(str::to_owned),
            body: body(value),
            now_ms: value["now_ms"].as_u64().expect("now_ms"),
            unix_secs: value["unix_secs"].as_i64().unwrap_or_default(),
        },
        "network_failed" => FeedPageEvent::NetworkFailed {
            request: value["request"].as_u64().expect("request"),
        },
        "clock" => FeedPageEvent::Clock {
            now_ms: value["now_ms"].as_u64().expect("now_ms"),
            unix_secs: value["unix_secs"].as_i64().unwrap_or_default(),
        },
        "app_resumed" => FeedPageEvent::AppResumed {
            now_ms: value["now_ms"].as_u64().expect("now_ms"),
            unix_secs: value["unix_secs"].as_i64().unwrap_or_default(),
        },
        "app_paused" => FeedPageEvent::AppPaused,
        "closed" => FeedPageEvent::Closed,
        _ => panic!("unknown event"),
    }
}
fn target(value: &RowTarget) -> Value {
    match value {
        RowTarget::ArtistPublisher { feed_guid, name } => {
            json!({"kind":"artist_publisher","feed_guid":feed_guid,"name":name})
        }
        RowTarget::Curator { feed_guid, name } => {
            json!({"kind":"curator","feed_guid":feed_guid,"name":name})
        }
        RowTarget::Release { feed_guid, title } => {
            json!({"kind":"release","feed_guid":feed_guid,"title":title})
        }
        RowTarget::Playlist { feed_guid, title } => {
            json!({"kind":"playlist","feed_guid":feed_guid,"title":title})
        }
        RowTarget::Search { query } => json!({"kind":"search","query":query}),
        RowTarget::Show { feed_guid, title } => {
            json!({"kind":"show","feed_guid":feed_guid,"title":title})
        }
        RowTarget::Episode {
            feed_guid,
            track_guid,
            title,
        } => {
            json!({"kind":"episode","feed_guid":feed_guid,"track_guid":track_guid,"title":title})
        }
        RowTarget::Track {
            feed_guid,
            track_guid,
            title,
        } => {
            json!({"kind":"track","feed_guid":feed_guid,"track_guid":track_guid,"title":title})
        }
        RowTarget::ArtistName { artist_key, name } => {
            json!({"kind":"artist_name","artist_key":artist_key,"name":name})
        }
    }
}
fn row_line_json(line: &RowLine) -> Value {
    let dot = line
        .dot
        .as_ref()
        .map(|dot| json!({"color":dot.color.token(),"hollow":dot.hollow}));
    let parts: Vec<_> = line
        .parts
        .iter()
        .map(|part| match part {
            RowPart::Type { word } => json!({"type":"type","word":word}),
            RowPart::Date { unix_secs, part } => {
                let part = match part {
                    RowDatePart::Year => "year",
                    RowDatePart::Day => "day",
                };
                json!({"type":"date","unix_secs":unix_secs,"part":part})
            }
            RowPart::State { word } => json!({"type":"state","word":word}),
        })
        .collect();
    json!({"dot":dot,"parts":parts})
}

fn work(value: &PageWork) -> Value {
    json!({"feed_guid":value.feed_guid,"title":value.title,"title_is_fallback":value.title_is_fallback,
        "kind":value.kind.map(|kind| kind.noun().to_ascii_lowercase()),
        "image_url":value.image_url,"newest_item_at":value.newest_item_at,"state":state_key(value.state),
        "line":value.line.as_ref().map(row_line_json),"target":target(&value.target)})
}
fn section(value: &musicindex_api::ReleaseSection) -> Value {
    let kind = match value.kind {
        musicindex_api::ReleaseSectionKind::AlbumsAndEps => "albums_and_eps",
        musicindex_api::ReleaseSectionKind::Singles => "singles",
    };
    json!({"kind":kind,"title":value.title,"count":value.count,"rows":value.rows})
}
fn view(value: &FeedPageView) -> Value {
    let header = value.header.as_ref().map(|header| json!({
        "kind": kind_text(header.kind), "title":header.title,"type_word":header.type_word,
        "image_url":header.image_url,"subtitle":header.subtitle.as_ref().map(|subtitle| json!({
            "text":subtitle.text,"is_fallback":subtitle.is_fallback,"state":subtitle.state.map(state_key),"link":subtitle.link.as_ref().map(target)
        })), "funding_links":header.funding_links.iter().map(|link| json!({"url":link.url,"label":link.label,"shown_text":link.shown_text})).collect::<Vec<_>>(),
        "actions":actions(&header.actions), "metadata_line":header.metadata_line.as_ref().map(line_json),"description":header.description
    }));
    if let Some(release) = &value.release {
        assert_eq!(
            Some(&release.type_word),
            value.header.as_ref().map(|header| &header.type_word)
        );
    }
    let release = value.release.as_ref().map(|r| json!({
        "feed_guid":r.feed_guid,
        "title":r.title,
        "release_date":r.release_date,
        "image_url":r.image_url,
        "release_kind":r.release_kind,
        "track_count":r.track_count,
        "type_word":r.type_word,
        "release_artist":r.release_artist,
        "release_artist_source":r.release_artist_source,
        "publishers":r.publishers.iter().map(|p| json!({"feed_guid":p.feed_guid,"remote_feed_title":p.remote_feed_title,"remote_release_artist":p.remote_release_artist,"remote_release_artist_source":p.remote_release_artist_source,"two_way_validated":p.two_way_validated,"role_agreement":p.role_agreement,"publisher_rel":p.publisher_rel,"music_rel":p.music_rel})).collect::<Vec<_>>()
    }));
    let rows: Vec<_> = value.rows.iter().map(|row| json!({
        "id":row.id,"title":row.title,"title_is_fallback":row.title_is_fallback,"artist":row.artist,"artist_is_fallback":row.artist_is_fallback,
        "duration_secs":row.duration_secs,"image_url":row.image_url,"pending":row.pending,"queue_index":row.queue_index,
        "item":row.item.as_ref().map(|item| json!({"feed_guid":item.feed_guid,"track_guid":item.track_guid,
            "title":item.title,"artist":item.artist,"image_url":item.image_url,"audio_url":item.audio_url,"candidates":item.candidates,"duration_secs":item.duration_secs}))
    })).collect();
    json!({"footer":value.footer.as_ref().map(|footer| json!({"date":footer.date,"total":footer.total})),"kind":value.kind.map(|kind| kind_text(kind.into())),"state":state(&value.state),"header":header,"release":release,"rows":rows,"can_play":value.can_play,"can_add_release":value.can_add_release,
        "works":value.works.as_ref().map(|works| json!({"listed":works.listed.iter().map(work).collect::<Vec<_>>(),"claims":works.claims.iter().map(work).collect::<Vec<_>>(),"sections":works.sections.iter().map(section).collect::<Vec<_>>()}))})
}
#[test]
fn podcast_page_gives_its_group_to_the_queue_and_library() {
    use musicindex_api::library::{LibraryRelease, LibraryTrack};
    use musicindex_api::player::queue_item;

    let file = document("feed-page");
    let case = file["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["name"] == "show-page-reads-the-podcast-group")
        .unwrap();
    let mut page = FeedPage::new(file["base_url"].as_str().unwrap());
    for step in case["steps"].as_array().unwrap() {
        page.update(event(&step["event"]));
    }
    let view = page.view(Language::En);
    let item = view.rows[0].item.as_ref().unwrap();
    let release = view.release.as_ref().unwrap();
    assert_eq!(view.group, MediumGroup::Podcast);
    assert_eq!(item.group, MediumGroup::Podcast);
    assert_eq!(queue_item(item, "queue-copy".into()).group, item.group);
    assert_eq!(library_track(item, release).group, item.group);
    assert_eq!(
        LibraryTrack::from_page(item, release).unwrap().group,
        item.group
    );
    let stored_release = LibraryRelease::from_page(&release.feed_guid, &view).unwrap();
    assert_eq!(stored_release.group, view.group);
    assert_eq!(stored_release.tracks[0].group, item.group);
}

fn explicit_view(page: &FeedPageView) -> Value {
    use musicindex_api::library::{
        LibraryAddError, LibraryAddItems, LibraryAddTarget, LibraryRelease, library_add_items,
    };
    let release_add = page.release.as_ref().map(|release| {
        let feed_guid = release.feed_guid.clone();
        let stored = LibraryRelease::from_page(&feed_guid, page);
        if page.hidden_count > 0 {
            assert!(stored.is_none());
        }
        let target = LibraryAddTarget::ReleaseFeed { feed_guid, group: page.group };
        match library_add_items(target, Some(page)) {
            Ok(LibraryAddItems::Release { release }) => json!({
                "tracks": release.tracks.iter().map(|track| json!([track.track_guid, track.is_explicit])).collect::<Vec<_>>(),
                "from_page": stored.is_some(),
            }),
            Err(LibraryAddError::HiddenTracks) => json!({"error":"hidden_tracks","from_page":stored.is_some()}),
            _ => Value::Null,
        }
    });
    let queue = musicindex_api::page_queue(&page.rows, None);
    json!({
        "withheld": page.is_withheld,
        "note": page.explicit_note,
        "unknown": page.explicit_unknown,
        "hidden_count": page.hidden_count,
        "header_mark": page.header.as_ref().map(|header| header.is_explicit),
        "release_mark": page.release.as_ref().map(|release| release.is_explicit),
        "has_information": page.header.as_ref().is_some_and(|header| header.information.is_some()),
        "row_marks": page.rows.iter().map(|row| row.is_explicit).collect::<Vec<_>>(),
        "release_add": release_add,
        "row_blocks": page.rows.iter().map(|row| row.play_block).collect::<Vec<_>>(),
        "queue_at_rows": page.rows.iter().map(|row| musicindex_api::page_queue(&page.rows, Some(row.id)).map(|queue| queue.start)).collect::<Vec<_>>(),
        "item_marks": page.rows.iter().filter_map(|row| row.item.as_ref().map(|item| item.is_explicit)).collect::<Vec<_>>(),
        "queue": queue.map(|queue| queue.items.into_iter().map(|item| item.track_guid).collect::<Vec<_>>()),
    })
}

fn check_subset(actual: &Value, expected: &Value, context: &str) {
    if let Some(fields) = expected.as_object() {
        for (key, value) in fields {
            let actual = actual
                .get(key)
                .unwrap_or_else(|| panic!("{context}: missing {key}"));
            check_subset(actual, value, &format!("{context}.{key}"));
        }
    } else if let Some(rows) = expected.as_array() {
        assert_eq!(
            actual.as_array().map(Vec::len),
            Some(rows.len()),
            "{context}"
        );
        for (index, row) in rows.iter().enumerate() {
            check_subset(&actual[index], row, &format!("{context}[{index}]"));
        }
    } else {
        assert_eq!(actual, expected, "{context}");
    }
}

fn live_play_item(row: &LiveTabRow) -> Value {
    let section = match row.section {
        LiveTabSection::LiveNow => "live_now",
        LiveTabSection::StartingSoon => "starting_soon",
        LiveTabSection::RecentlyLive => "recently_live",
    };
    let live_values: Vec<_> = row
        .live_values
        .iter()
        .map(|value| json!({"uri": value.uri, "protocol": value.protocol}))
        .collect();
    json!({
        "group": row.group, "status": row.status, "added": row.added, "id": row.id,
        "section": section, "feed_guid": row.feed_guid, "title": row.title,
        "feed_title": row.feed_title, "image_url": row.image_url,
        "scheduled_start": row.scheduled_start, "scheduled_end": row.scheduled_end,
        "stream_url": row.stream_url, "candidates": row.candidates, "versions": row.versions,
        "live_values": live_values, "shows_live_dot": row.shows_live_dot,
        "can_play": row.can_play, "is_explicit": row.is_explicit,
    })
}

fn check_feed_page_buttons(page: &FeedPage, buttons: &Value) {
    if let Some(buttons) = buttons.as_array() {
        for expected in buttons {
            let language = Language::from_tag(expected["language"].as_str().unwrap());
            let view = page.view(language);
            assert_eq!(
                json!(view.add_release_reason),
                expected["reason"],
                "{expected}"
            );
            let button = page_button(
                &PageButtonState::Release {
                    state: musicindex_api::download::LibraryItemState::NotInLibrary,
                    library: PageLibrary {
                        in_library: false,
                        can_add: view.can_add_release,
                    },
                    add_reason: view.add_release_reason,
                    track_count: 0,
                },
                language,
            );
            assert_eq!(json!(button.action), expected["action"], "{expected}");
            assert_eq!(json!(button.hint), expected["hint"], "{expected}");
            assert_eq!(json!(button.reason), expected["reason"], "{expected}");
        }
    }
}

#[test]
fn feed_page_cases() {
    let file = document("feed-page");
    for case in file["cases"].as_array().expect("cases") {
        for key in ["owner", "source"] {
            assert_ne!(case[key].as_str().expect(key), "");
        }
        let mut page = FeedPage::new(file["base_url"].as_str().expect("base_url"));
        for (index, step) in case["steps"].as_array().expect("steps").iter().enumerate() {
            let effects: Vec<_> = page
                .update(event(&step["event"]))
                .iter()
                .map(effect)
                .collect();
            assert_eq!(
                json!(effects),
                step["effects"],
                "{} step {index} effects",
                case["name"]
            );
            let page_view = page.view(Language::En);
            check_feed_page_buttons(&page, &step["page_buttons"]);
            let mut actual = view(&page_view);
            if step.get("expect").is_some() || step["view"].get("has_live_item").is_some() {
                actual["has_live_item"] = json!(page_view.has_live_item);
            }
            let expected_view = step.get("expect").unwrap_or(&step["view"]);
            if expected_view.get("live_row").is_some() {
                actual["live_row"] = json!(page_view.live_row.as_ref().map(|row| {
                    json!({
                        "state": row.state, "live_item_guid": row.live_item_guid,
                        "title": row.title, "candidates": row.candidates,
                        "play_item": row.play_item.as_ref().map(live_play_item),
                    })
                }));
            }
            if let Some(expected) = step.get("expect") {
                actual["explicit"] = explicit_view(&page_view);
                if expected.get("episodes").is_some() {
                    actual["episodes"] = json!(page_view.episodes.as_ref().map(arrangement_json));
                }
                if expected.get("section_lists").is_some() {
                    let works = page_view.works.as_ref().unwrap();
                    actual["section_lists"] = json!(works.sections.iter().map(|section| {
                        json!({"order": section.rows, "layout": section.layout, "menu": section.menu.as_ref().map(menu_json)})
                    }).collect::<Vec<_>>());
                }
                if expected.get("artist_play").is_some() {
                    let releases = page_view
                        .works
                        .as_ref()
                        .unwrap()
                        .listed
                        .iter()
                        .map(|row| {
                            let guid = &row.feed_guid;
                            musicindex_api::ArtistRelease {
                                release_date: row.newest_item_at,
                                items: vec![feed_page_item(&json!({
                                    "feed_guid": guid, "track_guid": guid, "title": row.title,
                                    "audio_url": "https://audio.example/track.mp3",
                                }))],
                            }
                        })
                        .collect();
                    actual["artist_play"] = json!(
                        musicindex_api::artist_play_items(releases)
                            .into_iter()
                            .map(|item| item.track_guid)
                            .collect::<Vec<_>>()
                    );
                }

                check_subset(&actual, expected, &format!("{} step {index}", case["name"]));
            } else {
                assert_eq!(actual, step["view"], "{} step {index} view", case["name"]);
            }
        }
    }
}

#[test]
fn release_credit_and_library_artist_use_the_same_name_key() {
    let file = document("feed-page");
    let case = file["cases"]
        .as_array()
        .expect("cases")
        .iter()
        .find(|case| case["name"] == "release-credit-artist-name-with-accent")
        .expect("artist name case");
    let mut page = FeedPage::new(file["base_url"].as_str().expect("base_url"));
    for step in case["steps"].as_array().expect("steps") {
        page.update(event(&step["event"]));
    }
    let view = page.view(Language::En);
    let subtitle = view.header.expect("header").subtitle.expect("credit");
    let Some(RowTarget::ArtistName { artist_key, .. }) = subtitle.link else {
        panic!("expected an artist name target");
    };
    let release = view.release.expect("release");
    let mut library = LibraryModel::new();
    library.update(LibraryEvent::AddRelease {
        release: serde_json::from_value(json!({
            "feedGuid": release.feed_guid,
            "title": release.title,
            "artist": subtitle.text,
            "artistInputs": musicindex_api::library::LibraryArtistInputs::from(&release),
            "typeWord": "",
            "tracks": [],
        }))
        .expect("Library release"),
    });
    let artists = library.view(Language::En).lists.artists;
    let [artist] = artists.as_slice() else {
        panic!("expected one Library artist");
    };
    let Some(LibraryArtistRoute::Name { key, .. }) = &artist.route else {
        panic!("expected a Library artist name route");
    };
    assert_eq!(&artist_key, key);
}

#[test]
fn one_playlist_track_uses_the_first_remote_key() {
    let file = document("feed-page");
    let case = file["cases"]
        .as_array()
        .expect("cases")
        .iter()
        .find(|case| case["name"] == "playlist-remote-items")
        .expect("playlist case");
    let mut page = FeedPage::new(file["base_url"].as_str().expect("base_url"));
    let mut open = case["steps"][0]["event"].clone();
    open["track_guid"] = json!("a");
    page.update(event(&open));
    let mut response = case["steps"][1]["event"].clone();
    response["body"]["data"]["remote_items"][3]["remote_track_guid"] = json!("a");
    let effects: Vec<_> = page.update(event(&response)).iter().map(effect).collect();
    assert_eq!(json!(effects), case["steps"][1]["effects"]);
    let rows = page.view(Language::En).rows;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, 2);
    assert_eq!(
        page.update(event(&case["steps"][2]["event"])),
        [] as [musicindex_api::ListEffect; 0]
    );
    let view = page.view(Language::En);
    assert!(view.can_play);
    assert_eq!(view.rows[0].queue_index, Some(0));
    assert_eq!(view.rows[0].item.as_ref().expect("item").feed_guid, "f1");
}

#[test]
fn another_track_opens_a_new_page_and_ignores_the_old_answer() {
    let file = document("feed-page");
    let case = file["cases"]
        .as_array()
        .expect("cases")
        .iter()
        .find(|case| case["name"] == "one-track-found")
        .expect("one track case");
    let mut page = FeedPage::new(file["base_url"].as_str().expect("base_url"));
    page.update(event(&case["steps"][0]["event"]));
    page.update(event(&case["steps"][1]["event"]));
    assert_eq!(
        page.update(event(&case["steps"][0]["event"])),
        [] as [musicindex_api::ListEffect; 0]
    );
    let mut open = case["steps"][0]["event"].clone();
    open["track_guid"] = json!("c");
    let effects: Vec<_> = page.update(event(&open)).iter().map(effect).collect();
    let mut expected = case["steps"][0]["effects"].clone();
    expected[0]["request"] = json!(3);
    assert_eq!(json!(effects), expected);
    assert!(page.view(Language::En).header.is_none());
    assert_eq!(
        page.update(event(&case["steps"][2]["event"])),
        [] as [musicindex_api::ListEffect; 0]
    );
    let mut response = case["steps"][1]["event"].clone();
    response["request"] = json!(3);
    let effects: Vec<_> = page.update(event(&response)).iter().map(effect).collect();
    assert_eq!(
        json!(effects),
        json!([{
            "type": "send", "request": 4,
            "url": "https://node.example/v1/feeds/f/tracks/c?include=source_enclosures%2Csource_links%2Csource_contributors%2Cvalue_blocks%2Cvalue_time_splits%2Clocal_value_time_splits"
        }])
    );
    assert_eq!(page.view(Language::En).rows.len(), 1);
    assert_eq!(page.view(Language::En).rows[0].id, 2);
}
#[test]
fn page_action_cases() {
    for case in document("page-actions")["cases"].as_array().expect("cases") {
        for key in ["owner", "source"] {
            assert_ne!(case[key].as_str().expect(key), "");
        }
        // The artist cases give one list of track states from all releases on the page.
        let downloads = case.get("downloads").map(|downloads| PageDownloads {
            complete: downloads["complete"].as_bool().expect("complete"),
            states: downloads["states"]
                .as_array()
                .expect("states")
                .iter()
                .map(|state| {
                    let blocked = state.get("play_block");
                    musicindex_api::PageTrackDownload {
                        state: serde_json::from_value(if blocked.is_some() {
                            state["state"].clone()
                        } else {
                            state.clone()
                        })
                        .expect("state"),
                        play_block: blocked.map(|reason| {
                            serde_json::from_value(reason.clone()).expect("play block")
                        }),
                    }
                })
                .collect(),
        });
        let actual = page_actions(
            kind(case["kind"].as_str().expect("kind")),
            if case["group"] == "podcast" {
                MediumGroup::Podcast
            } else {
                MediumGroup::Music
            },
            case["can_play"].as_bool().expect("can_play"),
            case["has_funding"].as_bool().expect("has_funding"),
            case["has_information"].as_bool().unwrap_or(false),
            u32::try_from(case["track_count"].as_u64().expect("track_count")).expect("count"),
            case["complete_tracks"].as_bool().unwrap_or(true),
            downloads.as_ref(),
            case.get("library").map(|library| PageLibrary {
                in_library: library["in_library"].as_bool().expect("in_library"),
                can_add: library["can_add"].as_bool().expect("can_add"),
            }),
            case["private_feed"].as_bool().expect("private_feed"),
            Language::from_tag(case["language"].as_str().unwrap_or("en")),
        );
        assert_eq!(
            actual.information,
            case["information"].as_bool().unwrap_or_default()
        );
        assert_eq!(
            actual.stop_downloads_word.as_deref(),
            case["stop_downloads_word"].as_str(),
            "{}",
            case["name"]
        );
        assert_eq!(
            actions(&actual),
            json!({
                "play": case["play"],
                "right": case["right"],
                "menu": case["menu"],
                "download_word": case.get("download_word").expect("download_word"),
                "remove_downloads_word": case.get("remove_downloads_word").expect("remove_downloads_word"),
            }),
            "{}",
            case["name"]
        );
    }
}
#[test]
fn page_button_cases() {
    let document = document("page-actions");
    for case in document["page_button_cases"]
        .as_array()
        .expect("page button cases")
    {
        let state: PageButtonState = serde_json::from_value(case["state"].clone()).expect("state");
        let actual = page_button(
            &state,
            Language::from_tag(case["language"].as_str().expect("language")),
        );
        assert_eq!(json!(actual.action), case["action"], "{case}");
        assert_eq!(json!(actual.hint), case["hint"], "{case}");
        assert_eq!(json!(actual.reason), case["reason"], "{case}");
    }
}
#[test]
fn page_follow_word_cases() {
    let document = document("page-actions");
    for case in document["follow_word_cases"]
        .as_array()
        .expect("follow_word_cases")
    {
        let following = case["following"].as_bool().expect("following");
        assert_eq!(
            page_follow_word(following, Language::En),
            case["word"].as_str().expect("word")
        );
    }
}
#[test]
fn reverse_cases() {
    let cases = document("page-actions")["reverse_cases"]
        .as_array()
        .expect("reverse_cases")
        .clone();
    assert_ne!(cases.len(), 0);
    for case in cases {
        for key in ["owner", "source"] {
            assert_ne!(case[key].as_str().expect(key), "");
        }
        let page = kind(case["kind"].as_str().expect("kind"));
        let count =
            u32::try_from(case["track_count"].as_u64().expect("track_count")).expect("count");
        let reversed = case["reversed"].as_bool().expect("reversed");
        let item = reverse_item(page, count, reversed, Language::En).map(|item| {
            json!({"title": item.title, "accessible_name": item.accessible_name, "is_on": item.is_on})
        });
        assert_eq!(
            json!({"order": track_order(page, count, reversed), "item": item, "can_move": musicindex_api::can_move_rows(page, reversed)}),
            json!({"order": case["order"], "item": case["item"], "can_move": case["can_move"]}),
            "{}",
            case["name"]
        );
    }
}

fn optional_text(value: &Value, key: &str) -> Option<String> {
    value[key].as_str().map(str::to_owned)
}
fn feed_page_item(i: &Value) -> FeedPageItem {
    FeedPageItem {
        is_explicit: false,
        group: MediumGroup::Music,
        feed_guid: i["feed_guid"].as_str().expect("feed_guid").into(),
        track_guid: i["track_guid"].as_str().expect("track_guid").into(),
        title: i["title"].as_str().expect("title").into(),
        artist: optional_text(i, "artist"),
        image_url: optional_text(i, "image_url"),
        audio_url: i["audio_url"].as_str().expect("audio_url").into(),
        candidates: serde_json::from_value(i["candidates"].clone()).unwrap_or_else(|_| {
            i["audio_url"]
                .as_str()
                .and_then(musicindex_feed::MediaCandidate::from_url)
                .into_iter()
                .collect()
        }),
        versions: Vec::new(),
        duration_secs: i["duration_secs"].as_i64(),
        pub_date: i["pub_date"].as_i64(),
    }
}

#[test]
fn library_track_cases() {
    for case in document("library-track")["cases"]
        .as_array()
        .expect("cases")
    {
        for key in ["owner", "source"] {
            assert_ne!(case[key].as_str().expect(key), "");
        }
        let i = &case["item"];
        let r = &case["release"];
        let item = feed_page_item(i);
        let release = FeedPageRelease {
            is_explicit: false,
            feed_guid: r["feed_guid"].as_str().expect("feed_guid").into(),
            title: r["title"].as_str().expect("title").into(),
            release_date: r["release_date"].as_i64(),
            image_url: optional_text(r, "image_url"),
            release_kind: optional_text(r, "release_kind"),
            track_count: r["track_count"].as_u64().expect("track_count"),
            type_word: optional_text(r, "type_word"),
            release_artist: optional_text(r, "release_artist"),
            release_artist_source: optional_text(r, "release_artist_source"),
            publishers: r["publishers"]
                .as_array()
                .expect("publishers")
                .iter()
                .map(
                    |p| musicindex_publisher::release_artist::ReleasePublisherRow {
                        feed_guid: p["feed_guid"].as_str().expect("feed_guid").into(),
                        remote_feed_title: optional_text(p, "remote_feed_title"),
                        remote_release_artist: optional_text(p, "remote_release_artist"),
                        remote_release_artist_source: optional_text(
                            p,
                            "remote_release_artist_source",
                        ),
                        two_way_validated: p["two_way_validated"]
                            .as_bool()
                            .expect("two_way_validated"),
                        role_agreement: optional_text(p, "role_agreement"),
                        publisher_rel: optional_text(p, "publisher_rel"),
                        music_rel: optional_text(p, "music_rel"),
                    },
                )
                .collect(),
        };
        let result = library_track(&item, &release);
        let actual = json!({"feed_guid":result.feed_guid,"track_guid":result.track_guid,"title":result.title,"artist":result.artist,"image_url":result.image_url,"audio_url":result.audio_url,"candidates":result.candidates,"duration_secs":result.duration_secs});
        assert_eq!(actual, case["expected"], "{}", case["name"]);
    }
}

fn large_playlist(batch: bool) -> (FeedPage, Vec<musicindex_api::ListEffect>, Vec<Value>) {
    let file = document("feed-page");
    let case = file["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["name"] == "playlist-remote-items")
        .unwrap();
    let mut page = FeedPage::new("https://node.example");
    page.update(FeedPageEvent::NodeOptions {
        options: musicindex_api::NodeOptions {
            track_batch: batch,
            ..Default::default()
        },
    });
    page.update(event(&case["steps"][0]["event"]));
    let mut response = case["steps"][1]["event"].clone();
    let template = case["steps"][2]["event"]["body"]["data"].clone();
    let tracks: Vec<_> = (0..250)
        .map(|index| {
            let mut track = template.clone();
            track["feed_guid"] = json!(format!("feed-{index}"));
            track["track_guid"] = json!(format!("track-{index}"));
            track
        })
        .collect();
    response["body"]["data"]["remote_items"] = json!(
        tracks
            .iter()
            .enumerate()
            .map(|(index, track)| json!({
                "position":index,"source":"remote_item","remote_feed_guid":track["feed_guid"],
                "remote_track_guid":track["track_guid"]
            }))
            .collect::<Vec<_>>()
    );
    let effects = page.update(event(&response));
    (page, effects, tracks)
}
fn answer_tracks(request: u64, tracks: &[Value], batch: bool) -> FeedPageEvent {
    let data = if batch {
        json!(
            tracks
                .iter()
                .map(|track| json!({
                    "feed_guid":track["feed_guid"],"track_guid":track["track_guid"],
                    "track":track,"superseded_by":"ignored"
                }))
                .collect::<Vec<_>>()
        )
    } else {
        tracks[0].clone()
    };
    FeedPageEvent::Response {
        request,
        status: 200,
        retry_after: None,
        body: json!({"data":data,"pagination":{"has_more":false},
            "meta":{"api_version":"1","node_pubkey":"node"}})
        .to_string()
        .into_bytes(),
        now_ms: 0,
        unix_secs: 0,
    }
}
fn sent(effects: &[musicindex_api::ListEffect]) -> (u64, &str, Option<&str>) {
    let [musicindex_api::ListEffect::Send { request, url, body }] = effects else {
        panic!("one request")
    };
    (*request, url, body.as_deref())
}
#[test]
fn groups_and_single_requests_give_equal_views_for_250_tracks() {
    let mut views = Vec::new();
    for batch in [false, true] {
        let (mut page, mut effects, tracks) = large_playlist(batch);
        let size = if batch { 100 } else { 1 };
        let mut requests = 0;
        for (index, group) in tracks.chunks(size).enumerate() {
            let (request, url, body) = sent(&effects);
            if batch {
                assert_eq!(
                    url,
                    "https://node.example/v1/track-batch?include=source_enclosures"
                );
                let body: Value = serde_json::from_str(body.unwrap()).unwrap();
                assert_eq!(
                    body["tracks"],
                    json!(
                        group
                            .iter()
                            .map(|track| json!({
                                "feed_guid":track["feed_guid"],"track_guid":track["track_guid"]
                            }))
                            .collect::<Vec<_>>()
                    )
                );
            } else {
                assert!(body.is_none());
                assert_eq!(
                    url,
                    format!(
                        "https://node.example/v1/feeds/feed-{index}/tracks/track-{index}?include=source_enclosures"
                    )
                );
            }
            requests += 1;
            effects = page.update(answer_tracks(request, group, batch));
            assert!(
                page.view(Language::En).rows[..(index * size + group.len())]
                    .iter()
                    .all(|row| !row.pending)
            );
        }
        assert_eq!(requests, if batch { 3 } else { 250 });
        assert_eq!(effects, [] as [musicindex_api::ListEffect; 0]);
        views.push(page.view(Language::En));
    }
    assert_eq!(views[0], views[1]);
}
#[test]
fn failed_second_group_keeps_loaded_rows_and_retries_the_group() {
    let (mut page, effects, tracks) = large_playlist(true);
    let effects = page.update(answer_tracks(sent(&effects).0, &tracks[..100], true));
    let (_, _, body) = sent(&effects);
    let expected = body.unwrap().to_owned();
    let request = sent(&effects).0;
    let repeat = page.update(FeedPageEvent::NetworkFailed { request });
    assert_eq!(repeat.len(), 1);
    let (repeated, repeated_url, repeated_body) = sent(&repeat);
    assert_ne!(repeated, request);
    assert_eq!(repeated_url, sent(&effects).1);
    assert_eq!(repeated_body, Some(expected.as_str()));
    assert_eq!(
        page.update(FeedPageEvent::NetworkFailed { request: repeated }),
        [] as [musicindex_api::ListEffect; 0]
    );
    let view = page.view(Language::En);
    assert_eq!(
        view.state,
        musicindex_api::ListState::Failed {
            text: "musicindex is not available".into(),
            failure: musicindex_api::ReadFailure::Transport,
        }
    );
    assert!(view.rows[..100].iter().all(|row| !row.pending));
    assert!(view.rows[100..].iter().all(|row| row.pending));
    let effects = page.update(FeedPageEvent::Open {
        kind: FeedPageKind::PublicPlaylist,
        feed_guid: "f".into(),
        track_guid: None,
        group: MediumGroup::Music,
    });
    assert_eq!(sent(&effects).2, Some(expected.as_str()));
}
#[test]
fn app_pause_stops_the_next_group_until_resume() {
    let (mut page, effects, tracks) = large_playlist(true);
    let request = sent(&effects).0;
    assert_eq!(
        page.update(FeedPageEvent::AppPaused),
        [] as [musicindex_api::ListEffect; 0]
    );
    assert_eq!(
        page.update(answer_tracks(request, &tracks[..100], true)),
        [] as [musicindex_api::ListEffect; 0]
    );
    let effects = page.update(FeedPageEvent::AppResumed {
        now_ms: 0,
        unix_secs: 0,
    });
    let body: Value = serde_json::from_str(sent(&effects).2.unwrap()).unwrap();
    assert_eq!(body["tracks"].as_array().unwrap().len(), 100);
    assert_eq!(body["tracks"][0]["track_guid"], "track-100");
}

#[test]
fn changed_options_keep_the_open_group_and_control_subsequent_requests() {
    let (mut page, effects, tracks) = large_playlist(true);
    let request = sent(&effects).0;
    assert_eq!(
        page.update(FeedPageEvent::NodeOptions {
            options: musicindex_api::NodeOptions::default()
        }),
        [] as [musicindex_api::ListEffect; 0]
    );
    let effects = page.update(answer_tracks(request, &tracks[..100], true));
    assert!(sent(&effects).2.is_none());
    assert!(
        page.view(Language::En).rows[..100]
            .iter()
            .all(|row| !row.pending)
    );
    page.update(FeedPageEvent::AppPaused);
    page.update(FeedPageEvent::NodeOptions {
        options: musicindex_api::NodeOptions {
            track_batch: true,
            ..Default::default()
        },
    });
    assert_eq!(
        page.update(answer_tracks(sent(&effects).0, &tracks[100..101], false)),
        [] as [musicindex_api::ListEffect; 0]
    );
    page.update(FeedPageEvent::NodeOptions {
        options: musicindex_api::NodeOptions::default(),
    });
    let effects = page.update(FeedPageEvent::AppResumed {
        now_ms: 0,
        unix_secs: 0,
    });
    assert!(sent(&effects).2.is_none());
    assert!(
        sent(&effects)
            .1
            .ends_with("/feed-101/tracks/track-101?include=source_enclosures")
    );
}

#[test]
fn page_header_cases() {
    use musicindex_api::{
        ArtistRelease, ShuffleKey, artist_metadata_line, artist_play_items, page_metadata_text,
        page_total_text, plain_description, playlist_metadata_line, release_metadata_line,
        shuffle_order,
    };
    let file = document("page-header");
    for (function, cases) in file.as_object().expect("functions") {
        for c in cases.as_array().expect("cases") {
            for key in ["owner", "source"] {
                assert_ne!(c[key].as_str().expect(key), "");
            }
            let actual = match function.as_str() {
                "page_metadata_text" => json!(page_metadata_text(
                    &line_from(&c["line"]),
                    c["date_text"].as_str(),
                    Language::En
                )),
                "release_metadata_line" => json!(
                    release_metadata_line(c["type_word"].as_str(), c["release_date"].as_i64())
                        .as_ref()
                        .map(line_json)
                ),
                "artist_metadata_line" => {
                    line_json(&artist_metadata_line(c["releases"].as_i64(), Language::En))
                }
                "playlist_metadata_line" => {
                    line_json(&playlist_metadata_line(c["updated"].as_i64(), Language::En))
                }
                "page_total_text" => json!(page_total_text(
                    &c["durations"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(Value::as_i64)
                        .collect::<Vec<_>>(),
                    if c["group"] == "podcast" {
                        MediumGroup::Podcast
                    } else {
                        MediumGroup::Music
                    },
                    Language::En,
                )),
                "plain_description" => json!(plain_description(c["text"].as_str())),
                "shuffle_order" => {
                    let keys = if let Some(keys) = c["keys"].as_array() {
                        keys.iter()
                            .map(|key| ShuffleKey {
                                artist: key["artist"].as_str().map(str::to_owned),
                                release: key["release"].as_str().unwrap().to_owned(),
                            })
                            .collect()
                    } else {
                        vec![
                            ShuffleKey {
                                artist: None,
                                release: "release".into()
                            };
                            usize::try_from(c["count"].as_u64().unwrap()).unwrap()
                        ]
                    };
                    let seed = c["seed"].as_u64().unwrap();
                    let order = shuffle_order(&keys, seed);
                    assert_eq!(order, shuffle_order(&keys, seed));
                    let mut sorted = order.clone();
                    sorted.sort_unstable();
                    assert_eq!(
                        sorted,
                        (0..u32::try_from(keys.len()).unwrap()).collect::<Vec<_>>()
                    );
                    json!(order)
                }
                "page_queue" => page_queue_json(c),
                "artist_play_items" => {
                    let releases = c["releases"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|r| ArtistRelease {
                            release_date: r["release_date"].as_i64(),
                            items: r["items"]
                                .as_array()
                                .unwrap()
                                .iter()
                                .map(feed_page_item)
                                .collect(),
                        })
                        .collect();
                    json!(
                        artist_play_items(releases)
                            .into_iter()
                            .map(|item| item.track_guid)
                            .collect::<Vec<_>>()
                    )
                }
                _ => panic!("unknown function: {function}"),
            };
            assert_eq!(actual, c["expected"], "{function}: {}", c["name"]);
        }
    }
}

fn page_queue_json(c: &Value) -> Value {
    use musicindex_api::{FeedPageRow, page_queue};
    let rows: Vec<_> = c["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| FeedPageRow {
            play_block: serde_json::from_value(row["play_block"].clone()).expect("play block"),
            is_explicit: false,
            id: row["id"].as_u64().unwrap(),
            feed_guid: row["track_guid"].as_str().map(|_| "feed".into()),
            track_guid: row["track_guid"].as_str().map(str::to_owned),
            title: String::new(),
            title_is_fallback: false,
            artist: None,
            artist_is_fallback: false,
            duration_secs: None,
            image_url: None,
            pending: false,
            item: row["track_guid"].as_str().map(|guid| FeedPageItem {
                is_explicit: false,
                group: MediumGroup::Music,
                feed_guid: "feed".into(),
                track_guid: guid.into(),
                title: guid.into(),
                artist: None,
                image_url: None,
                audio_url: "https://example.org/audio.mp3".into(),
                candidates: Vec::new(),
                versions: Vec::new(),
                duration_secs: None,
                pub_date: None,
            }),
            queue_index: row["queue_index"].as_u64(),
        })
        .collect();
    json!(page_queue(&rows, c["row_id"].as_u64()).map(|queue| json!({
        "track_guids": queue.items.into_iter().map(|item| item.track_guid).collect::<Vec<_>>(),
        "start": queue.start,
    })))
}

fn line_json(line: &musicindex_api::PageMetadataLine) -> Value {
    json!({
        "words": line.words,
        "date": line.date.as_ref().map(|date| json!({
            "updated": date.updated,
            "unix_secs": date.unix_secs,
            "part": match date.part {
                musicindex_api::PageDatePart::Year => "year",
                musicindex_api::PageDatePart::MonthYear => "month_year",
            },
        })),
    })
}
fn line_from(value: &Value) -> musicindex_api::PageMetadataLine {
    musicindex_api::PageMetadataLine {
        words: value["words"].as_str().expect("words").to_owned(),
        date: (!value["date"].is_null()).then(|| musicindex_api::PageLineDate {
            updated: value["date"]["updated"].as_bool().unwrap(),
            unix_secs: value["date"]["unix_secs"].as_i64().expect("unix_secs"),
            part: match value["date"]["part"].as_str().expect("part") {
                "year" => musicindex_api::PageDatePart::Year,
                "month_year" => musicindex_api::PageDatePart::MonthYear,
                other => panic!("unknown part {other}"),
            },
        }),
    }
}

fn state_key(state: musicindex_publisher::link_state::LinkState) -> &'static str {
    use musicindex_publisher::link_state::LinkState;
    match state {
        LinkState::Confirmed => "confirmed",
        LinkState::RoleFromRelease => "role_from_release",
        LinkState::Claim => "claim",
        LinkState::Name => "name",
    }
}

#[test]
fn row_target_page_open() {
    let open = |kind, feed: &str, track: Option<&str>, group| {
        Some(FeedPageEvent::Open {
            kind,
            feed_guid: feed.into(),
            track_guid: track.map(str::to_owned),
            group,
        })
    };
    let cases = [
        (
            RowTarget::Show {
                feed_guid: "s".into(),
                title: "Show".into(),
            },
            open(FeedPageKind::Release, "s", None, MediumGroup::Podcast),
        ),
        (
            RowTarget::Episode {
                feed_guid: "s".into(),
                track_guid: "e".into(),
                title: "Episode".into(),
            },
            open(FeedPageKind::Release, "s", Some("e"), MediumGroup::Podcast),
        ),
        (
            RowTarget::Release {
                feed_guid: "r".into(),
                title: "Album".into(),
            },
            open(FeedPageKind::Release, "r", None, MediumGroup::Music),
        ),
        (
            RowTarget::Playlist {
                feed_guid: "p".into(),
                title: "Mix".into(),
            },
            open(FeedPageKind::PublicPlaylist, "p", None, MediumGroup::Music),
        ),
        (
            RowTarget::Curator {
                feed_guid: "c".into(),
                name: "Curator".into(),
            },
            open(FeedPageKind::Curator, "c", None, MediumGroup::Music),
        ),
        (
            RowTarget::ArtistPublisher {
                feed_guid: "a".into(),
                name: "Band".into(),
            },
            open(FeedPageKind::ArtistPublisher, "a", None, MediumGroup::Music),
        ),
        (
            RowTarget::ArtistName {
                artist_key: "k".into(),
                name: "Band".into(),
            },
            None,
        ),
        (
            RowTarget::Search {
                query: "Band".into(),
            },
            None,
        ),
    ];
    for (target, expected) in cases {
        assert_eq!(target.page_open(), expected, "{target:?}");
    }
}

fn information_json(sheet: &musicindex_api::information::InformationSheet) -> Value {
    use musicindex_api::information::InformationSplitRecipients;
    let links = sheet.links.as_ref().map(|links| json!({
        "title": links.title,
        "labels": links.rows.iter().map(|r| &r.label).collect::<Vec<_>>(),
        "urls": links.rows.iter().map(|r| { assert_eq!(r.url, r.copy_text); &r.url }).collect::<Vec<_>>(),
        "support": links.support_links.iter().map(|r| &r.shown_text).collect::<Vec<_>>(),
    }));
    let payments = sheet.payments.as_ref().map(|payments| {
        let blocks: Vec<_> = payments.blocks.iter().map(|block| {
            let percentages: Vec<_> = block.routes.groups.iter().flat_map(|group| &group.rows)
                .map(|row| &row.percentage_text).collect();
            json!([block.label, block.routes.names_line, block.routes.accessibility_name, percentages, block.empty_text])
        }).collect();
        let splits: Vec<_> = payments.time_splits.iter().map(|split| {
            let recipients = match &split.recipients {
                InformationSplitRecipients::Local { routes } => {
                    let rows: Vec<_> = routes.groups.iter().flat_map(|group| &group.rows)
                        .map(|row| json!({
                            "name": row.name, "address": row.full_address,
                            "percentage_text": row.percentage_text, "shares_text": row.shares_text,
                        }))
                        .collect();
                    json!({"kind": "local", "rows": rows})
                }
                InformationSplitRecipients::Remote {
                    title, artist, image_url, percentage_text, remote_start_time,
                    remote_start_text, status_text, target: remote_target,
                } => json!({
                    "kind": "remote", "title": title, "artist": artist, "image_url": image_url,
                    "percentage_text": percentage_text, "remote_start_time": remote_start_time,
                    "remote_start_text": remote_start_text, "status_text": status_text,
                    "target": remote_target.as_ref().map(target),
                }),
            };
            json!({
                "start_time": split.start_time, "range_text": split.range_text,
                "block_label": split.block_label, "recipients": recipients,
            })
        }).collect();
        json!({"title": payments.title, "note": payments.note, "from_release": payments.from_release, "blocks": blocks, "splits": splits})
    });
    let credits = sheet.credits.as_ref().map(|credits| {
        credits
            .rows
            .iter()
            .map(|row| {
                json!([
                    row.name,
                    row.role_text,
                    format!("{:?}", row.marker),
                    row.target.as_ref().map(target),
                    row.npub_url
                ])
            })
            .collect::<Vec<_>>()
    });
    json!({
        "title": sheet.title, "subject": sheet.subject_title, "links": links, "payments": payments,
        "credits": credits, "credits_title": sheet.credits.as_ref().map(|credits| &credits.title),
    })
}

fn track_information_event(value: &Value) -> musicindex_api::information::TrackInformationEvent {
    use musicindex_api::information::TrackInformationEvent as Track;
    if value["type"] == "open" {
        return Track::Open {
            feed_guid: value["feed_guid"].as_str().unwrap().into(),
            track_guid: value["track_guid"].as_str().unwrap().into(),
            group: serde_json::from_value(value["group"].clone()).unwrap(),
        };
    }
    match event(value) {
        FeedPageEvent::NodeOptions { options } => Track::NodeOptions { options },
        FeedPageEvent::Response {
            request,
            status,
            retry_after,
            body,
            now_ms,
            ..
        } => Track::Response {
            request,
            status,
            retry_after,
            body,
            now_ms,
        },
        FeedPageEvent::NetworkFailed { request } => Track::NetworkFailed { request },
        FeedPageEvent::Clock { now_ms, .. } => Track::Clock { now_ms },
        FeedPageEvent::AppResumed { now_ms, .. } => Track::AppResumed { now_ms },
        FeedPageEvent::AppPaused => Track::AppPaused,
        FeedPageEvent::Closed => Track::Closed,
        _ => panic!("Unexpected track information event."),
    }
}

fn check_information(expected: &Value, actual: &Value, case: &Value) {
    if let Some(expected) = expected.as_object() {
        for (key, value) in expected {
            check_information(value, &actual[key], case);
        }
    } else {
        assert_eq!(expected, actual, "{}", case["name"]);
    }
}

#[test]
fn information_cases() {
    use musicindex_api::information::TrackInformation;
    let file = document("information");
    for case in file["cases"].as_array().unwrap() {
        let language = Language::from_tag(case["language"].as_str().unwrap());
        let mut page = FeedPage::new("https://node.example");
        let mut track = TrackInformation::new("https://node.example");
        for step in case["steps"].as_array().unwrap() {
            let (effects, actual) = if case["model"] == "page" {
                let effects = page.update(event(&step["event"]));
                let view = page.view(language);
                let button = view.header.as_ref().is_some_and(|h| h.actions.information);
                let sheet = view.header.as_ref().and_then(|h| h.information.as_ref());
                assert_eq!(button, sheet.is_some());
                (
                    effects,
                    json!({
                        "state": state(&view.state), "button": button, "sheet": sheet.map(information_json),
                        "rows": view.rows.iter().map(|row| json!({
                            "feed_guid": row.feed_guid, "track_guid": row.track_guid,
                            "playable": row.item.is_some(),
                        })).collect::<Vec<_>>(),
                        "funding_urls": view.header.as_ref().map(|header| {
                            header.funding_links.iter().map(|link| &link.url).collect::<Vec<_>>()
                        }),
                    }),
                )
            } else {
                let effects = track.update(track_information_event(&step["event"]));
                let view = track.view(language);
                (
                    effects,
                    json!({
                        "state": state(&view.state), "sheet": view.sheet.as_ref().map(information_json),
                        "empty": view.empty_text, "retry": view.retry_text,
                    }),
                )
            };
            assert_eq!(
                step["effects"],
                json!(effects.iter().map(effect).collect::<Vec<_>>()),
                "{}",
                case["name"]
            );
            let mut expected = step["view"].clone();
            if expected.get("sheet").is_none() {
                expected["sheet"] = Value::Null;
            }
            check_information(&expected, &actual, case);
        }
    }
}

#[test]
fn information_payment_routes_match_boost_routes() {
    use musicindex_api::boost::{BoostRoutes, BoostShare};
    use musicindex_api::information::feed_information;
    use musicindex_relay_client::live_value::{DestinationKind, LiveValueDestination};

    let file = document("information");
    let feed =
        serde_json::from_value(file["cases"][0]["steps"][1]["event"]["body"]["data"].clone())
            .expect("A feed with value blocks.");
    let sheet = feed_information(&feed, Language::En).expect("An information sheet.");
    let payments = sheet.payments.expect("A payments section.");
    let routes = &payments.blocks[0].routes;
    let shares =
        [("Artist", 75.0, false), ("Fee", 25.0, true)].map(|(name, split, fee)| BoostShare {
            destination: LiveValueDestination {
                kind: DestinationKind::Node {
                    pubkey: "address".into(),
                },
                name: Some(name.into()),
                split,
                fee,
                custom_key: None,
                custom_value: None,
            },
            percent: split,
            msat: 1000,
        });
    let boost = BoostRoutes::new(&shares, Language::En);
    assert_eq!(routes.accessibility_name, boost.accessibility_name);
    assert_eq!(routes.names_line, boost.names_line);
    assert_eq!(
        routes.fee_note.as_deref(),
        Some("Fee: Fee 25.0\u{a0}%. The payment includes the fee.")
    );
    assert_eq!(routes.segments.len(), boost.segments.len());
    for (segment, boost_segment) in routes.segments.iter().zip(&boost.segments) {
        assert_eq!(segment.name, boost_segment.name);
        assert_eq!(segment.fraction.to_bits(), boost_segment.fraction.to_bits());
        assert_eq!(segment.fee, boost_segment.fee);
        assert_eq!(segment.is_other, boost_segment.is_other);
    }
    assert_eq!(routes.groups.len(), boost.groups.len());
    for (group, boost_group) in routes.groups.iter().zip(&boost.groups) {
        assert_eq!(group.title, boost_group.title);
        assert_eq!(group.empty_text, boost_group.empty_text);
        assert_eq!(group.rows.len(), boost_group.rows.len());
        for (row, boost_row) in group.rows.iter().zip(&boost_group.rows) {
            assert_eq!(row.name, boost_row.name);
            assert_eq!(row.percentage_text, boost_row.percentage_text);
            assert_eq!(row.shares_text, boost_row.shares_text);
        }
    }
}

#[test]
fn episode_split_reads_stop_at_sixty_songs() {
    let file = document("information");
    let case = file["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| {
            case["name"]
                == "The episode page batches song reads while the sheet and playback are available"
        })
        .unwrap();
    let steps = &case["steps"];
    for batch in [false, true] {
        let mut page = FeedPage::new("https://node.example");
        for step in usize::from(!batch)..3 {
            page.update(event(&steps[step]["event"]));
        }
        let mut episode = steps[3]["event"].clone();
        let songs: Vec<_> = (0..61)
            .map(|index| {
                let mut split = episode["body"]["data"]["value_time_splits"][0].clone();
                split["start_time"] = json!(index);
                split["remote_item_guid"] = json!(format!("song-{index}"));
                split
            })
            .collect();
        episode["body"]["data"]["value_time_splits"] = json!(songs);
        let mut effects = page.update(event(&episode));
        let mut song = steps[4]["event"]["body"]["data"][0]["track"].clone();
        song["title"] = json!("Indexed song");
        if batch {
            let tracks: Vec<_> = (0..60)
                .map(|index| {
                    song["track_guid"] = json!(format!("song-{index}"));
                    song.clone()
                })
                .collect();
            let (request, url, body) = sent(&effects);
            assert_eq!(url, "https://node.example/v1/track-batch");
            let body: Value = serde_json::from_str(body.unwrap()).unwrap();
            let expected: Vec<_> = (0..60)
                .map(|index| json!({"feed_guid": "album", "track_guid": format!("song-{index}")}))
                .collect();
            assert_eq!(body["tracks"], json!(expected));
            effects = page.update(answer_tracks(request, &tracks, true));
        } else {
            for index in 0..60 {
                song["track_guid"] = json!(format!("song-{index}"));
                let (request, url, body) = sent(&effects);
                assert!(body.is_none());
                assert_eq!(
                    url,
                    format!("https://node.example/v1/feeds/album/tracks/song-{index}")
                );
                effects = page.update(answer_tracks(request, std::slice::from_ref(&song), false));
            }
        }
        assert_eq!(effects, []);
        let header = page.view(Language::En).header.unwrap();
        let splits = header.information.unwrap().payments.unwrap().time_splits;
        let titles: Vec<_> = splits
            .iter()
            .map(|split| match &split.recipients {
                musicindex_api::information::InformationSplitRecipients::Remote {
                    title, ..
                } => title.as_str(),
                musicindex_api::information::InformationSplitRecipients::Local { .. } => {
                    panic!("Expected a remote split.")
                }
            })
            .collect();
        assert_eq!(&titles[..60], ["Indexed song"; 60]);
        assert_eq!(titles[60..], ["Track"]);
    }
}

#[test]
fn reverse_order_requires_the_last_feed_page() {
    let document = document("feed-page");
    let show = document["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["name"] == "Show sort keeps the feed and queue sequence")
        .unwrap();
    let steps = show["steps"].as_array().unwrap();
    for complete in [false, true] {
        let mut page = FeedPage::new("https://node.example");
        let mut open = steps[1]["event"].clone();
        open["group"] = json!("music");
        let mut effects = page.update(event(&open));
        let mut feed = steps[2]["event"].clone();
        feed["body"]["data"]["raw_medium"] = json!("music");
        for index in 1..=musicindex_api::paging::PAGE_LIMIT {
            let has_more = !complete || index < musicindex_api::paging::PAGE_LIMIT;
            feed["request"] = json!(sent(&effects).0);
            feed["body"]["pagination"] = json!({
                "has_more": has_more,
                "cursor": has_more.then(|| index.to_string()),
            });
            effects = page.update(event(&feed));
            feed["body"]["data"]["tracks"] = json!([]);
        }
        for step in &steps[3..] {
            let mut track = step["event"].clone();
            track["request"] = json!(sent(&effects).0);
            effects = page.update(event(&track));
            let view = page.view(Language::En);
            assert!(view.can_play);
            assert_eq!(view.rows.len(), 2);
            assert_eq!(view.complete_tracks, complete);
            assert!(complete || !view.can_add_release);
            assert_eq!(
                view.header
                    .unwrap()
                    .actions
                    .menu
                    .contains(&PageMenuItem::ReverseOrder),
                complete
            );
        }
    }
}

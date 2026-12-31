//! Runs the list filter cases of musicindex ADR 0128.

use musicindex_api::{
    ArtistBrowseEvent, ArtistBrowseList, ArtistNamesEvent, ArtistNamesList, FilterState,
    ListEffect, ListFilter, LiveTabEvent, LiveTabList, RecentFeedsEvent, RecentFeedsList,
    RecentFeedsQuery, RecentTracksEvent, RecentTracksList, SearchList, SearchListEvent,
    SearchListOptions, list_filter_params, node_options,
};
use musicindex_language::Language;
use musicindex_search::saved_filter::{FilterFields, ListRoute, SavedFilter};
use serde_json::{Value, json};

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().expect("text")
}
fn state(state: &FilterState) -> &'static str {
    match state {
        FilterState::Off => "off",
        FilterState::Full => "full",
        FilterState::Partial { .. } => "partial",
        FilterState::NoRow => "no_row",
        FilterState::TooManyExclusions => "too_many_exclusions",
    }
}
fn route(key: &str) -> ListRoute {
    match key {
        "feeds/recent" => ListRoute::FeedsRecent,
        "feeds/by-name" => ListRoute::FeedsByName,
        "feeds/playlist-publishers" => ListRoute::PlaylistPublishers,
        "artist-names" => ListRoute::ArtistNames,
        "live-items" => ListRoute::LiveItems,
        "recent-tracks" => ListRoute::RecentTracks,
        _ => panic!("route"),
    }
}
fn sends(effects: &[ListEffect]) -> Value {
    json!(
        effects
            .iter()
            .map(|effect| match effect {
                ListEffect::Send { request, url, .. } => json!({"request":request,"url":url}),
                ListEffect::WakeAt { at_ms } => json!({"wake":at_ms}),
            })
            .collect::<Vec<_>>()
    )
}
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "The shared case runner covers the events of the catalog lists."
)]
fn list_filter_cases() {
    let file: Value =
        serde_json::from_str(include_str!("../cases/list-filter-cases.json")).expect("JSON");
    let fields = FilterFields::from_capabilities(&file["capabilities"]);
    assert_eq!(
        node_options(200, file["capabilities"].to_string().as_bytes()).filter_fields,
        fields
    );
    for case in file["param_cases"].as_array().expect("params") {
        let fields = case
            .get("capabilities")
            .map_or_else(|| fields.clone(), FilterFields::from_capabilities);
        let filter = ListFilter {
            show_explicit: case["show_explicit"].as_bool().unwrap_or(false),
            saved: SavedFilter::parse(text(case, "text")).expect("filter"),
            fields,
        };
        let (actual, params) =
            list_filter_params(&filter, route(text(case, "route")), case["medium"].as_str());
        assert_eq!(state(&actual), text(case, "state"), "{case}");
        assert_eq!(json!(params), case["params"], "{case}");
        let missing = match actual {
            FilterState::Partial { missing } => missing,
            _ => Vec::new(),
        };
        assert_eq!(json!(missing), case["missing"], "{case}");
    }
    for case in file["list_cases"].as_array().expect("lists") {
        let mut recent = RecentFeedsList::new("https://node.example");
        let mut browse = ArtistBrowseList::backstage(
            "https://node.example",
            &musicindex_api::NodeOptions::default(),
        );
        let mut tracks = RecentTracksList::new("https://node.example");
        let mut names = if case["list"] == "release_names" {
            ArtistNamesList::releases("https://node.example")
        } else {
            ArtistNamesList::new("https://node.example")
        };
        let mut live = LiveTabList::new("https://node.example");
        live.update(LiveTabEvent::Segment {
            segment: musicindex_api::LiveSegment::MyStations,
            now_ms: 0,
            unix_secs: 0,
        });
        // The case file holds the music requests only.
        let options = SearchListOptions {
            podcasts: case["podcasts"].as_bool().unwrap_or(false),
            ..SearchListOptions::default()
        };
        let mut search = SearchList::new("https://node.example", options);
        for step in case["steps"].as_array().expect("steps") {
            let event = &step["event"];
            let filter = || {
                Some(ListFilter {
                    show_explicit: event["show_explicit"].as_bool().unwrap_or(false),
                    saved: SavedFilter::parse(text(event, "text")).expect("filter"),
                    fields: case
                        .get("capabilities")
                        .map_or_else(|| fields.clone(), FilterFields::from_capabilities),
                })
            };
            let request = event["request"].as_u64().unwrap_or_default();
            let body = event
                .get("body")
                .map_or_else(Vec::new, |body| body.to_string().into_bytes());
            let status = if text(event, "type") == "stale" {
                429
            } else {
                200
            };
            let expected_rows =
                usize::try_from(step["rows"].as_u64().expect("rows")).expect("rows");
            let (effects, actual) = match text(case, "list") {
                "recent" => {
                    let effects = recent.update(match text(event, "type") {
                        "open" => RecentFeedsEvent::Open {
                            query: RecentFeedsQuery {
                                medium: event["medium"].as_str().map(str::to_owned),
                                ..RecentFeedsQuery::default()
                            },
                        },
                        "load_more" => RecentFeedsEvent::LoadMore,
                        "filter" => RecentFeedsEvent::Filter { filter: filter() },
                        "stale" | "response" => RecentFeedsEvent::Response {
                            request,
                            status,
                            retry_after: None,
                            body,
                            now_ms: 0,
                        },
                        _ => panic!("event"),
                    });
                    let view = recent.view(Language::En);
                    assert_eq!(view.rows.len(), expected_rows);
                    check_explicit(
                        step,
                        view.explicit_unknown,
                        view.rows.iter().map(|row| row.is_explicit),
                    );
                    (effects, view.filter)
                }
                "names" | "release_names" => {
                    let effects = names.update(match text(event, "type") {
                        "open" => ArtistNamesEvent::Open {
                            prefix: "rain".into(),
                        },
                        "filter" => ArtistNamesEvent::Filter { filter: filter() },
                        "stale" | "response" => ArtistNamesEvent::Response {
                            request,
                            status,
                            retry_after: None,
                            body,
                            now_ms: 0,
                        },
                        _ => panic!("event"),
                    });
                    let view = names.view(Language::En);
                    assert_eq!(view.rows.len(), expected_rows);
                    check_explicit(
                        step,
                        view.explicit_unknown,
                        view.rows.iter().map(|row| row.is_explicit),
                    );
                    (effects, view.filter)
                }
                "live" => {
                    let effects = live.update(match text(event, "type") {
                        "open" => LiveTabEvent::Open {
                            feeds: vec!["feed".into()],
                            now_ms: 0,
                            unix_secs: 0,
                        },
                        "filter" => LiveTabEvent::Filter { filter: filter() },
                        "stale" | "response" => LiveTabEvent::Response {
                            request,
                            status,
                            retry_after: None,
                            body,
                            now_ms: 0,
                        },
                        _ => panic!("event"),
                    });
                    let view = live.view(Language::En);
                    assert_eq!(
                        view.live_now.len() + view.starting_soon.len() + view.recently_live.len(),
                        expected_rows
                    );
                    check_explicit(
                        step,
                        view.explicit_unknown,
                        view.live_now
                            .iter()
                            .chain(&view.starting_soon)
                            .chain(&view.recently_live)
                            .map(|row| row.is_explicit),
                    );
                    (effects, view.filter)
                }
                "browse" => {
                    let effects = browse.update(match text(event, "type") {
                        "open" => ArtistBrowseEvent::Open,
                        "load_more" => ArtistBrowseEvent::LoadMore,
                        "filter" => ArtistBrowseEvent::Filter { filter: filter() },
                        _ => ArtistBrowseEvent::Response {
                            request,
                            status,
                            retry_after: None,
                            body,
                            now_ms: 0,
                        },
                    });
                    let view = browse.view(Language::En);
                    assert_eq!(view.rows.len(), expected_rows);
                    check_explicit(
                        step,
                        view.explicit_unknown,
                        view.rows.iter().map(|row| row.is_explicit),
                    );
                    (effects, view.filter)
                }
                "tracks" => {
                    let effects = tracks.update(match text(event, "type") {
                        "open" => RecentTracksEvent::Open,
                        "load_more" => RecentTracksEvent::LoadMore,
                        "filter" => RecentTracksEvent::Filter { filter: filter() },
                        _ => RecentTracksEvent::Response {
                            request,
                            status,
                            retry_after: None,
                            body,
                            now_ms: 0,
                        },
                    });
                    let view = tracks.view(Language::En);
                    assert_eq!(view.rows.len(), expected_rows);
                    check_explicit(
                        step,
                        view.explicit_unknown,
                        view.rows.iter().map(|row| row.is_explicit),
                    );
                    (effects, view.filter)
                }
                kind => {
                    let effects = search.update(match text(event, "type") {
                        "open" => SearchListEvent::Open {
                            text: event["text"]
                                .as_str()
                                .unwrap_or(if kind == "search_empty" { "" } else { "rain" })
                                .into(),
                        },
                        "filter" => SearchListEvent::Filter { filter: filter() },
                        "stale" | "response" => SearchListEvent::Response {
                            request,
                            status,
                            retry_after: None,
                            body,
                            now_ms: 0,
                        },
                        _ => panic!("event"),
                    });
                    assert_eq!(
                        search
                            .view(Language::En)
                            .scopes
                            .iter()
                            .map(|scope| scope.rows.len())
                            .sum::<usize>(),
                        expected_rows
                    );
                    if let Some(states) = step.get("scope_filters") {
                        assert_eq!(
                            json!(
                                search
                                    .view(Language::En)
                                    .scopes
                                    .iter()
                                    .map(|scope| state(&scope.filter))
                                    .collect::<Vec<_>>()
                            ),
                            *states
                        );
                    }
                    if search.view(Language::En).filter == FilterState::NoRow
                        || matches!(
                            search.view(Language::En).filter,
                            FilterState::TooManyExclusions
                        )
                    {
                        assert!(
                            search
                                .view(Language::En)
                                .scopes
                                .iter()
                                .all(|scope| scope.state == musicindex_api::ListState::Idle)
                        );
                    }
                    let view = search.view(Language::En);
                    check_explicit(
                        step,
                        view.explicit_unknown,
                        view.scopes
                            .iter()
                            .flat_map(|scope| &scope.rows)
                            .chain(&view.publishers)
                            .chain(&view.all.releases)
                            .chain(&view.all.tracks)
                            .chain(&view.all.publishers)
                            .chain(view.all.podcasts.iter().flatten())
                            .map(|row| row.is_explicit),
                    );
                    if let Some(expected) = step.get("search_unknown") {
                        assert_eq!(
                            json!(
                                view.scopes
                                    .iter()
                                    .map(|scope| scope.explicit_unknown)
                                    .chain([view.all.explicit_unknown])
                                    .collect::<Vec<_>>()
                            ),
                            *expected
                        );
                    }
                    (effects, view.filter)
                }
            };
            assert_eq!(sends(&effects), step["sends"], "{case} {step}");
            assert_eq!(state(&actual), text(step, "state"), "{case} {step}");
            // ADR 0128 R-QUERY-26 item 5: the state of the view names each
            // field that a request of the list did not apply.
            if let Some(expected) = step.get("missing") {
                let missing = match &actual {
                    FilterState::Partial { missing, .. } => missing.clone(),
                    _ => Vec::new(),
                };
                assert_eq!(&json!(missing), expected, "{case} {step}");
            }
        }
    }
}

fn check_explicit(step: &Value, unknown: bool, marks: impl Iterator<Item = bool>) {
    if let Some(expected) = step.get("explicit_unknown") {
        assert_eq!(json!(unknown), *expected, "{step}");
    }
    if let Some(expected) = step.get("marks") {
        assert_eq!(json!(marks.collect::<Vec<_>>()), *expected, "{step}");
    }
}

#[test]
fn malformed_capabilities_give_no_fields() {
    for value in [
        json!(null),
        json!({"search_filters":[],"list_filters":true}),
        json!({"search_filters":{"feed":["host",1]},"list_filters":{"feeds/recent":{"feed":false}}}),
    ] {
        let fields = FilterFields::from_capabilities(&value);
        assert!(
            fields
                .search_fields(musicindex_search::plan::IndexEntity::Feed)
                .is_empty()
        );
        assert!(fields.list_fields(ListRoute::FeedsRecent, None).is_empty());
    }
}

#[test]
fn older_responses_can_omit_the_new_fields() {
    use musicindex_api::generated::{
        ArtistTrackItem, FeedRemoteItemResponse, FeedResponse, LiveItemListResponse,
        LiveItemResponse, PublisherResponse, SearchResponseItem, TrackResponse, TrackSummary,
    };
    use serde::de::DeserializeOwned;

    fn read<T: DeserializeOwned>(value: Value) -> T {
        serde_json::from_value(value).unwrap()
    }

    let artist_track: ArtistTrackItem = read(json!({
        "track_guid": "t", "feed_guid": "f", "title": "Track", "feed_title": "Feed", "created_at": 0
    }));
    assert_eq!(artist_track.explicit, None);
    let remote: FeedRemoteItemResponse = read(json!({
        "position": 0, "remote_feed_guid": "f", "source": "remote_item"
    }));
    assert_eq!(remote.remote_explicit, None);
    let feed: FeedResponse = read(json!({
        "feed_guid": "f", "feed_url": "https://feed.example", "title": "Feed",
        "copy_count": 0, "created_at": 0, "updated_at": 0, "explicit": true
    }));
    assert_eq!(feed.declared_explicit, None);
    assert!(feed.explicit);
    let mut live = json!({
        "live_item_guid": "l", "title": "Live", "status": "live", "live_values": [],
        "confirming_relay": false, "in_now_view": true, "in_upcoming_view": false,
        "link_scheme_added": false, "alternate_enclosures": []
    });
    let live_item: LiveItemResponse = read(live.clone());
    assert_eq!(live_item.explicit, None);
    live["feed_guid"] = json!("f");
    let live_item: LiveItemListResponse = read(live);
    assert_eq!(live_item.explicit, None);
    let publisher: PublisherResponse = read(json!({
        "direction": "music_to_publisher", "remote_feed_guid": "p", "publisher_feed_guid": "p",
        "music_feed_guid": "f", "music_names_publisher": true, "publisher_lists_music": false,
        "publisher_link_resolution": "guid", "reciprocal_declared": false,
        "two_way_validated": false, "role_source": "none"
    }));
    assert_eq!(publisher.remote_explicit, None);
    let search: SearchResponseItem = read(json!({
        "entity_type": "feed", "entity_id": "f", "rank": 1, "quality_score": 1
    }));
    assert_eq!(search.explicit, None);
    let track: TrackResponse = read(json!({
        "track_guid": "t", "feed_guid": "f", "title": "Track", "feed_title": "Feed",
        "created_at": 0, "updated_at": 0, "explicit": false
    }));
    assert_eq!(track.declared_explicit, None);
    let summary: TrackSummary = read(json!({"track_guid": "t", "title": "Track"}));
    assert_eq!(summary.explicit, None);
}

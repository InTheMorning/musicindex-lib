//! Runs the list filter cases of musicindex ADR 0128.

use musicindex_api::{
    ArtistNamesEvent, ArtistNamesList, FilterState, ListEffect, ListFilter, LiveTabEvent,
    LiveTabList, RecentFeedsEvent, RecentFeedsList, RecentFeedsQuery, SearchList, SearchListEvent,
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
        FilterState::TooManyExclusions { .. } => "too_many_exclusions",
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
    reason = "The shared case runner covers the events of four list types."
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
            saved: SavedFilter::parse(text(case, "text")).expect("filter"),
            fields,
        };
        let (actual, params) =
            list_filter_params(&filter, route(text(case, "route")), case["medium"].as_str());
        assert_eq!(state(&actual), text(case, "state"), "{case}");
        assert_eq!(json!(params), case["params"], "{case}");
        let missing = match actual {
            FilterState::Partial { missing, note } => {
                assert_eq!(
                    note,
                    musicindex_search::saved_filter::not_fully_filtered_note(&missing)
                );
                missing
            }
            _ => Vec::new(),
        };
        assert_eq!(json!(missing), case["missing"], "{case}");
    }
    for case in file["list_cases"].as_array().expect("lists") {
        let mut recent = RecentFeedsList::new("https://node.example");
        let mut names = ArtistNamesList::new("https://node.example");
        let mut live = LiveTabList::new("https://node.example");
        live.update(LiveTabEvent::Segment {
            segment: musicindex_api::LiveSegment::MyStations,
            now_ms: 0,
            unix_secs: 0,
        });
        // The case file holds the music requests only.
        let options = SearchListOptions {
            podcasts: false,
            ..SearchListOptions::default()
        };
        let mut search = SearchList::new("https://node.example", options);
        for step in case["steps"].as_array().expect("steps") {
            let event = &step["event"];
            let filter = || {
                Some(ListFilter {
                    saved: SavedFilter::parse(text(event, "text")).expect("filter"),
                    fields: fields.clone(),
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
                            query: RecentFeedsQuery::default(),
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
                    assert_eq!(
                        recent.view(Language::En).rows.len(),
                        expected_rows,
                        "{step} {:?}",
                        recent.view(Language::En)
                    );
                    (effects, recent.view(Language::En).filter)
                }
                "names" => {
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
                    assert_eq!(names.view(Language::En).rows.len(), expected_rows);
                    (effects, names.view(Language::En).filter)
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
                            FilterState::TooManyExclusions { .. }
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
                    (effects, search.view(Language::En).filter)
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

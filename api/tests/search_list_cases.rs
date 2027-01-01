//! Runs `api/cases/search-list-cases.json` (musicindex ADR 0125 §How This
//! Decision Is Checked). The Swift and Kotlin runners of `ffi/tests` run the
//! same file. A difference is a defect: correct the crate, or change the case
//! with the record that its "owner" names.

#[expect(dead_code, reason = "This runner uses only the menu serializer.")]
#[path = "common/phone_lists.rs"]
mod phone_lists;
use musicindex_api::library::ListSort;
use phone_lists::menu_json;

#[path = "common/row_lines.rs"]
mod row_lines;

use row_lines::row_line_json;
mod common;
use common::{body, effect, state};
use musicindex_language::Language;

use musicindex_api::{
    EntityArtwork, ListFilter, RowTarget, SearchList, SearchListEvent, SearchListOptions,
    SearchListRow, SearchListView, SearchScope, entity_artwork,
};
use musicindex_publisher::row_text::SearchEntity;
use musicindex_search::{
    plan::PlanOptions,
    saved_filter::{FilterFields, SavedFilter},
};
use serde_json::{Map, Value, json};

const SCOPES: [(&str, SearchScope); 5] = [
    ("releases", SearchScope::Releases),
    ("tracks", SearchScope::Tracks),
    ("artists", SearchScope::Artists),
    ("backstage", SearchScope::Backstage),
    ("podcasts", SearchScope::Podcasts),
];

/// The scope that the view leaves out when the list has no podcast request.
const PODCASTS: &str = "podcasts";

#[test]
fn scope_titles() {
    assert_eq!(
        SearchScope::ALL.map(|scope| scope.title(Language::En)),
        ["Releases", "Tracks", "Artists", "Backstage", "Podcasts"]
    );
}

fn flag(value: &Value, key: &str) -> bool {
    value.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn number(value: &Value, key: &str) -> u64 {
    value[key]
        .as_u64()
        .unwrap_or_else(|| panic!("{key} is not a number"))
}

fn scope(name: &str) -> SearchScope {
    SCOPES
        .iter()
        .find(|(key, _)| *key == name)
        .map_or_else(|| panic!("unknown scope {name}"), |(_, scope)| *scope)
}

const SORTS: [(&str, ListSort); 6] = [
    ("relevance", ListSort::Relevance),
    ("a_to_z", ListSort::AToZ),
    ("z_to_a", ListSort::ZToA),
    ("newest", ListSort::Newest),
    ("oldest", ListSort::Oldest),
    ("page_order", ListSort::PageOrder),
];

fn sort_key(sort: ListSort) -> &'static str {
    SORTS
        .iter()
        .find(|(_, value)| *value == sort)
        .map_or_else(|| panic!("unknown sort {sort:?}"), |(name, _)| *name)
}

fn ids(rows: &[SearchListRow]) -> Vec<String> {
    rows.iter().map(|row| row.id.clone()).collect()
}

fn event(value: &Value) -> SearchListEvent {
    match value["type"].as_str().expect("type") {
        "filter" => SearchListEvent::Filter {
            filter: value["text"].as_str().map(|text| ListFilter {
                show_explicit: value["show_explicit"].as_bool().unwrap_or(false),
                saved: SavedFilter::parse(text).expect("filter"),
                fields: FilterFields::from_capabilities(&value["capabilities"]),
            }),
        },
        "open" => SearchListEvent::Open {
            text: value["text"].as_str().expect("text").to_owned(),
        },
        "load_more" => SearchListEvent::LoadMore {
            scope: scope(value["scope"].as_str().expect("scope")),
        },
        "response" => SearchListEvent::Response {
            request: number(value, "request"),
            status: u16::try_from(number(value, "status")).expect("status"),
            retry_after: value["retry_after"].as_str().map(str::to_owned),
            body: body(value),
            now_ms: number(value, "now_ms"),
        },
        "network_failed" => SearchListEvent::NetworkFailed {
            request: number(value, "request"),
        },
        "clock" => SearchListEvent::Clock {
            now_ms: number(value, "now_ms"),
        },
        "closed" => SearchListEvent::Closed,
        "app_paused" => SearchListEvent::AppPaused,
        "app_resumed" => SearchListEvent::AppResumed {
            now_ms: number(value, "now_ms"),
        },
        "sort" => {
            let name = value["sort"].as_str().expect("sort");
            SearchListEvent::Sort {
                sort: SORTS
                    .iter()
                    .find(|(key, _)| *key == name)
                    .map_or_else(|| panic!("unknown sort {name}"), |(_, sort)| *sort),
            }
        }
        other => panic!("unknown event {other}"),
    }
}

fn row(row: &SearchListRow) -> Value {
    let target = match &row.target {
        RowTarget::Release { feed_guid, title } => {
            json!({ "kind": "release", "feed_guid": feed_guid, "title": title })
        }
        RowTarget::Playlist { feed_guid, title } => {
            json!({ "kind": "playlist", "feed_guid": feed_guid, "title": title })
        }
        RowTarget::Curator { feed_guid, name } => {
            json!({ "kind": "curator", "feed_guid": feed_guid, "name": name })
        }
        RowTarget::ArtistPublisher { feed_guid, name } => {
            json!({ "kind": "artist_publisher", "feed_guid": feed_guid, "name": name })
        }
        RowTarget::ArtistName { artist_key, name } => {
            json!({ "kind": "artist_name", "artist_key": artist_key, "name": name })
        }
        RowTarget::Show { feed_guid, title } => {
            json!({ "kind": "show", "feed_guid": feed_guid, "title": title })
        }
        RowTarget::Episode {
            feed_guid,
            track_guid,
            title,
        } => {
            json!({ "kind": "episode", "feed_guid": feed_guid, "track_guid": track_guid, "title": title })
        }
        RowTarget::Search { .. } | RowTarget::Track { .. } => panic!("unexpected target"),
    };
    let entity = match row.entity {
        SearchEntity::Feed => "feed",
        SearchEntity::Track => "track",
        SearchEntity::Publisher => "publisher",
    };
    json!({
        "entity": entity,
        "entity_id": row.entity_id,
        "feed_guid": row.feed_guid,
        "title": row.title,
        "dot": row.dot.token(),
        "link_state": row.link_state.map(state_key),
        "image_url": row.image_url,
        "cover_image_urls": row.cover_image_urls,
        "target": target,
    })
}

/// The view in the form of the case file, with each default.
fn actual_view(view: &SearchListView) -> Value {
    let mut scopes = Map::new();
    for (key, value) in SCOPES {
        let Some(scope) = view.scopes.iter().find(|scope| scope.scope == value) else {
            assert_eq!(key, PODCASTS, "each music scope is in the view");
            continue;
        };
        let note = scope
            .note
            .as_ref()
            .map(|note| json!({ "title": note.title, "text": note.text }));
        scopes.insert(
            key.to_owned(),
            json!({
                "rows": scope.rows.iter().map(|row| row.id.clone()).collect::<Vec<_>>(),
                "state": state(&scope.state),
                "has_more": scope.has_more,
                "can_load_more": scope.can_load_more,
                "note": note,
            }),
        );
    }
    let all_note = view
        .all
        .note
        .as_ref()
        .map(|note| json!({ "title": note.title, "text": note.text }));
    json!({
        "scopes": scopes,
        "publishers": ids(&view.publishers),
        "all": {
            "releases": ids(&view.all.releases),
            "tracks": ids(&view.all.tracks),
            "publishers": ids(&view.all.publishers),
            "podcasts": view.all.podcasts.as_deref().map(ids),
            "note": all_note,
        },
        "sort": sort_key(view.sort),
    })
}

/// The expected view of a step, with each default. `podcasts` is the option of
/// the case: the scope Podcasts shows unless the step gives it as null.
fn expected_view(step: &Value, podcasts: bool) -> Value {
    let mut scopes = Map::new();
    let shows_podcasts = podcasts && !step["view"].get(PODCASTS).is_some_and(Value::is_null);
    for (key, _) in SCOPES {
        if key == PODCASTS && !shows_podcasts {
            continue;
        }
        let given = step["view"].get(key).cloned().unwrap_or_else(|| json!({}));
        let mut scope = json!({
            "rows": [], "state": "idle", "has_more": false, "can_load_more": false, "note": null,
        });
        for (name, value) in given.as_object().expect("a scope is an object") {
            assert!(scope.get(name).is_some(), "unknown scope key {name}");
            scope[name] = value.clone();
        }
        scopes.insert(key.to_owned(), scope);
    }
    let publishers = step.get("publishers").cloned().unwrap_or_else(|| json!([]));
    let mut all = json!({
        "releases": [], "tracks": [], "publishers": [],
        "podcasts": if shows_podcasts { json!([]) } else { Value::Null },
        "note": null,
    });
    let given = step.get("all").cloned().unwrap_or_else(|| json!({}));
    for (name, value) in given.as_object().expect("all is an object") {
        assert!(all.get(name).is_some(), "unknown all key {name}");
        all[name] = value.clone();
    }
    let sort = step
        .get("sort")
        .cloned()
        .unwrap_or_else(|| json!("relevance"));
    json!({ "scopes": scopes, "publishers": publishers, "all": all, "sort": sort })
}

fn assert_cover_mosaic(row: &SearchListRow) {
    if row.image_url.is_none()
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

fn expected_search_row(expected: &Value, row: &SearchListRow) -> Value {
    let mut expected_row = expected.clone();
    if expected_row.get("cover_image_urls").is_none() {
        expected_row["cover_image_urls"] = json!([]);
    }
    assert_cover_mosaic(row);
    expected_row
}

fn check_menus(view: &SearchListView, step: &Value, label: &str, index: usize) {
    if let Some(menus) = step.get("menus") {
        let releases = view
            .scopes
            .iter()
            .find(|scope| scope.scope == SearchScope::Releases)
            .unwrap();
        assert_eq!(
            json!(releases.menu.as_ref().map(menu_json)),
            menus["releases"],
            "{label} step {index}: Releases menu"
        );
        assert_eq!(
            json!(view.all.menu.as_ref().map(menu_json)),
            menus["all"],
            "{label} step {index}: All menu"
        );
    }
}

#[test]
fn search_list_cases() {
    let document = common::document("search-list");
    let base_url = document["base_url"].as_str().expect("base_url");
    let cases = document["cases"].as_array().expect("cases");
    assert!(!cases.is_empty(), "the case list is empty");
    let mut differences = Vec::new();
    for case in cases {
        for key in ["name", "owner", "source"] {
            assert!(!case[key].as_str().unwrap_or_default().is_empty(), "{key}");
        }
        let label = format!("{}: {}", case["owner"], case["name"]);
        let given = case.get("options").cloned().unwrap_or_else(|| json!({}));
        let options = SearchListOptions {
            plan: PlanOptions {
                send_exclusions_only: flag(&given, "send_exclusions_only"),
                search_medium: flag(&given, "search_medium"),
                search_role_filter: flag(&given, "search_role_filter"),
            },
            playlist_links: flag(&given, "playlist_links"),
            search_agreed_role_other_than: flag(&given, "search_agreed_role_other_than"),
            // A case with no option podcasts uses the default of the crate.
            podcasts: given
                .get("podcasts")
                .and_then(Value::as_bool)
                .unwrap_or(SearchListOptions::default().podcasts),
        };
        let expected_rows = case.get("expected_rows").and_then(Value::as_object);
        let mut rows_seen = Vec::new();
        let case_base = case
            .get("base_url")
            .map_or(base_url, |value| value.as_str().expect("base_url"));
        let language = Language::from_tag(case["language"].as_str().unwrap_or("en"));
        let mut list = SearchList::new(case_base, options);
        for (index, step) in case["steps"].as_array().expect("steps").iter().enumerate() {
            let effects: Vec<Value> = list
                .update(event(&step["event"]))
                .iter()
                .map(effect)
                .collect();
            if Value::Array(effects.clone()) != step["effects"] {
                differences.push(format!(
                    "{label} step {index}: effects {} != {}",
                    Value::Array(effects),
                    step["effects"]
                ));
            }
            let view = list.view(language);
            check_menus(&view, step, &label, index);
            for check in step["needs"].as_array().into_iter().flatten() {
                let row = check["row"].as_str();
                assert_eq!(check["edge"], "end");
                let actual = list.needs_more(
                    scope(check["scope"].as_str().expect("scope")),
                    row,
                    u32::try_from(check["rows"].as_u64().expect("rows")).expect("rows"),
                );
                assert_eq!(
                    actual,
                    check["expected"].as_bool().expect("expected"),
                    "{} step {index} needs {check}",
                    case["name"]
                );
            }

            let actual = actual_view(&view);
            let expected = expected_view(step, options.podcasts);
            if actual != expected {
                differences.push(format!("{label} step {index}: view {actual} != {expected}"));
            }
            let shown = view
                .scopes
                .iter()
                .flat_map(|scope| &scope.rows)
                .chain(&view.publishers)
                .chain(&view.all.releases)
                .chain(&view.all.tracks)
                .chain(&view.all.publishers)
                .chain(view.all.podcasts.iter().flatten());
            for shown_row in shown {
                if let Some(expected_row) = expected_rows.and_then(|rows| rows.get(&shown_row.id)) {
                    rows_seen.push(shown_row.id.clone());
                    let expected_row = expected_search_row(expected_row, shown_row);
                    let mut actual = row(shown_row);
                    if expected_row.get("lines").is_some() {
                        actual["lines"] =
                            Value::Array(shown_row.lines.iter().map(row_line_json).collect());
                    }
                    if actual != expected_row {
                        differences.push(format!(
                            "{label} step {index}: row {} {} != {expected_row}",
                            shown_row.id, actual
                        ));
                    }
                }
            }
        }
        for id in expected_rows.into_iter().flat_map(Map::keys) {
            if !rows_seen.contains(id) {
                differences.push(format!("{label}: the row {id} never shows"));
            }
        }
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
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

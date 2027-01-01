//! Runs the artist browse cases of musicindex ADR 0138 R-ARTIST-3 through the Rust API.

#[path = "common/row_lines.rs"]
mod row_lines;

use row_lines::row_line_json;
mod common;
#[path = "common/phone_lists.rs"]
#[expect(dead_code, reason = "This runner uses only the menu serializer.")]
mod phone_lists;
use common::{body, document, effect, state};
use musicindex_api::library::ListSort;
use musicindex_api::{
    ArtistBrowseEvent, ArtistBrowseList, ArtistBrowseRow, ArtistBrowseView, BrowseTab,
    EntityArtwork, FilterState, ListFilter, RowTarget, entity_artwork,
};
use musicindex_api::{ListLayout, ListSelections};
use musicindex_language::Language;
use musicindex_search::saved_filter::{FilterFields, SavedFilter};
use phone_lists::menu_json;
use serde_json::{Value, json};

const SORTS: [(&str, ListSort); 4] = [
    ("a_to_z", ListSort::AToZ),
    ("z_to_a", ListSort::ZToA),
    ("newest", ListSort::Newest),
    ("oldest", ListSort::Oldest),
];

fn event(value: &Value) -> ArtistBrowseEvent {
    let number = |key: &str| value[key].as_u64().expect("number");
    match value["type"].as_str().expect("type") {
        "filter" => ArtistBrowseEvent::Filter {
            filter: value["text"].as_str().map(|text| ListFilter {
                show_explicit: value["show_explicit"].as_bool().unwrap_or(false),
                saved: SavedFilter::parse(text).expect("filter"),
                fields: FilterFields::from_capabilities(&value["capabilities"]),
            }),
        },
        "open" => ArtistBrowseEvent::Open,
        "lists" => ArtistBrowseEvent::Lists {
            selections: ListSelections::read(
                value["saved_json"].as_str().map(str::as_bytes),
                ListLayout::Rows,
            ),
        },
        "jump" => ArtistBrowseEvent::Jump {
            letter: value["letter"].as_str().expect("letter").to_owned(),
        },
        "load_more" => ArtistBrowseEvent::LoadMore,
        "load_earlier" => ArtistBrowseEvent::LoadEarlier,
        "response" => ArtistBrowseEvent::Response {
            request: number("request"),
            status: u16::try_from(number("status")).expect("status"),
            retry_after: value["retry_after"].as_str().map(str::to_owned),
            body: body(value),
            now_ms: number("now_ms"),
        },
        "network_failed" => ArtistBrowseEvent::NetworkFailed {
            request: number("request"),
        },
        "clock" => ArtistBrowseEvent::Clock {
            now_ms: number("now_ms"),
        },
        "closed" => ArtistBrowseEvent::Closed,
        "app_paused" => ArtistBrowseEvent::AppPaused,
        "app_resumed" => ArtistBrowseEvent::AppResumed {
            now_ms: number("now_ms"),
        },
        other => panic!("unknown event {other}"),
    }
}

fn sort(sort: ListSort) -> &'static str {
    SORTS
        .iter()
        .find(|(_, value)| *value == sort)
        .expect("sort")
        .0
}

fn row(row: &ArtistBrowseRow) -> Value {
    let target = match &row.target {
        RowTarget::Curator { feed_guid, name } => {
            json!({"kind": "curator", "feed_guid": feed_guid, "name": name})
        }
        RowTarget::ArtistPublisher { feed_guid, name } => {
            json!({"kind": "artist_publisher", "feed_guid": feed_guid, "name": name})
        }
        RowTarget::ArtistName { artist_key, name } => {
            json!({"kind": "artist_name", "artist_key": artist_key, "name": name})
        }
        other => panic!("unexpected target {other:?}"),
    };
    json!({
        "id": row.id, "name": row.name, "image_url": row.image_url, "dot": row.dot.token(),
        "cover_image_urls": row.cover_image_urls,
        "link_state": row.link_state.map(state_key), "heading": row.heading, "target": target,
    })
}

fn view(view: &ArtistBrowseView, expected: &Value) -> Value {
    let rows: Vec<_> = view
        .rows
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let mut actual = row(item);
            if expected["rows"][index].get("lines").is_some() {
                actual["lines"] = Value::Array(item.lines.iter().map(row_line_json).collect());
            }
            actual
        })
        .collect();
    let filter = match view.filter {
        FilterState::Off => "off",
        FilterState::Full => "full",
        ref other => panic!("unexpected filter state {other:?}"),
    };
    json!({
        "filter": filter,
        "sort": sort(view.sort),
        "rows": rows,
        "state": state(&view.state),
        "has_more": view.has_more,
        "can_load_more": view.can_load_more,
        "earlier_state": state(&view.earlier_state),
        "has_earlier": view.has_earlier,
        "can_load_earlier": view.can_load_earlier,
        "groups": view.groups.iter().map(|group| json!({
            "id": group.id, "letter": group.letter, "first_row": group.first_row, "rows": group.rows,
        })).collect::<Vec<_>>(),
        "shows_letter_rail": view.shows_letter_rail,
        "jump": view.jump.as_ref().map(|jump| json!({"number": jump.number, "row_id": jump.row_id})),
    })
}

#[test]
fn browse_tabs() {
    assert_eq!(
        BrowseTab::ALL.map(|tab| tab.title(Language::En)),
        ["Releases", "Artists", "Tracks", "Podcasts", "Backstage"]
    );
}

fn assert_cover_mosaic(row: &ArtistBrowseRow) {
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

#[test]
fn cases() {
    let document = document("artist-browse");
    let base = document["base_url"].as_str().expect("base_url");
    for case in document["cases"].as_array().expect("cases") {
        let options = musicindex_api::NodeOptions {
            sort: case["sort"].as_bool().unwrap_or(true),
            artist_newest: case["artist_newest"].as_bool().expect("artist_newest"),
            browse_agreed_role_other_than: case["browse_agreed_role_other_than"]
                .as_bool()
                .unwrap_or_default(),
            ..musicindex_api::NodeOptions::default()
        };
        let mut list = match case["group"].as_str().unwrap_or("artists") {
            "artists" => ArtistBrowseList::new(base, &options),
            "backstage" => ArtistBrowseList::backstage(base, &options),
            group => panic!("unknown browse group {group}"),
        };
        for (index, step) in case["steps"].as_array().expect("steps").iter().enumerate() {
            let label = format!("{}: {} step {index}", case["owner"], case["name"]);
            let effects: Vec<_> = list
                .update(event(&step["event"]))
                .iter()
                .map(effect)
                .collect();
            assert_eq!(json!(effects), step["effects"], "{label} effects");
            let actual = list.view(Language::En);
            let mut expected = step["view"].clone();
            for (row, expected_row) in actual.rows.iter().zip(
                expected
                    .get_mut("rows")
                    .and_then(Value::as_array_mut)
                    .into_iter()
                    .flatten(),
            ) {
                if expected_row.get("cover_image_urls").is_none() {
                    expected_row["cover_image_urls"] = json!([]);
                }
                assert_cover_mosaic(row);
            }
            let mut actual_view = view(&actual, &expected);
            if expected.get("row_ids").is_some() {
                actual_view.as_object_mut().unwrap().remove("rows");
                actual_view["row_ids"] =
                    json!(actual.rows.iter().map(|row| &row.id).collect::<Vec<_>>());
            }
            if expected.get("layout").is_some() {
                actual_view["layout"] = json!(actual.layout);
            }
            if expected.get("menu").is_some() {
                actual_view["menu"] = json!(actual.menu.as_ref().map(menu_json));
            }
            if expected.get("marks").is_some() {
                actual_view["marks"] = json!(
                    actual
                        .rows
                        .iter()
                        .map(|row| row.is_explicit)
                        .collect::<Vec<_>>()
                );
            }
            if expected.get("explicit_unknown").is_some() {
                actual_view["explicit_unknown"] = json!(actual.explicit_unknown);
            }
            assert_eq!(actual_view, expected, "{label} view");
            for check in step["needs"].as_array().into_iter().flatten() {
                let row = check["row"].as_str();
                let actual = match check["edge"].as_str().expect("edge") {
                    "start" => list.needs_earlier(row),
                    "end" => list.needs_more(row),
                    other => panic!("unknown edge {other}"),
                };
                assert_eq!(
                    actual,
                    check["expected"].as_bool().expect("expected"),
                    "{} step {index} needs {check}",
                    case["name"]
                );
            }
        }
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

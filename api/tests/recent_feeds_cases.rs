//! Runs the recent-feeds cases through the Rust API.

#[path = "common/row_lines.rs"]
mod row_lines;

use row_lines::row_line_json;
mod common;
#[path = "common/phone_lists.rs"]
mod phone_lists;
use common::{body, document, effect, state};
use musicindex_api::{
    FilterState, ListFilter, MediumGroup, PublisherLink, RecentFeedItem, RecentFeedsEvent,
    RecentFeedsList, RecentFeedsQuery, RecentFeedsView, ReleaseFilter, ReleaseSectionKind,
    RowTarget, SinglesPage, SpanDay, singles_group_label, singles_span_text,
};
use musicindex_language::Language;
use musicindex_search::saved_filter::{FilterFields, SavedFilter};
use phone_lists::{arrangement_json, menu_json};
use serde_json::{Value, json};
fn event(value: &Value) -> RecentFeedsEvent {
    match value["type"].as_str().expect("type") {
        "node_options" => RecentFeedsEvent::NodeOptions {
            options: musicindex_api::node_options(200, &body(value)),
        },
        "lists" => RecentFeedsEvent::Lists {
            selections: musicindex_api::ListSelections::read(
                value["saved_json"].as_str().map(str::as_bytes),
                if value["browse_layout"] == "Rows" {
                    musicindex_api::ListLayout::Rows
                } else {
                    musicindex_api::ListLayout::Tiles
                },
            ),
        },
        "filter" => RecentFeedsEvent::Filter {
            filter: value["text"].as_str().map(|text| ListFilter {
                show_explicit: value["show_explicit"].as_bool().unwrap_or(false),
                saved: SavedFilter::parse(text).expect("filter"),
                fields: FilterFields::from_capabilities(&value["capabilities"]),
            }),
        },
        "open" => RecentFeedsEvent::Open {
            query: RecentFeedsQuery {
                artist_key: value["query"]["artist_key"].as_str().map(str::to_owned),
                medium: value["query"]["medium"].as_str().map(str::to_owned),
                limit: value["query"]["limit"]
                    .as_u64()
                    .map(|value| u32::try_from(value).expect("limit")),
                releases: value["query"]["releases"]
                    .as_str()
                    .map(|filter| match filter {
                        "all" => ReleaseFilter::All,
                        "albums_and_eps" => ReleaseFilter::AlbumsAndEps,
                        "singles" => ReleaseFilter::Singles,
                        other => panic!("unknown release filter {other}"),
                    }),
                group: match value["query"]["group"].as_str() {
                    None | Some("music") => MediumGroup::Music,
                    Some("podcast") => MediumGroup::Podcast,
                    Some(other) => panic!("unknown group {other}"),
                },
            },
        },
        "load_more" => RecentFeedsEvent::LoadMore,
        "response" => RecentFeedsEvent::Response {
            request: value["request"].as_u64().expect("request"),
            status: u16::try_from(value["status"].as_u64().expect("status")).expect("status"),
            retry_after: value["retry_after"].as_str().map(str::to_owned),
            body: body(value),
            now_ms: value["now_ms"].as_u64().expect("now_ms"),
        },
        "network_failed" => RecentFeedsEvent::NetworkFailed {
            request: value["request"].as_u64().expect("request"),
        },
        "clock" => RecentFeedsEvent::Clock {
            now_ms: value["now_ms"].as_u64().expect("now_ms"),
        },
        "closed" => RecentFeedsEvent::Closed,
        "app_paused" => RecentFeedsEvent::AppPaused,
        "app_resumed" => RecentFeedsEvent::AppResumed {
            now_ms: value["now_ms"].as_u64().expect("now_ms"),
        },
        other => panic!("unknown event {other}"),
    }
}
#[test]
fn cases() {
    let document = document("recent-feeds");
    for case in document["cases"].as_array().expect("cases") {
        let mut list = RecentFeedsList::new(document["base_url"].as_str().expect("base_url"));
        let mut kept_page = None;
        for (index, step) in case["steps"].as_array().expect("steps").iter().enumerate() {
            let effects: Vec<_> = list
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
            let language = Language::from_tag(step["language"].as_str().unwrap_or("en"));
            let view = list.view(language);
            check_singles(step, &list, &view, &mut kept_page, language);
            for check in step["needs"].as_array().into_iter().flatten() {
                let row = check["row"].as_str();
                assert_eq!(check["edge"], "end");
                let actual = list.needs_more(row);
                assert_eq!(
                    actual,
                    check["expected"].as_bool().expect("expected"),
                    "{} step {index} needs {check}",
                    case["name"]
                );
            }

            let actual = recent_view(&view, &step["view"]);
            assert_eq!(actual, step["view"], "{} step {index} view", case["name"]);
        }
    }
}
fn recent_view(view: &RecentFeedsView, expected: &Value) -> Value {
    let rows: Vec<_> = view.rows.iter().enumerate().map(|(index, row)| {
                let mut actual = json!({
                "id": row.id, "feed_guid": row.feed_guid, "title": row.title, "image_url": row.image_url,
                "release_date": row.release_date,
                "confirmed_publisher": row.confirmed_publisher.as_ref().map(link),
                "unconfirmed_publisher": row.unconfirmed_publisher.as_ref().map(link),
                });
                if expected["rows"][index].get("newest_item_at").is_some() {
                    actual["newest_item_at"] = json!(row.newest_item_at);
                }
                if expected["rows"][index].get("lines").is_some() {
                    actual["lines"] = Value::Array(row.lines.iter().map(row_line_json).collect());
                }
                if expected["rows"][index].get("kind").is_some() {
                    actual["kind"] = json!(row.kind.map(|kind| kind.noun().to_ascii_lowercase()));
                }
                actual
            }).collect();
    let mut actual = json!({"state": state(&view.state), "has_more": view.has_more, "can_load_more": view.can_load_more});
    if expected.get("row_ids").is_some() {
        actual["row_ids"] = json!(view.rows.iter().map(|row| &row.id).collect::<Vec<_>>());
    } else {
        actual["rows"] = json!(rows);
    }
    if expected.get("layout").is_some() {
        actual["layout"] = json!(view.layout);
    }
    if expected.get("menu").is_some() {
        actual["menu"] = json!(view.menu.as_ref().map(menu_json));
    }
    if expected.get("items").is_some() {
        actual["items"] = json!(view.items.iter().map(item).collect::<Vec<_>>());
    }
    if expected.get("release_filters").is_some() {
        actual["release_filters"] =
            json!(view.release_filters.iter().map(|option| {
                    let filter = match option.filter {
                        ReleaseFilter::All => "all",
                        ReleaseFilter::AlbumsAndEps => "albums_and_eps",
                        ReleaseFilter::Singles => "singles",
                    };
                    json!({"filter": filter, "label": option.label, "selected": option.selected})
                }).collect::<Vec<_>>());
    }
    if expected.get("filter_no_row").is_some() {
        actual["filter_no_row"] = json!(view.filter == FilterState::NoRow);
    }
    if expected.get("section_lists").is_some() {
        actual["section_lists"] = json!(view.sections.iter().map(|section| {
            json!({"order": section.rows, "layout": section.layout, "menu": section.menu.as_ref().map(menu_json)})
        }).collect::<Vec<_>>());
    }
    if expected.get("sections").is_some() {
        actual["sections"] = json!(view.sections.iter().map(|section| {
                    let kind = match section.kind {
                        ReleaseSectionKind::AlbumsAndEps => "albums_and_eps",
                        ReleaseSectionKind::Singles => "singles",
                    };
                    json!({"kind": kind, "title": section.title, "count": section.count, "rows": section.rows})
                }).collect::<Vec<_>>());
    }
    // A view with no note leaves out the key.
    if let Some(note) = &view.note {
        actual["note"] = json!(note);
    }
    if expected.get("explicit_unknown").is_some() {
        actual["explicit_unknown"] = json!(view.explicit_unknown);
    }
    if expected.get("marks").is_some() {
        actual["marks"] = json!(
            view.rows
                .iter()
                .map(|row| row.is_explicit)
                .collect::<Vec<_>>()
        );
    }
    actual
}

fn item(item: &RecentFeedItem) -> Value {
    match item {
        RecentFeedItem::Release { row } => json!({"row": row}),
        RecentFeedItem::Singles { group } => json!({
            "id": group.id, "artist": group.artist, "rows": group.rows,
            "newest_date": group.newest_date, "oldest_date": group.oldest_date,
            "open": group.open, "count_text": group.count_text,
            "cover_image_urls": group.cover_image_urls, "target": target(&group.target),
        }),
    }
}

fn target(target: &RowTarget) -> Value {
    match target {
        RowTarget::ArtistPublisher { feed_guid, name } => {
            json!({"feed_guid": feed_guid, "name": name})
        }
        RowTarget::ArtistName { artist_key, name } => {
            json!({"artist_key": artist_key, "name": name})
        }
        RowTarget::Search { query } => json!({"query": query}),
        _ => panic!("expected an artist or search target"),
    }
}

fn page(page: &SinglesPage) -> Value {
    json!({
        "artist": page.artist, "newest_date": page.newest_date, "oldest_date": page.oldest_date,
        "rows": page.rows.iter().map(|row| &row.id).collect::<Vec<_>>(),
        "play_label": page.play_label, "all_label": page.all_label, "all_target": target(&page.all_target),
    })
}

fn check_singles(
    step: &Value,
    list: &RecentFeedsList,
    view: &RecentFeedsView,
    kept_page: &mut Option<SinglesPage>,
    language: Language,
) {
    for check in step["pages"].as_array().into_iter().flatten() {
        let actual = list.singles_page(
            check["id"].as_str().expect("group ID"),
            check["count"]
                .as_u64()
                .map(|count| u32::try_from(count).expect("count")),
            language,
        );
        assert_eq!(json!(actual.as_ref().map(page)), check["expected"]);
        if let Some(expected) = check.get("arrangement") {
            let selections = musicindex_api::ListSelections::read(
                check["saved_json"].as_str().map(str::as_bytes),
                musicindex_api::ListLayout::Rows,
            );
            let arrangement =
                musicindex_api::singles_page_list(actual.as_ref().unwrap(), &selections, language);
            assert_eq!(arrangement_json(&arrangement), *expected);
        }
        if check["keep"] == true {
            *kept_page = actual;
        }
    }
    if let Some(expected) = step.get("kept_page") {
        assert_eq!(&page(kept_page.as_ref().expect("kept page")), expected);
    }
    for check in step["group_labels"].as_array().into_iter().flatten() {
        let group = view
            .items
            .iter()
            .find_map(|item| match item {
                RecentFeedItem::Singles { group } if check["id"] == group.id => Some(group),
                _ => None,
            })
            .expect("group");
        assert_eq!(
            singles_group_label(group, check["dates"].as_str().expect("dates"), language),
            check["expected"]
        );
    }
}

fn span_day(value: &Value) -> SpanDay {
    SpanDay {
        year: i32::try_from(value["year"].as_i64().expect("year")).expect("year"),
        month: u32::try_from(value["month"].as_u64().expect("month")).expect("month"),
        day: u32::try_from(value["day"].as_u64().expect("day")).expect("day"),
        month_day_text: value["month_day_text"]
            .as_str()
            .expect("month and day")
            .to_owned(),
        date_text: value["date_text"].as_str().expect("date").to_owned(),
    }
}

#[test]
fn spans() {
    let document = document("recent-feeds");
    for case in document["span_cases"].as_array().expect("span cases") {
        let oldest = span_day(&case["oldest"]);
        let newest = span_day(&case["newest"]);
        let language = Language::from_tag(case["language"].as_str().expect("language"));
        assert_eq!(
            singles_span_text(&oldest, &newest, language),
            case["expected"],
            "{}",
            case["name"]
        );
    }
}

fn link(link: &PublisherLink) -> Value {
    json!({"feed_guid": link.feed_guid, "title": link.title, "role": link.role, "role_agreement": link.role_agreement, "is_explicit": link.is_explicit})
}

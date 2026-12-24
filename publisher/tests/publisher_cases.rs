//! Runs the case file `cases/publisher-cases.json` against the crate (musicindex
//! ADR 0117 R-CORE-5).
//!
//! Each binding runs the same file. A difference is a defect. Correct the crate,
//! or change the case with the record that the case names in `owner`.

use musicindex_language::Language;
use std::fs;
use std::path::Path;

use musicindex_publisher::curators::{CuratorOrder, CuratorRouteRow, PlaylistLink, curator_rows};
use musicindex_publisher::kind::{
    ArtistGroup, ArtistRowKind, Kind, PublisherRow, artist_group, is_backstage, publisher_kind,
    publisher_scope_roles,
};
use musicindex_publisher::names::{CreditMatch, credit_match, publisher_names};
use musicindex_publisher::roles::{KnownRole, agreed_values_label, rel_roles};
use serde_json::Value;

fn case_file() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("cases/publisher-cases.json");
    let text = fs::read_to_string(path).expect("the case file reads");
    serde_json::from_str(&text).expect("the case file is JSON")
}

fn section<'a>(file: &'a Value, name: &str) -> &'a Vec<Value> {
    file[name].as_array().expect("each section is a list")
}

fn text(value: &Value) -> Option<String> {
    value.as_str().map(str::to_owned)
}

fn texts(value: &Value) -> Option<Vec<String>> {
    value.as_array().map(|list| {
        list.iter()
            .map(|item| item.as_str().expect("a list item is a text").to_owned())
            .collect()
    })
}

fn role_words(roles: &[KnownRole]) -> Vec<String> {
    roles.iter().map(|role| role.word().to_owned()).collect()
}

fn owner(case: &Value) -> String {
    let owner = case["owner"].as_str().unwrap_or_default();
    assert!(
        !owner.is_empty(),
        "musicindex ADR 0117 R-CORE-5: the case {:?} names no owner. Add the record that owns its rule.",
        case["name"]
    );
    owner.to_owned()
}

#[test]
fn names_give_the_credit_match_of_each_case() {
    let file = case_file();
    for case in section(&file, "names") {
        let owner = owner(case);
        let names = publisher_names(
            case["title"].as_str().expect("a name case has a title"),
            case["release_artist"].as_str(),
            case["release_artist_source"].as_str(),
        );
        let actual = credit_match(case["credit"].as_str().expect("a credit"), &names).map(
            |found| match found {
                CreditMatch::Same => "same",
                CreditMatch::With => "with",
            },
        );
        assert_eq!(
            actual,
            case["expected"].as_str(),
            "{owner}: {}",
            case["name"]
        );
    }
}

fn row_of(value: &Value) -> PublisherRow {
    PublisherRow {
        title: text(&value["title"]).unwrap_or_default(),
        release_artist: text(&value["release_artist"]),
        release_artist_source: text(&value["release_artist_source"]),
        two_way_link_count: value["two_way_link_count"].as_i64(),
        two_way_playlist_link_count: value["two_way_playlist_link_count"].as_i64(),
        one_way_link_count: value["one_way_link_count"].as_i64(),
        agreed_roles: texts(&value["agreed_roles"]),
        confirmed_release_artists: texts(&value["confirmed_release_artists"]),
        first_named_count: value["first_named_count"].as_i64(),
    }
}

#[test]
fn kinds_give_the_kind_the_artist_group_and_the_backstage_result() {
    let file = case_file();
    for case in section(&file, "kinds") {
        let owner = owner(case);
        let name = &case["name"];
        let row = row_of(&case["row"]);
        let playlist_links = case["playlist_links"].as_bool().expect("playlist_links");
        let row_kind = match case["row_kind"].as_str() {
            Some("name") => ArtistRowKind::Name,
            Some("publisher") => ArtistRowKind::Publisher,
            _ => ArtistRowKind::Other,
        };
        let expected = &case["expected"];
        let group = artist_group(row_kind, &row, playlist_links).map(|group| match group {
            ArtistGroup::Stated => "stated",
            ArtistGroup::Inferred => "inferred",
            ArtistGroup::Names => "names",
        });
        assert_eq!(group, expected["group"].as_str(), "{owner}: {name}");
        if row_kind != ArtistRowKind::Publisher {
            continue;
        }
        assert_eq!(
            Some(is_backstage(&row)),
            expected["backstage"].as_bool(),
            "{owner}: {name}"
        );
        let kind = publisher_kind(&row, playlist_links);
        let word = kind.as_ref().map(|kind| match kind.kind {
            Kind::Artist => "artist",
            Kind::Label => "label",
            Kind::Feed => "feed",
            Kind::Unverified => "unverified",
        });
        assert_eq!(word, expected["kind"].as_str(), "{owner}: {name}");
        let roles = kind
            .as_ref()
            .map(|kind| role_words(&kind.roles))
            .unwrap_or_default();
        assert_eq!(Some(roles), texts(&expected["roles"]), "{owner}: {name}");
        let other_roles = kind
            .as_ref()
            .map(|kind| kind.other_roles.as_slice())
            .unwrap_or_default();
        assert_eq!(
            other_roles,
            texts(&expected["other_roles"]).unwrap_or_default(),
            "{owner}: {name}"
        );
        let inferred = kind.as_ref().is_some_and(|kind| kind.inferred);
        assert_eq!(
            Some(inferred),
            expected["inferred"].as_bool(),
            "{owner}: {name}"
        );
    }
}

#[test]
fn studio_role_has_no_artist_scope() {
    let file = case_file();
    let case = section(&file, "kinds")
        .iter()
        .find(|case| case["name"] == "a studio role stops the name match")
        .expect("studio case");
    let row = row_of(&case["row"]);
    assert!(!publisher_scope_roles(&row, true).contains(&KnownRole::Artist));
}

#[test]
fn curators_give_the_rows_of_each_case() {
    let file = case_file();
    for case in section(&file, "curators") {
        let owner = owner(case);
        let route: Vec<CuratorRouteRow> = case["route"]
            .as_array()
            .expect("route is a list")
            .iter()
            .map(|row| CuratorRouteRow {
                feed_guid: text(&row["feed_guid"]).unwrap_or_default(),
                title: text(&row["title"]).unwrap_or_default(),
                agreed_roles: texts(&row["agreed_roles"]),
                two_way_playlist_link_count: row["two_way_playlist_link_count"].as_i64(),
                newest_playlist_at: row["newest_playlist_at"].as_i64(),
            })
            .collect();
        let links: Vec<PlaylistLink> = case["links"]
            .as_array()
            .expect("links is a list")
            .iter()
            .map(|link| PlaylistLink {
                feed_guid: text(&link["feed_guid"]).unwrap_or_default(),
                role: text(&link["role"]),
                role_agreement: text(&link["role_agreement"]),
            })
            .collect();
        let order = match case["order"].as_str() {
            Some("newest") => CuratorOrder::Newest,
            Some("title") => CuratorOrder::Title,
            other => panic!("{owner}: the order {other:?} is not newest or title"),
        };
        let reversed = case["reversed"].as_bool().expect("reversed");
        let actual: Vec<Value> = curator_rows(&route, &links, order, reversed, Language::En)
            .into_iter()
            .map(|row| {
                serde_json::json!({
                    "feed_guid": row.feed_guid,
                    "label": row.label.text,
                    "role": row.label.role.map(KnownRole::word),
                    "dot": row.label.dot.token(),
                    "count_text": row.count_text,
                    "roles": role_words(&row.roles),
                })
            })
            .collect();
        assert_eq!(
            &Value::from(actual),
            &case["expected"],
            "{owner}: {}",
            case["name"]
        );
    }
}

#[test]
fn rel_roles_give_the_roles_of_each_case() {
    let file = case_file();
    for case in section(&file, "rel_roles") {
        let owner = owner(case);
        let rel = case["rel"].as_str().expect("A case has a raw role value.");
        assert_eq!(
            Some(rel_roles(rel)),
            texts(&case["expected"]),
            "{owner}: {}",
            case["name"]
        );
    }
}

#[test]
fn role_labels_give_the_text_and_the_dot_of_each_case() {
    let file = case_file();
    for case in section(&file, "role_labels") {
        let owner = owner(case);
        let words = texts(&case["roles"]).expect("roles is a list");
        let label = agreed_values_label(&words, Language::En);
        assert_eq!(
            Some(label.text),
            text(&case["text"]),
            "{owner}: {}",
            case["name"]
        );
        assert_eq!(
            label.role.map(KnownRole::word),
            case["role"].as_str(),
            "{owner}: {}",
            case["name"]
        );
        assert_eq!(
            Some(label.dot.token()),
            case["dot"].as_str(),
            "{owner}: {}",
            case["name"]
        );
    }
}

#[test]
fn release_artists_give_the_artist_row_of_each_case() {
    use musicindex_publisher::release_artist::{
        ReleaseArtist, ReleasePublisherRow, release_artist,
    };
    let file = case_file();
    for case in section(&file, "release_artists") {
        let owner = owner(case);
        let rows: Vec<ReleasePublisherRow> = case["rows"]
            .as_array()
            .expect("rows is a list")
            .iter()
            .map(release_row)
            .collect();
        let actual = match release_artist(
            case["release_artist"].as_str(),
            case["release_artist_source"].as_str(),
            &rows,
        ) {
            ReleaseArtist::Publishers(guids) => serde_json::json!({ "publishers": guids }),
            ReleaseArtist::Name { key, text } => {
                serde_json::json!({ "name": { "key": key, "text": text } })
            }
            ReleaseArtist::NoArtist => serde_json::json!({ "no_artist": true }),
        };
        assert_eq!(&actual, &case["expected"], "{owner}: {}", case["name"]);
    }
}

fn credit_json(line: &musicindex_publisher::row_text::CreditLine) -> Value {
    serde_json::json!({ "text": line.text, "fallback": line.fallback })
}

#[test]
fn track_credit_lines_give_the_line_of_each_case() {
    use musicindex_publisher::row_text::track_credit_line;
    let file = case_file();
    for case in section(&file, "track_credit_lines") {
        let owner = owner(case);
        let line = track_credit_line(
            case["medium"].as_str(),
            case["track_artist"].as_str(),
            Language::En,
        );
        assert_eq!(
            &line.as_ref().map_or(Value::Null, credit_json),
            &case["expected"],
            "{owner}: {}",
            case["name"]
        );
    }
}

#[test]
fn release_credit_lines_give_the_line_of_each_case() {
    use musicindex_publisher::row_text::release_credit_line;
    let file = case_file();
    for case in section(&file, "release_credit_lines") {
        let owner = owner(case);
        let line = release_credit_line(
            case["medium"].as_str(),
            case["release_artist"].as_str(),
            case["release_artist_source"].as_str(),
            Language::En,
        );
        assert_eq!(
            &line.as_ref().map_or(Value::Null, credit_json),
            &case["expected"],
            "{owner}: {}",
            case["name"]
        );
    }
}

#[test]
fn search_row_type_words_give_the_word_and_the_dot_of_each_case() {
    use musicindex_publisher::row_text::{SearchEntity, SearchRow, search_row_type_word};
    let file = case_file();
    for case in section(&file, "search_row_type_words") {
        let owner = owner(case);
        let entity = match case["entity"].as_str() {
            Some("feed") => SearchEntity::Feed,
            Some("track") => SearchEntity::Track,
            Some("publisher") => SearchEntity::Publisher,
            other => panic!("{owner}: the entity {other:?} is not feed, track or publisher"),
        };
        let row = SearchRow {
            entity,
            medium: text(&case["medium"]),
            release_kind: text(&case["release_kind"]),
            episode_count: case["episode_count"].as_i64(),
            publisher: row_of(&case["row"]),
        };
        let playlist_links = case["playlist_links"].as_bool().expect("playlist_links");
        let found = search_row_type_word(&row, playlist_links, Language::En);
        let actual = serde_json::json!({
            "word": found.word,
            "dot": found.dot.token(),
            "hollow": found.hollow,
            "state": found.state.map(state_text),
        });
        assert_eq!(&actual, &case["expected"], "{owner}: {}", case["name"]);
    }
}

#[test]
fn release_type_words_give_the_word_of_each_case() {
    use musicindex_publisher::row_text::release_type_word;
    let file = case_file();
    for case in section(&file, "release_type_words") {
        let owner = owner(case);
        let word = release_type_word(
            case["medium"].as_str(),
            case["release_kind"].as_str(),
            case["track_count"].as_i64(),
            Language::En,
        );
        assert_eq!(
            &serde_json::json!(word),
            &case["expected"],
            "{owner}: {}",
            case["name"]
        );
    }
}

#[test]
fn item_type_words_give_the_word_of_each_case() {
    use musicindex_publisher::row_text::item_type_word;
    let file = case_file();
    for case in section(&file, "item_type_words") {
        let owner = owner(case);
        let word = item_type_word(case["medium"].as_str(), Language::En);
        assert_eq!(
            &serde_json::json!(word),
            &case["expected"],
            "{owner}: {}",
            case["name"]
        );
    }
}

fn release_row(row: &Value) -> musicindex_publisher::release_artist::ReleasePublisherRow {
    musicindex_publisher::release_artist::ReleasePublisherRow {
        feed_guid: text(&row["feed_guid"]).unwrap_or_default(),
        remote_feed_title: text(&row["remote_feed_title"]),
        remote_release_artist: text(&row["remote_release_artist"]),
        remote_release_artist_source: text(&row["remote_release_artist_source"]),
        two_way_validated: row["two_way_validated"]
            .as_bool()
            .expect("two_way_validated"),
        role_agreement: text(&row["role_agreement"]),
        publisher_rel: text(&row["publisher_rel"]),
        music_rel: text(&row["music_rel"]),
    }
}

#[test]
fn link_states_give_the_state_the_words_and_the_tap_of_each_case() {
    use musicindex_publisher::link_state::{LinkMarker, LinkTap, link_state, link_tap};
    let file = case_file();
    for case in section(&file, "link_states") {
        let owner = owner(case);
        let row = (!case["link"].is_null()).then(|| release_row(&case["link"]));
        let name = case["link_name"].as_str().expect("link_name");
        let tap = match link_tap(row.as_ref(), name) {
            LinkTap::EntityPage { feed_guid } => serde_json::json!({ "entity_page": feed_guid }),
            LinkTap::Search { name } => serde_json::json!({ "search": name }),
        };
        let actual = match link_state(row.as_ref()) {
            None => serde_json::json!({ "state": null, "tap": tap }),
            Some(state) => serde_json::json!({
                "state": state_text(state),
                "label": state.label(Language::En),
                "help_text": state.help_text(Language::En),
                "marker": match state.marker() {
                    LinkMarker::Filled => "filled",
                    LinkMarker::Hollow => "hollow",
                    LinkMarker::HollowWithClaim => "hollow_with_claim",
                    LinkMarker::None => "none",
                },
                "row_text": state.row_text(case["role_word"].as_str().expect("role_word"), Language::En),
                "on_entity_page": state.on_entity_page(),
                "tap": tap,
            }),
        };
        assert_eq!(&actual, &case["expected"], "{owner}: {}", case["name"]);
    }
}

#[test]
fn entity_page_works_give_the_listed_works_and_the_claims_of_each_case() {
    use musicindex_publisher::link_state::entity_page_works;
    let file = case_file();
    for case in section(&file, "entity_page_works") {
        let owner = owner(case);
        let rows: Vec<_> = case["rows"]
            .as_array()
            .expect("rows is a list")
            .iter()
            .map(release_row)
            .collect();
        let works = entity_page_works(&rows);
        let actual = serde_json::json!({ "listed": works.listed, "claims": works.claims });
        assert_eq!(&actual, &case["expected"], "{owner}: {}", case["name"]);
    }
}

fn state_text(state: musicindex_publisher::link_state::LinkState) -> &'static str {
    use musicindex_publisher::link_state::LinkState;
    match state {
        LinkState::Confirmed => "confirmed",
        LinkState::RoleFromRelease => "role_from_release",
        LinkState::Claim => "claim",
        LinkState::Name => "name",
    }
}

#[path = "common/row_lines.rs"]
mod row_line_json;

use musicindex_api::library::{LibraryEvent, LibraryModel, NewRowKind};
use musicindex_api::{
    ArtistBrowseEvent, ArtistBrowseList, FeedPage, FeedPageEvent, FeedPageKind, ListEffect,
    LiveTabEvent, LiveTabList, MediumGroup, RecentFeedItem, RecentFeedsEvent, RecentFeedsList,
    RecentFeedsQuery, RecentTracksEvent, RecentTracksList, ReleaseFilter, SearchList,
    SearchListEvent, SearchListOptions, SearchScope, node_options,
};
use musicindex_api::{
    RowItem, RowItemKind, RowLine, RowLineDot, RowList, RowListening, RowListeningLook, RowLive,
    row_lines, row_listening_look,
};
use musicindex_language::Language;
use musicindex_publisher::{link_state::LinkState, roles::KnownRole, row_text::RowDot};
use row_line_json::row_line_json;
use serde_json::{Value, json};

fn row_list(value: &Value) -> RowList {
    let Some(name) = value.as_str() else {
        assert_eq!(value["kind"], "browse_releases");
        return RowList::BrowseReleases {
            singles_only: value["singles_only"].as_bool().unwrap(),
        };
    };
    match name {
        "library_artists" => RowList::LibraryArtists,
        "library_releases" => RowList::LibraryReleases,
        "library_tracks" => RowList::LibraryTracks,
        "library_shows" => RowList::LibraryShows,
        "library_episodes" => RowList::LibraryEpisodes,
        "personal_playlists" => RowList::PersonalPlaylists,
        "library_curators" => RowList::LibraryCurators,
        "library_public_playlists" => RowList::LibraryPublicPlaylists,
        "entity_page_releases" => RowList::EntityPageReleases,
        "curator_page_playlists" => RowList::CuratorPagePlaylists,
        "release_page" => RowList::ReleasePage,
        "show_page" => RowList::ShowPage,
        "playlist_page" => RowList::PlaylistPage,
        "singles_page" => RowList::SinglesPage,
        "search_library" => RowList::SearchLibrary,
        "search_releases" => RowList::SearchReleases,
        "search_tracks" => RowList::SearchTracks,
        "search_artists" => RowList::SearchArtists,
        "search_backstage" => RowList::SearchBackstage,
        "search_podcasts" => RowList::SearchPodcasts,
        "browse_singles_groups" => RowList::BrowseSinglesGroups,
        "browse_tracks" => RowList::BrowseTracks,
        "browse_artists" => RowList::BrowseArtists,
        "browse_backstage" => RowList::BrowseBackstage,
        "browse_podcasts" => RowList::BrowsePodcasts,
        "queue" => RowList::Queue,
        "live_items" => RowList::LiveItems,
        "live_page_row" => RowList::LivePageRow,
        _ => panic!("Unknown row list {name}."),
    }
}

fn row_item(value: &Value) -> RowItem {
    let kind = match value["kind"].as_str().unwrap() {
        "release" => RowItemKind::Release,
        "show" => RowItemKind::Show,
        "track" => RowItemKind::Track,
        "episode" => RowItemKind::Episode,
        "playlist" => RowItemKind::Playlist,
        "publisher" => RowItemKind::Publisher,
        "singles_group" => RowItemKind::SinglesGroup,
        "live" => RowItemKind::Live,
        kind => panic!("Unknown row item kind {kind}."),
    };
    let text = |key: &str| value[key].as_str().map(str::to_owned);
    RowItem {
        kind,
        type_word: text("type_word"),
        dot: value.get("dot").map(|dot| RowLineDot {
            color: match dot["color"].as_str().unwrap() {
                "feed" => RowDot::Feed,
                "playlist" => RowDot::Playlist,
                "track" => RowDot::Track,
                "artist" => RowDot::Role(KnownRole::Artist),
                "label" => RowDot::Role(KnownRole::Label),
                "curator" => RowDot::Role(KnownRole::Curator),
                color => panic!("Unknown dot color {color}."),
            },
            hollow: dot["hollow"].as_bool().unwrap(),
        }),
        link_state: value["link_state"].as_str().map(|state| match state {
            "confirmed" => LinkState::Confirmed,
            "role_from_release" => LinkState::RoleFromRelease,
            "claim" => LinkState::Claim,
            "name" => LinkState::Name,
            _ => panic!("Unknown link state {state}."),
        }),
        credit: text("credit"),
        credit_unread: value["credit_unread"].as_bool().unwrap_or_default(),
        feed_title: text("feed_title"),
        item_title: text("item_title"),
        count: value["count"].as_u64(),
        date: value["date"].as_i64(),
        oldest_date: value["oldest_date"].as_i64(),
        duration_secs: value["duration_secs"].as_i64(),
        listening: value
            .get("listening")
            .map_or(RowListening::NotStarted, |state| {
                match state["kind"].as_str().unwrap() {
                    "not_started" => RowListening::NotStarted,
                    "started" => RowListening::Started {
                        position_secs: state["position_secs"].as_i64().unwrap(),
                    },
                    "played" => RowListening::Played,
                    kind => panic!("Unknown listening state {kind}."),
                }
            }),
        live: value
            .get("live")
            .map(|live| match live["kind"].as_str().unwrap() {
                "now" => RowLive::Now,
                "starts" => RowLive::Starts {
                    unix_secs: live["unix_secs"].as_i64().unwrap(),
                },
                kind => panic!("Unknown live state {kind}."),
            }),
    }
}

fn lines_json(lines: &[RowLine]) -> Value {
    Value::Array(lines.iter().map(row_line_json).collect())
}

#[test]
fn row_lines_cases() {
    let document: Value =
        serde_json::from_str(include_str!("../cases/row-lines-cases.json")).unwrap();
    for case in document["cases"].as_array().unwrap() {
        let list = row_list(&case["list"]);
        let item = row_item(&case["item"]);
        let language = Language::from_tag(case["language"].as_str().unwrap());
        assert_eq!(
            lines_json(&row_lines(list, &item, language)),
            case["lines"],
            "{}",
            case["name"]
        );
        if let Some(look) = case.get("look") {
            assert_eq!(
                row_listening_look(&item),
                RowListeningLook {
                    progress: look["progress"].as_f64(),
                    played: look["played"].as_bool().unwrap(),
                },
                "{}",
                case["name"]
            );
        }
    }
}

const BASE: &str = "https://node.example";

fn fixture_case(document: &str, name: &str) -> Value {
    let path = format!("{}/cases/{document}-cases.json", env!("CARGO_MANIFEST_DIR"));
    let document: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    document["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["name"] == name)
        .unwrap()
        .clone()
}

fn fixture(document: &str, name: &str) -> Vec<Value> {
    fixture_case(document, name)["steps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|step| step["event"].clone())
        .collect()
}

fn bytes(value: &Value) -> Vec<u8> {
    serde_json::to_vec(value).unwrap()
}

#[test]
fn search_music_rows_use_the_fallback_for_placeholder_credits() {
    let mut steps = fixture(
        "search-list",
        "one page of each request gives the rows of each scope",
    );
    steps[1]["body"]["data"][0]["release_artist"] = json!("...");
    steps[2]["body"]["data"][0]["track_artist"] = json!("...");
    let mut list = SearchList::new(BASE, SearchListOptions::default());
    list.update(SearchListEvent::Open {
        text: "rain".into(),
    });
    for event in &steps[1..4] {
        list.update(SearchListEvent::Response {
            request: event["request"].as_u64().unwrap(),
            status: 200,
            retry_after: None,
            body: bytes(&event["body"]),
            now_ms: 0,
        });
    }
    let view = list.view(Language::En);
    let scope = |kind| {
        &view
            .scopes
            .iter()
            .find(|scope| scope.scope == kind)
            .unwrap()
            .rows
    };
    assert_eq!(
        lines_json(&scope(SearchScope::Releases)[0].lines),
        json!([
            {"dot":{"color":"feed","hollow":false},"parts":[
                {"type":"type","word":"Album"},{"type":"credit","text":"Unknown artist","fallback":true}
            ]}
        ])
    );
    assert_eq!(
        lines_json(&scope(SearchScope::Tracks)[0].lines),
        json!([
            {"dot":null,"parts":[
                {"type":"credit","text":"Unknown artist","fallback":true},{"type":"duration","secs":185}
            ]}
        ])
    );
    assert_eq!(
        lines_json(&view.publishers[0].lines),
        json!([
            {"dot":{"color":"artist","hollow":false},"parts":[
                {"type":"count","kind":"release","value":3,"text":"3 releases"}
            ]}
        ])
    );
    assert_eq!(
        view.publishers[0].lines,
        scope(SearchScope::Artists)[0].lines
    );
}

#[test]
fn search_podcast_rows_omit_placeholder_credits() {
    let steps = fixture(
        "search-list",
        "The scope Podcasts reads the podcast path and gives the shows and the episodes",
    );
    let mut list = SearchList::new(BASE, SearchListOptions::default());
    list.update(SearchListEvent::Open {
        text: "homegrown".into(),
    });
    let mut body = steps[4]["body"].clone();
    body["data"][0]["release_artist"] = json!("...");
    body["data"][1]["track_artist"] = json!("...");
    body["data"][1]["feed_title"] = json!("...");
    body["data"][1]["duration_secs"] = json!(225);
    list.update(SearchListEvent::Response {
        request: steps[4]["request"].as_u64().unwrap(),
        status: 200,
        retry_after: None,
        body: bytes(&body),
        now_ms: 0,
    });
    let view = list.view(Language::En);
    let rows = &view
        .scopes
        .iter()
        .find(|scope| scope.scope == SearchScope::Podcasts)
        .unwrap()
        .rows;
    let show = rows.iter().find(|row| row.entity_id == "s1").unwrap();
    assert_eq!(
        lines_json(&show.lines),
        json!([{"dot":{"color":"feed","hollow":false},"parts":[{"type":"type","word":"Show"}]}])
    );
    let episode = rows.iter().find(|row| row.entity_id == "e1").unwrap();
    assert_eq!(
        lines_json(&episode.lines),
        json!([
            {"dot":{"color":"track","hollow":false},"parts":[
                {"type":"type","word":"Episode"},{"type":"feed_name","text":"..."}
            ]},
            {"dot":null,"parts":[
                {"type":"date","unix_secs":1_694_656_819,"part":"day"},{"type":"duration","secs":225}
            ]}
        ])
    );
    assert_eq!(episode.listening, RowListeningLook::default());
}

#[test]
fn browse_release_uses_the_fallback_for_a_placeholder_credit() {
    let steps = fixture(
        "recent-feeds",
        "A release row gets the type word of release_type_word",
    );
    let mut list = RecentFeedsList::new(BASE);
    list.update(RecentFeedsEvent::Open {
        query: RecentFeedsQuery::default(),
    });
    let mut body = steps[1]["body"].clone();
    body["data"].as_array_mut().unwrap().truncate(1);
    body["data"][0]["release_artist"] = json!("...");
    list.update(RecentFeedsEvent::Response {
        request: 1,
        status: 200,
        retry_after: None,
        body: bytes(&body),
        now_ms: 0,
    });
    assert_eq!(
        lines_json(&list.view(Language::En).rows[0].lines),
        json!([
            {"dot":{"color":"feed","hollow":false},"parts":[
                {"type":"type","word":"Album"},{"type":"credit","text":"Unknown artist","fallback":true}
            ]}
        ])
    );
}

#[test]
fn singles_group_lines() {
    let steps = fixture(
        "recent-feeds",
        "Three visible singles group by newest item time",
    );
    let mut list = RecentFeedsList::new(BASE);
    list.update(RecentFeedsEvent::Open {
        query: RecentFeedsQuery {
            releases: Some(ReleaseFilter::All),
            ..RecentFeedsQuery::default()
        },
    });
    list.update(RecentFeedsEvent::Response {
        request: 1,
        status: 200,
        retry_after: None,
        body: bytes(&steps[1]["body"]),
        now_ms: 0,
    });
    let language = Language::En;
    let view = list.view(language);
    let RecentFeedItem::Singles { group } = &view.items[0] else {
        panic!("Expected a group of singles.");
    };
    assert_eq!(
        lines_json(&group.lines),
        json!([
            {"dot":null,"parts":[
                {"type":"count","kind":"single","value":3,"text":"3 Singles"},
                {"type":"date_range","oldest":1_727_740_800,"newest":1_728_950_400}
            ]}
        ])
    );
    let page = list.singles_page(&group.id, None, language).unwrap();
    assert!(page.rows.iter().all(|row| row.lines.is_empty()));
}

#[test]
fn browse_track_uses_the_fallback_for_a_placeholder_credit() {
    let document: Value =
        serde_json::from_str(include_str!("../cases/recent-tracks-cases.json")).unwrap();
    let mut list = RecentTracksList::new(BASE);
    list.update(RecentTracksEvent::Open);
    let mut body = document["cases"][0]["steps"][1]["event"]["body"].clone();
    body["data"][0]["track_artist"] = json!("...");
    list.update(RecentTracksEvent::Response {
        request: 1,
        status: 200,
        retry_after: None,
        body: bytes(&body),
        now_ms: 0,
    });
    assert_eq!(
        lines_json(&list.view(Language::En).rows[0].lines),
        json!([
            {"dot":null,"parts":[
                {"type":"credit","text":"Unknown artist","fallback":true},{"type":"duration","secs":101}
            ]}
        ])
    );
}

#[test]
fn artist_browse_row_lines() {
    let steps = fixture(
        "artist-browse",
        "Backstage curator and label rows have their search targets",
    );
    let mut list = ArtistBrowseList::backstage(BASE, &node_options(0, b""));
    list.update(ArtistBrowseEvent::Open);
    let mut body = steps[1]["body"].clone();
    body["data"].as_array_mut().unwrap().remove(0);
    list.update(ArtistBrowseEvent::Response {
        request: 1,
        status: 200,
        retry_after: None,
        body: bytes(&body),
        now_ms: 0,
    });
    assert_eq!(
        lines_json(&list.view(Language::En).rows[0].lines),
        json!([
            {"dot":{"color":"label","hollow":false},"parts":[
                {"type":"type","word":"Label"},{"type":"count","kind":"release","value":1,"text":"1 release"}
            ]}
        ])
    );
}

#[test]
fn library_artist_row_lines() {
    let steps = fixture("library", "stored-kind-and-count-Album");
    let mut model = LibraryModel::new();
    model.update(LibraryEvent::Load {
        library: Some(bytes(&steps[0]["library"])),
        follows: None,
    });
    let view = model.view(Language::En);
    assert_eq!(
        lines_json(&view.lists.artists[0].lines),
        json!([
            {"dot":null,"parts":[{"type":"count","kind":"release","value":1,"text":"1 release"}]}
        ])
    );
}

#[test]
fn library_artist_row_dots() {
    let steps = fixture(
        "library-public",
        "Swift artist facts preserve inferred and stated dots",
    );
    let library = json!({"releases": [steps[1]["release"]], "singleTracks": []});
    let mut model = LibraryModel::with_base_url(BASE);
    model.update(LibraryEvent::NodeOptions {
        options: node_options(200, &bytes(&steps[0]["body"])),
    });
    model.update(LibraryEvent::Load {
        library: Some(bytes(&library)),
        follows: None,
    });
    model.update(LibraryEvent::ReadArtistFacts {
        now_ms: 0,
        unix_secs: 0,
        refresh: false,
    });
    model.update(LibraryEvent::Response {
        request: steps[3]["request"].as_u64().unwrap(),
        status: 200,
        retry_after: None,
        body: bytes(&steps[3]["body"]),
        now_ms: 0,
    });
    let view = model.view(Language::En);
    let rows: Vec<_> = view
        .lists
        .artists
        .iter()
        .map(|row| (row.title.as_str(), lines_json(&row.lines)))
        .collect();
    let count = json!({"type":"count","kind":"release","value":1,"text":"1 release"});
    let state = json!({"type":"state","word":"role from the release"});
    assert_eq!(
        rows,
        [
            (
                "Inferred",
                json!([{"dot":{"color":"artist","hollow":true},"parts":[count, state]}])
            ),
            (
                "Stated",
                json!([{"dot":{"color":"artist","hollow":false},"parts":[count]}])
            ),
        ]
    );
}

#[test]
fn new_release_row_uses_the_fallback_for_a_placeholder_credit() {
    let case = fixture_case(
        "new-items",
        "a release row with no artist shows Unknown artist and leaves after play",
    );
    let mut follows = case["follows"].clone();
    follows["newItems"]["releases"][0]["artist"] = json!("...");
    let mut model = LibraryModel::new();
    model.update(LibraryEvent::Load {
        library: Some(bytes(&case["library"])),
        follows: Some(bytes(&follows)),
    });
    for (language, artist, count) in [
        (Language::En, "Unknown artist", "2 new tracks"),
        (Language::Fr, "Artiste inconnu", "2 nouvelles pistes"),
    ] {
        let view = model.view(language);
        let row = &view.lists.new.sections[0].rows[0];
        assert_eq!(row.kind, NewRowKind::Release);
        assert_eq!(
            lines_json(&row.lines),
            json!([
                {"dot":null,"parts":[
                    {"type":"credit","text":artist,"fallback":true},
                    {"type":"type","word":"Album"},
                    {"type":"count","kind":"track","value":2,"text":count}
                ]}
            ])
        );
    }
}

#[test]
fn new_track_row_does_not_show_the_release_artist() {
    let case = fixture_case(
        "new-items",
        "a release row with no artist shows Unknown artist and leaves after play",
    );
    let mut follows = case["follows"].clone();
    let tracks = follows["newItems"]["tracks"].as_array_mut().unwrap();
    tracks.truncate(1);
    tracks[0]["releaseIsNew"] = json!(false);
    follows["newItems"]["releases"][0]["artist"] = json!("Ava Lark");
    let mut library = case["library"].clone();
    library["releases"][0]["tracks"][0]["artist"] = json!("...");
    let mut model = LibraryModel::new();
    model.update(LibraryEvent::Load {
        library: Some(bytes(&library)),
        follows: Some(bytes(&follows)),
    });
    for (language, artist, sentence) in [
        (Language::En, "Unknown artist", "New track in Low Tide"),
        (
            Language::Fr,
            "Artiste inconnu",
            "Nouvelle piste dans Low Tide",
        ),
    ] {
        let view = model.view(language);
        let row = &view.lists.new.sections[0].rows[0];
        assert_eq!(row.kind, NewRowKind::Track);
        assert_eq!(
            lines_json(&row.lines),
            json!([
                {"dot":null,"parts":[
                    {"type":"credit","text":artist,"fallback":true},
                    {"type":"new_item","text":sentence}
                ]}
            ])
        );
    }
}

#[test]
fn library_follow_row_lines() {
    let steps = fixture(
        "library-public",
        "Swift curator details and followed linked playlists",
    );
    let mut model = LibraryModel::with_base_url(BASE);
    model.update(LibraryEvent::NodeOptions {
        options: node_options(200, &bytes(&steps[0]["body"])),
    });
    model.update(LibraryEvent::Load {
        library: None,
        follows: Some(bytes(&steps[1]["follows"])),
    });
    model.update(LibraryEvent::ReadPublicData {
        now_ms: 0,
        unix_secs: 0,
    });
    for event in &steps[4..6] {
        model.update(LibraryEvent::Response {
            request: event["request"].as_u64().unwrap(),
            status: 200,
            retry_after: None,
            body: bytes(&event["body"]),
            now_ms: 0,
        });
    }
    let view = model.view(Language::En);
    let rows = &view.lists.public_rows;
    let curator = rows.iter().find(|row| row.id == "curator:c").unwrap();
    assert_eq!(
        lines_json(&curator.lines),
        json!([
            {"dot":null,"parts":[
                {"type":"count","kind":"playlist","value":4,"text":"4 playlists"},
                {"type":"date","unix_secs":1_764_720_000,"part":"day"}
            ]}
        ])
    );
    let playlist = rows
        .iter()
        .find(|row| row.id == "playlist:unverified")
        .unwrap();
    assert_eq!(playlist.note.as_deref(), Some("claim"));
    assert_eq!(playlist.lines, []);
}

#[test]
fn feed_page_row_lines() {
    let steps = fixture("feed-page", "playlist-with-no-playable-track");
    let mut page = FeedPage::new(BASE);
    page.update(FeedPageEvent::Open {
        kind: FeedPageKind::PublicPlaylist,
        feed_guid: "f".into(),
        track_guid: None,
        group: MediumGroup::Music,
    });
    for event in &steps[1..3] {
        let request = event["request"].as_u64().unwrap();
        page.update(FeedPageEvent::Response {
            request,
            status: 200,
            retry_after: None,
            body: bytes(&event["body"]),
            now_ms: 0,
            unix_secs: 0,
        });
        if request == 1 {
            assert_eq!(page.view(Language::En).rows[0].lines, []);
        }
    }
    assert_eq!(
        lines_json(&page.view(Language::En).rows[0].lines),
        json!([
            {"dot":null,"parts":[
                {"type":"credit","text":"Unknown artist","fallback":true},{"type":"duration","secs":180}
            ]}
        ])
    );
}

#[test]
fn release_page_uses_the_fallback_for_placeholder_credits() {
    let mut steps = fixture("feed-page", "album-and-funding-links");
    steps[1]["body"]["data"]["release_artist"] = json!("...");
    steps[2]["body"]["data"]["track_artist"] = json!("...");
    steps[2]["body"]["data"]["title"] = json!("...");
    let mut page = FeedPage::new(BASE);
    page.update(FeedPageEvent::Open {
        kind: FeedPageKind::Release,
        feed_guid: "f".into(),
        track_guid: None,
        group: MediumGroup::Music,
    });
    for event in &steps[1..3] {
        page.update(FeedPageEvent::Response {
            request: event["request"].as_u64().unwrap(),
            status: 200,
            retry_after: None,
            body: bytes(&event["body"]),
            now_ms: 0,
            unix_secs: 0,
        });
    }
    let view = page.view(Language::En);
    let subtitle = view.header.unwrap().subtitle.unwrap();
    assert_eq!(subtitle.text, "Unknown artist");
    assert!(subtitle.is_fallback);
    assert_eq!(subtitle.state, None);
    assert_eq!(subtitle.link, None);
    let row = &view.rows[0];
    assert!(!row.pending);
    assert_eq!(row.title, "...");
    assert_eq!(row.artist.as_deref(), Some("Unknown artist"));
    assert_eq!(row.item.as_ref().unwrap().artist, None);
    assert_eq!(
        lines_json(&row.lines),
        json!([{"dot":null,"parts":[{"type":"duration","secs":60}]}])
    );
}

#[test]
fn show_page_episode_row_lines() {
    let steps = fixture("feed-page", "show-page-reads-the-podcast-group");
    let mut page = FeedPage::new(BASE);
    page.update(FeedPageEvent::Open {
        kind: FeedPageKind::Release,
        feed_guid: "s".into(),
        track_guid: None,
        group: MediumGroup::Podcast,
    });
    let mut feed = steps[1]["body"].clone();
    feed["data"]["tracks"][0]["pub_date"] = json!(1_733_011_200);
    let mut track = steps[2]["body"].clone();
    track["data"]["track_artist"] = json!("...");
    track["data"]
        .as_object_mut()
        .unwrap()
        .remove("enclosure_url");
    // The date of the feed shows when the track answer has none.
    track["data"].as_object_mut().unwrap().remove("pub_date");
    for (event, body) in [(&steps[1], feed), (&steps[2], track)] {
        page.update(FeedPageEvent::Response {
            request: event["request"].as_u64().unwrap(),
            status: 200,
            retry_after: None,
            body: bytes(&body),
            now_ms: 0,
            unix_secs: 0,
        });
    }
    let view = page.view(Language::En);
    let episode = &view.rows[0];
    assert!(!episode.pending);
    assert_eq!(episode.artist, None);
    assert!(episode.item.is_none());
    assert_eq!(
        lines_json(&episode.lines),
        json!([
            {"dot":null,"parts":[
                {"type":"date","unix_secs":1_733_011_200,"part":"day"},{"type":"duration","secs":600}
            ]}
        ])
    );
    assert_eq!(episode.listening, RowListeningLook::default());
}

#[test]
fn live_tab_row_lines() {
    let steps = fixture("live-tab", "Row fields and RFC scheme characters");
    let mut body = steps
        .iter()
        .find_map(|event| {
            let data = event["body"]["data"].as_array()?;
            (data.first()?["live_item_guid"] == "full").then(|| event["body"].clone())
        })
        .unwrap();
    body["data"].as_array_mut().unwrap().truncate(1);
    let mut tab = LiveTabList::new(BASE);
    let effects = tab.update(LiveTabEvent::Open {
        feeds: vec!["f".into()],
        now_ms: 100,
        unix_secs: 1_000_000,
    });
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            ListEffect::Send { request, url, .. }
                if url == &format!("{BASE}/v1/live-items?view=now") =>
            {
                Some(*request)
            }
            _ => None,
        })
        .unwrap();
    tab.update(LiveTabEvent::Response {
        request,
        status: 200,
        retry_after: None,
        body: bytes(&body),
        now_ms: 110,
    });
    assert_eq!(
        lines_json(&tab.view(Language::En).music.live_now[0].lines),
        json!([
            {"dot":null,"parts":[{"type":"feed_name","text":"Feed "}]},
            {"dot":null,"parts":[{"type":"live_now","word":"Live now"}]}
        ])
    );
}

//! Runs the feed page and page action cases through the Rust API
mod common;
use common::{body, document, effect, state};
use musicindex_api::{
    FeedPage, FeedPageEvent, FeedPageKind, FeedPageView, PageAction, PageKind, RowTarget,
    page_actions,
};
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
fn action(value: PageAction) -> &'static str {
    match value {
        PageAction::Play => "play",
        PageAction::Library => "library",
        PageAction::Follow => "follow",
        PageAction::AutoBoost => "auto_boost",
        PageAction::SupportLinks => "support_links",
        PageAction::More => "more",
    }
}
fn event(value: &Value) -> FeedPageEvent {
    match value["type"].as_str().expect("type") {
        "open" => FeedPageEvent::Open {
            kind: match kind(value["kind"].as_str().expect("kind")) {
                PageKind::Release => FeedPageKind::Release,
                PageKind::PublicPlaylist => FeedPageKind::PublicPlaylist,
                _ => panic!("unsupported feed page kind"),
            },
            feed_guid: value["feed_guid"].as_str().expect("feed_guid").into(),
        },
        "response" => FeedPageEvent::Response {
            request: value["request"].as_u64().expect("request"),
            status: u16::try_from(value["status"].as_u64().expect("status")).expect("status"),
            retry_after: value["retry_after"].as_str().map(str::to_owned),
            body: body(value),
            now_ms: value["now_ms"].as_u64().expect("now_ms"),
        },
        "network_failed" => FeedPageEvent::NetworkFailed {
            request: value["request"].as_u64().expect("request"),
        },
        "clock" => FeedPageEvent::Clock {
            now_ms: value["now_ms"].as_u64().expect("now_ms"),
        },
        "app_resumed" => FeedPageEvent::AppResumed {
            now_ms: value["now_ms"].as_u64().expect("now_ms"),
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
        _ => panic!("unexpected target"),
    }
}
fn view(value: &FeedPageView) -> Value {
    let header = value.header.as_ref().map(|header| json!({
        "kind": kind_text(header.kind), "title":header.title,"type_word":header.type_word,
        "image_url":header.image_url,"subtitle":header.subtitle.as_ref().map(|subtitle| json!({
            "text":subtitle.text,"is_fallback":subtitle.is_fallback,"link":subtitle.link.as_ref().map(target)
        })), "funding_links":header.funding_links.iter().map(|link| json!({"url":link.url,"label":link.label,"shown_text":link.shown_text})).collect::<Vec<_>>(),
        "actions":header.actions.iter().copied().map(action).collect::<Vec<_>>()
    }));
    let rows: Vec<_> = value.rows.iter().map(|row| json!({
        "id":row.id,"title":row.title,"artist":row.artist,"artist_is_fallback":row.artist_is_fallback,
        "duration_secs":row.duration_secs,"image_url":row.image_url,"pending":row.pending,"queue_index":row.queue_index,
        "item":row.item.as_ref().map(|item| json!({"feed_guid":item.feed_guid,"track_guid":item.track_guid,
            "title":item.title,"artist":item.artist,"image_url":item.image_url,"audio_url":item.audio_url,"duration_secs":item.duration_secs}))
    })).collect();
    json!({"kind":value.kind.map(|kind| kind_text(kind.into())),"state":state(&value.state),"header":header,"rows":rows,"can_play":value.can_play})
}
#[test]
fn feed_page_cases() {
    let file = document("feed-page");
    for case in file["cases"].as_array().expect("cases") {
        for key in ["owner", "source"] {
            assert!(!case[key].as_str().expect(key).is_empty());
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
            assert_eq!(
                view(&page.view()),
                step["view"],
                "{} step {index} view",
                case["name"]
            );
        }
    }
}
#[test]
fn page_action_cases() {
    for case in document("page-actions")["cases"].as_array().expect("cases") {
        for key in ["owner", "source"] {
            assert!(!case[key].as_str().expect(key).is_empty());
        }
        let actual: Vec<_> = page_actions(
            kind(case["kind"].as_str().expect("kind")),
            case["can_play"].as_bool().expect("can_play"),
            case["has_funding"].as_bool().expect("has_funding"),
        )
        .into_iter()
        .map(action)
        .collect();
        assert_eq!(json!(actual), case["actions"], "{}", case["name"]);
    }
}

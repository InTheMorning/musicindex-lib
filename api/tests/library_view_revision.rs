#[path = "common/library_revision.rs"]
mod library_revision;
use library_revision::RevisionChecks;

use musicindex_api::ListState;
use musicindex_api::library::{LibraryEffect, LibraryEvent, LibraryModel};
use musicindex_language::Language;
use serde_json::json;

fn request(effects: &[LibraryEffect]) -> u64 {
    effects
        .iter()
        .find_map(|effect| match effect {
            LibraryEffect::Send { request, .. } => Some(*request),
            _ => None,
        })
        .expect("The model must send an HTTP request.")
}

fn clock(now_ms: u64, day_start_secs: i64) -> LibraryEvent {
    LibraryEvent::Clock {
        now_ms,
        unix_secs: day_start_secs,
        day_start_secs,
    }
}

fn read(now_ms: u64) -> LibraryEvent {
    LibraryEvent::ReadFollowedFeeds {
        now_ms,
        unix_secs: i64::try_from(now_ms / 1000).unwrap(),
        refresh: true,
    }
}

fn model_with_artists(count: usize) -> LibraryModel {
    let follows: Vec<_> = (0..count)
        .map(|index| json!({"kind":"artistName","key":format!("artist{index}"),"name":format!("Artist {index}")}))
        .collect();
    let mut model = LibraryModel::with_base_url("https://node.example");
    assert_eq!(model.view_revision(), 0);
    model.update(LibraryEvent::Load {
        library: None,
        follows: Some(json!({"follows": follows}).to_string().into_bytes()),
    });
    model
}

fn answer(request: u64, artist: usize, now_ms: u64) -> LibraryEvent {
    LibraryEvent::Response {
        request,
        status: 200,
        retry_after: None,
        body: json!({
            "data": [{
                "feed_guid": format!("feed{artist}"),
                "title": format!("Feed {artist}"),
                "feed_url": format!("https://node.example/feed{artist}"),
                "raw_medium": "podcast",
                "explicit": false,
                "copy_count": 1,
                "created_at": 0,
                "updated_at": 0
            }],
            "meta": {"api_version":"v1", "node_pubkey":"test"},
            "pagination": {"has_more":false}
        })
        .to_string()
        .into_bytes(),
        now_ms,
    }
}

#[test]
fn twenty_equal_follow_answers_change_the_revision_only_at_start_and_end() {
    let mut model = model_with_artists(20);
    let mut effects = model.update(read(1000));
    for artist in 0..20 {
        effects = model.update(answer(request(&effects), artist, 1001));
    }
    let cached = model.view(Language::En);
    assert_eq!(cached.followed_feeds.len(), 20);
    assert_eq!(cached.followed_feeds_state, ListState::Idle);

    let revision = model.view_revision();
    effects = model.update(read(2000));
    assert_eq!(model.view_revision(), revision + 1);
    for artist in 0..20 {
        effects = model.update(answer(request(&effects), artist, 2001));
        assert_eq!(
            model.view_revision(),
            revision + if artist == 19 { 2 } else { 1 }
        );
    }
    let refreshed = model.view(Language::En);
    assert_eq!(
        refreshed.followed_feeds_by_follow,
        cached.followed_feeds_by_follow
    );
    assert_eq!(refreshed.artist_push_feeds, cached.artist_push_feeds);
    assert_eq!(refreshed.followed_feeds_state, ListState::Idle);
    assert_eq!(model.view_revision() - revision, 2);
}

#[test]
fn clock_changes_the_revision_at_a_day_boundary_or_when_a_read_is_due() {
    let mut model = model_with_artists(1);
    let effects = model.update(read(1000));
    model.update(answer(request(&effects), 0, 1001));
    let revision = model.view_revision();
    assert!(!model.view(Language::En).followed_feeds_is_due);

    model.update(clock(2000, 0));
    assert_eq!(model.view_revision(), revision);
    model.update(clock(3000, 86_400));
    assert_eq!(model.view_revision(), revision + 1);
    assert!(!model.view(Language::En).followed_feeds_is_due);
    model.update(clock(901_000, 86_400));
    assert_eq!(model.view_revision(), revision + 2);
    assert!(model.view(Language::En).followed_feeds_is_due);
}

#[test]
fn playing_a_new_track_changes_the_revision_at_the_heard_limit() {
    let mut model = LibraryModel::new();
    model.update(LibraryEvent::Load {
        library: None,
        follows: Some(
            json!({
                "follows": [{"kind":"playlist","key":"p","name":"Playlist"}],
                "newItems": {"tracks": [{
                    "trackGuid":"t", "feedGuid":"r", "title":"Track",
                    "sources":[{"kind":"playlist","key":"p"}]
                }]}
            })
            .to_string()
            .into_bytes(),
        ),
    });
    let before = model.view(Language::En);
    assert!(model.is_new_track("t"));
    assert_eq!(before.lists.new.count, 1);
    let revision = model.view_revision();
    let played = |played_ms| LibraryEvent::Played {
        track_guid: "t".into(),
        duration_ms: Some(180_000),
        played_ms,
    };
    for _ in 0..5 {
        model.update(played(5000));
        assert_eq!(model.view_revision(), revision);
        assert_eq!(model.view(Language::En), before);
    }
    model.update(played(5000));
    assert_eq!(model.view_revision(), revision + 1);
    assert!(!model.is_new_track("t"));
    assert_eq!(model.view(Language::En).lists.new.count, 0);
}

#[test]
fn revision_follows_visible_failure_and_resume_states() {
    let mut model = model_with_artists(1);
    let effects = model.update(read(1000));
    let revision = model.view_revision();

    let first = request(&effects);
    let retry = request(&model.update(LibraryEvent::NetworkFailed { request: first }));
    assert_ne!(first, retry);
    assert_eq!(model.view_revision(), revision);
    assert_eq!(
        model.view(Language::En).followed_feeds_state,
        ListState::Loading
    );

    model.update(LibraryEvent::NetworkFailed { request: retry });
    assert_eq!(model.view_revision(), revision + 1);
    assert!(matches!(
        model.view(Language::En).followed_feeds_state,
        ListState::Failed { .. }
    ));
    assert_eq!(
        model.update(LibraryEvent::NetworkFailed { request: retry }),
        [] as [LibraryEffect; 0]
    );
    model.update(LibraryEvent::AppPaused);
    assert_eq!(model.view_revision(), revision + 1);

    let resumed = request(&model.update(LibraryEvent::AppResumed));
    assert_eq!(model.view_revision(), revision + 2);
    assert_eq!(
        model.view(Language::En).followed_feeds_state,
        ListState::Loading
    );
    model.update(answer(resumed, 0, 2000));
    assert_eq!(model.view_revision(), revision + 3);
    assert_eq!(
        model.view(Language::En).followed_feeds_state,
        ListState::Idle
    );
}

#[test]
fn a_new_day_with_no_new_rows_can_give_an_equal_view() {
    let mut checks = RevisionChecks::default();
    let mut model = LibraryModel::new();
    checks.update(&mut model, "day", 0, clock(1000, 0));
    let revision = model.view_revision();
    checks.update(&mut model, "day", 1, clock(2000, 86_400));
    assert_eq!(model.view_revision(), revision + 1);
    checks.update(&mut model, "day", 2, clock(3000, 86_400));
    assert_eq!(model.view_revision(), revision + 1);
    checks.report();
}

# API Task 058: The Feed Read Of The Play Gives The Fields Of The Track Information Screen

Owner: musicindex ADR 0149 R-PODSEARCH-5 item 4 for the group of the read
(`~/build/musicindex/docs/adr/0149-the-phone-search-finds-podcasts.md`), and musicindex ADR 0117 R-CORE-1 for the
rule that the app does not decode the body. The URL is [api task 054](api-task-054.md), and the gate is
[api task 057](api-task-057.md).

Source: a message from the orchestrator session on 2026-12-19. The Rainbrook track information screen reads the
same feed with the same URL (`TrackInfoModel.nowPlayingInfo`, `InfoMenu.NowPlaying`). It takes three fields
from the feed: the website URL, the npub and the RSS URL. It decodes them with its own `FeedResponse`. The title on
that screen is the track title, not the feed title.

Status: done.

## Decisions

Operator choices, 2026-12-19, through the orchestrator session:

1. The one feed read decode also gives `website_url`, `npub` and `feed_url`. Each field is `Option<String>`.
2. The gate rule of api task 057 and its cases stay.
3. The old binding names are removed. Only Rainbrook b717532 and the next Android pin use them.

Choices of this session, from the request to select a neutral name:

4. The read is not only for a boost now. The module is `api/src/play_feed.rs`, and the binding is in
   `ffi/src/api.rs`. The names are `play_feed_url`, `read_play_feed` and `PlayFeed`. A play feed is the feed of
   the item that plays.
5. The cases move to `api/cases/play-feed-cases.json`. The api runners of Swift and Kotlin read the file from the
   folder of the search cases, as they read `stored-group-cases.json`. Thus `run.sh` does not change.

## Field Rules

The rules follow the generated `FeedResponse` (`api/src/generated.rs`) and the Rainbrook `FeedResponse` extension
(`Core/MusicIndexAPI.swift`).

- `title` is `data.title` and `feed_url` is `data.feed_url`, each when it is a JSON string.
- `website_url` is the `url` of the `source_links` row with `link_type` `website` and the lowest `position`.
- `npub` is the `value` of the `source_ids` row with `scheme` `nostr_npub` and the lowest `position`.
- A row that is not an object, has no integer `position` or has another kind is skipped. Of two rows with one
  position, the first row applies. A list that is not an array gives no value.
- A field with a wrong type gives `None`. The other fields and the gate do not change.

The Rainbrook decode refuses the full body when one row has a wrong type, or when `feed_guid` or `title` is
absent or is not text. The crate gives a value for each correct field in these bodies. The crate gives the URL text, and the app makes the `URL` value from it.

## Files

- Read: `api/src/boost/track_value.rs`, `api/src/generated.rs`, `api/src/url.rs`, `ffi/src/boost.rs`,
  `ffi/src/api.rs`, `~/build/xcode/rainbrook/Rainbrook/Core/MusicIndexAPI.swift` and
  `~/build/xcode/rainbrook/Rainbrook/TrackInfoModel.swift` (no change in Rainbrook).
- Change: `api/src/play_feed.rs` (new), `api/src/lib.rs`, `api/src/boost/track_value.rs`, `ffi/src/boost.rs`,
  `ffi/src/api.rs`, `api/tests/play_feed_cases.rs` (new), `api/tests/boost_cases.rs`,
  `api/cases/play-feed-cases.json` (new), `api/cases/boost/track-value-cases.json`,
  `ffi/tests/swift/api/main.swift`, `ffi/tests/kotlin/api/ApiCases.kt`, `ffi/tests/swift/boost/main.swift`,
  `ffi/tests/kotlin/boost/BoostCases.kt`, `docs/tasks/api-task-057.md` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Play feed URL | extend | api/src/play_feed.rs | `play_feed_url` is `track_value_feed_url` in a neutral module. |
| Play feed decode | extend | api/src/play_feed.rs | `read_play_feed` is `read_track_value_feed` with three more fields. |
| Group path, feed path and include list | reuse | api/src/url.rs | `in_group`, `feed_path` and `FEED_INCLUDE`. |
| Source row read | new | api/src/play_feed.rs | Searched api/src/feed_page.rs, api/src/generated.rs and the boost module. `feed_page.rs` reads typed `source_links` rows from a strict decode, which refuses bodies that the gate must accept. |
| Text field read | extend | api/src/boost/stored.rs | `stored::text` becomes `pub(crate)`, and `play_feed` uses it. |
| Play feed cases | new | api/cases/play-feed-cases.json | Searched api/cases. The read is not a boost read, so `track-value-cases.json` is not the correct file. |

## Case File

`api/cases/play-feed-cases.json` has the URL case of api task 054 and the two gate cases of api task 057, with
four keys in each expected object. It also has three new cases:

- Present: a website row and an npub row with the lowest position give their values, and a funding row and a
  `podcast_guid` row are skipped. Two rows with one position give the first row.
- Absent: no lists, empty lists, lists with no matching row, and `null` values give no values.
- Wrong type: a number `feed_url`, a text `source_links`, an object `source_ids`, a number `url` and a number
  `value` give no values. A row that is text or `null`, a text position and a fraction position are skipped.
  When the first website row has a `null` `url`, or the first npub row has a number `value`, a later valid row
  gives no value.

## Acceptance Criteria

Mechanical:

1. The Rust test `play_feed_cases` passes each case. The Rust boost test passes with no feed case.
2. The Swift and Kotlin api runners pass each case of `play-feed-cases.json`. The boost runners pass.
3. `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass for `musicindex-api`
   and `musicindex-ffi`. `api/Cargo.toml` gets no HTTP client dependency.
4. No old binding name stays in the code: `boost_track_value_feed_url`, `boost_read_track_value_feed` and
   `BoostTrackValueFeed`.

Visual: none in this repository. The apps check the track information screen on a device.

## Changes For The Apps At The Pin

- `playFeedUrl(baseUrl, feedGuid, group)` replaces `boostTrackValueFeedUrl(base, feedGuid, group)`.
- `readPlayFeed(body)` replaces `boostReadTrackValueFeed(bytes)`. The result has `title`, `websiteUrl`, `npub` and
  `feedUrl`.
- The value read gives the payload only when the status is 200 and the result is not `nil`.
- The track information screen takes `websiteUrl`, `npub` and `feedUrl` from the same result and decodes no part
  of the body. The title on that screen stays the track title.

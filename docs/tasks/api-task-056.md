# API Task 056: The Feed Title Of The Feed Read Of A Play, And The Row Candidates Of A Selection Add

Owner: musicindex ADR 0149 R-PODSEARCH-5 item 4 for the feed read
(`~/build/musicindex/docs/adr/0149-the-phone-search-finds-podcasts.md`), and Rainbrook ADR 0044 items 15 and 45
for the add. The feed read is [api task 054](api-task-054.md). The add is [api task 055](api-task-055.md).

Source: a message from the orchestrator session on 2026-12-19.

Status: done. [api task 057](api-task-057.md) replaces the decoder `boost_read_track_value_feed_title` of this task
with `boost_read_track_value_feed`.

## Decisions

Operator choices, 2026-12-19, through the orchestrator session:

1. The crate decodes the feed title (`data.title`) of the answer of the feed read of
   `boost_track_value_feed_url`. Rainbrook (`FeedResponse`) and Android (c08e6d2) decode it themselves at this
   time.
2. A body with no `data` object, or a malformed body, gives no title.
3. Close limit (a) of the last review of the api task 055 diff: a case proves that the page row also replaces a
   selected item that has a candidate.

The decoder reads the body only, as `read_track_value` does. The app gives the body of the answer. The error body
of a node answer that is not 200 has no `data` object, so it gives no title.

The crate decode and the app decodes are different:

- The Rainbrook `FeedResponse` must have `data.feed_guid` and correct types in each optional field. The crate
  examines `data.title` only.
- Android (c08e6d2) changes a number title to text and an empty title to no title. The crate gives no title for a
  number, and gives the empty text for an empty title.
- Each app uses a successful feed read as the gate of the value payload. The crate gives `None` for no `data`
  object and also for no title. Thus the crate result is not a payload gate.

The node spec makes `title` a required text (`api/src/generated.rs`). For an answer that agrees with the spec, the
only difference is an empty title.

## Files

- Read: `api/src/boost/track_value.rs`, `ffi/src/boost.rs`, `~/build/xcode/rainbrook/Rainbrook/Core/MusicIndexAPI.swift`
  (no change).
- Change: `api/src/boost/track_value.rs`, `ffi/src/boost.rs`, `api/tests/boost_cases.rs`,
  `api/cases/boost/track-value-cases.json`, `api/cases/library-read-add-cases.json`,
  `ffi/tests/swift/boost/main.swift`, `ffi/tests/kotlin/boost/BoostCases.kt` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Track value decode | extend | api/src/boost/track_value.rs | `read_track_value_feed_title` has the byte order mark rule and the `data` object rule of `read_track_value`. |
| Text field read | reuse | api/src/boost/stored.rs | `text` gives the text of `data.title`. |
| Feed answer decode | new | api/src/boost/track_value.rs | Searched api/src/request.rs and api/src/generated.rs. `FeedDetailPage` decodes the same answer, but it must have `feed_url`, `copy_count`, `created_at`, `explicit` and `pagination`. Thus it refuses bodies that the two apps accept. |
| Track value cases | extend | api/cases/boost/track-value-cases.json | A `feed_title` step has the key `bytes`. |
| Add cases | extend | api/cases/library-read-add-cases.json | One queue case uses the page of the case "Track target uses release data". |

## Case Files

`api/cases/boost/track-value-cases.json` gets two cases with `feed_title` steps:

- A feed answer gives "Mutton, Mead & Music". A body with a byte order mark gives its title.
- An error body, `data` as `null`, a `data` object with no title, a title that is a number, a malformed body and an
  empty body each give no title.

`api/cases/library-read-add-cases.json` gets one queue case. The selected item has the title "Old title" and the
candidate `https://example.org/old.mp3`. The track gets the title and the candidates of the page row.

The step with a byte order mark has the U+FEFF character as raw text in the case file.

## Acceptance Criteria

Mechanical:

1. The Rust boost test and the Rust library test pass each case, with the new cases.
2. The Swift and Kotlin boost runners pass the `feed_title` steps. The Swift and Kotlin library runners pass the new
   add case.
3. `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass for `musicindex-api`
   and `musicindex-ffi`. `api/Cargo.toml` gets no HTTP client dependency.

Visual: none in this repository.

## Changes For The Apps At The Pin

- `boostReadTrackValueFeedTitle(bytes)` gives the feed title of the answer of the feed read. The app can use it
  instead of its own decode of `data.title`.
- The app keeps its status 200 check and its payload gate. It uses the crate result only for the title.

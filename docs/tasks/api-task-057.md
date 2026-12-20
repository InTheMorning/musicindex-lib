# API Task 057: One Read Gives The Payload Gate And The Feed Title Of The Feed Read Of A Play

Owner: musicindex ADR 0149 R-PODSEARCH-5 item 4 for the feed read
(`~/build/musicindex/docs/adr/0149-the-phone-search-finds-podcasts.md`), and musicindex ADR 0117 R-CORE-1 for the
rule that the app does not decode the body. The feed read is [api task 054](api-task-054.md).

Source: a message from the orchestrator session on 2026-12-19. The decoder of [api task 056](api-task-056.md)
gave only the title. Thus each app had to decode the body for the gate of the value payload.

Status: done. [api task 058](api-task-058.md) moves the read to the module `play_feed` and replaces
`boost_read_track_value_feed` with `read_play_feed`.

## Decisions

Operator choices, 2026-12-19, through the orchestrator session:

1. `boost_read_track_value_feed(bytes) -> Option<BoostTrackValueFeed>` replaces
   `boost_read_track_value_feed_title`. `BoostTrackValueFeed` has one field, `title: Option<String>`.
2. `None` means that the body has no `data` object: a malformed or empty body, `data` as `null` or not an object,
   or an error body. `Some` with no title means a feed with no title text.
3. The decoder keeps the byte order mark rule. A number title gives no title, and an empty title gives `""`.
4. The app keeps its HTTP status 200 check. It gives the value payload only when the status is 200 and the result
   is `Some`. The app decodes no part of the body.

## Files

- Read: `api/src/boost/track_value.rs`, `ffi/src/boost.rs`.
- Change: `api/src/boost/track_value.rs`, `ffi/src/boost.rs`, `api/tests/boost_cases.rs`,
  `api/cases/boost/track-value-cases.json`, `ffi/tests/swift/boost/main.swift`, `ffi/tests/kotlin/boost/BoostCases.kt`,
  `docs/tasks/api-task-056.md` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Feed read decode | extend | api/src/boost/track_value.rs | `read_track_value_feed` replaces `read_track_value_feed_title` and also gives the gate. |
| Text field read | reuse | api/src/boost/stored.rs | `text` gives the text of `data.title`. |
| Track value cases | extend | api/cases/boost/track-value-cases.json | A `feed_read` step expects `null` or an object with the key `title`. |

## Case File

`api/cases/boost/track-value-cases.json` replaces the two `feed_title` cases of api task 056 with two `feed_read`
cases:

- A `data` object gives `{"title": ...}`. The steps are a feed answer, a body with a byte order mark, an empty
  title, no title and a number title. The last two give `{"title": null}`.
- No `data` object gives `null`. The steps are an error body, `data` as `null`, `data` as text, `data` as an
  array, a malformed body and an empty body.

The step with a byte order mark has the U+FEFF character as raw text in the case file.

## Acceptance Criteria

Mechanical:

1. The Rust boost test passes each track value case, with the new cases.
2. The Swift and Kotlin boost runners pass the `feed_read` steps.
3. `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass for `musicindex-api`
   and `musicindex-ffi`. `api/Cargo.toml` gets no HTTP client dependency.

Visual: none in this repository.

## Changes For The Apps At The Pin

- `boostReadTrackValueFeed(bytes)` replaces `boostReadTrackValueFeedTitle(bytes)`.
- The app gives the value payload of the play only when the status is 200 and the result is not `nil`. It takes
  the feed title from `title` of the result. It decodes no part of the body itself.

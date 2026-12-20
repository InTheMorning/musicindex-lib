# API Task 053: The Track Value Read And A Page Open Take The Group Of The Record

Owner: musicindex ADR 0149 R-PODSEARCH-5 items 2 and 4
(`~/build/musicindex/docs/adr/0149-the-phone-search-finds-podcasts.md`). The track value read is Rainbrook ADR 0047
§The value of an on-demand item.

Source: a message from the orchestrator session on 2026-12-19. It gives the decisions on the findings of api task
051.

Status: done.

## Decisions

Operator choices, 2026-12-19, through the orchestrator session:

1. `track_value_url` and `boost_track_value_url` take the group of the record. A podcast record reads
   `/podcast/v1/feeds/{feed}/tracks/{track}?include=payment_routes`.
2. The followed feed reads do not change. A follow is an artist follow, and the Library has no podcast follow. The
   orchestrator records this as an open point.
3. The binding field `FeedPageEvent.Open.group` is not optional. The app gives the group of the record, with no
   default `music`.

## Node Check

On 2026-12-19, `https://api.musicindex.org/podcast/v1/search?q=mead` gave the show "Mutton, Mead & Music"
(`8d3aa9e5-1e42-5108-a7e0-463883d35e14`) and its episode "First" (`bc5d7fd5-ceee-449a-af07-08ad14fd072b`).
`/podcast/v1/feeds/{feed}/tracks/{track}?include=payment_routes` gave HTTP 200 with two `payment_routes`.
`/v1/feeds/{feed}/tracks/{track}?include=payment_routes` gave HTTP 404 for the same episode.

## Files

- Read: `api/src/boost/track_value.rs`, `api/src/url.rs`, `api/src/feed_page.rs`, `ffi/src/boost.rs`,
  `ffi/src/api.rs`.
- Change: the files above, `api/tests/boost_cases.rs`, `api/cases/boost/track-value-cases.json`,
  `ffi/tests/swift/boost/main.swift`, `ffi/tests/kotlin/boost/BoostCases.kt`, `ffi/tests/swift/api/main.swift`,
  `ffi/tests/kotlin/api/ApiCases.kt` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Group path | extend | api/src/url.rs | `in_group` moves from `feed_page.rs` to `url.rs`, so the page and the value read use one function. |
| Track path | reuse | api/src/url.rs | `track_path` gives the `/v1` path, and `in_group` moves it into the group. |
| Track value URL | extend | api/src/boost/track_value.rs | `track_value_url` takes `group: MediumGroup`. |
| Binding open event | extend | ffi/src/api.rs | `FeedPageEvent::Open.group` is a `MediumGroup`, not an `Option`. |
| Track value cases | extend | api/cases/boost/track-value-cases.json | A `url` step can have the key `group`. |

## Case File

`api/cases/boost/track-value-cases.json` gets one case with two `url` steps. A music item gives
`https://api.musicindex.org/v1/feeds/feed/tracks/track?include=payment_routes`. A podcast item gives the podcast path
of the episode of the node check.

## Acceptance Criteria

Mechanical:

1. The Rust boost test passes each track value case, with the new case.
2. The Swift and Kotlin boost runners pass the new case. The Swift and Kotlin api runners compile with an open event
   that always has a group.
3. `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass for `musicindex-api`
   and `musicindex-ffi`. `api/Cargo.toml` gets no HTTP client dependency.

Visual: none in this repository. The apps check the boost heart of a podcast episode on a device.

## Changes For The Apps At The Pin

- `boostTrackValueUrl(base, feedGuid, trackGuid, group)`: give the group of the queue item or the record.
- `FeedPageEvent.Open(kind, feedGuid, trackGuid, group)`: the group is required. Each call that gave no group must
  give the group of its record. A call that gave no group read the music page before.

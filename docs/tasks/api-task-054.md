# API Task 054: The Feed Read Of A Play Takes The Group Of The Record

Owner: musicindex ADR 0149 R-PODSEARCH-5 item 4
(`~/build/musicindex/docs/adr/0149-the-phone-search-finds-podcasts.md`). The value read of a play is Rainbrook ADR
0047 §The value of an on-demand item.

Source: a message from the orchestrator session on 2026-12-19. The iPhone app reads the feed at `/v1/feeds/{guid}`
(`BoostModel.feedRead`) before `on_demand_payload`. Thus a podcast play gets no value payload.

Status: done.

## Decisions

Operator choices, 2026-12-19, through the orchestrator session:

1. The crate gives the URL of this feed read in the group of the record. The function is in the same module as
   `track_value_url`.
2. The group is required in the binding.
3. The query comes from the current app read. The app does not change in this task.

## Query From The App

`Rainbrook/Core/MusicIndexAPI.swift`, path `.feed(guid)`: `/v1/feeds/{guid}` with
`include=tracks,remote_items,publisher,source_links,source_ids`. The crate writes each comma as `%2C`, because the
function `url` encodes the query. The app writes the comma as it is.

## Node Check

On 2026-12-19, `https://api.musicindex.org/podcast/v1/feeds/8d3aa9e5-1e42-5108-a7e0-463883d35e14` with
`include=tracks%2Cremote_items%2Cpublisher%2Csource_links%2Csource_ids` gave HTTP 200, with the title
"Mutton, Mead & Music" and 167 tracks. The `/v1` path gave HTTP 404 for the same feed. The node accepts `%2C`.

## Files

- Read: `api/src/boost/track_value.rs`, `api/src/url.rs`, `ffi/src/boost.rs`.
- Change: `api/src/boost/track_value.rs`, `ffi/src/boost.rs`, `api/tests/boost_cases.rs`,
  `api/cases/boost/track-value-cases.json`, `ffi/tests/swift/boost/main.swift`, `ffi/tests/kotlin/boost/BoostCases.kt`
  and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Track value URL | extend | api/src/boost/track_value.rs | `track_value_feed_url` is in the same module as `track_value_url` and has the same private key rule. |
| Group path | reuse | api/src/url.rs | `in_group` moves the `/v1` path into the group. |
| Feed path | reuse | api/src/url.rs | `feed_path` gives the `/v1` feed path. |
| Track value cases | extend | api/cases/boost/track-value-cases.json | A `feed_url` step has the keys `base`, `feed_guid` and `group`. |

## Case File

`api/cases/boost/track-value-cases.json` gets one case with three `feed_url` steps:

- A music item gives `https://api.musicindex.org/v1/feeds/feed?include=tracks%2Cremote_items%2Cpublisher%2Csource_links%2Csource_ids`.
- A podcast item gives the podcast path of the feed of the node check.
- A private key gives no URL.

## Acceptance Criteria

Mechanical:

1. The Rust boost test passes each track value case, with the new case.
2. The Swift and Kotlin boost runners pass the new case.
3. `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass for `musicindex-api`
   and `musicindex-ffi`. `api/Cargo.toml` gets no HTTP client dependency.

Visual: none in this repository. The apps check the boost heart of a podcast episode on a device.

## Changes For The Apps At The Pin

- `boostTrackValueFeedUrl(base, feedGuid, group)` gives the URL of the feed read before `on_demand_payload`. Give the
  group of the queue item or the record. A result of no URL means a private key, and the app makes no read.

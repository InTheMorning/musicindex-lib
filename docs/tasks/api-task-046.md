# Task 046: The Boost Record Of A Song Names The Song And The Show

Owner: musicindex ADR 0146 (musicindex `71e031b`). This task is the musicindex-lib part of that record:
R-BOOSTSONG-1, R-BOOSTSONG-2 item 5, R-BOOSTSONG-3 and R-BOOSTSONG-5.

Source: a message from the orchestrator session on 2026-12-17. The research is
`research_notes/podcast-apps/boost-record-song-and-show-brief.md` in `../musicindex-research`.

Status: done on 2026-12-17.

## Goal

A boost of a song payload names the song feed in `podcast` and the song and the show in `episode`. Both phone apps
get these values from one function of the crate and one case file.

## Files

- Read: the ADR above, `relay-client/src/live_value.rs`, `api/src/boost/record.rs`, `ffi/src/boost.rs` and
  `ffi/src/relay.rs`.
- Change: the files above, `api/src/boost/mod.rs`, `api/src/boost/plan.rs`, `api/tests/boost_cases.rs`,
  `api/cases/boost/record-cases.json`, `api/cases/boost/payer-cases.json`, `ffi/tests/swift/boost/main.swift`,
  `ffi/tests/kotlin/boost/BoostCases.kt` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Live value payload | extend | relay-client/src/live_value.rs | The payload keeps `type` and gives its kind. |
| Boost record | extend | api/src/boost/record.rs | The context gives the show and the song feed title. |
| Boost binding | extend | ffi/src/boost.rs | The binding exports the show and the new context. |
| Relay binding | extend | ffi/src/relay.rs | The binding exports the payload type and kind. |
| Boost record cases | extend | api/cases/boost/record-cases.json | The cases of ADR 0146 are added. |

## Design

1. `LiveValuePayload.payload_type` holds the `type` text. `LiveValuePayload::kind` gives `Song`, `Show` or `Other`
   (R-BOOSTSONG-1). A payload with no `type` is a song only when its `feedGuid` and `itemGuid` have text.
2. `boost_show` gives the show from the first value with text: the `feed_title` of the live item, the kept show
   payload title, then the name of the station that plays (R-BOOSTSONG-2). `kept_show_title` gives the kept title
   after a payload: a show payload gives its title, and each other payload keeps the earlier value. The crate keeps
   no state. The app keeps the value and removes it when a new stream starts.
3. `BoostContext` has `show: Option<BoostShow>` and `song_feed_title: Option<String>` in place of `station_name`
   (R-BOOSTSONG-2 item 5). `BoostShow` has `title` and `source`, and `BoostShowSource` is `LiveItem`,
   `ShowPayload` or `Station`.
4. The record of a song payload follows R-BOOSTSONG-3. The record has no remote key.
5. The binding names are `BoostShow`, `BoostShowSource`, `boost_show`, `boost_kept_show_title`,
   `RelayValuePayload.payload_type`, `RelayPayloadKind` and `relay_payload_kind`. The field `payload_type` has the
   default `None`, so an app constructor with no such argument continues to build.
6. ADR 0146 does not change the record of a payload that is not a song (R-BOOSTSONG-4). Its `podcast`
   is the `podcastName`, else the show title only when the show source is the station. This keeps the station name of
   the earlier `station_name` field. A live item title or a show payload title does not go into `podcast` of such a
   record.

## Open

- Item 6 of the design is the choice of this task. The orchestrator can confirm it or change it.

## Acceptance criteria

Mechanical:

1. `api/cases/boost/record-cases.json` has a case for each item 1 to 9 of the musicindex-lib list of ADR 0146
   §Acceptance Criteria. The field `source` of each case names its item.
2. `api/tests/boost_cases.rs` fails when a record has a key that starts with `remote_` (item 10).
3. The gate passes with Rust 1.99.1: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace`, and the Swift and Kotlin runners.
4. `scripts/check-rust-version.sh` passes.

Visual: the operator does checks 1 and 2 of ADR 0146 §Visual in Alby and Helipad after the apps use this code.

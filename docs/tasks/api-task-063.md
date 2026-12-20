# API Task 063: The Binding Gives The Group Of A Relay Payload

Owner: musicindex ADR 0149 R-PODSEARCH-5 item 5 and musicindex ADR 0146 R-BOOSTSONG-3 item 2. musicindex ADR 0117
R-CORE-1 owns the rule that the app only draws.

Source: a message from the orchestrator session on 2026-12-20. Rainbrook 531b777 and Rainbrook for Android 386465f
take the group for the feed title read of a boost song from `trackSongSelect(...)?.group`. That call gives no
song for a dead block or for a payload with no item GUID. Thus the read has no group in those conditions.

Status: done.

## Decisions

1. `payload_group` in `api/src/info_menu.rs` becomes public. The binding name is `relay_payload_group`, because
   the binding has more than one payload type. `track_song_select` continues to call `payload_group`.

## Rules

- Rule F: `relay_payload_group` gives the group podcast only for the payload key `group` with the value
  `podcast`. No key or each other value gives the group music. The rule applies also to a dead block and to a
  payload with no item GUID.

## Files

- Read: `docs/tasks/api-task-062.md`.
- Change: `api/src/info_menu.rs`, `api/src/lib.rs`, `ffi/src/api.rs`, `api/tests/info_menu_cases.rs`,
  `api/cases/info-menu-cases.json`, `ffi/tests/swift/api/main.swift`, `ffi/tests/kotlin/api/ApiCases.kt`,
  `AGENTS.md` and this file.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Payload group | extend | api/src/info_menu.rs | `payload_group` becomes public, with no change to its rule. |
| Binding value payload | reuse | ffi/src/relay.rs | `RelayValuePayload` is the input. |
| Medium group | reuse | ffi/src/station.rs | The binding `MediumGroup` is the result. |
| Info menu runners | extend | api/tests/info_menu_cases.rs | The step `payload_group` joins the steps of the runners. |

## Case File

`api/cases/info-menu-cases.json` gets one case with ten steps of the op `payload_group`. Eight steps give the
values `podcast`, no key, `music` and `Podcast`, each with a dead block and with a payload that is not a dead
block. Two steps have no item GUID.

## Acceptance Criteria

Mechanical:

1. The Rust test `info_menu_cases` and the Swift and Kotlin api runners pass each case of
   `info-menu-cases.json` (rule F).
2. `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass for the workspace.
   `api/Cargo.toml` gets no HTTP client dependency.

Visual: none in this repository.

## Changes For The Apps At The Pin

- Rainbrook and Rainbrook for Android: the feed title read of a boost song takes its group from
  `relayPayloadGroup(payload)` and not from `trackSongSelect(...)?.group`.

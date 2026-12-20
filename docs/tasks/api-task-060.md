# API Task 060: The Crate Selects The Support Links Of The Info Menu

Owner: Rainbrook ADR 0031 items 17 and 18 for the rules of the links, Rainbrook ADR 0048 item 49 for the group
Support links, and Rainbrook ADR 0028 for the value that ended.
musicindex ADR 0117 R-CORE-1 owns the rule that the app only draws the menu.

Source: a message from the orchestrator session on 2026-12-20. The rules come from
`Rainbrook/Core/TrackActions.swift` at Rainbrook 689cc77 and from `AutoBoostModel.playInfo` at Rainbrook for
Android cd69949. The two apps apply the same rules.

Status: done.

## Decisions

1. A call of its own, `info_menu_support_links(queue_play, track, value_ended)`. The app gives its result to
   `InfoMenuInput::support_links`. The `InfoMenuInput` record of [api task 059](api-task-059.md) does not change,
   so the change of the apps is small. Each app deletes its own rule.

## Rules

- Rule A: a queue play gives no links.
- Rule B: a relay track with a value that ended gives no links.
- Else the links are the funding links of the relay track that plays, in their sequence and with no change.
- No relay track gives no links.

## Files

- Read: the two app sources above, `api/src/info_menu.rs`, `relay-client/src/track_display.rs` and
  `ffi/src/relay.rs`.
- Change: `api/src/info_menu.rs`, `api/src/lib.rs`, `ffi/src/api.rs`, `api/tests/info_menu_cases.rs`,
  `api/cases/info-menu-cases.json`, `ffi/tests/swift/api/main.swift`, `ffi/tests/kotlin/api/ApiCases.kt` and
  `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Info menu module | extend | api/src/info_menu.rs | `info_menu_support_links` joins the info menu calls. |
| Relay track and funding links | reuse | relay-client/src/track_display.rs | `TrackDisplay` and its `funding` list. |
| Info menu cases and runners | extend | api/cases/info-menu-cases.json | The op `links` joins the cases of api task 059. |

## Case File

`api/cases/info-menu-cases.json` gets four cases with the op `links`: the usual case, rule A, rule B and no relay
track. The file now has 17 cases.

## Acceptance Criteria

Mechanical:

1. The Rust test `info_menu_cases` passes each case.
2. The Swift and Kotlin api runners pass each case of `info-menu-cases.json`.
3. `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass for `musicindex-api`
   and `musicindex-ffi`. `api/Cargo.toml` gets no HTTP client dependency.

Visual: none in this repository.

## Changes For The Apps At The Pin

- iPhone: `TrackActions` takes its links from `infoMenuSupportLinks(queuePlay:track:valueEnded:)`. The queue
  initializer gives `queuePlay: true`.
- Android: `AutoBoostModel.playInfo` takes its links from `infoMenuSupportLinks(queuePlay, track, valueEnded)`.
- Rainbrook ADR 0031 item 17 says that `TrackActions` holds the rule, and the Android `playInfo` KDoc names the
  iPhone `TrackActions`. Each app change updates that text in its own repository.

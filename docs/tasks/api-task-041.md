# Task 041: The Pause Limit, The Drop Limits And The Stall Budget

Owner: Rainbrook ADR 0053 (Rainbrook `572105c`) owns the pause limit, the chime limit and the total drop limit.
Rainbrook ADR 0021 §The stall budget owns the stall budget. Musicindex ADR 0117 puts the logic for the two phone apps
in musicindex-lib. Musicindex ADR 0121 applies: the crate has no clock, no timer and no I/O.

Source: part B of the brief `research_notes/performance/pause-and-offline-limits-brief.md` in musicindex-research
(research `3beadcb`), sent by the orchestrator session on 2026-12-16. Where the brief and ADR 0053 differ, the ADR
applies. The iPhone source of the stall budget is `Rainbrook/Core/StallBudget.swift` and its use in
`Rainbrook/RadioPlayer.swift` (`startDrop`, near line 1450), Rainbrook `572105c`.

Status: done on 2026-12-16.

## Goal

The model `PlaybackLimits` takes the events of the player with their time. It gives the actions of the limits and
the next deadline. The app runs the timer to the deadline and does the actions. Part C of the brief moves the two
apps to the model and removes the Swift `StallBudget`.

## Files

- Read: the ADR and the brief above, `api/src/player/transport.rs`, `api/src/player/on_demand.rs`,
  `ffi/src/player.rs`, `api/tests/player_cases.rs` and the two player runners.
- Change: `api/src/player/limits.rs` (new), `api/src/player.rs`, `api/src/player/transport.rs`,
  `api/cases/player/limits-cases.json` (new), `api/cases/player/transport-cases.json`, `api/tests/player_cases.rs`,
  `ffi/src/player.rs`, `ffi/tests/swift/player/main.swift`, `ffi/tests/kotlin/player/PlayerCases.kt` and
  `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Playback state | extend | api/src/player/transport.rs | `PlaybackState` gets the state `Released` for the state after the pause limit. |
| Event model pattern | reuse | api/src/player/on_demand.rs | The model uses the same form: `update` with an event, and `view`. |
| Binding object | extend | ffi/src/player.rs | The binding adds `PlaybackLimits` in the form of `OnDemandPlays`. |
| Case runners | extend | api/tests/player_cases.rs | The Rust test and the Swift and Kotlin player runners read one more case file. |
| Limits model | new | api/src/player/limits.rs | Searched `api/src/player/`, `stream/src/` and `relay-client/src/` for a pause limit, a deadline model and a stall budget. None exists in lib. The Swift `StallBudget` moves into this model. |

## Design

1. Each event has the time `at` in seconds. The clock of the app must continue during a suspension.
2. Before the model applies an event, it gives the action of each deadline that `at` reached, in deadline order. This
   is the late time of ADR 0053 §The pause limit item 7.
3. The deadline is inclusive: a pause of 300 s gives `release_at_pause_limit`.
4. `Pause` starts the pause limit and ends a drop. A second `Pause` keeps the deadline. `Seek` during a pause
   starts the limit again. `Play`, `Stop` and `SourceChange` end each limit.
5. `DropStart` starts the chime delay, the total limit (300 s) and the stall budget. A second `DropStart` in
   the same drop does nothing.
6. The chime starts 3 s after `DropStart` (ADR 0021 §The chime) and stops 30 s after it starts, at 33 s (ADR 0053
   §The offline drop limit item 1). The actions are `start_chime` and `stop_chime`, and `chime_allowed` is true
   between them. A late time after 33 s gives no chime action. `Second` counts one second with a satisfied path. At 60 counted seconds, the model
   gives `fail_at_stall_budget` with the stall budget message.
7. After the drop limit or the stall budget, the phase is `failed`. `DropEnd` does not change it (ADR 0053 §The
   offline drop limit item 4).
8. After the pause limit, the phase is `released`, and the app sets `PlaybackState::Released`. The main control of
   that state is Play, `can_stop` is false and the state has no status text.
9. The model ignores an event with a time that is not finite.

Correction of 2026-12-16 from the orchestrator session: the chime limit counts from the chime start, not from
`DropStart`. The first version stopped the chime at 30 s.

Operator choice: the stall budget message moves into lib as `STALL_BUDGET_MESSAGE`, with the text of
`RadioPlayer.swift`.

## Acceptance Criteria

Mechanical:

- MB1. `api/cases/player/limits-cases.json` has cases for these conditions. The Rust test, the Swift runner and the
  Kotlin runner run the file.
  - a pause of 299 s and a pause of 300 s
  - Play before the limit, and a seek during a pause
  - a drop with no path for 300 s
  - the chime: not allowed at 2 s, allowed at 3 s and 32 s, and `stop_chime` at 33 s
  - a drop that ends at 59 counted seconds
- MB2. `cargo fmt`, `cargo clippy`, the tests and the Swift and Kotlin runners pass.

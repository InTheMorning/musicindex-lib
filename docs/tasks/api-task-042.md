# Task 042: An Event That Ends The Pending Station Reads

Owner: Rainbrook ADR 0053 and its energy audit item D1. Musicindex ADR 0140 owns the station list. Musicindex ADR
0121 applies: the crate has no clock, no timer and no I/O.

Source: a message from the orchestrator session on 2026-12-16.

Operator choice (orchestrator session, 2026-12-16): this is a defect correction. It has no new ADR.

Status: done on 2026-12-16.

## Goal

Before this task, `StationList` had no event that ends a pending read. A read and its retry wait continued after the
app left the station list. The new event `StationEvent::Close` ends them.

## Files

- Read: `api/src/station.rs`, `api/src/request.rs`, `ffi/src/station.rs` and the two station runners.
- Change: `api/src/station.rs`, `api/tests/station_cases.rs`, `api/cases/station-cases.json`, `ffi/src/station.rs`,
  `ffi/tests/swift/api/main.swift`, `ffi/tests/kotlin/api/ApiCases.kt` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Station model | extend | api/src/station.rs | `StationEvent` gets the event `Close`. |
| Request pacing | reuse | api/src/request.rs | `Requests` keeps the 429 pause of the node. |
| Binding enum | extend | ffi/src/station.rs | The binding `StationEvent` gets `Close` and its two conversions. |
| Case runners | extend | api/tests/station_cases.rs | The Rust test and the Swift and Kotlin runners read the event `close`. |

## Design

1. `Close` has no fields. It ends each pending read, its play flag and its retry wait. It gives no effect.
2. A `Response` or a `NetworkFailed` for an ended request does nothing.
3. After `Close`, a row shows its last result. A row with no result shows `unread`.
4. `Close` keeps the 429 pause of the node until its time. `Open` after `Close` starts the reads of the feed
   stations again. During the pause, `Open` gives `wake_at` at the end of the pause.
5. `Play` after `Close` starts the read of that station again.

Correction in the same task: after this change, `Open` and `Play` start the read before the clock step. Before this
change, an `Open` during a 429 pause gave no `wake_at`, because the clock found no read that waited.

## Acceptance criteria

Mechanical:

1. The case "Close ends a pending Play read and a late response does nothing" passes in `cargo test`. Checked by
   `api/tests/station_cases.rs`.
2. The case "Close ends a retry wait and Open after Close reads again" passes. Checked by the same test.
3. The case "Open after Close keeps the 429 pause and gives its wake time" passes. Checked by the same test.
4. The case "Play after Close reads the station again and gives play" passes. Checked by the same test.
5. The Swift runner and the Kotlin runner pass all station cases. Checked by `ffi/tests/swift/run.sh` and
   `ffi/tests/kotlin/run.sh`.

Visual: none. The apps do not send `Close` at this time.

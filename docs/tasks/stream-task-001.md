# Task 001: The ICY And HLS Text

Owner: musicindex ADR 0117 R-CORE-1 and R-CORE-5, and musicindex ADR 0121 R-IO-1, R-IO-2 and R-IO-3. The rules
of the subject are in the Rainbrook ADRs that the Swift code cites. The source is the brief
`research_notes/client-apps/icy-hls-text-move-brief.md` at musicindex-research commit 07e4a65, section "Step 1".

## Goal

Port seven Swift files of Rainbrook at commit 88f07f2 into the new crate `musicindex-stream`, and export them in
`musicindex-ffi`. The Rust test and the Swift and the Kotlin binding runners run the new case files.

## Files

- Read: the Swift sources in `~/build/xcode/rainbrook/Rainbrook/Core`: `IcyTitle.swift`, `TrackLines.swift`,
  `IcySync.swift`, `StationIdentity.swift`, `HLSMasterPlaylist.swift`, `HLSMediaPlaylist.swift` and
  `HLSWindow.swift`. Read the tests of these types in `~/build/xcode/rainbrook/Tests/RainbrookCoreTests`.
- Change: `Cargo.toml`, `stream/` (new), `ffi/Cargo.toml`, `ffi/src/lib.rs`, `ffi/src/relay.rs` (only the
  conversion of `RelayValuePayload` to the crate type), `ffi/src/stream.rs` (new),
  `ffi/tests/swift/run.sh`, `ffi/tests/swift/stream/main.swift` (new), `ffi/tests/kotlin/run.sh`,
  `ffi/tests/kotlin/stream/StreamCases.kt` (new), `.github/workflows/ci.yml` (only a comment) and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Display state | reuse | relay-client/src/track_display.rs | `TrackDisplay`, `Artwork` and `PublicationDay` are the relay types of the ICY sync and the lines. |
| Live value payload | reuse | relay-client/src/live_value.rs | `LiveValuePayload` gives the dead block flag of the station identity. |
| URL parser | reuse | relay-client/Cargo.toml | The `url` crate resolves the variant URLs. |
| Stream crate | new | stream/src/lib.rs | Searched relay-client/src, search/src and the other crates of the workspace. The relay client takes the relay inputs, and no crate takes the player metadata and the HLS playlists. |
| Case file test | new | stream/tests/stream_cases.rs | Searched relay-client/tests/relay_cases.rs. It reads only the case folder of its crate, so the new test uses the same pattern for stream/cases. |
| Relay binding module | extend | ffi/src/relay.rs | Adds the conversion of `RelayValuePayload` to the crate type. |
| Stream binding module | new | ffi/src/stream.rs | Searched ffi/src. Each binding module exposes one subject. |
| Swift case runner | new | ffi/tests/swift/stream/main.swift | Searched ffi/tests/swift. Each runner runs one subject. |
| Kotlin case runner | new | ffi/tests/kotlin/stream/StreamCases.kt | Searched ffi/tests/kotlin. Each runner runs one subject. |

## Rules

- Keep each rule of the Swift code and each rule comment that names a Rainbrook ADR.
- No function of the crate or the binding has a path to a panic from an input that the app can give (R-IO-3).
  `IcySync` in the binding uses the value of a poisoned lock.
- The crate makes no network call, and has no thread, no timer and no async runtime (R-IO-1). It gives no
  commands, so it has no step function (R-IO-2).
- Each case has `name`, `owner` and `source`. `owner` is the Rainbrook ADR. `source` is the Swift test name.
- These Swift tests get no case:
  - `TrackLinesTests.testDateFormatGivesTheSameDayInEachTimeZone` and the date text part of
    `testSelectGivesTheDateTextOfTheRelayTrack`. The date text uses the locale, so it stays in the app. The
    publication day of the lines has a case.
  - `SegmentFrameTests.testWithSegmentFrameKeepsTheTextAndTheTitleAlone`. It tests a copy of a record, and the
    crate has no function for it.
  - The fourteen tests in `StationIdentityTests` that use `BoostPairing`. The boost subject is not in this task.

## Acceptance Criteria

Mechanical, proved by `cargo test -p musicindex-stream`, `ffi/tests/swift/run.sh`, `ffi/tests/kotlin/run.sh` and
the gate of `project-baseline`:

1. `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt -- --check` pass in
   the workspace.
2. The five case files exist. The Rust test, the Swift runner and the Kotlin runner give the same case count
   for each file. The two scripts exit with status 0.
3. When one expected value in a case file changes, the Rust test and the two runners fail. The main session
   does this check.
4. Each Swift test of the nine test files has a case, or this file names it with the reason.

Visual: none.

Operator choice: the crate is `musicindex-stream` and not `musicindex-relay-client`. The relay client takes the
relay inputs. This crate takes the player metadata and the HLS playlists, and the HLS parts have no relation to
the relay.

## Open Points

- The `url` crate resolves a variant URI with the WHATWG rules. Foundation `URL(string:relativeTo:)` uses
  different rules. For example, a backslash or a tab in the URI gives a different path. The capital letters and
  the percent encoding can also be different.
- `StationIdentity` keeps the image text as it is. Foundation `URL(string:)` gives no image for a text that it
  cannot read, and it percent-encodes a space.
- `SegmentFrame` uses `serde_json`, which stops at a nesting depth of 128. `JSONSerialization` accepts a deeper
  document.
- UniFFI 0.33 panics when it lowers a string of more than `i32::MAX` bytes. `icy_title_text` and
  `icy_title_icy_text` join two inputs, so two very long inputs can cause this panic (R-IO-3).
- The relay binding locks its mutex with `expect`. A poisoned lock causes a panic (R-IO-3).
- The binding exposes `IcySync` as an object that the app shares. The Swift type is a value that the app copies.

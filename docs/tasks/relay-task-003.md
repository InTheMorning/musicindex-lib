# Task 003: The Relay Display Payload

Owner: musicindex ADR 0117 R-CORE-1 and R-CORE-5, and musicindex ADR 0121 R-IO-1 and R-IO-3. The rules of the
subject are in the Rainbrook ADRs that the Swift code cites. The source is the brief
`research_notes/client-apps/relay-events-move-brief.md` at musicindex-research commit b391697, section "Step 1b".
The design is [the relay client plan](../plans/relay-client-plan.md). [Task 001](relay-task-001.md) and
[task 002](relay-task-002.md) made the crate and its binding.

## Goal

Port three Swift files of Rainbrook at commit b92c9bb into the crate `musicindex-relay-client`, and export them in
`musicindex-ffi`. The Swift and the Kotlin binding runners and the Rust test run the new case files.

## Files

- Read: the Swift sources in `~/build/xcode/rainbrook/Rainbrook/Core`: `TrackDisplay.swift`,
  `RemoteValueDisplay.swift` and `DisplayTiming.swift`. Read the tests `TrackDisplayTests.swift`,
  `RemoteValueDisplayTests.swift` and `DisplayTimingTests.swift` in `~/build/xcode/rainbrook/Tests/RainbrookCoreTests`.
  Read `relay-client/src/live_value.rs`, `relay-client/tests/relay_cases.rs`, `ffi/src/relay.rs`,
  `ffi/tests/swift/relay/main.swift` and `ffi/tests/kotlin/relay/RelayCases.kt` as the examples.
- Change: `relay-client/src/lib.rs`, `relay-client/src/live_value.rs` (only to share the web URL check),
  `relay-client/src/track_display.rs` (new), `relay-client/src/remote_value_display.rs` (new),
  `relay-client/src/display_timing.rs` (new), `relay-client/cases/track-display-cases.json` (new),
  `relay-client/cases/remote-value-display-cases.json` (new), `relay-client/cases/display-timing-cases.json` (new),
  `relay-client/tests/relay_cases.rs`, `ffi/src/relay.rs`, `ffi/tests/swift/relay/main.swift` and
  `ffi/tests/kotlin/relay/RelayCases.kt`. Do not change a different file. Do not change a file in a different
  repository.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Relay client crate | extend | relay-client/src/lib.rs | Adds three modules. |
| Payload decode error | reuse | relay-client/src/live_value.rs | `DecodeError` of the live value payload. |
| Web URL check | extend | relay-client/src/live_value.rs | The `image` check (`http` or `https` with a host) becomes one `pub(crate)` function that the three checks use. |
| URL parser | reuse | relay-client/Cargo.toml | The `url` crate. |
| Case file test | extend | relay-client/tests/relay_cases.rs | Adds a test for each new case file. |
| Binding module | extend | ffi/src/relay.rs | Adds the records and the functions. |
| Swift case runner | extend | ffi/tests/swift/relay/main.swift | Adds the new case files. |
| Kotlin case runner | extend | ffi/tests/kotlin/relay/RelayCases.kt | Adds the new case files. |

## The Port

`track_display.rs`:

- `decode_track_display(body: &[u8]) -> Result<Option<TrackDisplay>, DecodeError>` keeps each rule of
  `TrackDisplay.decode`. `{"track": null}` gives `Ok(None)`.
- `TrackDisplay` has `artist`, `title`, `artwork: Option<Artwork>`, `value: Option<ValueIdentity>`, `album`,
  `song_line`, `play_id`, `funding: Vec<SupportLink>` and `pub_date: Option<PublicationDay>`.
- `Artwork` is `Relay { sha256, mime }` or `Url { url }`. The URL is the text of the payload.
- `SupportLink` has `url`, `label` and `shown_text`. `shown_text` is the value of the Swift property `shownText`,
  because a UniFFI record has no computed property.
- `PublicationDay` has `year`, `month` and `day`. The Swift method `shownText(locale:)` formats a date with the
  locale. It stays in the app, and it gets no port.

`remote_value_display.rs`:

- `LiveBlockType` (`Music`, `Chapter`, `Podcast`, `Other`) and `LiveBlockSelection` (four booleans, with
  `includes` and `Default` that gives the Swift `defaults`).
- `block_type(payload: &[u8]) -> Option<LiveBlockType>`, `song_key(track: &TrackDisplay, block_type,
  selection: &LiveBlockSelection) -> String` and `remote_value_track(payload: &[u8]) -> Option<TrackDisplay>`
  keep each rule of `RemoteValueDisplay`.

`display_timing.rs`:

- `MAXIMUM_DISPLAY_DELAY_SECONDS` (60) and `display_delay_milliseconds(buffered_ahead: f64) -> u64` keep the rule
  of `DisplayTiming.delay`. The result is the Swift duration in whole milliseconds.

The binding:

- Records `RelayTrackDisplay`, `RelayValueIdentity`, `RelaySupportLink`, `RelayPublicationDay`, the enum
  `RelayArtwork`, the enum `RelayBlockType` and the record `RelayBlockSelection`.
- Functions `decode_track_display(body) -> Result<Option<RelayTrackDisplay>, RelayError>` (the error is
  `InvalidPayload`), `relay_block_type(payload) -> Option<RelayBlockType>`,
  `relay_song_key(track, block_type, selection) -> String`, `remote_value_track(payload) -> Option<RelayTrackDisplay>`
  and `display_delay_milliseconds(buffered_ahead) -> u64`.

## Rules

- Keep each rule of the Swift code. The `url` crate and `URL(string:)` can give different results. For each case
  of the Swift tests, keep the Swift result. Write a comment that names each difference.
- No function of the crate or the binding has a path to a panic from an input that the app can give (R-IO-3).
  In a bound path, do not use `unwrap` or `expect`. Do not use an index that can be out of range. Do not use an
  `as` cast that can lose a value. The crate makes no network call (R-IO-1).
- Each public item has a doc comment that names the Rainbrook ADR of the Swift comment.
- Each case has `name`, `owner` and `source`. `owner` is the Rainbrook ADR. `source` is the Swift test name. Give
  each Swift test of the three test files one case or more. Use the input and the expected value of the test.
- When a test cannot become a case, add it to the list in the report with the reason. The test of
  `PublicationDay.shownText(locale:)` gets no case.
- The Rust test, the Swift runner and the Kotlin runner run each of the three new case files. They fail when a
  section of a file is empty. Each runner prints one line for each case file with its case count.
- Use the skill `/home/citizen/.agents/skills/rust-skills/rust-dev/SKILL.md` for the Rust code.
- Write each comment and the report in Simplified Technical English. The skill is
  `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Do not commit. The main session reads the diff, runs the checks and makes the commit.

## Acceptance Criteria

Mechanical, proved by `cargo test -p musicindex-relay-client`, `ffi/tests/swift/run.sh`,
`ffi/tests/kotlin/run.sh` and the gate of `project-baseline`:

1. `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt -- --check` pass in
   the workspace.
2. The three new case files exist. The Rust test, the Swift runner and the Kotlin runner give the same case count
   for each file. The two scripts exit with status 0.
3. When one expected value in a new case file changes, the Rust test and the two scripts fail. The main
   session does this check.
4. The report gives the case count of each new file, and the list of Swift tests with no case and the reason.

Visual: none.

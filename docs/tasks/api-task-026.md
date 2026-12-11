# Task 026: The Player Screen And The Relay Display Session

Owner: musicindex ADR 0117 R-CORE-1 items 4 and 5, ADR 0121 R-IO-1 and ADR 0125 R-VIEW-1. Rainbrook ADR 0014 (the
status of the player screen), ADR 0021 (waiting for the network), ADR 0035 (the transport, the seek and the HLS
window) and ADR 0048 item 40 (the source name) give the player screen. musicindex ADR 0085 R-DATE-1 gives the time
text. Rainbrook ADR 0008, ADR 0011, ADR 0018 and ADR 0028 rule 13 give the relay display session.

The request is from the orchestrator session on 2026-12-11. The brief is
`research_notes/client-apps/queue-and-player-lib-brief.md` in `../musicindex-research` at commit `3905bf5`. This task
does item 6 of the brief and the player screen part of item 2. Task 025 does the queue, the end action, the play
count and the playback log.

The Swift sources are in Rainbrook `226681e`: `Rainbrook/Core/PlayerScreenModel.swift` (without `TrackActions` and
`ManualBoostTarget`), `Rainbrook/Core/TransportModel.swift` (without `previous` and `next`, which task 025 moved),
`Rainbrook/Core/PlaybackState.swift`, `Rainbrook/Core/PlayTimeText.swift`, and `Rainbrook/TrackInfoModel.swift`
lines 504 to 589 and 790 to 932. The Kotlin source is
`app/src/main/java/org/rainbrook/rainbrook/relay/TrackDisplayModel.kt` in `../rainbrook-android` at `0348856`.

## Goal

The crate gives the player screen state and the relay display session. Rainbrook and Rainbrook for Android use the
binding. The apps keep the audio players, the timers, the audio clock and the overlays of the live item, the station
identity and the queue item.

## Files

- New in `api/`: `src/player/screen.rs`, `src/player/transport.rs` and `src/player/play_time.rs`. Change
  `src/player.rs` and `api/Cargo.toml` (add `musicindex-stream = { path = "../stream" }`).
- New in `stream/`: `src/display_session.rs` and `cases/display-session-cases.json`. Change `src/lib.rs` and the
  case test of the crate.
- New case files in `api/cases/player/`: `screen-cases.json`, `transport-cases.json` and `play-time-cases.json`.
  Change `api/tests/player_cases.rs`.
- Change in `ffi/`: `src/player.rs`, `src/stream.rs`, `tests/swift/player/main.swift`,
  `tests/swift/stream/main.swift`, `tests/kotlin/player/PlayerCases.kt` and `tests/kotlin/stream/StreamCases.kt`.
- Write only `## Result` in this file. Do not change `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| ICY sync | reuse | stream/src/icy_sync.rs | `IcySync` holds the relay states and selects the lines. The session calls it. |
| Track lines | reuse | stream/src/track_lines.rs | `TrackLines::select` gives the lines without ICY. |
| HLS window | reuse | stream/src/hls_window.rs | `HlsWindow` gives the clamp, the distance and `shows_go_live` of the window row. |
| Track display decode | reuse | relay-client/src/track_display.rs | `decode_track_display` reads a snapshot body and an event body. |
| Display delay | reuse | relay-client/src/display_timing.rs | `display_delay_milliseconds` gives the delay of a streamed state. |
| Relay updates | reuse | relay-client/src/event_stream.rs | `EventStreamUpdate` is the input of the session. |
| Artwork URL | reuse | relay-client/src/event.rs | `artwork_url` gives the URL of a relay artwork hash. |
| Live tab row | reuse | api/src/live_tab.rs | `LiveTabRow` gives the show and the episode of the source name. |
| Model lock of a binding | reuse | ffi/src/lib.rs | `crate::lock` gives the model of a binding object. |
| Player screen and display session | new | api/src/player/ and stream/src/ | Searched api/src, stream/src, relay-client/src and ffi/src on 2026-12-11. No screen state, transport table, time text or display session exists. |

## Design

### The play state: `PlaybackState`

An enum with `Stopped`, `Connecting`, `Playing`, `Paused`, `Interrupted` and `Failed { message }`. The methods are
`status_text`, `can_stop` and `error_message`, with the values of `PlaybackState.swift`.

### The transport: `TransportSource`

An enum with `IcecastStation`, `HlsStation` and `Track`. The functions give the values of `TransportModel.swift`:
`lock_commands` (a list in the sequence of the Swift enum `LockCommand`), `previous_next`, `seek_range`, `has_window`
and `main_control(state)`. The constant `SKIP_BACKWARD_SECONDS` is 15. Use the restart threshold of task 025. Do not
write a second constant.

### The time text: `play_time`

`text(seconds)`, `behind_live(seconds)` and `spoken(seconds)` give the text of `PlayTimeText.swift`. A negative or
not finite value gives "0:00" and "0 seconds".

### The player screen: `player_screen`

`player_screen(input) -> PlayerScreenView` is a function with no state. The input has the fields `state`,
`has_saved_stream`, `waiting_for_network`, `source`, `window` (an optional `HlsWindow` of `musicindex-stream`),
`position` and `duration_seconds`. The view has `status`, `control`, `is_control_enabled`, `is_connecting`,
`window_row` and `seek_row`, with the rules of the Swift `init` in the same sequence.

- `WindowRow` has `start`, `latest_position`, `position`, `bar_position`, `behind_live`, `spoken_behind_live` and
  `shows_go_live`.
- `SeekRow` has `elapsed`, `remaining`, `spoken_value` and `fraction`.
- The constants `WAITING_FOR_NETWORK_STATUS` ("Waiting for the network") and `NO_STATION_STATUS` ("Add a station in
  Settings") are public.

`source_name(live_item, queue_context_title, station_name, app_name) -> SourceName` gives `title` and `subtitle`. The
Swift function gives "Rainbrook" when no source has a name. The crate takes the app name from the app.

### The relay display session: `DisplaySession`

`stream/src/display_session.rs` holds the session of one playback. It replaces `TrackDisplayModel.kt` and the relay
part of `TrackInfoModel.swift`. The crate has no timer. It gives a wait to the app, and the app gives the fire back.

- `DisplaySession::new(event: RelayEvent)`. The event gives the artwork URL.
- `update(DisplayEvent) -> DisplayResult`. `DisplayEvent` has three variants:
  - `Relay { update: EventStreamUpdate, buffered_ahead_seconds: f64 }`
  - `IcyText(IcyText)`
  - `Fire { id: u64 }`
- `DisplayResult` has `waits: Vec<DisplayWait { id, milliseconds }>` and `changed: bool`. `changed` is true when
  `view().shown` changed.
- `view() -> DisplayView` gives `shown` (an optional `ShownTrack { artist, title, artwork_url }`), `has_icy`,
  `relay_track` (the relay track that the sync selects, for the boost of the app), `lines` (the optional
  `TrackLines` of the selection, before the overlays of the app) and `value_ended` (the value end of the selected
  track).

Apply the decisions of the Kotlin `update` and `icyText` in the same sequence:

1. `Snapshot`: decode the body. A bad body changes nothing. Give the track to `receive(track, false)`. With ICY,
   show again. Without ICY, cancel each wait and set the timed track.
2. `Event`: decode the data. A bad body changes nothing. The delay is `display_delay_milliseconds(buffered_ahead)`.
   `held = receive(track, has_icy)`. With ICY, a held value end gets a wait, and the session shows again. Without
   ICY, the timed track gets a wait.
3. `Replay`: decode, `receive(track, false)`, and with ICY show again.
4. `Status(Stopped(NotFound | NotReserved))`: cancel each wait, `clear_states`, and set no timed track.
   `Status(Waiting)` without ICY: cancel each wait and set no timed track. Each other status changes nothing.
5. `IcyText`: `receive_icy_text`. The first ICY text cancels each wait. Then show again.
6. `Fire { id }`: an unknown or cancelled id changes nothing. A fire of a timed track sets that track and removes
   each older wait of a timed track, as `firePendingApply` of the Swift app does. A fire of a value end calls
   `release_value_end` and shows again when it gives true.
7. The selection: with ICY, no lines when the sync has no relay track and no ICY track, else `sync.lines()`.
   Without ICY, `TrackLines::select(timed, None)`. The artwork is the relay URL of the hash, the payload URL, or
   none.

Operator choice: the Kotlin app fires each wait alone, so an older wait that fires after a newer one shows the older
track. The crate uses the Swift rule. Report this in `## Result`.

The binding object `DisplaySession` in `ffi/src/stream.rs` takes the binding types `RelayUpdate`, `IcyText` and
`RelayEvent`. The app closes the session when the playback stops.

### Binding

`ffi/src/player.rs` exports `PlaybackState`, `TransportSource` and its functions, the time text functions,
`player_screen`, `source_name` and the two status constants as functions. The window of the input is the binding
object `HlsWindow`. Follow the form of `ffi/src/api.rs`. The binding has no rule of its own.

## Rules For The Implementer

- Read each Swift source, the Kotlin source and each test of the list below before you write code. Keep each rule.
- Use the `rust-dev` rules. Keep the code small. Use no `unwrap` outside the tests.
- If a choice is not in this file and it changes the API, stop and report it.
- Write each comment and the `## Result` text in ASD-STE100. Read `~/.agents/skills/asd-ste100/SKILL.md` first.
- Do not commit.

## Acceptance Criteria

Mechanical:

1. `api/cases/player/transport-cases.json` gives each value of each source, each main control and the two
   constants.
2. `api/cases/player/play-time-cases.json` gives each example of `PlayTimeTextTests`, a value of more than one hour,
   a negative value and a value that is not finite.
3. `api/cases/player/screen-cases.json` covers each status, the control and its enabled state, the pulse, the
   window row at the offset and behind the threshold, a paused position before the window, the seek row with a bad
   time, and each source name case.
4. `stream/cases/display-session-cases.json` has one case for each test of `TrackDisplayModelTest.kt` (24) in
   `../rainbrook-android/app/src/test/java/org/rainbrook/rainbrook/relay/`. Each case gives the inputs, the waits,
   the fires and the `shown` value after each step. Each `shown` value is the same as the value of the Kotlin test.
   Also add a case for an older wait that fires after a newer one.
5. Each test of `PlayerScreenModelTests` (34), `TransportModelTests` (the tests that task 025 did not map),
   `PlayTimeTextTests` (3), `BoostBeforeIcyTests` (4) and `JingleReplayTests` (7) has a case, or a reason that it
   stays in Swift. `## Result` gives a table with each test name and its case name or its reason. The Swift tests are
   in `../xcode/rainbrook/Tests/RainbrookCoreTests/`.
6. The Rust test, `ffi/tests/swift/player/main.swift`, `ffi/tests/swift/stream/main.swift`,
   `ffi/tests/kotlin/player/PlayerCases.kt` and `ffi/tests/kotlin/stream/StreamCases.kt` read each new case file and
   compare each result and each complete view.
7. `cargo tree -p musicindex-api -e normal` and `cargo tree -p musicindex-stream -e normal` show no HTTP client.
8. The gate passes: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt -- --check`,
   `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`.

Visual: none in this repository.

## Result


The crate gives the player screen, transport values, time text and relay display session.
The Swift and Kotlin bindings expose the same rules.
The apps keep their audio players, clocks, timers and display overlays.

Operator decision: a newer timed apply removes earlier timed applies, as Swift does.
An older wait cannot put an earlier track on screen after a newer timed apply.
This changes the Kotlin behavior described in the task.

The code reuses `IcySync`, `TrackLines`, `HlsWindow`, the relay decoder, the display delay, the artwork URL and `LiveTabRow`.
The binding reuses `crate::lock`.
The new components are the screen values, transport values, time text and display session.
The queue reads `RESTART_THRESHOLD_SECONDS` in place of its earlier literal.
`Cargo.lock` records the new `musicindex-stream` dependency of `musicindex-api`.

The case files contain 131 screen cases, 18 transport cases, 14 time cases and 35 display session cases.
Each runner compares the complete results and views.
Each selected relay track must equal the complete decoded case track.
The three close cases check the app adapter, which stops inputs after session closure.
The crate has no close event. The app ends the session with its playback.

The binding functions are `player_screen`, `player_seek_row`, `source_name`, `playback_status_text`, `playback_can_stop` and `playback_error_message`.
The transport functions have the prefix `transport_`, and the time functions have the prefix `play_time_`.
The binding also gives the two status constants and two transport constants as functions.
The `DisplaySession` object gives `update` and `view`.

The new Swift player cases compare numbers with an absolute tolerance of `1e-12`.
The earlier player cases still compare numbers exactly.
All Boolean, text, array and object checks stay exact.

| Check | Result |
| --- | --- |
| `cargo build` | Pass |
| `cargo test` | Pass |
| `cargo clippy --all-targets -- -D warnings` | Pass |
| `cargo fmt -- --check` | Pass |
| `ffi/tests/swift/run.sh` | Pass |
| `ffi/tests/kotlin/run.sh` | Pass |
| Final Rust player and stream cases | Pass |
| Final Kotlin player cases | Pass |
| New documentation examples | Pass |
| Normal dependency trees of `musicindex-api` and `musicindex-stream` | No HTTP client |
| Base component guard and `git diff --check` | Pass |

### Swift Test Map

The screen cases are in `api/cases/player/screen-cases.json`.
The transport and time cases are in the adjacent case files.
The display session cases are in `stream/cases/display-session-cases.json`.
Each row below names the initial test.
An explanation identifies a test that stays in Swift.

| Swift test | Case or explanation |
| --- | --- |
| `PlayerScreenModelTests.testLiveSourceNameWithShowTakesPriorityOverQueueAndStation` | `source-live-show` |
| `PlayerScreenModelTests.testLiveSourceNameWithoutShowHasOnlyEpisode` | `source-live-missing-show`, `source-live-empty-show` |
| `PlayerScreenModelTests.testQueueSourceNameTakesPriorityOverStation` | `source-queue` |
| `PlayerScreenModelTests.testStationSourceNameHasNoSubtitle` | `source-station` |
| `PlayerScreenModelTests.testMissingSourceNameUsesRainbrook` | `source-missing`, `source-empty`, `source-app-name` |
| `PlayerScreenModelTests.testStoppedAndFailedStatesShowPlay` | `icecast_station stopped saved True waiting False`, `icecast_station failed saved True waiting False` |
| `PlayerScreenModelTests.testActiveStatesShowStop` | `icecast_station connecting saved True waiting False`, `icecast_station playing saved True waiting False`, `icecast_station interrupted saved True waiting False` |
| `PlayerScreenModelTests.testPlayIsDisabledWithoutSavedStream` | `icecast_station stopped saved False waiting False` |
| `PlayerScreenModelTests.testFailedStateShowsErrorMessage` | `icecast_station failed saved True waiting False` |
| `PlayerScreenModelTests.testStoppedAndPlayingWithSavedStreamShowNoStatus` | `icecast_station stopped saved True waiting False`, `icecast_station playing saved True waiting False` |
| `PlayerScreenModelTests.testInterruptedShowsStatus` | `icecast_station interrupted saved True waiting False` |
| `PlayerScreenModelTests.testDropWithNoPathShowsWaitingForNetwork` | `icecast_station connecting saved True waiting True` |
| `PlayerScreenModelTests.testConnectingWithPathShowsNoStatusAndPulses` | `icecast_station connecting saved True waiting False` |
| `PlayerScreenModelTests.testConnectingWithNoPathDoesNotPulse` | `icecast_station connecting saved True waiting True` |
| `PlayerScreenModelTests.testOtherStatesDoNotPulse` | The `icecast_station` cases for stopped, playing, paused, interrupted and failed states. |
| `PlayerScreenModelTests.testPlayingIgnoresWaitingForNetwork` | `icecast_station playing saved True waiting True` |
| `PlayerScreenModelTests.testHLSStationShowsPauseWhilePlayingAndPlayWhilePaused` | The `hls_station` cases for playing, connecting and paused states. |
| `PlayerScreenModelTests.testIcecastStationKeepsStop` | `icecast_station playing saved True waiting False` |
| `PlayerScreenModelTests.testIcecastStationShowsNoWindowRowWithAWindow` | `window icecast_station playing 1090` |
| `PlayerScreenModelTests.testHLSStationWithNoSeekRangeShowsNoWindowRow` | `hls_station playing saved True waiting False` |
| `PlayerScreenModelTests.testStoppedHLSStationShowsNoWindowRow` | `window hls_station stopped 1090` |
| `PlayerScreenModelTests.testWindowRowAtTheOffsetShowsNoDistance` | `window hls_station playing 1090` |
| `PlayerScreenModelTests.testWindowRowBehindTheThresholdShowsDistanceAndGoLive` | `window hls_station paused 1055` |
| `PlayerScreenModelTests.testPausedPositionBeforeTheWindowKeepsTheBarAtTheStart` | `window hls_station paused 900` |
| `PlayerScreenModelTests.testTrackSeekRowTimesAndFraction` | `seek row 65 200`, `seek row 0 200`, `seek row 250 200`, `seek row 3665 7400` |
| `PlayerScreenModelTests.testTrackSeekRowClampsInvalidTimes` | The `seek row` cases with NaN, infinity, negative times and zero duration. |
| `PlayerScreenModelTests.testOnlyTrackWithDurationShowsSeekRow` | The `seek` cases for each source, state and duration. |
| `PlayerScreenModelTests.testRoutesWithNoFundingGiveBoostOnAndSupportLinksOff` | Swift keeps this test. `TrackActions` and `ManualBoostTarget` are not part of this task. |
| `PlayerScreenModelTests.testFundingWithNoPayableRoutesGivesSupportLinksOnAndBoostOff` | Swift keeps this test. `TrackActions` and `ManualBoostTarget` are not part of this task. |
| `PlayerScreenModelTests.testTrackChangeChangesBothStatesInOneValue` | Swift keeps this test. `TrackActions` and `ManualBoostTarget` are not part of this task. |
| `PlayerScreenModelTests.testEndedValueBlockTurnsOffBothButtons` | Swift keeps this test. `TrackActions` and `ManualBoostTarget` are not part of this task. |
| `PlayerScreenModelTests.testOnDemandPlayWithPayableValueGivesBoostOn` | Swift keeps this test. `TrackActions` and `ManualBoostTarget` are not part of this task. |
| `PlayerScreenModelTests.testOnDemandPlayWithNoPayableValueGivesBoostOff` | Swift keeps this test. `TrackActions` and `ManualBoostTarget` are not part of this task. |
| `PlayerScreenModelTests.testNoTrackGivesBothButtonsOff` | Swift keeps this test. `TrackActions` and `ManualBoostTarget` are not part of this task. |
| `TransportModelTests.testIcecastControlsAndCommands` | `icecast_station` cases in `transport-cases.json` |
| `TransportModelTests.testHLSControlsAndCommands` | `hls_station` cases in `transport-cases.json` |
| `TransportModelTests.testIcecastSourceValues` | `icecast_station` cases in `transport-cases.json` |
| `TransportModelTests.testHLSSourceValues` | `hls_station` cases in `transport-cases.json` |
| `TransportModelTests.testTrackSourceValues` | `track` cases in `transport-cases.json` |
| `TransportModelTests.testPreviousUsesThreeSecondThresholdAndHistory` | Task 025: `previous-threshold` in `queue-cases.json`. |
| `TransportModelTests.testPreviousWithEmptyHistoryRestarts` | Task 025: `previous-threshold` in `queue-cases.json`. |
| `TransportModelTests.testPreviousFromUpNextRestoresContextPosition` | Task 025: `previous-restores-position` in `queue-cases.json`. |
| `TransportModelTests.testNextAtEndKeepsLastItemCurrent` | Task 025: `end-keeps-current` in `queue-cases.json`. |
| `PlayTimeTextTests.testDurationTextExamples` | `time 0`, `time 65`, `time 600`, `time 3600`, `time 3725.9`, `time -Infinity` |
| `PlayTimeTextTests.testBehindLiveText` | `time 65` |
| `PlayTimeTextTests.testSpokenTextExamples` | `time 65`, `time 1`, `time 0`, `time 3725`, `time 120` |
| `BoostBeforeIcyTests.testWithoutIcyThePayableRelayTrackIsTheBoostTarget` | `snapshotShowsTheTrackImmediately` covers selection. Swift keeps the payment pairing assertion. |
| `BoostBeforeIcyTests.testWithoutIcyTheDeadBlockIsNoBoostTarget` | Swift keeps this test. Payment pairing is not part of this task. |
| `BoostBeforeIcyTests.testWithIcyTheTrackThatTheIcyTextSelectsWins` | `afterTheFirstIcyTextTheIcyTextReleasesTheState` |
| `BoostBeforeIcyTests.testRelayTracksBeforeTheFirstIcyTextStartNoAutoBoost` | Swift keeps this test. The automatic boost trigger is not part of this task. |
| `JingleReplayTests.testTheJingleOf20261125ShowsTheStationLinesAndNoManualTarget` | Swift keeps this test. The station overlay and payment pairing stay in the app. |
| `JingleReplayTests.testTheDisplayStateBeforeTheDeadBlockGivesTheSameResult` | Swift keeps this test. The station overlay and payment pairing stay in the app. |
| `JingleReplayTests.testTheDeadBlockWithAReservedHostGivesTheSameResult` | Swift keeps this test. The station overlay and payment pairing stay in the app. |
| `JingleReplayTests.testOnHlsTheStationLinesWaitForThePlayTime` | `valueEndWaitsForAudio` covers the delay. Swift keeps the station overlay and payment assertions. |
| `JingleReplayTests.testTheDeadBlockAloneStopsTheManualBoostWhenItsAudioPlays` | Swift keeps this test. It checks payment pairing without a display state. |
| `JingleReplayTests.testANewStreamTitleCancelsTheHeldValueEnd` | `newIcyTextCancelsHeldValueEnd` |
| `JingleReplayTests.testANewValueBlockCancelsTheHeldValueEnd` | `newValueBlockCancelsHeldValueEnd` |

### Kotlin Test Map

Each of the 24 tests in `TrackDisplayModelTest.kt` has a case with the same name.
The three close cases check the app adapter because the app owns session closure.
The case `newerTimedApplyRemovesOlderTimedApplies` checks the Swift rule for waits that fire out of sequence.

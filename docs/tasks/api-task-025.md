# Task 025: The Playback Queue, The End Action, The Play Count And The Playback Log

Owner: musicindex ADR 0117 R-CORE-1 items 4 and 5, ADR 0121 R-IO-1 and ADR 0125 R-VIEW-1. Rainbrook ADR 0034
(the queue), ADR 0035 (previous and next), ADR 0047 (the play count) and ADR 0022 (the playback log) give the
behavior.

The request is from the orchestrator session on 2026-12-11. The brief is
`research_notes/client-apps/queue-and-player-lib-brief.md` in `../musicindex-research` at commit `3905bf5`. This task
does items 1 to 5 and 7 of the brief. Task 026 does the player screen and the relay display session.

The Swift sources are in Rainbrook `226681e`, folder `../xcode/rainbrook/Rainbrook/Core/`: `PlaybackQueue.swift`,
`TransportModel.swift` (the functions `previous` and `next`), `QueueSettings.swift`, `OnDemandPlays.swift`,
`PlayedAudio.swift` and `PlaybackLog.swift`. `RadioPlayer.swift` lines 302 to 344 apply the end action.

## Goal

The crate holds the queue, the end action, the play count of an on-demand item and the playback log. Rainbrook and
Rainbrook for Android use the binding. The apps keep the audio players, the timers, the files and the settings stores.

## Files

- New in `api/`: `src/player.rs` and the folder `src/player/` with `queue.rs`, `end_action.rs`, `on_demand.rs` and
  `log.rs`. New case files in `cases/player/`, and the test `tests/player_cases.rs`.
- Change: `api/src/lib.rs`.
- New in `ffi/`: `src/player.rs`, `tests/swift/player/main.swift` and `tests/kotlin/player/PlayerCases.kt`.
- Change in `ffi/`: `src/lib.rs`, `tests/swift/run.sh` and `tests/kotlin/run.sh`.
- This file: write only the section `## Result`.
- Do not change `AGENTS.md`. Do not change a file in a different repository. Do not commit.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Playable item of a page | reuse | api/src/feed_page.rs | `FeedPageItem` gives the fields of a queue item. `queue_item` makes one from it. |
| Stored JSON numbers | reuse | api/Cargo.toml | `serde_json` has `float_roundtrip`, so a stored number stays the same. |
| Model lock of a binding | reuse | ffi/src/lib.rs | `crate::lock` gives the model of a binding object. |
| Case runner form | reuse | ffi/tests/swift/api/main.swift | Use the same JSON helpers. The Kotlin form is in `ffi/tests/kotlin/api/ApiCases.kt`. |
| Queue, end action, play count and log | new | api/src/player/ | Searched api/src, stream/src, relay-client/src and ffi/src on 2026-12-11. No queue, queue item, play count or log type exists. |

## Design

Each model has the form of ADR 0125: `new()`, `update(event)` with a result, and `view()`. The model reads no clock,
makes no random value and reads no file. The app gives each identity and each time.

### The queue: `PlaybackQueue`

Types:

- `QueueItem { id: String, feed_guid, track_guid, title, artist: Option<String>, image_url: Option<String>,
  audio_url: String, duration_seconds: Option<f64> }`. The app gives `id`. Rainbrook gives a UUID text. A copy for Up
  Next has a new `id` from the app (Swift `withNewID`).
- `pub fn queue_item(item: &FeedPageItem, id: String) -> QueueItem`. `duration_seconds` is `duration_secs` as `f64`.
- `IndexedQueueItem { index: u32, item: QueueItem }`. `QueueOrigin`: `Context`, `UpNext`.
- `QueueEvent`:
  - `StartContext { items, index: u32, title: Option<String> }`: Swift `startContext`.
  - `PlayNext { items }` and `AddToQueue { items }`: the list goes first or last in Up Next, in list sequence.
  - `MoveUpNext { from: Vec<u32>, to: u32 }`: Swift `moveUpNext`.
  - `RemoveUpNext { at: Vec<u32> }` and `ClearUpNext`: the result is `Removed` with each removed item and its index
    before the removal, in index sequence. The app keeps this list for the undo of `PillModel`.
  - `RestoreUpNext { items: Vec<IndexedQueueItem> }`: Swift `restoreUpNext`. It skips the current item and an `id`
    that Up Next has.
  - `Previous { position_seconds: f64 }`: Swift `TransportModel.previous` with the threshold of 3 seconds.
  - `Next { end_action: QueueEndAction, has_station: bool }`: Swift `TransportModel.next` and `RadioPlayer.nextTrack`.
    At the end of the queue: `PlayStation` with a station gives `PlayStation` and the queue does not change.
    `RepeatContext` restarts the context and gives `Play`. Each other case gives `Cue` with the first item of the
    context. An empty context gives `EndOfQueue` ([api task 066](api-task-066.md) changes this item).
  - `SetResumeSeconds { seconds: f64 }`.
- `QueueResult`: `None`, `Removed { items }`, `Play { item }`, `Restart`, `PlayStation`, `Cue { item }`, `EndOfQueue`.
  `Previous` and `Next` with no current item give `None`, as `RadioPlayer` does.
- `QueueView { context, context_title, context_position: Option<u32>, up_next, history, current, current_origin,
  resume_seconds }`. `history` is newest first, at most 50 items.

The private state and each rule are the same as in `PlaybackQueue.swift`, also `contextID` and the history entries.

### The stored queue

- `PlaybackQueue::read(bytes: &[u8]) -> Result<PlaybackQueue, QueueReadError>` and `PlaybackQueue::to_json(&self) ->
  Vec<u8>`.
- Use the key names of the Swift encoder: `context`, `contextTitle`, `contextPosition`, `contextID`, `upNext`,
  `historyEntries`, `current`, `currentOrigin` and `resumeSeconds`. A history entry has `item`, `origin`,
  `contextPosition` and `contextID`. A queue item has `id`, `feedGuid`, `trackGuid`, `title`, `artist`, `imageURL`,
  `audioURL` and `durationSeconds`. `currentOrigin` and `origin` are `context` or `upNext`.
- The read accepts the same files as the Swift decoder. A key of an `Optional` Swift property can be missing. Each other
  key is necessary, and a missing one gives an error. The write omits each `None` value, as the Swift encoder does.
- The binding constructor `PlaybackQueue.read(bytes)` gives an empty queue for a bad file, as
  `PlaybackQueueFileStore.load` does. Give also a function that gives the error, for the tests.

Make two fixtures with the Swift encoder on Linux, with no personal data:

1. Copy `QueueItem`, `QueueOrigin`, `PlaybackQueue` and its `HistoryEntry` from Rainbrook `226681e` into a temporary
   Swift file outside the repository. Remove the property `cover` and `PlaybackQueueFileStore`, because they need
   app types.
2. Make a queue with a context title, Up Next, a history from two contexts and a resume time. Encode it with
   `JSONEncoder()` and no options. Write `api/cases/player/queue/iphone-queue.json`.
3. Make a second queue with no context title and no current item. Write
   `api/cases/player/queue/iphone-queue-no-context-title.json`.
4. Record the commands in `## Result`. Do not add the Swift file to the repository.

A case reads each fixture and compares the complete view. A case also writes the queue and reads it again.

### The end action: `QueueEndAction`

- `Stop`, `PlayStation`, `RepeatContext`. The stored texts are `stop`, `playStation` and `repeatContext`. The labels
  are "Stop", "Play selected station" and "Repeat".
- `pub fn queue_end_action_setting(stored: Option<String>, then_play_station: bool) -> QueueEndActionSetting`.
  `stored` is the value of `rainbrook.queue.endAction`, or `None` when the key is missing. A value of a different type
  is `Some("")`. The result has `action`, `write: Option<String>` and `remove_then_play_station: bool`.
- With a stored value, the action is the parsed text, or `Stop` for an unknown text, and nothing is written. With no
  stored value, the action comes from the old Boolean, `write` is its text and `remove_then_play_station` is true.
- Give the two keys as constants.

### The play count: `OnDemandPlays`

Copy the rules of `OnDemandPlays.swift` and `PlayedAudio.swift`:

- `OnDemandEvent`: `Start { item_id, play_id, duration_seconds: Option<f64>, position: f64 }`, `Played { position }`,
  `Pause`, `Seek { position }`, `Leave { ended: bool }`, `TakeBoostMoment { minimum_play_seconds: i64 }`.
  The app gives `play_id`. A `Start` for the same item ignores `play_id`.
- `OnDemandResult`: `None`, `Left { moment: PlayMoment }`, `BoostMoment`. `Start` of a different item gives the moment
  of the play that it leaves.
- `PlayMoment { play_id, item_id, played_seconds, duration_seconds }`.
- `OnDemandView { current: Option<CurrentPlay> }`, with `play_id`, `item_id`, `played_seconds`, `duration_seconds` and
  `boosted`.
- `pub fn boost_threshold_seconds(duration_seconds: Option<f64>, minimum_play_seconds: i64) -> f64`.

### The playback log: `PlaybackLog`

- `LogEntry { date: f64, text: String }`. `date` is the number of the Swift encoder: seconds from
  2001-01-01T00:00:00Z. Android gives `System.currentTimeMillis() / 1000.0 - 978307200.0`. Write this in the doc
  comment.
- `LogEvent`: `Add { entry }`, `Clear`. The log keeps the last 500 entries, oldest first.
- `PlaybackLog::read(bytes) -> Result<..>` reads the JSON array of `playback-log.json` and keeps the last 500.
  `to_json()` writes the same form.
- `text()` gives one line for each entry: the UTC time in ISO 8601 with milliseconds, a space, the text. Example:
  `2026-12-11T17:14:16.123Z Started`. Make the values of the text cases with `ISO8601DateFormatter` and the options
  `.withInternetDateTime` and `.withFractionalSeconds` in Swift on Linux. Write the date code without a new
  dependency.

### Binding

`ffi/src/player.rs` exports the types, the objects `PlaybackQueue`, `OnDemandPlays` and `PlaybackLog`, and the
functions `queue_item`, `queue_end_action_setting`, `queue_end_action_text`, `queue_end_action_label` and
`boost_threshold_seconds`. Follow the form of `ffi/src/api.rs`. The binding has no rule of its own. A doc comment of
each public type, variant and field states what the app does with it.

## Rules For The Implementer

- Read each Swift source and each Swift test of the list below before you write code. Keep each Swift rule.
- Use the `rust-dev` rules. Keep the code small. Use no `unwrap` outside the tests.
- If a choice is not in this file and it changes the API, stop and report it.
- Write each comment and the `## Result` text in ASD-STE100. Read `~/.agents/skills/asd-ste100/SKILL.md` first.
- Do not commit.

## Acceptance Criteria

Mechanical:

1. `api/cases/player/queue-cases.json` covers each `QueueEvent`, the history limit of 50, `Previous` at the start of
   the history, `Previous` after 3 seconds, a history item from an earlier context, the three end actions, the undo
   of one removal and of **Clear** with `RestoreUpNext`, and a restore that skips the current item and a repeated
   `id`.
2. A case reads `iphone-queue.json` and `iphone-queue-no-context-title.json` and gives the complete view. A file with
   a missing necessary key gives an error. A write and a read give the same view.
3. `api/cases/player/end-action-cases.json` covers a stored text, an unknown text, the move of `true` and of `false`,
   and the labels.
4. `api/cases/player/on-demand-cases.json` covers the count after a seek and after a pause, a step of more than 5
   seconds, the end of a play, a second `Start` of the same item, and the boost moment with each threshold case.
5. `api/cases/player/log-cases.json` covers the limit of 500, `Clear`, the text, a read with more than 500 entries,
   and a write and a read.
6. Each test of `PlaybackQueueTests` (20), `QueueSettingsTests` (4), `OnDemandPlaysTests` (3), `PlayedAudioTests`
   (9), `PlaybackLogTests` (5) and the `previous` and `next` tests of `TransportModelTests` has a case. `## Result`
   gives a table with each test name and its case name, or the reason that it stays in Swift. The tests are in
   `../xcode/rainbrook/Tests/RainbrookCoreTests/`.
7. `api/tests/player_cases.rs`, `ffi/tests/swift/player/main.swift` and `ffi/tests/kotlin/player/PlayerCases.kt` read
   each case file and compare each result and each complete view.
8. `cargo tree -p musicindex-api -e normal` shows no HTTP client.
9. The gate passes: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt -- --check`,
   `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`.

Visual: none in this repository.

## Result

Implemented the queue, the end setting, the play counter and the playback log in `api/src/player/`.
The binding exposes the three model objects and the requested functions in `ffi/src/player.rs`.
`queue_read_error` gives the queue decoder error. The queue binding constructor returns an empty queue for invalid bytes.
The log binding constructor reports a `PlaybackReadError` for invalid bytes.

The code reuses `FeedPageItem`, `serde_json` with `float_roundtrip`, and `crate::lock`.
The models have no audio player, file operation, clock, timer or random identity source.
`RadioPlayer.nextTrack` end decisions have one queue event result.
The app performs the seek, stop, station selection and audio start operations.

There are 63 shared cases. Rust, Swift and Kotlin compare each complete view and each result.
The log runners also compare the text from the Swift formatter.
The queue cases check required keys, optional keys, both fixtures and JSON round trips.
The cases also check the complete undo of **Clear**, duplicate restore identities and all three end actions.
Rust tests also check nonfinite audio positions and the conversion from `FeedPageItem`.

The fixtures contain no personal data. The temporary Swift oracle uses the sources from Rainbrook `226681e`.
The queue source omits only `cover` and `PlaybackQueueFileStore`.
The queue fixture has two context histories, Up Next and a fractional resume position.
The second fixture has no context title or current item.

The oracle also uses `ISO8601DateFormatter` with `.withInternetDateTime` and `.withFractionalSeconds` for each log text.
For play-count cases, the oracle replaces random play identities with the supplied test identities.

The temporary source and scripts stay in `/tmp/`.

Commands used for the fixtures and expected values:

```sh
python3 /tmp/api025-cases.py
swift /tmp/api025-oracle.swift
```

The Python script uses this command to read the pinned sources:

```sh
git -C ../xcode/rainbrook show 226681e:Rainbrook/Core/PlaybackQueue.swift
```

The Swift script calls `JSONEncoder()` without options for both queue fixtures.
It writes `api/cases/player/queue/iphone-queue.json` and `api/cases/player/queue/iphone-queue-no-context-title.json`.

| Swift test | Shared case or reason to keep the test in Swift |
| --- | --- |
| `PlaybackQueueTests.testListQueueActionsKeepOrderAndEmptyListsChangeNothing` | list-order |
| `PlaybackQueueTests.testRestoreUpNextAfterClearAndSwipe` | restore-clear-and-swipe, undo-clear-complete |
| `PlaybackQueueTests.testRestoreUpNextSkipsCurrentAndDuplicatesAndClampsIndices` | restore-skips-current-and-duplicates. Negative indices stay in Swift because the event uses u32 |
| `PlaybackQueueTests.testWithNewIDKeepsAllOtherFields` | Stays in Swift. The app makes each new UUID. Rust and both bindings test queue_item with supplied identities |
| `PlaybackQueueTests.testTwoAddsOfOneSourceHaveDifferentIDs` | Stays in Swift. The app supplies each new identity. The two-source-copies case preserves the supplied identities |
| `PlaybackQueueTests.testContextTitlePersistsAndNewContextClearsIt` | context-title |
| `PlaybackQueueTests.testQueueWithoutContextTitleDecodes` | missing-title-keeps-current |
| `PlaybackQueueTests.testUpNextPlaysBeforeNextContextItem` | up-next-priority |
| `PlaybackQueueTests.testNewContextKeepsUpNext` | new-context-keeps-up-next |
| `PlaybackQueueTests.testUpNextDoesNotChangeContextPosition` | up-next-priority |
| `PlaybackQueueTests.testAdvanceAtEndKeepsLastItemCurrent` | end-keeps-current |
| `PlaybackQueueTests.testRestartEmptyContextChangesNothing` | empty-context-repeat |
| `PlaybackQueueTests.testRestartContextAtEndRecordsLastItemAndResetsPosition` | repeat-context |
| `PlaybackQueueTests.testRestartContextFromUpNextKeepsRemainingItems` | Stays in Swift. The task exposes RepeatContext only after `advance` reaches the queue end |
| `PlaybackQueueTests.testHistoryKeepsFiftyNewestItemsFirst` | history-limit |
| `PlaybackQueueTests.testPlayNextAndAddToQueueUseStartAndEnd` | list-order |
| `PlaybackQueueTests.testUpNextEditsKeepContextAndPosition` | edits-keep-context |
| `PlaybackQueueTests.testPreviousGoesBackTwoItemsAndPutsLeftItemsBack` | previous-restores-position |
| `PlaybackQueueTests.testPreviousToItemOfEarlierContextPlaysAsUpNext` | earlier-context |
| `PlaybackQueueTests.testFileStoreRoundTripAndInvalidFiles` | iphone-queue, required-keys. File operations stay in Swift because the app owns the store |
| `QueueSettingsTests.testDefaultIsStopAndIsStored` | migrate-false |
| `QueueSettingsTests.testEachActionPersists` | stored-stop, stored-playStation, stored-repeatContext |
| `QueueSettingsTests.testEarlierSwitchMovesOnlyOnce` | migrate-true, migrate-false, stored-playStation |
| `QueueSettingsTests.testUnknownActionGivesStopWithoutReadingEarlierSwitch` | stored-unknown |
| `OnDemandPlaysTests.testSeekRestartAndPauseKeepOnePlay` | seek-restart-pause |
| `OnDemandPlaysTests.testDifferentItemGivesEarlierMomentAndStartsFromZero` | different-item |
| `OnDemandPlaysTests.testShortSongCountsFinalStepAndReachesDefaultThreshold` | short-song-final-step |
| `PlayedAudioTests.testHalfSecondStepsCountThirtySeconds` | half-second-steps |
| `PlayedAudioTests.testSeekAddsNoTimeAndUnreportedForwardJumpAddsNoTime` | seek-and-jump |
| `PlayedAudioTests.testSeekBackAndReplayCountAgain` | replay-counts-again |
| `PlayedAudioTests.testPreviousRestartKeepsCountAndCanReachBoostMoment` | previous-reaches-boost |
| `PlayedAudioTests.testPauseAndStationWaitKeepCountWithoutAddingTime` | pause-station-wait |
| `PlayedAudioTests.testShortTrackReachesThresholdAtEnd` | short-track-end. The `Left` moment gives 45 seconds, and its last step gives the threshold 45. The app compares the two values, as `BoostPlan.swift` does. `TakeBoostMoment` after `Leave` gives `None`, because no play is current |
| `PlayedAudioTests.testBoostMomentCanGiveTrueOnlyOnce` | boost-once |
| `PlayedAudioTests.testNewPlayOfSameItemStartsAtZero` | new-play-zero |
| `PlayedAudioTests.testBelowThresholdAndZeroThreshold` | below-and-zero |
| `PlaybackLogTests.testAddKeepsTheLast500` | add-limit |
| `PlaybackLogTests.testClearRemovesAllEntries` | read-limit, text-and-roundtrip |
| `PlaybackLogTests.testTextGivesOneLineForEachEntry` | text-and-roundtrip |
| `PlaybackLogTests.testEncodeAndDecodeGiveTheSameLog` | text-and-roundtrip |
| `PlaybackLogTests.testInitKeepsTheLast500` | read-limit |
| `TransportModelTests.testPreviousUsesThreeSecondThresholdAndHistory` | previous-threshold |
| `TransportModelTests.testPreviousWithEmptyHistoryRestarts` | previous-threshold |
| `TransportModelTests.testPreviousFromUpNextRestoresContextPosition` | previous-restores-position |
| `TransportModelTests.testNextAtEndKeepsLastItemCurrent` | end-keeps-current |

| Check | Result |
| --- | --- |
| `cargo build` | Passed |
| `cargo test` | Passed, including the six player tests |
| `cargo clippy --all-targets -- -D warnings` | Passed |
| `cargo fmt -- --check` | Passed |
| `ffi/tests/kotlin/run.sh` | Passed, including 63 player cases |
| `ffi/tests/swift/run.sh` | Passed, including 63 player cases. The separate debug run also passed |
| `cargo tree -p musicindex-api -e normal` | No HTTP client |
| Base component guard | Passed |

The first Swift run stopped because a parallel release build changed its input library.
The new Swift run uses an unchanged release library.

New code folders are `api/src/player/`, `api/cases/player/`, `api/cases/player/queue/`,
`ffi/tests/swift/player/` and `ffi/tests/kotlin/player/`.
Only this Result section changes in the task file. No documentation file moved. No root document changed.
The Result section adds no relative Markdown link. No broken link was found in the affected text.

Operator choice (main session, from the Astra review): the read accepts an `id` that is not a UUID and an audio URL
that Swift does not read. The read refuses a negative position, a position of more than `u32::MAX` and a position
with a fraction. The Swift encoder writes none of these values, so a file of the app gives the same queue. A file
with a refused value gives an empty queue in the binding, as the Swift file store does.

No commit was made.

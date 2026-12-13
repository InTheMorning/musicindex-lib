# Task 029: The Boost Rules

Owner: musicindex ADR 0117 R-CORE-1 and R-CORE-9, ADR 0121 R-IO-1 and R-IO-2, Rainbrook ADR 0047, ADR 0038,
ADR 0039, ADR 0024, ADR 0028 and ADR 0010. The brief is `research_notes/client-apps/boost-rules-lib-brief.md` in
musicindex-research (commit c52948f). The orchestrator sent this task on 2026-12-11 as slice 1 of parity step 6.

Orchestrator choice on 2026-12-11: the rules go in the module `api/src/boost/` of musicindex-api, not in a new crate.
musicindex-api already holds `PlayMoment` and `boost_threshold_seconds` (`api/src/player/on_demand.rs`) and already
depends on musicindex-relay-client and musicindex-stream. musicindex-api gets a new dependency on musicindex-value.

## Goal

Rainbrook for iPhone decides each auto-boost, each manual boost and the heart of the **Boost** button in Swift only.
Rainbrook for Android has no boost code. Move the rules of these Swift files at Rainbrook `530cfdb`, in
`~/build/xcode/rainbrook/Rainbrook/Core/`, into `api/src/boost/`, with the Swift and Kotlin bindings:

- `BoostTrigger.swift` (all).
- `AutoBoostHeart.swift` (all) and `AutoBoostLine.swift` (all).
- `BoostPlan.swift` (all).
- `BoostSplit.swift` (all). `BoostPlan` uses it, so it moves with the plan.
- `BoostOverride.swift`: the types, the edit rule of `set`, the validity rule of `isValid`, `amount` and
  `onDemandTargets`. The UserDefaults store stays in Swift.
- `SpendingLimit.swift`: `DailyLimit`, `SpendingLimit`, the constants, `dayKey` and the read rule of
  `SpendingLimitStore.limit` and `storedDailySats`. The UserDefaults store stays in Swift.
- `DailySongRecord.swift`: `DailySongRecord` and its JSON form. The file store stays in Swift.
- `BoostPairing.swift` (all).
- `BoostStatusText.swift` (all).
- From `BoostPayer.swift`: only the counts of `BoostResult` that the status text and the heart mark read.

The module has no clock, no network call, no store and no random identifier. The app gives each time, each stored
value and each play identifier.

## Files

- Read: the Swift files above, `Rainbrook/BoostModel.swift` lines 130 to 470 (how the app drives the rules),
  `Rainbrook/Core/BoostSettings.swift`, `Rainbrook/Core/TrackActions.swift` lines 1 to 30, the Swift tests in the
  table of §Swift tests, `docs/adr/0047-boosts.md` and `docs/adr/0039-*.md` in `~/build/xcode/rainbrook`,
  `relay-client/src/live_value.rs`, `relay-client/src/track_display.rs`, `stream/src/icy_sync.rs`,
  `value/src/amount.rs`, `value/src/lib.rs`, `api/src/player/on_demand.rs`, `ffi/src/relay.rs`, `ffi/src/player.rs`,
  and the runners `ffi/tests/swift/run.sh`, `ffi/tests/kotlin/run.sh`, `ffi/tests/swift/player/main.swift` and
  `ffi/tests/kotlin/player/PlayerCases.kt`.
- Change: `api/Cargo.toml`, `api/src/lib.rs`, the new files in `api/src/boost/`, the new case files in
  `api/cases/boost/`, the new `api/tests/boost_cases.rs`, the new `ffi/src/boost.rs`, `ffi/src/lib.rs`,
  `ffi/tests/swift/run.sh`, the new `ffi/tests/swift/boost/main.swift`, `ffi/tests/kotlin/run.sh`, the new
  `ffi/tests/kotlin/boost/BoostCases.kt`, and the section §Swift test map of this file.
- Do not change a file in `~/build/xcode`. Do not change `AGENTS.md`. The main session changes it.
- Do not commit. Leave each change in the working tree. The main session reads the diff and makes the commit.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Value payload and destinations | reuse | relay-client/src/live_value.rs | `LiveValuePayload` and `LiveValueDestination` are the payload and the destination of each rule. |
| Track display | reuse | relay-client/src/track_display.rs | The candidate and the pairing hold a `TrackDisplay`. |
| Song key | reuse | relay-client/src/remote_value_display.rs | `song_key` gives the Socket.IO key that the app gives to the trigger as its text. |
| ICY text normal form and state key | reuse | stream/src/icy_sync.rs | `normalize` and `key` are `icyNormalize` and `icyStateKey` of the Swift code. |
| Amount split | reuse | value/src/amount.rs | `split_amount`, `whole_sats` and `percentages` give the parts. Do not copy them. |
| Share text | reuse | value/src/lib.rs | `parse_share` reads each split, as the Swift binding call does. |
| On-demand play time | reuse | api/src/player/on_demand.rs | `PlayMoment` and `boost_threshold_seconds` give the on-demand threshold. |
| Boost rules | new | api/src/boost/ | Searched `relay-client`, `stream`, `value`, `api` and `ffi` on 2026-12-11: no trigger, plan, split part, override, limit, song record, pairing, heart or status text type. |
| Relay binding records | reuse | ffi/src/relay.rs | The binding `RelayTrackDisplay` and `RelayValuePayload` records and their conversions. |
| Player binding records | reuse | ffi/src/player.rs | The binding `PlayMoment` record. |
| Boost binding | new | ffi/src/boost.rs | Searched `ffi/src` on 2026-12-11: no boost object. The module follows `ffi/src/player.rs`. |

## Design

Each item keeps the behavior of the Swift code at `530cfdb`. When this design and the Swift code do not agree, stop
and report. Do not select one.

### Types And Numbers

1. A time is `f64` seconds on the clock of the app, as in Swift. An amount in sats is `i64`, and an amount in
   millisats is `i64`, as the Swift `Int` and `Int64`. A play identifier is a `String` that the app gives.
2. Each Swift `RelayTrackDisplay` is `TrackDisplay`, and each `RelayValuePayload` is `LiveValuePayload`.
3. `icyNormalize(text:)` is `musicindex_stream::icy_sync::normalize`. `icyStateKey(track:)` is
   `musicindex_stream::icy_sync::key`. Use the public path that the stream crate exports.

### The Trigger (`trigger.rs`)

4. `BoostTrigger` has the state and the three operations of the Swift type: `receive_text(text, track, time)`,
   `selected_track(track, time)` and `end_session()`. `stations_and_live_items` is a public field, default `true`.
   The app gives an ICY text or a Socket.IO song key to `receive_text`.
5. `running()` gives `Option<BoostRunning>`. `BoostRunning` has `id`, `track`, `start_time`, `in_scope` and
   `played_seconds(time)`, which is `max(0, time - start_time)`.
6. The Swift candidate identifier is a random UUID. Here it is the text `candidate-N`, where N is a counter of the
   trigger that starts at 1 and increases at each new candidate. `end_session` does not reset the counter. Thus two
   candidates of one trigger never have the same identifier. The app uses the identifier as a play identifier of the
   heart mark.
7. `BoostCompleted` has `icy_text`, `track`, `played_seconds` and `in_scope`, as `Completed` in Swift.

### The Heart And The Line (`heart.rs`)

8. `AutoBoostAmount` is `Amount(i64)`, `NotPermitted` or `Never(BoostOverrideTarget)`.
9. `auto_boost_heart(enabled, amount, has_value: Option<bool>, played_seconds, threshold_seconds, reduce_motion)`
   gives `AutoBoostHeart { fill, amount: Option<i64>, accessibility_value: Option<String> }`, as `make`.
   `AutoBoostHeart::NONE` is the Swift `none`.
10. `auto_boost_line_before(...)` and `auto_boost_line_after(title, amount_sats, recipients, result)` are the two
    functions of `AutoBoostLine`.
11. `AutoBoostHeartMark` has `record(failed, boosted_play_id, current_play_id)`, `play_started(id)` and
    `is_shown()`. Each identifier is `Option<String>` or `String`. `BoostResult::failed()` is the Swift
    `AutoBoostHeartMark.failed`.

### The Result And The Status Text (`status_text.rs`)

12. `BoostResult` has only `paid_msat`, `unknown_msat`, `paid_parts`, `unknown_parts` and `total_parts`, with
    `paid_sats()` and `unknown_sats()` from `whole_sats` of a value below 0 read as 0. The part results and the
    history stay in Swift.
13. `boost_status_text(result)`, `boost_retry_text(result)`, `boost_skip_text(reason)` and the constant
    `NO_WALLET_TEXT` give the texts of `BoostStatusText`, with the same words.

### The Split And The Plan (`plan.rs`)

14. `boost_shares(amount_sats, destinations)` and `boost_parts(amount_sats, destinations)` are `BoostSplit.shares`
    and `BoostSplit.parts`. Each share is `parse_share` of the text of the `split` value, as the Swift code reads
    `String($0.split)` through the binding. Check that the Rust text of an `f64` and the Swift text give the same
    `parse_share` result for each split in the cases. A part of a node destination pays millisats. A part of a
    lightning address pays full sats.
15. `BoostSkipReason` has the ten reasons of Swift, with the same payloads. `BoostDecision` is
    `Pay { payload, parts }` or `Skip(reason)`.
16. `decide`, `decide_on_demand` and `decide_manual` keep the Swift rule sequence and arguments.
    `ManualBoostTarget` is `Station(TrackDisplay)` or `OnDemand { title, artist, payload }`.
    `decide_on_demand` uses `PlayMoment` and `boost_threshold_seconds` of `api/src/player/on_demand.rs`.

### Overrides (`overrides.rs`)

17. `BoostOverrideTarget` is `Release { feed_guid }` or `Station { id: String }`. The Swift station identifier is a
    UUID. The app gives its text.
18. `BoostOverrideChoice` is `Amount(i64)` or `Never`. `BoostOverride` has `target`, `name` and `choice`.
19. `override_amount(overrides, permitted, release, station, default_amount)` is the Swift `amount`. The app gives
    the list that it read from its store.
20. `set_override(overrides, choice: Option<BoostOverrideChoice>, target, name) -> Option<Vec<BoostOverride>>` is
    the edit rule of `set`: `None` for an amount out of `AMOUNT_RANGE`, else the new list. The app stores the list.
21. `valid_overrides(overrides)` keeps each override that `isValid` accepts. `AMOUNT_RANGE` is `1..=100_000`, from
    `BoostSettings.amountRange`. `on_demand_target(feed_guid)` is `onDemandTargets`.
22. The JSON form of the UserDefaults store stays in Swift. The Android app has no stored overrides at this time.

### The Daily Limit (`limit.rs`)

23. `DailyLimit` is `Sats(i64)` or `NoLimit`. `CUSTOM_RANGE`, `DEFAULT_DAILY_LIMIT`, `FALLBACK_DAILY_SATS` and
    `CHOICES` are the Swift constants.
24. `SpendingLimit { daily, spent_sats, day }` has `remaining(day)`, `permits(amount, day)` and
    `recording(amount, day)`.
25. `day_key(year, month, day)` gives the text `yyyy-MM-dd` with four, two and two digits. The app takes the three
    numbers from its local calendar.
26. `stored_daily_sats(stored: Option<i64>)` and `spending_limit_from_stored(daily_sats, limit_off, spent_sats,
    spent_day, today)` are the read rules of `SpendingLimitStore`: `storedDailySats` and `limit`. `today` is the day
    key of the present date, for a store with no spent day.

### The Daily Song Record (`song_record.rs`)

27. `DailySongRecord` has `day()`, `contains(identity, day)` and `insert(identity, day)`, and
    `song_identity(payload)` gives `feedGuid itemGuid`, as in Swift.
28. `DailySongRecord::read(bytes)` reads the JSON of the Swift `Codable` form: `day` (a missing key is `None`) and
    `identities` (an array). A bad file gives an empty record. `write()` gives the JSON with the identities in
    sorted sequence. A record that `read` gives from the bytes of `write` is equal to the first record.

### The Pairing (`pairing.rs`)

29. `BoostPairing` has `CAPACITY` 8 and each operation of the Swift type: `receive(payload, audio_at, live_at)`,
    `hear(now)`, `position_jumped()`, `position_lost()`, `next_audio_time()`, `dead_block_is_heard()`,
    `manual_payload(track, value_ended)`, `clear()` and `payload(track)`.

### The Binding (`ffi/src/boost.rs`)

30. The objects `BoostTrigger`, `BoostPairing`, `AutoBoostHeartMark` and `DailySongRecord` have the methods of the
    crate types, with a `Mutex` as in `ffi/src/player.rs`. `DailySongRecord` has the constructors `new` and `read`.
31. The free functions have the names `boost_running_played_seconds`, `auto_boost_heart`, `auto_boost_line_before`,
    `auto_boost_line_after`, `boost_result_failed`, `boost_status_text`, `boost_retry_text`, `boost_skip_text`,
    `boost_no_wallet_text`, `boost_shares`, `boost_parts`, `boost_decide`, `boost_decide_on_demand`,
    `boost_decide_manual`, `boost_override_amount`, `boost_set_override`, `boost_valid_overrides`,
    `boost_on_demand_target`, `boost_amount_range`, `spending_limit_remaining`, `spending_limit_permits`,
    `spending_limit_recording`, `spending_limit_from_stored`, `stored_daily_sats`, `daily_limit_constants`,
    `day_key` and `daily_song_identity`.
32. The binding reuses the relay records of `ffi/src/relay.rs` and `PlayMoment` of `ffi/src/player.rs`. It does
    not make a second record for one of them.

## Cases

33. The case files are in `api/cases/boost/`: `trigger-cases.json`, `heart-cases.json`, `split-cases.json`,
    `plan-cases.json`, `override-cases.json`, `limit-cases.json`, `song-record-cases.json`, `pairing-cases.json` and
    `status-text-cases.json`. Each case has `name`, `owner` (the ADR and its item) and `source` (the Swift test
    function, or the Swift file and its lines).
34. A trigger case and a pairing case are a list of steps. Each step gives one operation and its input, and the
    expected result and the expected `running()` or the expected pairing reads after the step.
35. `api/tests/boost_cases.rs`, `ffi/tests/swift/boost/main.swift` and `ffi/tests/kotlin/boost/BoostCases.kt` run
    each case file. Add the subject `boost` to the two `run.sh` scripts. Each runner prints the number of cases of
    each file.

## Swift Tests

These Swift test files at `530cfdb`, in `~/build/xcode/rainbrook/Tests/RainbrookCoreTests/`, test the rules:

| File | Tests |
| --- | --- |
| `BoostTriggerTests.swift` | 22 |
| `BoostBeforeIcyTests.swift` | 3 |
| `JingleReplayTests.swift` | 5 |
| `DeadBlockPairingTests.swift` | 15 |
| `BoostPairingTests.swift` | 16 |
| `BoostPlanTests.swift` | 25 |
| `BoostSplitTests.swift` | all tests |
| `BoostOverrideTests.swift` | 8 |
| `SpendingLimitTests.swift` | 16 |
| `DailySongRecordTests.swift` | 3 |
| `AutoBoostHeartTests.swift` | 10 |
| `AutoBoostLineTests.swift` | 2 |
| `BoostStatusTextTests.swift` | 13 |
| `PlayerScreenModelTests.swift` | the tests that read the heart |

36. Each test function that tests a rule of §Design becomes one case or more. Its name is the `source` of the case.
37. A test function that tests only a Swift store, the wallet, the payment or a screen does not become a case.

## Swift Test Map

The delegate fills this table. It has one row for each test function of the files of §Swift tests.

| Swift test | Case file and case name, or "Stays in Swift" with the reason |
| --- | --- |
| `BoostTriggerTests.testFirstTextStartsNoCandidateAndOnlyMiddleTextCompletes` | `trigger-cases.json`: `testFirstTextStartsNoCandidateAndOnlyMiddleTextCompletes` |
| `BoostTriggerTests.testCandidateKeepsScopeValueFromItsStart` | `trigger-cases.json`: `testCandidateKeepsScopeValueFromItsStart` |
| `BoostTriggerTests.testFourTextsCompleteSecondThenThird` | `trigger-cases.json`: `testFourTextsCompleteSecondThenThird` |
| `BoostTriggerTests.testEmptyTextCompletesCandidateButDoesNotStartOne` | `trigger-cases.json`: `testEmptyTextCompletesCandidateButDoesNotStartOne` |
| `BoostTriggerTests.testRepeatOfPriorTextDropsCandidate` | `trigger-cases.json`: `testRepeatOfPriorTextDropsCandidate` |
| `BoostTriggerTests.testEndSessionDropsCandidateAndStartsNewSession` | `trigger-cases.json`: `testEndSessionDropsCandidateAndStartsNewSession` |
| `BoostTriggerTests.testSameTextOrCaseOrSpacingDifferenceChangesNothing` | `trigger-cases.json`: `testSameTextOrCaseOrSpacingDifferenceChangesNothing` |
| `BoostTriggerTests.testCompletedTrackIsNewestNonNilAndNilDoesNotClearIt` | `trigger-cases.json`: `testCompletedTrackIsNewestNonNilAndNilDoesNotClearIt` |
| `BoostTriggerTests.testCandidateWithNoGivenTrackCompletesWithNilTrack` | `trigger-cases.json`: `testCandidateWithNoGivenTrackCompletesWithNilTrack` |
| `BoostTriggerTests.testSwitchBackWithTwoDifferentKnownBlocksCompletesAndStartsACandidate` | `trigger-cases.json`: `testSwitchBackWithTwoDifferentKnownBlocksCompletesAndStartsACandidate` |
| `BoostTriggerTests.testSwitchBackToAnEmptyTextCompletesAndStartsNoCandidate` | `trigger-cases.json`: `testSwitchBackToAnEmptyTextCompletesAndStartsNoCandidate` |
| `BoostTriggerTests.testSwitchBackWithTheSameBlockDropsTheCandidateAsARepeat` | `trigger-cases.json`: `testSwitchBackWithTheSameBlockDropsTheCandidateAsARepeat` |
| `BoostTriggerTests.testSwitchBackWithNoBlockForTheSecondPlayDropsTheCandidateAsARepeat` | `trigger-cases.json`: `testSwitchBackWithNoBlockForTheSecondPlayDropsTheCandidateAsARepeat` |
| `BoostTriggerTests.testPlayedSecondsIsTheTimeFromTheTextToTheTextThatCompletesIt` | `trigger-cases.json`: `testPlayedSecondsIsTheTimeFromTheTextToTheTextThatCompletesIt` |
| `BoostTriggerTests.testThreeChapterStatesWithOneSongLineGiveThreeCandidates` | `trigger-cases.json`: `testThreeChapterStatesWithOneSongLineGiveThreeCandidates` |
| `BoostTriggerTests.testChapterCandidateKeepsDisabledScopeAtStart` | `trigger-cases.json`: `testChapterCandidateKeepsDisabledScopeAtStart` |
| `BoostTriggerTests.testChapterChangeStartsACandidateWhenTheListenerJoinedInTheEpisode` | `trigger-cases.json`: `testChapterChangeStartsACandidateWhenTheListenerJoinedInTheEpisode` |
| `BoostTriggerTests.testNewBlockWithoutTheSameSongLineIsNotAChapterChange` | `trigger-cases.json`: `testNewBlockWithoutTheSameSongLineIsNotAChapterChange` |
| `BoostTriggerTests.testReconnectRepeatBackToAnEpisodeDropsTheCandidate` | `trigger-cases.json`: `testReconnectRepeatBackToAnEpisodeDropsTheCandidate` |
| `BoostTriggerTests.testRunningIsNilForTheFirstTextAndForAnEmptyText` | `trigger-cases.json`: `testRunningIsNilForTheFirstTextAndForAnEmptyText` |
| `BoostTriggerTests.testRunningGivesThePlayTimeTheTrackAndTheScope` | `trigger-cases.json`: `testRunningGivesThePlayTimeTheTrackAndTheScope` |
| `BoostTriggerTests.testEachCandidateHasItsOwnIdentityAndEndSessionDropsIt` | `trigger-cases.json`: `testEachCandidateHasItsOwnIdentityAndEndSessionDropsIt` |
| `BoostBeforeIcyTests.testWithoutIcyThePayableRelayTrackIsTheBoostTarget` | `pairing-cases.json`: `testWithoutIcyThePayableRelayTrackIsTheBoostTarget` |
| `BoostBeforeIcyTests.testWithoutIcyTheDeadBlockIsNoBoostTarget` | `pairing-cases.json`: `testWithoutIcyTheDeadBlockIsNoBoostTarget` |
| `BoostBeforeIcyTests.testRelayTracksBeforeTheFirstIcyTextStartNoAutoBoost` | `trigger-cases.json`: `testRelayTracksBeforeTheFirstIcyTextStartNoAutoBoost` |
| `JingleReplayTests.testTheJingleOf20261125ShowsTheStationLinesAndNoManualTarget` | `pairing-cases.json`: `testTheJingleOf20261125ShowsTheStationLinesAndNoManualTarget` |
| `JingleReplayTests.testTheDisplayStateBeforeTheDeadBlockGivesTheSameResult` | `pairing-cases.json`: `testTheDisplayStateBeforeTheDeadBlockGivesTheSameResult` |
| `JingleReplayTests.testTheDeadBlockWithAReservedHostGivesTheSameResult` | `pairing-cases.json`: `testTheDeadBlockWithAReservedHostGivesTheSameResult` |
| `JingleReplayTests.testOnHlsTheStationLinesWaitForThePlayTime` | `pairing-cases.json`: `testOnHlsTheStationLinesWaitForThePlayTime` |
| `JingleReplayTests.testTheDeadBlockAloneStopsTheManualBoostWhenItsAudioPlays` | `pairing-cases.json`: `testTheDeadBlockAloneStopsTheManualBoostWhenItsAudioPlays` |
| `DeadBlockPairingTests.testADeadBlockWithNoDestinationsIsNotPayable` | `pairing-cases.json`: `testADeadBlockWithNoDestinationsIsNotPayable` |
| `DeadBlockPairingTests.testTheTitlePairingStillFindsTheSongThatEnded` | `pairing-cases.json`: `testTheTitlePairingStillFindsTheSongThatEnded` |
| `DeadBlockPairingTests.testTheDeadBlockPayloadAloneGivesNoManualTargetWhenItsAudioPlays` | `pairing-cases.json`: `testTheDeadBlockPayloadAloneGivesNoManualTargetWhenItsAudioPlays` |
| `DeadBlockPairingTests.testTheDeadBlockPayloadWithNoDestinationsGivesNoManualTarget` | `pairing-cases.json`: `testTheDeadBlockPayloadWithNoDestinationsGivesNoManualTarget` |
| `DeadBlockPairingTests.testTheNextSongPayloadGivesTheManualTargetAgain` | `pairing-cases.json`: `testTheNextSongPayloadGivesTheManualTargetAgain` |
| `DeadBlockPairingTests.testTheNextSongPayloadDoesNotCancelTheJingle` | `pairing-cases.json`: `testTheNextSongPayloadDoesNotCancelTheJingle` |
| `DeadBlockPairingTests.testASeekEndsTheHeardDeadBlock` | `pairing-cases.json`: `testASeekEndsTheHeardDeadBlock` |
| `DeadBlockPairingTests.testANewItemAfterAPauseGivesEachWaitingPayloadItsLiveTime` | `pairing-cases.json`: `testANewItemAfterAPauseGivesEachWaitingPayloadItsLiveTime` |
| `DeadBlockPairingTests.testARepeatOfAWaitingDeadBlockKeepsItsFirstTime` | `pairing-cases.json`: `testARepeatOfAWaitingDeadBlockKeepsItsFirstTime` |
| `DeadBlockPairingTests.testAReplayAfterTheSnapshotKeepsTheCurrentSongHeard` | `pairing-cases.json`: `testAReplayAfterTheSnapshotKeepsTheCurrentSongHeard` |
| `DeadBlockPairingTests.testASecondJingleWhileTheFirstWaitsIsKept` | `pairing-cases.json`: `testASecondJingleWhileTheFirstWaitsIsKept` |
| `DeadBlockPairingTests.testALaterPayloadWithAnEarlierTimeEndsTheWaitOfTheEarlierPayload` | `pairing-cases.json`: `testALaterPayloadWithAnEarlierTimeEndsTheWaitOfTheEarlierPayload` |
| `DeadBlockPairingTests.testTheHeardDeadBlockStaysWhenTheListRemovesIt` | `pairing-cases.json`: `testTheHeardDeadBlockStaysWhenTheListRemovesIt` |
| `DeadBlockPairingTests.testTheSameDeadBlockAtTheNextJingleWaitsForItsAudio` | `pairing-cases.json`: `testTheSameDeadBlockAtTheNextJingleWaitsForItsAudio` |
| `DeadBlockPairingTests.testAnEndedValueGivesNoManualTarget` | `pairing-cases.json`: `testAnEndedValueGivesNoManualTarget` |
| `BoostPairingTests.testCapacityConstantIsEight` | `pairing-cases.json`: `testCapacityConstantIsEight` |
| `BoostPairingTests.testPairsByNormalizedTitleWithNewestWinning` | `pairing-cases.json`: `testPairsByNormalizedTitleWithNewestWinning` |
| `BoostPairingTests.testPairingByTitleGivesNilForDifferentTitle` | `pairing-cases.json`: `testPairingByTitleGivesNilForDifferentTitle` |
| `BoostPairingTests.testPairingByTitleGivesNilForNonPayablePayload` | `pairing-cases.json`: `testPairingByTitleGivesNilForNonPayablePayload` |
| `BoostPairingTests.testPairsByBlockGuidEvenWhenNewerPayloadSharesTitle` | `pairing-cases.json`: `testPairsByBlockGuidEvenWhenNewerPayloadSharesTitle` |
| `BoostPairingTests.testPairingByBlockGuidGivesNilWhenMissing` | `pairing-cases.json`: `testPairingByBlockGuidGivesNilWhenMissing` |
| `BoostPairingTests.testListKeepsEightPayloadsNewestFirst` | `pairing-cases.json`: `testListKeepsEightPayloadsNewestFirst` |
| `BoostPairingTests.testEqualBlockGuidReplacesOlderPayload` | `pairing-cases.json`: `testEqualBlockGuidReplacesOlderPayload` |
| `BoostPairingTests.testClearRemovesAllPayloads` | `pairing-cases.json`: `testClearRemovesAllPayloads` |
| `BoostPairingTests.testMetadataSnapshotPayloadPairsWithRelayTrackByBlockGuid` | `pairing-cases.json`: `testMetadataSnapshotPayloadPairsWithRelayTrackByBlockGuid` |
| `BoostPairingTests.testEachChapterStatePairsWithItsOwnBlock` | `pairing-cases.json`: `testEachChapterStatePairsWithItsOwnBlock` |
| `BoostPairingTests.testTitlePairingMatchesArtistAndTitleOfTheTrack` | `pairing-cases.json`: `testTitlePairingMatchesArtistAndTitleOfTheTrack` |
| `BoostPairingTests.testTitlePairingMatchesTheSongLineOfTheTrack` | `pairing-cases.json`: `testTitlePairingMatchesTheSongLineOfTheTrack` |
| `BoostPairingTests.testTitlePairingPrefersTheKeyOverTheTitle` | `pairing-cases.json`: `testTitlePairingPrefersTheKeyOverTheTitle` |
| `BoostPairingTests.testTitlePairingGivesNilForANonPayableKeyMatch` | `pairing-cases.json`: `testTitlePairingGivesNilForANonPayableKeyMatch` |
| `BoostPairingTests.testDeadBlockWithAStationTitleNeverPairs` | `pairing-cases.json`: `testDeadBlockWithAStationTitleNeverPairs` |
| `BoostPlanTests.testDisabledSkips` | `plan-cases.json`: `testDisabledSkips` |
| `BoostPlanTests.testNoTrackSkips` | `plan-cases.json`: `testNoTrackSkips` |
| `BoostPlanTests.testNoPayloadSkips` | `plan-cases.json`: `testNoPayloadSkips` |
| `BoostPlanTests.testPaidBlockSkips` | `plan-cases.json`: `testPaidBlockSkips` |
| `BoostPlanTests.testOutOfScopeSkipsAfterDisabledCheck` | `plan-cases.json`: `testOutOfScopeSkipsAfterDisabledCheck` |
| `BoostPlanTests.testPaidSongSkipsOnlyForTheSameDayAndKnownIdentity` | `plan-cases.json`: `testPaidSongSkipsOnlyForTheSameDayAndKnownIdentity` |
| `BoostPlanTests.testOverDailyLimitSkipsWithRemainingSats` | `plan-cases.json`: `testOverDailyLimitSkipsWithRemainingSats` |
| `BoostPlanTests.testDailyLimitStopsAnOverrideAmount` | `plan-cases.json`: `testDailyLimitStopsAnOverrideAmount` |
| `BoostPlanTests.testNoLimitPaysEvenWhenSpentTotalIsLarge` | `plan-cases.json`: `testNoLimitPaysEvenWhenSpentTotalIsLarge` |
| `BoostPlanTests.testNoLimitWithZeroAmountDoesNotGiveOverDailyLimit` | `plan-cases.json`: `testNoLimitWithZeroAmountDoesNotGiveOverDailyLimit` |
| `BoostPlanTests.testFeeOverOneHundredPercentUsesTheSharesMethod` | `plan-cases.json`: `testFeeOverOneHundredPercentUsesTheSharesMethod` |
| `BoostPlanTests.testPayGivesThePayloadAndTheParts` | `plan-cases.json`: `testPayGivesThePayloadAndTheParts` |
| `BoostPlanTests.testPlayedSecondsBelowTheMinimumGivesTooShort` | `plan-cases.json`: `testPlayedSecondsBelowTheMinimumGivesTooShort` |
| `BoostPlanTests.testPlayedSecondsEqualToTheMinimumGivesPay` | `plan-cases.json`: `testPlayedSecondsEqualToTheMinimumGivesPay` |
| `BoostPlanTests.testMinimumOfZeroGivesPayForAVeryShortPlay` | `plan-cases.json`: `testMinimumOfZeroGivesPayForAVeryShortPlay` |
| `BoostPlanTests.testNoPayloadSkipsBeforeTheMinimumPlayTimeCheck` | `plan-cases.json`: `testNoPayloadSkipsBeforeTheMinimumPlayTimeCheck` |
| `BoostPlanTests.testRuleOrder` | `plan-cases.json`: `testRuleOrder` |
| `BoostPlanTests.testManualNoTrackSkips` | `plan-cases.json`: `testManualNoTrackSkips` |
| `BoostPlanTests.testManualNoPayloadSkips` | `plan-cases.json`: `testManualNoPayloadSkips` |
| `BoostPlanTests.testManualPaysSharesWhoseTotalIsOverOneHundredPercent` | `plan-cases.json`: `testManualPaysSharesWhoseTotalIsOverOneHundredPercent` |
| `BoostPlanTests.testManualPayGivesThePayloadAndTheParts` | `plan-cases.json`: `testManualPayGivesThePayloadAndTheParts` |
| `BoostPlanTests.testManualPaysWhereAutoBoostStopsForThePaidBlockAndTheDailyLimit` | `plan-cases.json`: `testManualPaysWhereAutoBoostStopsForThePaidBlockAndTheDailyLimit` |
| `BoostPlanTests.testManualRuleOrder` | `plan-cases.json`: `testManualRuleOrder` |
| `BoostPlanTests.testOnDemandDecisionOrderAndOverrideLimit` | `plan-cases.json`: `testOnDemandDecisionOrderAndOverrideLimit` |
| `BoostPlanTests.testOnDemandSecondPlayAndDailySongRecord` | `plan-cases.json`: `testOnDemandSecondPlayAndDailySongRecord` |
| `BoostSplitTests.testFeeComesFirstAndTheRestIsSharedInDestinationOrder` | `split-cases.json`: `testFeeComesFirstAndTheRestIsSharedInDestinationOrder` |
| `BoostSplitTests.testPartUnderOneSatIsLeftOut` | `split-cases.json`: `testPartUnderOneSatIsLeftOut` |
| `BoostSplitTests.testFeeSplitsOverOneHundredPercentGiveNoParts` | `split-cases.json`: `testFeeSplitsOverOneHundredPercentGiveNoParts` |
| `BoostSplitTests.testSumIsNotMoreThanTheAmountForThreeEqualSplits` | `split-cases.json`: `testSumIsNotMoreThanTheAmountForThreeEqualSplits` |
| `BoostSplitTests.testSumIsNotMoreThanTheAmountWithFeeAndRoundedShares` | `split-cases.json`: `testSumIsNotMoreThanTheAmountWithFeeAndRoundedShares` |
| `BoostSplitTests.testFeeOnlyLeavesTheRestUnpaid` | `split-cases.json`: `testFeeOnlyLeavesTheRestUnpaid` |
| `BoostSplitTests.testZeroAmountGivesNoParts` | `split-cases.json`: `testZeroAmountGivesNoParts` |
| `BoostSplitTests.testNoDestinationsGivesNoParts` | `split-cases.json`: `testNoDestinationsGivesNoParts` |
| `BoostSplitTests.testSharesKeepARecipientUnderOneSat` | `split-cases.json`: `testSharesKeepARecipientUnderOneSat` |
| `BoostSplitTests.testSharePercentUsesTheFeeSplitAndTheRest` | `split-cases.json`: `testSharePercentUsesTheFeeSplitAndTheRest` |
| `BoostSplitTests.testFeeSplitsOverOneHundredPercentUseTheSharesMethod` | `split-cases.json`: `testFeeSplitsOverOneHundredPercentUseTheSharesMethod` |
| `BoostSplitTests.testKeysendPartPaysMillisatsAndLightningAddressPartPaysFullSats` | `split-cases.json`: `testKeysendPartPaysMillisatsAndLightningAddressPartPaysFullSats` |
| `BoostSplitTests.testPartBelowOneSatIsPaidOnlyByKeysend` | `split-cases.json`: `testPartBelowOneSatIsPaidOnlyByKeysend` |
| `BoostOverrideTests.testReleaseThenStationThenDefault` | `override-cases.json`: `testReleaseThenStationThenDefault` |
| `BoostOverrideTests.testWrongTargetKindInPositionIsIgnored` | `override-cases.json`: `testWrongTargetKindInPositionIsIgnored` |
| `BoostOverrideTests.testNotPermittedTakesPrecedenceOverOverrides` | `override-cases.json`: `testNotPermittedTakesPrecedenceOverOverrides` |
| `BoostOverrideTests.testNeverReleaseWinsAndDoesNotChangeManualBoostAmount` | `override-cases.json`: `testNeverReleaseWinsAndDoesNotChangeManualBoostAmount` |
| `BoostOverrideTests.testSetRemovalValidationPersistenceAndPosition` | `override-cases.json`: `testSetRemovalValidationPersistenceAndPosition` |
| `BoostOverrideTests.testInvalidStoredAmountIsDroppedAndBadDataGivesEmptyList` | `override-cases.json`: `testInvalidStoredAmountIsDroppedAndBadDataGivesEmptyList` |
| `BoostOverrideTests.testOnDemandTargetIsOnlyTheRelease` | `override-cases.json`: `testOnDemandTargetIsOnlyTheRelease` |
| `BoostOverrideTests.testStoredArtistOverrideIsDeletedWithoutLosingOtherOverrides` | Stays in Swift. The UserDefaults JSON cleanup stays in the app. |
| `SpendingLimitTests.testDefaultDailyLimitIsNoLimitAndFallbackIsOneThousand` | `limit-cases.json`: `testDefaultDailyLimitIsNoLimitAndFallbackIsOneThousand` |
| `SpendingLimitTests.testPermitsAnAmountThatFits` | `limit-cases.json`: `testPermitsAnAmountThatFits` |
| `SpendingLimitTests.testPermitsRejectsAnAmountThatDoesNotFit` | `limit-cases.json`: `testPermitsRejectsAnAmountThatDoesNotFit` |
| `SpendingLimitTests.testPermitsRejectsZero` | `limit-cases.json`: `testPermitsRejectsZero` |
| `SpendingLimitTests.testRecordingAddsAmountsOnTheSameDay` | `limit-cases.json`: `testRecordingAddsAmountsOnTheSameDay` |
| `SpendingLimitTests.testRemainingOnANewDayIsTheFullDailyLimit` | `limit-cases.json`: `testRemainingOnANewDayIsTheFullDailyLimit` |
| `SpendingLimitTests.testRecordingOnANewDayStartsFromTheAmount` | `limit-cases.json`: `testRecordingOnANewDayStartsFromTheAmount` |
| `SpendingLimitTests.testRemainingNeverGoesBelowZero` | `limit-cases.json`: `testRemainingNeverGoesBelowZero` |
| `SpendingLimitTests.testDayKeyGivesTheFixedDateInTheFixedTimeZone` | `limit-cases.json`: `testDayKeyGivesTheFixedDateInTheFixedTimeZone` |
| `SpendingLimitTests.testStoreWithNoStoredValueGivesNoLimit` | `limit-cases.json`: `testStoreWithNoStoredValueGivesNoLimit` |
| `SpendingLimitTests.testStoreKeepsAStoredChoice` | `limit-cases.json`: `testStoreKeepsAStoredChoice` |
| `SpendingLimitTests.testStoreUnknownStoredValueUsesDefault` | `limit-cases.json`: `testStoreUnknownStoredValueUsesDefault` |
| `SpendingLimitTests.testNoLimitPermitsPositiveAmountsAndHasNoRemainingValue` | `limit-cases.json`: `testNoLimitPermitsPositiveAmountsAndHasNoRemainingValue` |
| `SpendingLimitTests.testStoreKeepsNoLimitAndStoredAmountSeparately` | `limit-cases.json`: `testStoreKeepsNoLimitAndStoredAmountSeparately` |
| `SpendingLimitTests.testStoreRecordPersistsTheSpentAmount` | `limit-cases.json`: `testStoreRecordPersistsTheSpentAmount` |
| `SpendingLimitTests.testStoreRecordOnANewDayResetsTheSpentAmount` | `limit-cases.json`: `testStoreRecordOnANewDayResetsTheSpentAmount` |
| `DailySongRecordTests.testNewDayRemovesEarlierIdentities` | `song-record-cases.json`: `testNewDayRemovesEarlierIdentities` |
| `DailySongRecordTests.testSongIdentityNeedsItemGuid` | `song-record-cases.json`: `testSongIdentityNeedsItemGuid` |
| `DailySongRecordTests.testFileStoreLoadsSavedRecordAndReturnsEmptyForMissingOrBadFile` | `song-record-cases.json`: `testFileStoreLoadsSavedRecordAndReturnsEmptyForMissingOrBadFile` |
| `AutoBoostHeartTests.testFillFollowsPlayedAudioAndClampsAtBothEnds` | `heart-cases.json`: `testFillFollowsPlayedAudioAndClampsAtBothEnds` |
| `AutoBoostHeartTests.testDefaultAndReleaseOverrideAmounts` | `heart-cases.json`: `testDefaultAndReleaseOverrideAmounts` |
| `AutoBoostHeartTests.testVoiceOverBeforeAndAfterThreshold` | `heart-cases.json`: `testVoiceOverBeforeAndAfterThreshold` |
| `AutoBoostHeartTests.testUnavailableAutoBoostHasNoFillOrAmountAndUsesExistingReason` | `heart-cases.json`: `testUnavailableAutoBoostHasNoFillOrAmountAndUsesExistingReason` |
| `AutoBoostHeartTests.testReduceMotionRoundsDownToQuartersWithoutChangingVoiceOver` | `heart-cases.json`: `testReduceMotionRoundsDownToQuartersWithoutChangingVoiceOver` |
| `AutoBoostHeartTests.testMarkStaysUntilNextPlayOrNextResult` | `heart-cases.json`: `testMarkStaysUntilNextPlayOrNextResult` |
| `AutoBoostHeartTests.testMarkOfResultBeforeNextPlayShowsOnNextPlay` | `heart-cases.json`: `testMarkOfResultBeforeNextPlayShowsOnNextPlay` |
| `AutoBoostHeartTests.testMarkStaysAtQueueEndAndNextResultChangesIt` | `heart-cases.json`: `testMarkStaysAtQueueEndAndNextResultChangesIt` |
| `AutoBoostHeartTests.testMarkClassifiesFailedPaidUnknownAndMixedParts` | `heart-cases.json`: `testMarkClassifiesFailedPaidUnknownAndMixedParts` |
| `AutoBoostHeartTests.testFullHeartWaitsForBoostMomentAndNextPlayStartsEmpty` | `heart-cases.json`: `testFullHeartWaitsForBoostMomentAndNextPlayStartsEmpty` |
| `AutoBoostLineTests.testBeforeTextConditionsAndPrecedence` | `heart-cases.json`: `testBeforeTextConditionsAndPrecedence` |
| `AutoBoostLineTests.testAfterWithAndWithoutRecipientNames` | `heart-cases.json`: `testAfterWithAndWithoutRecipientNames` |
| `BoostStatusTextTests.testAllPartsPaid` | `status-text-cases.json`: `testAllPartsPaid` |
| `BoostStatusTextTests.testSomePartsPaid` | `status-text-cases.json`: `testSomePartsPaid` |
| `BoostStatusTextTests.testPartWithAnUnknownResult` | `status-text-cases.json`: `testPartWithAnUnknownResult` |
| `BoostStatusTextTests.testUnknownResultAndNoFailedPart` | `status-text-cases.json`: `testUnknownResultAndNoFailedPart` |
| `BoostStatusTextTests.testOnlyUnknownResultsDoNotSayBoosted` | `status-text-cases.json`: `testOnlyUnknownResultsDoNotSayBoosted` |
| `BoostStatusTextTests.testNoPartPaid` | `status-text-cases.json`: `testNoPartPaid` |
| `BoostStatusTextTests.testRetryText` | `status-text-cases.json`: `testRetryText` |
| `BoostStatusTextTests.testOverDailyLimit` | `status-text-cases.json`: `testOverDailyLimit` |
| `BoostStatusTextTests.testNothingToPay` | `status-text-cases.json`: `testNothingToPay` |
| `BoostStatusTextTests.testTooShort` | `status-text-cases.json`: `testTooShort` |
| `BoostStatusTextTests.testReasonsWithNoMessage` | `status-text-cases.json`: `testReasonsWithNoMessage` |
| `BoostStatusTextTests.testSongPaidToday` | `status-text-cases.json`: `testSongPaidToday` |
| `BoostStatusTextTests.testNoWallet` | `status-text-cases.json`: `testNoWallet` |
| `PlayerScreenModelTests.testRoutesWithNoFundingGiveBoostOnAndSupportLinksOff` | Stays in Swift. TrackActions owns the screen button state. |
| `PlayerScreenModelTests.testFundingWithNoPayableRoutesGivesSupportLinksOnAndBoostOff` | Stays in Swift. TrackActions owns the screen button state. |
| `PlayerScreenModelTests.testTrackChangeChangesBothStatesInOneValue` | Stays in Swift. TrackActions owns the screen button state. |
| `PlayerScreenModelTests.testEndedValueBlockTurnsOffBothButtons` | Stays in Swift. TrackActions owns the screen button state. |
| `PlayerScreenModelTests.testOnDemandPlayWithPayableValueGivesBoostOn` | `plan-cases.json`: `testOnDemandPlayWithPayableValueGivesBoostOn` |
| `PlayerScreenModelTests.testOnDemandPlayWithNoPayableValueGivesBoostOff` | `plan-cases.json`: `testOnDemandPlayWithNoPayableValueGivesBoostOff` |
| `PlayerScreenModelTests.testNoTrackGivesBothButtonsOff` | Stays in Swift. TrackActions owns the screen button state. |

## Acceptance Criteria

Mechanical:

1. The Rust test, the Swift runner and the Kotlin runner pass each case file of `api/cases/boost/`.
2. The cases cover each rule of ADR 0047 §The trigger items 1 to 9, §The switch back and the chapter change of
   ADR 0024.
3. The cases cover each skip reason of the three decisions, each `AutoBoostAmount` and each override choice.
4. The cases cover the limit with no limit and with a custom amount, and the song record across two days.
5. The cases cover the pairing with a delay, the heart of an on-demand play, the heart of a station candidate and
   the heart mark.
6. §Swift test map has one row for each test function of §Swift tests.
7. `cargo tree -p musicindex-api -e normal` shows no HTTP client crate (no `reqwest`, `hyper`, `ureq` or `isahc`).
8. The gate passes in the workspace: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and
   `cargo fmt -- --check`. `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh` pass.

Visual: none. The Rainbrook session checks the screens after it uses the module.

## Report

The delegate reports the changed files, the result of each check of §Acceptance criteria and each difference from
the Swift code that it found. The delegate does not commit. Write the report in ASD-STE100 Simplified Technical
English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).

## Review

The main session read the diff of the boost module, the binding and the three runners. It compared each module with
the Swift file at `530cfdb`. The main session made these changes:

- It added the case `station candidate heart` to `heart-cases.json`, because no case examined the heart of a
  station candidate. The source is `Rainbrook/BoostModel.swift:395-425` at `530cfdb`. The station override is 50
  sats, the played time is 30 seconds and the threshold is 60 seconds. Thus the fill is 0.5. A second step without
  permission gives the empty heart. The main session changed the expected fill for one run. The test then gave an
  error, so the case examines the fill.
- `SpendingLimit::remaining` and `SpendingLimit::recording` use saturating arithmetic. Swift traps on an overflow
  there. musicindex ADR 0121 R-IO-3 forbids a panic path in the crate.

An independent review by Astra found six differences from Swift. The main session corrected two of them:

- The three cases of `JingleReplayTests` used a payload with an audio time and then a `hear` step. The Swift test uses
  `holdValueEnds = false`, and thus it gives the dead block payload with no audio time. The corrected cases also give
  the dead block payload with no audio time. Thus the step gives dead `true` and no manual target.
- `spending_limit_from_stored` cannot tell a missing key from a key with a value that is not an integer. For the
  second, Swift gives `.sats(1000)`. The doc comments of the crate function and of the binding tell the app the
  contract. The app gives `None` only for a missing key. It gives `Some(0)` for a value that is not an integer. The
  case `testStoreUnknownStoredValueUsesDefault` shows that `Some(0)` gives 1000 sats.

The main session records the other four differences and does not change the code:

- Swift `String ==` compares with Unicode canonical equivalence. The crate compares the bytes of the song record
  identities and the paid blocks. It also compares the bytes in the block match of the pairing, the block compare of
  the trigger and the target match of an override. Each of these values is a GUID in ASCII, so the two results agree
  for the values of a feed. The title compares use NFC.
- `BoostPairing::next_audio_time` ignores a payload with the audio time NaN. The Swift minimum keeps a NaN that is
  first in the list. The app gives an audio time from its audio clock, and that clock does not give NaN.
- The limit arithmetic saturates where Swift traps (see above). An overflow needs a spent quantity near `i64::MAX`.
- The on-demand threshold of `decide_on_demand` changes a value above `i64::MAX` to `i64::MAX`. Swift traps there. The
  minimum play time of the app is a small number of seconds.

## Correction Of 2026-12-13: The Singular For 1

Operator choice (orchestrator request of 2026-12-13): a boost text gives "1 sat" and "1 second" for a count of 1.
It gives "sats" and "seconds" for each other count. "Only 1 sat of the daily limit remains" uses the singular verb.
"The result of 1 payment is not known" also uses the singular. The iPhone test expects "1 payments". That
expectation is a defect, and the lib case is the reference (orchestrator choice of 2026-12-13). The helper
`status_text::noun` gives the word.

# API Task 061: The Crate Keeps The Value Of Each On-Demand Play

Owner: Rainbrook ADR 0047 §Auto-boost of an on-demand item items 3 and 7, §The value of an on-demand item and
§Manual boost. musicindex ADR 0117 R-CORE-1 owns the rule that the app only reads, pays and draws.

Source: a message from the orchestrator session on 2026-12-20. The rules come from `Rainbrook/BoostModel.swift`
at Rainbrook 689cc77 (`playReads`, `playValues`, `startOnDemandPlay`, `onDemandMoment`) and from
`AutoBoostModel.kt` at Rainbrook for Android 4f48158 (`playRecords`, `startOnDemandPlay`, `onDemandMoment`,
`refresh`).

Status: done.

## Decisions

1. An object that the app keeps, `boost::play_values::PlayValues`. The binding name is `BoostPlayValues`,
   with the `Boost` prefix of `BoostTrigger` and `BoostPairing`. Each app has a private type `PlayValue`. The app keeps one object for all plays.
2. The app keeps the async read, the wait for the read at the boost moment, the decision call and the payment.
   The object keeps only the read result of each play and applies the rules for that result.
3. The object does not keep the info menu feed of Android `playInfoSources`. That source is for the info menu, and
   the iPhone reads its info menu feed separately.

## Comparison Of The Two Apps

The two apps apply the same rules, with these differences:

- Android gives a manual target for a payload with no payable destination. The iPhone gives no target
  (`TrackActions(onDemandTitle:artist:payload:)` tests `isPayable`). ADR 0047 §Manual boost says that there is no
  manual target "when the value has no payable destination". The object follows the ADR. Android gets the ADR rule
  when it uses `manual_target`.
- Android decides one time for each play (`hasMoment`) and starts a read one time for each play identity
  (`startedPlayIds`). The iPhone has no moment guard, and its start guard stops at the end of the play. The play
  counter gives one moment for each play at `leave`, and each play has a new identity. Thus the two apps show the
  same result. The object keeps the two Android guards.

## Rules

- Rule A: only the first start of a play identity gives true. The app reads the value only then.
- Rule B: the musicindex read keeps the payload only when the feed read gave a result. The release name is the feed
  title, else the item title.
- Rule C: the library read of a private key keeps its payload. The release name is the release title of the
  library track, else the item title.
- Rule D: the release override target is `on_demand_target(feed_guid)`.
- Rule E: a read for a play that is not open keeps nothing and gives false.
- Rule F: `has_value` is none while the read runs and after the end. Else it states if the read gave a payload.
- Rule G: the manual target exists only for an open play with a payable payload. A missing artist gives an empty
  artist.
- Rule H: only the first moment of an open play gives true. The app decides the auto-boost only then.
- Rule I: the play keeps its value and its manual target until the app calls `end`. The app calls `end` after the
  read is complete, and decides with the value that `end` gives.

## Files

- Read: the two app sources above, `api/src/boost/overrides.rs`, `api/src/boost/plan.rs`,
  `api/src/play_feed.rs` and `api/src/player/on_demand.rs`.
- Change: `api/src/boost/play_values.rs`, `api/src/boost/mod.rs`, `ffi/src/boost.rs`, `ffi/src/api.rs`,
  `api/tests/boost_cases.rs`, `api/cases/boost/play-values-cases.json`, `ffi/tests/swift/boost/main.swift`,
  `ffi/tests/kotlin/boost/BoostCases.kt` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Play values state | new | api/src/boost/play_values.rs | Searched api/src/boost, api/src/player and ffi/src: no type keeps the read result of a play. `OnDemandPlays` counts the audio only. |
| Release target | reuse | api/src/boost/overrides.rs | `on_demand_target` gives the release target. |
| Manual target | reuse | api/src/boost/plan.rs | `ManualBoostTarget::OnDemand` is the target. |
| Play feed record | extend | ffi/src/api.rs | The binding `PlayFeed` gets a conversion to the crate `PlayFeed`. It replaces the inline conversion in `info_menu_state`. |
| Boost cases and runners | extend | api/tests/boost_cases.rs | The subject `play-values` joins the boost subjects. |

## Case File

`api/cases/boost/play-values-cases.json` has 13 cases with the steps `pv_start`, `pv_read_feed`,
`pv_read_library`, `pv_read`, `pv_moment` and `pv_end`.

## Acceptance Criteria

Mechanical:

1. The Rust test `boost_cases` passes each case of `play-values-cases.json`.
2. The Swift and Kotlin boost runners pass each case of `play-values-cases.json`.
3. `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass for `musicindex-api`
   and `musicindex-ffi`. `api/Cargo.toml` gets no HTTP client dependency.

Visual: none in this repository.

## Changes For The Apps At The Pin

- Each app keeps one `BoostPlayValues` object in its boost model.
- At the start of a play, the app calls `start` only when it can start the read at that time. On the iPhone, that
  is after the `library` and `musicIndex` guards, because `RootView` calls the start again when these are set.
- When `start` gives true, the app reads the value. Then it calls
  `readFeed` with the feed read and the track value payload, or `readLibrary` for a private key.
- The heart and the line take `hasValue(playId)`. The manual target comes from `manualTarget(playId, title,
  artist)`. The override sheet takes `value(playId)`. The override amount takes `value(playId).release`.
- At the boost moment, the app continues only when `moment(playId)` gives true. It waits for the read, calls
  `end(playId)`, and decides and pays with the value that `end` gives.
- iPhone: the `PlayFeed.playPayload` extension in `Rainbrook/Core/MusicIndexAPI.swift` is then dead, because
  rule B holds the gate.
- Android: `PlayRecord.value`, `PlayRecord.hasMoment`, `startedPlayIds` and the `payload.takeIf { read != null }`
  gate are then dead. `playRecords` keeps the item and the read job.

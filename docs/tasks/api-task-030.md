# Task 030: The Download Rules

Owner: musicindex ADR 0117 R-CORE-1, ADR 0121 R-IO-1 and R-IO-2, ADR 0125 and ADR 0126. Also Rainbrook ADR 0044
items 25 to 33 and ADR 0037 §The data source item 4. The brief is `research_notes/client-apps/downloads-lib-brief.md` in
musicindex-research (commit b4f37e6). The orchestrator sent this task on 2026-12-12 as parity step 5.

Orchestrator choice on 2026-12-12: the rules go in the module `api/src/download/` of musicindex-api. The HTTP
download stays in each app (R-IO-1).

Main session choice on 2026-12-12: the module also holds the rules of `Rainbrook/DownloadModel.swift` that are not
platform work. They go in the model `DownloadModel`, in the event and effect form of ADR 0125. These rules are:

- The pending deletions and the start after a restart.
- The match of a result with its task.
- The stop filter, the download filter and the progress step.
- The file store decision.

Without them, Rainbrook for Android must copy them. The brief names `DownloadModel.swift` only as a caller. This choice is open for the orchestrator.

## Goal

Rainbrook for iPhone has the download rules only in Swift. Rainbrook for Android has no download code. Move the rules
of these Swift files at Rainbrook `530cfdb` into `api/src/download/`, with the Swift and Kotlin bindings:

- `Rainbrook/Core/DownloadQueue.swift` (all): `DownloadJob`, `DownloadJobState`, `DownloadQueue` and
  `LibraryItemState` without `symbol`. Each app keeps its icon source (musicindex ADR 0126 R-LIBRARY-5).
- `Rainbrook/Core/DownloadStore.swift`: the file name rule, the GUID of a file name, the extension rule of `store`,
  the stored forms of `queue.json` and `pending-deletions.json` and `PlaybackSource`. The file system stays in Swift.
- `Rainbrook/Core/DownloadWhatYouAddSetting.swift`: only the key and the default value. The store stays in Swift.
- `Rainbrook/DownloadModel.swift`: the rules of the main session choice above. The `URLSession`, the background
  events, the lock of the delegate and the main actor stay in Swift.

The module has no clock, no network call, no file system and no store. The app gives each time of its monotonic
clock, each file list, each task identifier and each HTTP result.

## Files

- Read: the four Swift files above at `530cfdb` (`git -C ~/build/xcode/rainbrook show 530cfdb:PATH`),
  `Rainbrook/Core/MusicIndexAPI.swift` lines 370 to 385 (`RetryAfter`), the Swift tests in §Swift tests,
  `docs/adr/0044-*.md` in `~/build/xcode/rainbrook`, `~/build/musicindex/docs/adr/0126-*.md`,
  `api/src/library/mod.rs`, `api/src/library/stored.rs`, `api/src/player/queue.rs`, `api/src/paging.rs`,
  `api/src/library/private_feed.rs` (the use of `url`), `ffi/src/library.rs`, `ffi/src/player.rs`,
  `ffi/src/lib.rs`, `api/cases/library/make-fixtures/` and the runners `ffi/tests/swift/run.sh`,
  `ffi/tests/kotlin/run.sh`, `ffi/tests/swift/boost/main.swift` and `ffi/tests/kotlin/boost/BoostCases.kt`.
- Change: `api/src/lib.rs`, the new files in `api/src/download/`, the new case files and fixtures in
  `api/cases/download/`, `api/cases/library/make-fixtures/main.swift`, `api/cases/library/make-fixtures/run.sh`,
  `api/cases/library/make-fixtures/README.md`, the new `api/tests/download_cases.rs`, the new
  `ffi/src/download.rs`, `ffi/src/lib.rs`, `ffi/tests/swift/run.sh`, the new
  `ffi/tests/swift/download/main.swift`, `ffi/tests/kotlin/run.sh`, the new
  `ffi/tests/kotlin/download/DownloadCases.kt`, and the section §Swift test map of this file.
- Do not change a file in `~/build/xcode`. Do not change `AGENTS.md`. The main session changes it.
- Do not change the existing fixtures in `api/cases/library/`. If the fixture tool writes them again with other
  bytes, put back the committed bytes with `git checkout -- api/cases/library/*.json` and tell it in the report.
- Do not commit. Leave each change in the working tree. The main session reads the diff and makes the commit.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Library track | reuse | api/src/library/stored.rs | A job comes from a `LibraryTrack`: its feed GUID, track GUID and audio URL. |
| Queue item | reuse | api/src/player/queue.rs | `PlaybackSource` selects the file or the audio URL of a `QueueItem`. |
| Retry-After seconds | reuse | api/src/paging.rs | `retry_after_secs` is the Swift `RetryAfter.seconds`: 30 for a bad value, 0 for a negative value. |
| URL parse | reuse | api/Cargo.toml | The crate `url` gives the host and the path of an audio URL. |
| View model form | reuse | api/src/library/mod.rs | `DownloadModel` uses the `update`, effect and view form of `LibraryModel` (ADR 0125). |
| Library fixture tool | extend | api/cases/library/make-fixtures/main.swift | It writes the iPhone files with the Swift encoder. |
| Download queue, item state and model | new | api/src/download/ | Searched `api`, `fetch` and `ffi` on 2026-12-12: no queue, no job state, no item state and no download model type. |
| Download with progress | reuse | fetch/src/download.rs | Only the app side can use it. It makes a network call, so the client crate does not call it (R-IO-1). |
| Binding mutex | reuse | ffi/src/lib.rs | `crate::lock` holds each binding object. |
| Library and player binding records | reuse | ffi/src/library.rs | Use the binding `LibraryTrack` record and the binding queue item record of `ffi/src/player.rs`. |
| Base64 decode | new | api/Cargo.toml | Searched `api/Cargo.toml` and `Cargo.lock` on 2026-12-12: no base64 crate in the client crate. `base64` 0.22 reads the GUID of a file name. |
| Percent encoding | new | api/Cargo.toml | Searched `api/Cargo.toml` on 2026-12-12: `url` encodes a whole URL only. `percent-encoding` 2 encodes the stem of a file name. |
| Download binding | new | ffi/src/download.rs | Searched `ffi/src` on 2026-12-12: no download object. The module follows `ffi/src/boost.rs`. |

## Design

Each item keeps the behavior of the Swift code at `530cfdb`. When this design and the Swift code do not agree, stop
and report. Do not select one.

### Types And Numbers

1. A time is `now_ms: u64` of the monotonic clock of the app, in milliseconds. The Swift code uses the uptime in
   seconds. A rate limit time is `now_ms + seconds * 1000`, with saturating arithmetic.
2. A fraction is `f64`. A count is `u32`.
3. Each public type has a doc comment. No function panics (musicindex ADR 0121 R-IO-3).

### The Queue (`queue.rs`)

4. `DownloadJob { feed_guid, track_guid, audio_url }` with `From<&LibraryTrack>`. Its identifier is the track GUID.
5. `DownloadJobState` is `Queued`, `Running` or `Failed`.
6. `DownloadQueue` has `MAXIMUM_RUNNING` 3, `MAXIMUM_TRIES` 3 and each operation of the Swift type: `enqueue(jobs)`,
   `start(now_ms) -> Vec<DownloadJob>`, `finished(track_guid)`, `failed(track_guid, rate_limit_secs: Option<u64>,
   now_ms)`, `cancel(track_guids)`, `requeue_running(except)`, `state(track_guid)` and `next_start(now_ms)`.
7. `start` keeps the Swift sequence: entries in stored sequence, a maximum of 3 running jobs, never two running jobs of
   one feed, and no job of a stopped host.
8. The host of a job is the host of its audio URL in lowercase. A URL with no host is never stopped. A stop of a host
   keeps the later of the old and the new time.
9. `next_start(now_ms)` gives the earliest stop time after `now_ms`, or `None`.

### The Stored Forms (`stored.rs`)

10. `queue.json` is the Swift `Codable` form: `{"entries":[{"job":{"feedGuid":…,"trackGuid":…,"audioURL":…},
    "state":{"queued":{}},"tries":0}]}`. The state is an object with one empty object, as the Swift encoder writes an
    enum with no raw value. Verify each form against the fixture of item 26. The stop times are not in the file.
11. `DownloadQueue::read(bytes)` gives an empty queue for bytes that it cannot read. `write()` gives the JSON bytes.
12. `pending-deletions.json` is a JSON array of track GUIDs. `read_pending_deletions(bytes)` gives an empty set for
    bytes that it cannot read. `write_pending_deletions(set)` writes the GUIDs in sorted sequence.

### The File Name (`file_name.rs`)

13. `download_file_stem(track_guid)` gives `track-` and the standard Base64 of the UTF-8 bytes of the GUID, with `+`
    changed to `-` and `/` changed to `_`. The padding `=` stays.
14. `download_file_name(track_guid, audio_url)` gives the stem, a period and the extension. The extension is the path
    extension of the audio URL, or `mp3` when it has none. Follow `URL.pathExtension` of Foundation: the query and
    the fragment are not in the path, and the extension is the text after the last period of the last path
    component. Put each case of a URL that you cannot verify in the report.
15. `download_track_guid(file_name)` removes the extension, needs the prefix `track-`, changes `-` to `+` and `_` to
    `/`, and decodes the Base64 with padding. It gives `None` for a bad Base64 text or bytes that are not UTF-8.

### The Item State (`item_state.rs`)

16. `LibraryItemState` is `NotInLibrary`, `InLibrary`, `Queued`, `Downloading { fraction }`,
    `Partly { downloaded, of }`, `Downloaded` or `Failed`. It has `word()`, `page_word()`, `tap()` and
    `color_role()` with the Swift values. `DownloadTap` is `AddToLibrary`, `More`, `StopDownload` or
    `RetryDownload`. `ItemColorRole` is `Secondary`, `Accent` or `Warning`.
17. `track_item_state(in_library, has_file, job, fraction)` and `release_item_state(in_library, tracks)` follow
    `LibraryItemState.track` and `.release`. A fraction that is not finite is 0, and the bound is 0 to 1.
18. The word of `Downloading` is `Downloading, N percent`, where N is the bounded fraction times 100, rounded half
    away from zero.

### The Model (`model.rs`)

19. `DownloadModel::new()` and `update(DownloadEvent) -> Vec<DownloadEffect>`. Events:
    - `Launch { queue: Option<Vec<u8>>, pending_deletions: Option<Vec<u8>>, downloaded: Vec<String> }`: the files
      and the downloaded GUIDs that the app found. The model cancels the pending deletions in the queue, blocks them
      for the file store, and gives `DeleteFiles` and `SavePendingDeletions` of an empty set. The downloaded set
      does not contain the deleted GUIDs.
    - `Recovered { tasks: Vec<ExistingTask { track_guid: Option<String>, task_id: String, live: bool }>, now_ms }`:
      the tasks of the platform session after a restart. A task is kept when it has a GUID, the queue state of the
      GUID is running and `live` is true. Else the model gives `CancelTask`. Then the model replays the early
      results, requeues each running job with no kept task, becomes ready and starts the queue.
    - `TaskStarted { track_guid, task_id }`: the app made the task of a `StartDownload`. It is the `allow` call of
      the Swift delegate.
    - `Progress { track_guid, task_id, fraction: Option<f64> }`.
    - `Completed { track_guid, task_id, outcome, now_ms }`, where `DownloadOutcome` is `Stored` or
      `Failed { status: Option<u16>, retry_after: Option<String> }`. Status 429 gives the rate limit with
      `retry_after_secs`. Before `Recovered`, the model keeps the result and replays it as the Swift `earlyResults`.
    - `Enqueue { jobs, now_ms }`, `Stop { track_guids, now_ms }`, `MarkForDeletion { track_guids }`,
      `Keep { track_guids }`, `Commit { track_guids, now_ms }`, `CancelAndDelete { track_guids, now_ms }` and
      `Wake { now_ms }`.
20. Effects: `StartDownload { job }`, `ResumeTask { task_id }`, `CancelTask { task_id }`,
    `DeleteFiles { track_guids }`, `SaveQueue { json }`, `SavePendingDeletions { json }` and `WakeAt { at_ms }`.
    The effects keep the sequence of the Swift calls. Each start of the queue gives `SaveQueue`. A new `WakeAt`
    replaces the earlier one. A `Wake` with nothing to start is harmless.
21. Queries: `track_state(track_guid, in_library)`, `release_state(in_library, tracks: &[(String, bool)])`,
    `can_download(track_guid)`, `has_download(track_guid)`, `plays_from_file(track_guid)` and
    `may_store(track_guid, task_id)`. `may_store` is the store check of the Swift delegate: the task is not
    canceled, and the GUID is not blocked or the task is the allowed task of the GUID.
22. `Progress` changes the stored fraction only when the rounded percent changes, or when the fraction becomes
    `None`. The update gives no effect. The app reads the state again after each update.
23. `can_download`, `has_download`, `stop`, `commit`, `cancel_and_delete` and `track_state` follow the Swift model,
    with the pending deletions.

### The Playback Source And The Setting (`playback.rs`)

24. `playback_source(item: &QueueItem, downloaded: &BTreeSet<String>)` gives `PlaybackSource::File { track_guid }`
    when the GUID is downloaded, else `PlaybackSource::Stream { audio_url }`.
25. `DOWNLOAD_WHAT_YOU_ADD_KEY` is `rainbrook.downloads.downloadWhatYouAdd` and `DOWNLOAD_WHAT_YOU_ADD_DEFAULT` is
    `false`.

### The Fixtures

26. Extend the fixture tool. It writes `api/cases/download/iphone-download-queue.json` and
    `api/cases/download/iphone-pending-deletions.json` with the Swift encoder of Rainbrook `DownloadQueue` and
    `Set<String>`. The queue has a queued job, a running job, a failed job with three tries and an audio URL with a
    query. Use example data only. Record the Rainbrook commit in the README.
27. A case reads each fixture and writes the same JSON value. A JSON value compare ignores the key sequence, the
    escape of `/` and, for the pending deletions, the array sequence.

### The Binding (`ffi/src/download.rs`)

28. `DownloadQueue` and `DownloadModel` are UniFFI objects with a `Mutex`. `DownloadQueue` has the operations of
    item 6 and `read` and `write`. `DownloadModel` has `update` and the queries of item 21.
29. Free functions: `download_file_stem`, `download_file_name`, `download_track_guid`, `track_item_state`,
    `release_item_state`, `library_item_word`, `library_item_page_word`, `library_item_tap`,
    `library_item_color_role`, `read_pending_deletions`, `write_pending_deletions`, `playback_source`,
    `download_what_you_add_key` and `download_what_you_add_default`. A binding module only changes the types.

## Cases

30. The case files are in `api/cases/download/`: `queue-cases.json`, `stored-cases.json`, `file-name-cases.json`,
    `item-state-cases.json`, `model-cases.json` and `playback-cases.json`. Each case has `name`, `owner` (the ADR and
    its item) and `source` (the Swift test function, or the Swift file and its lines).
31. A queue case and a model case are a list of steps. Each step gives one operation and its input, and the expected
    result: the started jobs, the effects, the states that the step names and `next_start`.
32. The cases cover each item of the acceptance criteria of the brief:
    - The maximum of 3 running jobs, one running job for each feed, and the maximum of 3 tries.
    - The stop of a host after a rate limit, a host in uppercase, and the end of the stop.
    - Cancel, and the requeue after a restart.
    - Each of the seven item states of a track and of a release, with each word, page word, tap and color role.
    - The file name of a GUID with `+` and `/` in its Base64 form, a GUID with non-ASCII text, a bad file name.
    - The two fixtures.
    - In the model: the launch with pending deletions, and the recovery with a live task, a dead task and a task
      with no GUID.
    - In the model: an early result, a result of an old task, a 429 result and the progress step.
    - In the model: the stop filter, the commit, the keep and `may_store` after a cancel.
33. `api/tests/download_cases.rs`, `ffi/tests/swift/download/main.swift` and
    `ffi/tests/kotlin/download/DownloadCases.kt` run each case file. Add the subject `download` to the two `run.sh`
    scripts. Each runner prints the number of cases of each file.

## Swift Tests

These Swift test files at `530cfdb`, in `~/build/xcode/rainbrook/Tests/RainbrookCoreTests/`, test the rules:

| File | Tests |
| --- | --- |
| `DownloadQueueTests.swift` | 6 |
| `DownloadStoreTests.swift` | 5 |

34. Each test function that tests a rule of §Design becomes one case or more. Its name is the `source` of the case.
35. A test function that tests only the file system or the UserDefaults store does not become a case. Its row in
    §Swift test map says why.

## Swift Test Map

The delegate fills this table. It has one row for each test function of the files of §Swift tests.

| Swift test | Case or reason |
| --- | --- |
| `testSequenceSkipsBusyReleasesAndLimitsRunningJobs` | `queue-cases.json`: sequence and duplicates. |
| `testThreeFailuresAndExplicitRetry` | `queue-cases.json`: three tries and explicit retry. |
| `testRateLimitStopsHostAndFileDropsTheStop` | `queue-cases.json`: host stop and round trip. |
| `testRecoveryCancellationAndRoundTrip` | `queue-cases.json`: cancel and recovery. |
| `testLibraryItemStatePrecedenceAndWords` | `item-state-cases.json`: track states, release states and words. |
| `testRetryAfterPreservesWholeSecondParsing` | `model-cases.json`: Retry-After cases. |
| `testStoreMovesSafeFileAndDeletesAcrossExtensions` | `file-name-cases.json`: file names and GUIDs. The file system stays in the app. |
| `testQueueAndPendingDeletionsPersistenceAndInvalidFiles` | `stored-cases.json`: fixtures and invalid files. |
| `testPlaybackSourceAndLibraryJob` | `playback-cases.json`: Library job and playback sources. |
| `testSettingDefaultsOffAndPersists` | `playback-cases.json`: setting key and default. UserDefaults stays in the app. |
| `testWriteThrowsWhenFolderIsAFile` | No case. This test checks only file system errors. |

The pinned source has five functions in `DownloadStoreTests.swift`. The count of six in §Swift tests is incorrect.


## Acceptance Criteria

Mechanical:

1. The Rust test, the Swift runner and the Kotlin runner pass each case file of `api/cases/download/`.
2. The cases cover each item of §Cases item 32.
3. A case reads each iPhone fixture of item 26 and writes the same JSON value.
4. §Swift test map has one row for each test function of §Swift tests.
5. `cargo tree -p musicindex-api -e normal` shows no HTTP client crate (no `reqwest`, `hyper`, `ureq` or `isahc`).
6. The existing fixtures in `api/cases/library/` have no change.
7. The gate passes in the workspace: `cargo build`, `cargo test`, `cargo clippy --workspace --all-targets -- -D
   warnings` and `cargo fmt --all -- --check`. `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh` pass.

Visual: none. The Rainbrook and Android sessions check the screens after they use the module.

## Report

The delegate reports the changed files, the result of each check of §Acceptance criteria and each difference from
the Swift code that it found. The delegate does not commit. Write the report in ASD-STE100 Simplified Technical
English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).

## Review

The main session read the diff of the delegate. An independent review with `gpt-6-astra` found five differences from
the Swift code. The main session corrected three of them and added cases:

1. Late task registration. Swift registers a task before a different event can run. In the crate, the app sends
   `TaskStarted` after the effect batch. A `TaskStarted` after `Stop` gave `ResumeTask`, and the stopped track then
   got a file. The model resumes a task only when its job is running and has no task, and else it gives
   `CancelTask`. The model case "late task after stop and second task" shows this.
2. File name alphabet. Swift changes `-` to `+` and `_` to `/`, and then reads the standard Base64 alphabet. Thus
   Swift also reads `+` and `/`. The crate does the same at this time. The file name cases with `4L++` show this.
3. Stored state payload. The Swift decoder needs one key with an object. The crate accepted an array and two keys.
   The crate refuses them at this time, and the queue read gives an empty queue. Two stored cases show this.

Operator choice: the main session accepted two differences.

4. Swift compares two strings with canonical equivalence. The crate compares the bytes. A GUID from the node is UUID
   text, so the two compares give the same result.
5. `retry_after_secs` of `api/src/paging.rs` removes a newline around the number, and Swift does not. An HTTP header
   value cannot hold a newline, and the other lists use the same function.

The review found the Foundation source code for the padding rules of `download_track_guid` at `swift-6.2-RELEASE`.
Four or more `=` give one zero byte, more padding than necessary is accepted and the decoder ignores trailing bits. No test ran
on an Apple binary, so this source code is not a check of the installed Apple version.

`DownloadModel` moves into the crate. The orchestrator can change this choice.


# Task 010: The Library Step Function And Its Stored Form

Owner: musicindex ADR 0117 R-CORE-1, ADR 0121 R-IO-1, ADR 0125 R-VIEW-1 to R-VIEW-3 and R-VIEW-4 item 2 (the
Library lists are part of the API client subject). Rainbrook ADR 0044 (the Library). The source is
`research_notes/client-apps/library-model-lib-brief.md` in musicindex-research at `ec846f4`, items 1 to 4. It is
step 1 of the Android parity plan, which the operator approved on 2026-12-09.

This is the first of three tasks:

- Task 010 (this task): the state, the stored form, the add, remove and follow events, and the type word rule.
- Task 011: the Library lists, the sorts, the text filter, the saved filter and the search items (brief items 5
  and 6).
- Task 012: the requests of the followed feeds, of the artist facts and of the public data, and the Library add from
  a target (brief items 7 and 8).

## Goal

The Library of Rainbrook is in Swift only. Move its state and its stored form into `musicindex-api` as a step
function (ADR 0125 R-VIEW-1), with the Swift and Kotlin bindings.

### The Stored Form

1. Add Rust types for `LibraryContents`, `LibraryRelease`, `LibraryTrack`, `LibraryArtistInputs`, `FollowList`,
   `Follow` and `Follow.Kind` of `~/build/xcode/rainbrook/Rainbrook/Core/LibraryStore.swift`, `Follows.swift` and
   `LibraryArtists.swift`. The JSON keys are the Swift property names, for example `singleTracks`, `feedGuid` and
   `artworkURL`. The `Follow.Kind` values are `artistName`, `artistPublisher`, `playlist` and `curator`.
2. The read accepts each Library file and each follow file that the iPhone app writes now. It also accepts a file
   from before 2026-12-07 with no `releaseKind` and no `trackCount` (Rainbrook commit `39a84cd`). A missing optional
   field and a `null` field give `None`. A missing or unreadable file gives the empty value, as
   `JSONFileStore` does.
3. A date field (`releaseDate`) is a JSON number: the seconds since 2001-01-01 00:00:00 UTC, the
   `deferredToDate` form of `JSONEncoder`. The stored form keeps the number as it is, so a write gives the same
   number. The view and each Rust function give Unix seconds (`i64`). The offset is 978307200 seconds.
4. The fields `source`, `valueBlocks` and `channelValueBlocks` belong to the private feed library, which a later
   step moves. Keep each of them as an opaque JSON value (`serde_json::Value`), so a read and a write lose no data.
   The binding gives each of them as JSON text.
5. The write gives the JSON form that the iPhone decoder reads: the same keys, a `None` field left out, and no
   pretty print.
6. The crate does not open a file. The app reads and writes the bytes (brief item 2).

### The Step Function

7. Add `LibraryModel` with `new()`, `update(event) -> Vec<LibraryEffect>` and `view() -> LibraryView`. Use the
   form of `SearchList` in `api/src/search_list.rs`.
8. The events of this task:
   - `Load { library: Option<Vec<u8>>, follows: Option<Vec<u8>> }`: the bytes of the two files, or `None` when a
     file is missing. The load applies the type word rule (item 11). When the rule changes the contents, the load
     gives a `SaveLibrary` effect, as `LibraryStore.read` saves the change.
   - `AddRelease`, `AddTrack`, `RemoveRelease { feed_guid }`, `RemoveTrack { track_guid }`: the rules of
     `LibraryContents.add` and `remove` in Swift. A change gives a `SaveLibrary` effect. An event that changes
     nothing gives no effect.
   - `SetArtistInputs { feed_guid, inputs }`: the rule of `LibraryContents.setArtistInputs`.
   - `Follow`, `Unfollow { kind, key }`: the rules of `FollowList.add` and `remove`. A change gives a
     `SaveFollows` effect.
   - `Closed`, `AppPaused`, `AppResumed` (ADR 0125 R-VIEW-3 item 2). In this task they change no state.
9. `LibraryEffect` has `SaveLibrary { json: Vec<u8> }` and `SaveFollows { json: Vec<u8> }`. Tasks 011 and 012 add
   `Send` and `WakeAt`, with the fields of `ListEffect` in `api/src/request.rs`.
10. `LibraryView` gives the releases and the single tracks in Library order, the follows in add order,
    `all_tracks` (the rule of `LibraryContents.allTracks`), and the functions `contains_feed`, `contains_track` and
    `is_followed`. Each row has a stable ID (ADR 0125 R-VIEW-3 item 1): the feed GUID of a release, the track GUID
    of a track, and the kind and the key of a follow.

### The Type Word Rule

11. Port `LibraryContents.withTypeWordsAgain` and `LibraryContents.typeWord`. Use `release_type_word` of
    `publisher/src/row_text.rs`, which the Swift code calls through the binding. A private item (`isPrivate` in
    Swift, from `source`) keeps its type word.

### The Binding

12. Expose `LibraryModel`, its events, its effects and its view through UniFFI in a new module
    `ffi/src/library.rs`. Use the form of the `SearchList` binding in `ffi/src/api.rs`.

### The Fixtures

13. Make three fixture files with the Swift types and `JSONEncoder()` of Rainbrook:
    `api/cases/library/iphone-library-current.json`, `api/cases/library/iphone-library-before-2026-12-07.json` and
    `api/cases/library/iphone-follows.json`. Use invented titles and GUIDs, with no personal data. The fixtures
    contain these items:
    - A release with tracks, a single track, and a track with `artistInputs`.
    - A private item with `source` and `valueBlocks`, and a release date.
    - Each `Follow.Kind`, and the stored words "Album", "Single" and "Release".
14. First try `swift build --target RainbrookCore` in `~/build/xcode/rainbrook`. If it fails on Linux, compile a
    small tool with `swiftc` from the Rainbrook files that hold the Codable types. Give a stub for each function of
    the binding that the encoder does not call. Keep the tool and a short note of the Rainbrook commit in
    `api/cases/library/make-fixtures/`. Do not change a file in `~/build/xcode`.

## Files

- Read: the brief, the Swift files of items 1 and 11, `Tests/RainbrookCoreTests/LibraryStoreTests.swift` and
  `FollowsTests.swift` in Rainbrook, `api/src/search_list.rs`, `api/src/request.rs`, `api/src/feed_page.rs`,
  `api/src/lib.rs`, `publisher/src/row_text.rs`, `ffi/src/api.rs`, `ffi/src/lib.rs`, `ffi/tests/swift/run.sh`,
  `ffi/tests/kotlin/run.sh`, `ffi/tests/swift/api/main.swift` and `ffi/tests/kotlin/api/ApiCases.kt`.
- Change: `api/src/library/` (new), `api/src/lib.rs`, `api/Cargo.toml` if necessary, `api/cases/library/` (new),
  `api/tests/library_cases.rs` (new), `ffi/src/library.rs` (new), `ffi/src/lib.rs`, the Swift and Kotlin case
  runners and their `run.sh` files, and this file (the section "Result").
- Do not change `AGENTS.md`, `fetch/`, `fetch-guard/` or `tags/`. A different task changes `fetch/` at the same
  time.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Step function form | reuse | api/src/search_list.rs | `SearchList` has `new`, `update` and `view` (ADR 0125 R-VIEW-1). |
| Effects of a request | reuse | api/src/request.rs | `ListEffect` gives the fields of `Send` and `WakeAt` for tasks 011 and 012. |
| Type word | reuse | publisher/src/row_text.rs | `release_type_word` is the rule that the Swift code calls through the binding. |
| Release record and Library track | reuse | api/src/feed_page.rs | `FeedPageRelease` and `library_track`. Task 012 makes Library items from them. Do not copy them. |
| UniFFI binding | extend | ffi/src/lib.rs | A new module for the Library. |
| Swift case runner | extend | ffi/tests/swift/run.sh | It runs the Library case file. |
| Kotlin case runner | extend | ffi/tests/kotlin/run.sh | It runs the Library case file. |
| Library state, stored form and follows | new | api/src/library/ | Searched api, feed, publisher, search and ffi on 2026-12-09: no Library or follow type. |

## Acceptance Criteria

Mechanical:

1. The case file `api/cases/library-cases.json` gives lists of events, and the effects and the view after each
   event (ADR 0125 R-VIEW-1 item 5). The Rust test, the Swift runner and the Kotlin runner run it.
2. The cases cover: the add of a release and of a track, a duplicate add, a release that takes its single tracks, a
   release that replaces a release in its position, the remove of a release, the remove of a track that keeps the
   other tracks of its release as single tracks, an unknown ID, a follow of each kind, a duplicate follow and an
   unfollow. Each case of `LibraryStoreTests.swift` and `FollowsTests.swift` that tests a rule of this task has a
   case with the same values.
3. The cases cover the type word rule: a stored kind, a stored count, a stored "Release" of a release with tracks,
   a stored "Release" of a single track, a stored "Album", and a private item that keeps its word. A load that
   changes a word gives `SaveLibrary`, and a load that changes nothing gives no effect.
4. A case loads each fixture of item 13. The view has the values of the fixture. A Rust test writes the contents
   again and compares the JSON value with the fixture: equal keys and equal values, with the type word changes of
   item 11 only.
5. A case loads a missing file, an empty file and a file that is not JSON, and gets the empty value.
6. `cargo tree -p musicindex-api -e normal` shows no HTTP client.
7. The gate of `project-baseline` passes in `api/` and `ffi/`: `cargo build && cargo test`,
   `cargo clippy --all-targets -- -D warnings` and `cargo fmt -- --check`. `ffi/tests/swift/run.sh` and
   `ffi/tests/kotlin/run.sh` pass.

Visual: none.

## Rules For The Implementer

- Write each comment and each doc comment in ASD-STE100 Simplified Technical English. The skill is
  `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Do not commit. Leave the change in the working tree. The main session reads the diff and commits.
- A subagent does not make an architecture decision. If an item cannot be done as written, or a Swift rule needs a
  platform API, stop and report it.

## Result

Complete on 2026-12-09.

Main session review corrections (an independent review found the two defects, and the main session confirmed them):

- A read of a JSON number lost one unit of the last digit, for example `978307100.1234567`. `api/Cargo.toml` turns
  on the `serde_json` feature `float_roundtrip`. The unit test `a_write_keeps_the_stored_date_number` holds it.
- Swift `String` equality uses canonical equivalence. The follow key compare now uses NFC, and the case
  `follow-key-uses-canonical-equivalence` holds it. The GUID compares stay byte compares.

`api/src/library/` holds the Library state, the stored JSON types, the follow list, and the type word rule.
The model makes no file or network call.
Stored dates keep their JSON numbers. The view and event inputs use Unix seconds.
The three private feed fields stay as opaque JSON values.

`ffi/src/library.rs` extends the UniFFI binding with `LibraryModel`, its events, its effects, and its view.
The methods are `new`, `update`, `view`, `contains_feed`, `contains_track`, and `is_followed`.
Opaque fields cross the binding as JSON text. An unreadable JSON input gives an error before the model changes.
The binding uses `serde_json`, so `ffi/Cargo.toml` and `Cargo.lock` also changed.

The shared case file has 20 cases and 56 event steps.
The Rust, Swift, and Kotlin tests compare each effect and each view.
The Swift encoder tool made the three iPhone fixtures from Rainbrook commit `c492368fad9fd2b4427004666a794ff54415561d`.
The fixture note records the command and the source.
No Rainbrook source file changed.

Checks passed:

- `cargo build -p musicindex-api -p musicindex-ffi`
- `cargo test -p musicindex-api -p musicindex-ffi`
- `cargo clippy -p musicindex-api -p musicindex-ffi --all-targets -- -D warnings`
- `cargo fmt -p musicindex-api -p musicindex-ffi -- --check`
- `bash ffi/tests/swift/run.sh`
- `bash ffi/tests/kotlin/run.sh`
- `cargo tree -p musicindex-api -e normal`: no HTTP client.
- The base components guard and `git diff --check`.

The shared STE checker examined the new prose.
Its remaining word findings name technical subjects, such as the stored form, follow kind, event, and single track.
No document moved. No root document or document link was added.

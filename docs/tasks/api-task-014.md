# Task 014: The Followed Feed GUIDs Of Each Follow

Owner: musicindex ADR 0125 R-VIEW-1 and R-VIEW-3 item 1, and Rainbrook ADR 0037 §The pages item 1. The request is
from the orchestrator session on 2026-12-10. It blocks the move of the Rainbrook Library to `LibraryModel`.

`LibraryView.followed_feeds` gives one list for all follows. The Rainbrook artist page shows the live rows of one
follow only. `FollowsModel.liveRows(for:)` in `Rainbrook/FollowsModel.swift` selects the cache entry with the same
kind and key. With the combined list, an artist page also shows the live rows of the other follows.

## Goal

`LibraryView` gives the followed feed GUIDs of each follow, identified by the follow kind and key.

## Files

- Read: `api/src/library/mod.rs`, `api/src/library/followed.rs`, `ffi/src/library.rs`, the Swift and Kotlin
  Library runners, `api/tests/library_cases.rs`, and `Rainbrook/FollowsModel.swift` and `Rainbrook/Core/Follows.swift`
  in `~/build/xcode/rainbrook`.
- Change: `api/src/library/mod.rs`, `api/src/library/followed.rs`, `ffi/src/library.rs`,
  `api/cases/library-read-add-cases.json`, `api/tests/library_cases.rs`, the Swift and Kotlin Library runners,
  `AGENTS.md` and this file.
- Do not change a file in `~/build/xcode`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Library model | extend | api/src/library/mod.rs | The view gets one field. |
| Followed feeds read | extend | api/src/library/followed.rs | It holds the GUIDs of each follow. It gets a function that gives them in the sequence of the follow list. |
| Library case file | extend | api/cases/library-read-add-cases.json | Task 012 made it. It gets one case. |
| UniFFI binding | extend | ffi/src/library.rs | The view record gets one field and one record. |

## Design

- The new field is `followed_feeds_by_follow: Vec<LibraryFollowFeeds>`. `LibraryFollowFeeds` has `kind`, `key` and
  `feed_guids`. The kind and key are the stable ID of a follow (ADR 0125 R-VIEW-3 item 1).
- The entries are in the sequence of the follow list. `followed_feeds` stays.
- A follow with no cached read gives no entry. A follow with a cached read that found no feeds gives an entry with
  an empty list. The Swift cache `FollowedFeeds.feeds` is a dictionary, and it has an entry only after a read.
  `liveRows(for:)` gives no rows in the two conditions.
- A follow keeps its earlier GUIDs after a failed read, as `followed_feeds` does.

## Acceptance Criteria

Mechanical:

1. A case in `api/cases/library-read-add-cases.json` gives two follows with different feeds. The view gives two
   entries, each with the GUIDs of its follow only.
2. In the same case, a third follow has no cached read. The view gives no entry for it.
3. The Rust test, the Swift runner and the Kotlin runner compare `followed_feeds_by_follow` when a step names it.
4. The gate of `project-baseline` passes in `api/` and `ffi/`. `ffi/tests/swift/run.sh` and
   `ffi/tests/kotlin/run.sh` pass.

Visual: none.

## Result

The main session made the change. `Followed::feeds_by_follow` gives the entries, and `LibraryView` and the UniFFI
binding give `followed_feeds_by_follow`. The binding record is `LibraryFollowFeeds`.

The new case is "Each follow gives only its own feed GUIDs, and a follow with no read gives no entry". It uses the
four follows and the responses of the case "Each follow kind uses the Swift values". The expected values come from
`FollowedFeeds.read` in Swift, not from the model output. A fifth follow with no read gives no entry.

The main session ran the gate in `api/` and `ffi/`, the workspace build and `cargo tree`, and all passed. Each
binding runner passed 88 Library cases and 23 Library add cases. With one wrong expected value, the two runners
failed, so they compare the new field.

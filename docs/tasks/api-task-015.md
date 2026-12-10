# Task 015: The Library Membership Calls Build No View

Owner: musicindex ADR 0125 R-VIEW-1. The request is from the orchestrator session on 2026-12-10. This is a defect
correction.

At 6db8dff, `contains_feed`, `contains_track` and `is_followed` in `ffi/src/library.rs` each built the full
`LibraryView`. The view build sorts, filters and searches all the lists. Rainbrook calls `contains_track` for each
track of a release. A Rainbrook review measured about 8.3 ms for one call with 5,000 Library tracks. The main session
did not measure this.

## Goal

The three calls read the stored contents and the follow list. They build no view.

## Files

- Change: `api/src/library/mod.rs`, `ffi/src/library.rs` and this file.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Stored Library contents | extend | api/src/library/mod.rs | `LibraryContents::contains_track` was private. It is now public, and `contains_feed` is new. |
| Stored follow list | reuse | api/src/library/stored.rs | `FollowList::is_followed` gives the result with canonical key equality. |
| Library model | extend | api/src/library/mod.rs | It gets the three calls. |
| UniFFI binding | extend | ffi/src/library.rs | The three calls use the model calls. |

## Acceptance Criteria

Mechanical:

1. The unit test `membership_calls_equal_the_view_with_an_active_filter_and_search` shows that each model call
   gives the same result as the view method. A saved filter and a search are active, and the filtered lists are
   empty. The keys include a key in a different Unicode normalization form.
2. The binding calls do not call `view()`.
3. The gate of `project-baseline` passes in `api/` and `ffi/`. `ffi/tests/swift/run.sh` and
   `ffi/tests/kotlin/run.sh` pass.

Visual: none.

## Result

The main session made the change. Membership ignores the filter and the search, because `LibraryView.releases`,
`all_tracks` and `follows` hold the full stored data. Thus no call must use the view.

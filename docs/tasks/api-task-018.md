# Task 018: A Failed Track Request Stops The Page

Owner: musicindex ADR 0125 R-API-1, R-VIEW-1 and R-VIEW-4. The request is from the orchestrator session on 2026-12-10.
It is a defect correction, so it has no decision record. It changes item 12 of [api task 016](api-task-016.md).

A failed single track request ended the row of that track. The page then became `Idle` with no pending row, and
`can_add_release` was true. The Android session found the defect with a local test server. 16 of 18 track requests had
status 503, and the Library saved a release with two tracks. The apps use single requests when the node does not have
`track_batch`.

## Goal

A single track request that fails stops the page, as a failed group does. The page can send it again.

## Files

- Change: `api/src/feed_page.rs`, `api/cases/feed-page-cases.json`, `api/cases/library-read-add-cases.json`,
  `AGENTS.md`, this file, and the old rule in the files of api tasks 006, 012 and 016.
- Do not change a file in a different repository.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Feed page model | extend | api/src/feed_page.rs | The single request gets the failure rule of a group. |
| Request state | reuse | api/src/request.rs | It has the failed state, the retry and the 429 pause. |
| Feed page case file | extend | api/cases/feed-page-cases.json | It gets three cases, and three cases change. |
| Add case file | extend | api/cases/library-read-add-cases.json | It gets two cases, and one case changes. |

## Design

Orchestrator choice, 2026-12-10:

1. Status 404: the row ends without a track, and the next track follows.
2. Status 429: the pause, and then the same track.
3. A different status, no connection, or a body that is not readable: the state is `Failed` with `UNAVAILABLE_TEXT`.
   The loaded rows stay. The rows with no answer stay pending. No subsequent track request goes out.
4. `FeedPageEvent::Open` for the same page sends the request for the same track again and keeps the loaded rows.
5. The rule also applies after a refused group, and to a page with one selected track.

Known results:

- A track that always gives status 500 stops the tracks after it. A group has the same limit. The orchestrator
  accepts this.
- The `Track` target and `library_add_tracks` refuse a Failed page. Thus a loaded track of such a page cannot go into
  the Library through them until the page reads again. A failed group already had this result.
- A track add after a failed track request gives `UnplayableRelease`. Before, it gave `UnresolvedTrack`.
- If the node options with `track_batch` come while the page is `Failed`, the next `Open` can send a group. The group
  starts with the same track. A page with one selected track or a refused group continues with single requests.

## Acceptance Criteria

Mechanical, in the shared cases:

1. A1 and A3: `single-track-503-keeps-rows-and-retries`.
2. A2: `invalid-track-body-and-network-failure`.
3. A4: `missing-track-continues`, with no change.
4. A5: `batch-refused-then-single-503`.
5. A6: `one-track-503-and-retry`.
6. A7: the add case "Release feed rejects a page with a failed track request".
7. The gate of `project-baseline` passes in `api/`, `api-codegen/` and `ffi/`. `ffi/tests/swift/run.sh` and
   `ffi/tests/kotlin/run.sh` pass.

Visual: none.

## Result

The main session made the change in `OpenPage::response` and in the `NetworkFailed` event. The public types and the
binding did not change.

Changed feed page cases:

- `invalid-track-body-and-network-failure`: new steps for A2.
- `later-feed-failure-retains-entries`: no connection for the first track gives `Failed`, and `Open` sends it again.
- `playlist-non-track-answer-title-fallback`: the body is not a track, so the page is `Failed`. The new name is
  `playlist-non-track-answer-fails`.

Changed add case: "Track rejects a failed track read" gives `UnplayableRelease`. The new case "Track rejects a track
that is not indexed" keeps `UnresolvedTrack` for status 404.

The expected views come from the rules in the Design section and the values of existing cases, not from the model
output. With the old rule, each new or changed case failed, with the exception of the status 404 case.

The main session ran the gate, and all passed. Each binding runner passed 56 feed page cases with 260 steps, 88
Library cases and 32 Library add cases. The Astra review found no defect in the code or the cases. It found two
incorrect sentences in the documents, and they are corrected. No test used a live node.

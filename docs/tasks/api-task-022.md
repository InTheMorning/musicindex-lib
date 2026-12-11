# Task 022: The Newest Tracks List

Owner: Rainbrook ADR 0050 items 16 to 20. These records also give rules for the list:

- Stophammer ADR 0128, for the route, the sequence and the limit of tracks for each release.
- musicindex ADR 0122 R-CLIENT-2 and R-CLIENT-3 item 1, for the text and the credit line that the crate owns.
- musicindex ADR 0125 R-API-1, R-API-3 and R-VIEW-3, for the requests, the types and the view.
- musicindex ADR 0128 R-QUERY-26, for the saved filter.

The request is from the orchestrator session on 2026-12-10. The contract is stophammer `9769e37`.

## Goal

A client app shows the newest tracks of the node in one list, with a maximum of two tracks for each release. The
person scrolls to the last track.

## Files

- New: `api/src/recent_tracks.rs`, `api/cases/recent-tracks-cases.json`, `api/tests/recent_tracks_cases.rs`, this file.
- Change in `api/`: `openapi/openapi.json`, `src/generated.rs`, `src/lib.rs`, `src/node_options.rs`,
  `src/request.rs`, `src/search_list.rs`, `cases/node-options-cases.json`, `cases/list-filter-cases.json`,
  `tests/node_options_cases.rs`, `tests/list_filter_cases.rs`.
- Change in the other crates: `api-codegen/src/lib.rs`, `search/src/saved_filter.rs`, `publisher/src/row_text.rs`,
  `ffi/src/api.rs` and the Swift and Kotlin API runners.
- Change: `AGENTS.md`.
- Do not change a file in a different repository.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Request state | reuse | api/src/request.rs | `PagedRequest` and `Requests` give the paging, the 429 pause and the retry. |
| Saved filter | extend | search/src/saved_filter.rs | `ListRoute::RecentTracks` gives the key and the row type of the route. |
| Row text | extend | publisher/src/row_text.rs | `track_row_line` gives the second line. |
| Row ID and target | extend | api/src/search_list.rs | A track has one ID form and one target in the two lists. |
| Node options | extend | api/src/node_options.rs | `recent_tracks` tells that the node has the route. |
| Generated types | extend | api-codegen/src/lib.rs | `RecentTracksPage` comes from the pinned document. |
| Newest tracks list | new | api/src/recent_tracks.rs | Searched `recent_feeds.rs`, `artist_browse.rs` and `search_list.rs` in api/src. Each has a different row and a different query. |

## Design

`RecentTracksList::new(base_url)` makes a list that is not open. Each request is `GET /v1/recent-tracks` with
`limit=200`, `max_per_release=2`, the saved filter and the cursor. The list keeps the sequence of the node and does not
count the tracks of a release.

The events are the events of `RecentFeedsList`, but `Open` has no query. The view has `filter`, `rows`, `state`,
`has_more` and `can_load_more`.

The stable ID is `track:feed_guid:track_guid`, because two feeds can have the same track GUID. It is the ID of the same
track in `SearchList`. The target is the release, as for a track row of the search results.

## Operator choices

The orchestrator session can change these choices of the main session:

- A page with no new row continues with no event from the app and with no page limit (Rainbrook ADR 0050 item 18). A
  changed date can move a known track behind the cursor. The list reads each cursor automatically only one time. Thus
  a node that repeats a page cannot keep the list in a loop.
- The crate does not examine the capability before a request. The app reads `NodeOptions.recent_tracks` and shows the
  tab only with it.
- `Filter` removes the old rows at once.
- For a feed with no title, the target has the title of the track, as in the search results.

## Acceptance Criteria

Mechanical, in `api/cases/recent-tracks-cases.json` unless the line names a different file:

1. The list reads 12 pages to the last row, in the sequence of the node.
2. Each request has `limit=200` and `max_per_release=2`.
3. The second line is "Track · " and the credit line. With no track artist, the credit line is "Unknown artist".
4. A row gives the track image, else the feed image. It gives the duration, or no duration.
5. One track GUID in two feeds gives two rows. A repeated row shows one time.
6. The list shows more than two tracks of one release when the node gives them.
7. The saved filter is in each request. A change opens the first page again.
8. `role` and `not_role` are fields that do not apply (`api/cases/list-filter-cases.json`).
9. Status 429 gives a pause, and then the list sends the same page again.
10. Status 400 with no `code`, status 404 and a failed request give the failed state. `LoadMore` and `Open` send the
    page again.
11. A late answer after `Closed` or `Filter` changes nothing.
12. A page with no new row continues with no event. A repeated page stops the automatic read.
13. `recent_tracks` is `true` only with the capability (`api/cases/node-options-cases.json`).
14. The gate of `project-baseline` passes in the workspace. `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh` pass.

Visual: none in this repository. The app sessions do the visual checks of Rainbrook ADR 0050.

## Result

The main session made the change and ran the gate. All checks passed. Each binding runner passed 11 newest tracks
cases with 89 steps. The Astra review found one defect: a page that has only known rows did not continue. Criterion 12
now has a case for it. No test used a live node, because the node with this route is not deployed.

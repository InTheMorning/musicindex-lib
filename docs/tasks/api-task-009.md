# Task 009: One Track From The Feed Page Model

Owner: musicindex ADR 0125 R-VIEW-4 item 2 (the feed page) and ADR 0121 R-IO-1. Rainbrook ADR 0044 items 7 and
45 give the Library rules. The orchestrator session sent this task on 2026-12-09, after api task 008.

## Goal

Rainbrook `LibraryTrackSource` adds one track to the Library. At Rainbrook 43e7e2f it opens the full release page
and reads each track of the release to get the one track. The model must read the feed pages and then only the
one track.

## Operator Choices

- Orchestrator choice, 2026-12-09: `FeedPageEvent::Open` gets an optional `track_guid`. When it is set, the model
  reads the feed pages and then only that one track. The view holds only the row of that track. The other rows
  are not in the view, so no row stays pending. The release record, the type word from `track_count`, the
  publishers and the subtitle are the same as for the full page.
- Orchestrator choice, 2026-12-09: when the feed has no entry with that GUID, the view gives the same state that
  the page uses now.
- The main session resolved the last point. The model has no state for a missing track. A feed with
  no entries gives the state `Idle`, no rows and `can_play` `false`. A missing track gives the same values. The
  state `Failed` is not used, because its text "musicindex is not available" is not true for a missing track.

## The Event

Change `FeedPageEvent::Open { kind, feed_guid }` to `Open { kind, feed_guid, track_guid: Option<String> }` in
`api/src/feed_page.rs` and in the binding `FeedPageEvent` of `ffi/src/api.rs`.

- `track_guid: None` gives the full page, as before.
- An `Open` with the same kind, feed GUID and track GUID retries a failed feed request, as before. A different
  track GUID starts a new page.
- Store the track GUID in `OpenPage`.

## The Rules With A Track GUID

1. The feed requests do not change. The model reads each feed page, as for the full page.
2. After the last feed page, the model finds the first entry whose key has the track GUID `track_guid`. For a
   release, the key is the feed GUID of the page and the `track_guid` of the entry. For a public playlist, the key
   is the `remote_feed_guid` and the `remote_track_guid` of the entry.
3. The model sends one track request, for the key of that entry. It sends no other track request.
4. The view gives only the row of that entry. The row keeps its `id`, which is the index of the entry in the feed.
   Its `queue_index` is 0 when it has a playable item.
5. When no entry has the track GUID, the model sends no track request. The view gives the state `Idle`, `rows`
   `[]` and `can_play` `false`.
6. `header` and `release` are the same as for the full page. `track_count` is the number of `tracks` entries of all
   feed pages, not 1.
7. A failure of the track request, a 429 pause and the app pause work as for the full page.

Keep one model. Do not copy the feed paging or the request logic. A small change of `keys` and of `rows()` is
sufficient.

## Cases

Add `"track_guid"` to the `open` event of the case format. The runners give `None` when the key is missing or
`null`. Do not change the existing cases.

Add these cases to `api/cases/feed-page-cases.json`, with `owner` "musicindex ADR 0125 R-VIEW-4, Rainbrook ADR 0044
item 7" and `source` "Rainbrook/Core/LibraryTrackSource.swift":

| Name | The case shows |
| --- | --- |
| `one-track-found` | A release with the tracks a, b and c and `track_guid` "b". After the feed answer, the model sends one track request, for b. The view has one row with `id` 1, and the record has `track_count` 3. After the track answer, the row has an item with `queue_index` 0, and `can_play` is `true`. |
| `one-track-not-found` | A release with the tracks a and b and `track_guid` "x". After the feed answer, the model sends no request. The view has the state `idle`, `rows` `[]`, `can_play` `false`, and the same header and record as the full page. |
| `one-track-request-count` | A release with two feed pages (a cursor on the first page) and three tracks in each page, with `track_guid` of the fifth track. The effects show three requests in all: the first feed page, the second feed page and the one track. The record has `track_count` 6. |
| `one-track-retry-after-feed-failure` | A release with `track_guid` "a". The feed request fails with the status 500. An `Open` with the same kind, feed GUID and track GUID sends the feed request again. Then the one track request follows. |

Change the three runners:

- `api/tests/feed_page_cases.rs`: read `track_guid` in the `open` event.
- `ffi/tests/swift/api/main.swift`: the same, in `feedEvent`.
- `ffi/tests/kotlin/api/ApiCases.kt`: the same, in the feed page event function.

## Files

- Change: `api/src/feed_page.rs`, `ffi/src/api.rs`, `api/cases/feed-page-cases.json`,
  `api/tests/feed_page_cases.rs`, `ffi/tests/swift/api/main.swift`, `ffi/tests/kotlin/api/ApiCases.kt` and the doc
  example at the top of `api/src/feed_page.rs`.
- Do not change: `api/openapi/openapi.json`, `api/src/generated.rs` and each file in another repository.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Feed page model | extend | api/src/feed_page.rs | `Open` gets an optional track GUID. The keys and the rows are limited to that track. |
| Request state | reuse | api/src/request.rs | The feed paging, the 429 pause and the app pause do not change. |
| API binding | extend | ffi/src/api.rs | The binding `FeedPageEvent::Open` gets `track_guid`. |
| Case runners | extend | ffi/tests/swift/api/main.swift | The Swift and Kotlin runners read `track_guid`. |

## Acceptance Criteria

All criteria are mechanical.

1. The four new cases pass in the Rust test, the Swift runner and the Kotlin runner.
2. The existing feed page cases pass with no change to their JSON.
3. The gate passes:
   - `cargo fmt --all --check`
   - `cargo clippy --workspace --all-targets -- -D warnings`
   - `cargo test --workspace`
   - `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`, each with exit 0.
   - `cargo tree -p musicindex-api -e normal` shows no HTTP client.

## Rules For The Delegate

- Write each comment and each document change in Simplified Technical English. Read
  `/home/citizen/.agents/skills/asd-ste100/SKILL.md` first.
- Do not commit. Leave the change in the working tree. The main session reads the diff and commits.
- If a step needs an architecture decision, stop and report the question.

## Open Points

None.

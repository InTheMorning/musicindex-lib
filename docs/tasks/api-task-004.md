# Task 004: The Live Tab List

Owner: musicindex ADR 0125 R-VIEW-1 to R-VIEW-4 and R-API-1 to R-API-3. Other owners: musicindex ADR 0121 R-IO-1 to
R-IO-3, ADR 0117 R-CORE-3 and R-CORE-5, ADR 0124 R-PRIVATE-3 item 4 and ADR 0087.

The source is `research_notes/client-apps/api-live-and-recent-lists-brief.md` in musicindex-research at `e13517c`.
The rules come from `Rainbrook/Core/LiveTab.swift`, `Rainbrook/FollowsModel.swift`, `Rainbrook/LiveView.swift` and
`Rainbrook/Core/MusicIndexAPI.swift` at Rainbrook `a20ed59`. Rainbrook ADR 0037 §The Live tab owns the rules there.
This task comes after [task 003](api-task-003.md) and uses its parts.

## Goal

The Live tab list moves into `musicindex-api` as a step function, with **New from your artists**. Rainbrook can then
delete `LiveTab.swift` when it moves.

## Files

- Read: the brief, ADR 0125, `api/src/` after task 003, `api/cases/recent-feeds-cases.json`,
  `relay-client/src/live_item.rs`, `ffi/src/api.rs` and `ffi/src/relay.rs`.
- Read the Swift sources with `git -C ~/build/xcode/rainbrook show a20ed59:PATH`. Do not change that repository.
- Change: `api/Cargo.toml`, `Cargo.lock`, `api/src/lib.rs`, `api/src/request.rs`, `api/src/live_tab.rs` (new),
  `api/cases/live-tab-cases.json` (new), `api/tests/` (a runner for the new case file), `ffi/src/api.rs`, the Swift
  and Kotlin runners of `ffi/tests/swift/api/` and `ffi/tests/kotlin/api/`, and the two `run.sh` scripts.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Request state, 429 pause, app pause and request IDs | reuse | api/src/request.rs | `Requests` and `PagedRequest` of task 003. The Live tab has one shared `Requests` for all of its requests. Add the `Page` implementation of `LiveItemsPage`. |
| Recent feeds request and rows | reuse | api/src/recent_feeds.rs | **New from your artists** uses one `RecentFeedsQueryState` for each artist key, with the shared `Requests`. Do not copy it. |
| Generated types | reuse | api/src/generated.rs | `LiveItemsPage` and `LiveItemListResponse` from task 003. |
| Live value tag | reuse | relay-client/src/live_item.rs | `LiveValueTag` holds each live value of a row. `musicindex-relay-client` has no HTTP client. |
| FFI binding of the API client | extend | ffi/src/api.rs | Add the Live tab types and the bound object. Use the `LiveValueTag` record of `ffi/src/relay.rs`. |
| Case runners | extend | api/tests/common/mod.rs | The new Rust runner uses `body`, `effect` and `state` of this helper. The Swift and Kotlin runners read the new case file. |

## The Design

The form is the form of `SearchList`: `new(base_url)`, `update(event) -> Vec<ListEffect>` and `view()`.

### The Events

Each time `now_ms` is the milliseconds of the monotonic clock of the app. Each time `unix_secs` is the Unix time in
seconds. The crate reads no clock (R-VIEW-1 item 4).

- `Open { feeds, artist_keys, now_ms, unix_secs }`: the tab shows. `feeds` is the list of the followed feed GUIDs.
  `artist_keys` is the list of the followed artist keys, in the sequence of the follow list.
- `Follows { feeds, artist_keys, now_ms, unix_secs }`: the follows changed while the tab shows.
- `Response { request, status, retry_after, body, now_ms }` and `NetworkFailed { request }`.
- `Clock { now_ms, unix_secs }`.
- `Closed`, `AppPaused` and `AppResumed { now_ms, unix_secs }`.

### The Read

A read sends the requests of the three sections and of **New from your artists**. The list starts a read in these
conditions, when the tab is open and the app is not paused:

1. The first `Open`.
2. An `Open` or a `Follows` event with feeds or artist keys that are not equal to those of the last read.
3. An `Open`, a `Clock` or an `AppResumed` event at or after the due time. The due time is the start of the last
   completed read + `READ_INTERVAL_MS` (60 000).

When a read is open and the follows change, the list starts one more read after the open read completes. At most one
read is open.

When a read starts, it keeps `now_ms` as its start time and `unix_secs` as the time of the 7-day limit.

When a read completes, the list gives `WakeAt` at the due time. When an `Open` event starts no read, the list gives
`WakeAt` at the due time again, because the app can stop its timer when the tab closes.

### The Sections

- **Live Now** sends `GET /v1/live-items?view=now`.
- **Starting Soon** sends `GET /v1/live-items?view=upcoming`.
- **Recently Live** sends `GET /v1/live-items?view=all&status=ended`.
- Each section reads each page, to `PAGE_LIMIT` pages, with the `cursor` of the page before. The list sends the next
  page when the page before has `has_more` true and a cursor.
- With no followed feed, the list sends no live items request, and the three sections are empty.
- The view of a section keeps only the rows whose `feed_guid` is in the feeds of the last `Open` or `Follows` event.
- The view of **Starting Soon** sorts the rows by `scheduled_start`, the earliest first. A row with no start is last.
- The view of **Recently Live** keeps a row only while the `unix_secs` of the read is less than its end +
  `RECENTLY_LIVE_SECS` (604 800). The end is `scheduled_end`, else `scheduled_start`. A row with neither is not kept.
  The newest end is first.
- Rows that are equal in a sort keep the sequence of the node. A section keeps the first row of each ID.
- A section takes its new rows only when each of its pages completes. When a page fails, the section keeps the rows
  of the read before (Rainbrook ADR 0037 §The data source item 6).

`LiveTabRow` has these fields:

- `id`: the `live_item_guid`.
- `section`, `feed_guid`, `title`, `feed_title`, `scheduled_start` and `scheduled_end`.
- `image_url`: the `feed_image_url`, only when it has a URL scheme.
- `stream_url`: the `enclosure_url`, only when it has a URL scheme.
- `live_values`: each value of `live_values`, as `LiveValueTag`. A null protocol gives an empty text.
- `shows_live_dot`: true only for a row of **Live Now**.
- `can_play`: true only with a `stream_url`.

A URL scheme is a letter, then letters, digits, `+`, `-` or `.`, then `:`, as RFC 3986 section 3.1 gives it.

### New From Your Artists

- The list sends one recent feeds request for each artist key, with `artist_key` only, and reads one page. Use one
  `RecentFeedsQueryState` of task 003 for each key, with the shared `Requests`.
- An artist key that starts with `private:` sends no request and gives no row.
- The rows join in the sequence of the artist keys, then of the page. The list keeps the first row of each
  `feed_guid`. It sorts the rows by `release_date`, the newest first. A row with no date is last. It keeps the first
  `NEW_RELEASE_COUNT` (20) rows. The rows are `RecentFeedRow` of task 003.
- With no artist key, the list sends no request, and the rows are empty.
- The rows change only when each request of the read completes. When one request fails, the list keeps the rows of
  the read before.

### The View

`LiveTabView` has these fields:

- `live_now`, `starting_soon` and `recently_live`: the rows of the three sections.
- `new_releases`: the rows of **New from your artists**.
- `state: ListState`:
  - `Loading` while a read is open, or while it waits for "app resumed".
  - `Paused { until_ms }` while the read waits for the 429 pause.
  - `Failed { text: UNAVAILABLE_TEXT }` when a request of the last completed read failed.
  - `Idle` in each other condition.
- `read_at_ms`: the start time of the last completed read, or `None`.

### Closed, App Paused And App Resumed

- `Closed` stops the open read. The list ignores each response of it. The rows, the state of the last completed read
  and `read_at_ms` stay, so that the next `Open` shows them.
- `AppPaused` sends no new request until `AppResumed`. A response of an open request still applies.
- The 429 pause applies to each request of the list, as in the search list.

### The Case File

`api/cases/live-tab-cases.json` has the form of the other case files. It has these cases:

- No followed feed and no artist key: no request, and empty sections.
- The three views with a filter by the follows.
- The sort of **Starting Soon** and of **Recently Live**, with equal rows.
- The 7-day limit at its edge: a row at end + 604 799 seconds stays, and a row at end + 604 800 seconds goes.
- A row with no time in **Recently Live**, and a row with no start in **Starting Soon**.
- The page limit of 10 pages.
- A failure that keeps the earlier rows of a section, and the state `Failed`.
- The wake at 60 seconds, a `Clock` before the due time, and a `Clock` at the due time.
- **New from your artists** with one `feed_guid` that two artist keys give, the sort, the limit of 20 rows, a private
  artist key and a failure.
- A change of the follows during a read.
- `Closed` with a late response, and `AppPaused` with `AppResumed`.
- A `429` pause.
- The fields of a row: the URL scheme rule, the live values and the two flags.

## Acceptance Criteria

Mechanical:

1. `cargo test -p musicindex-api` passes each case of the four earlier case files and of `live-tab-cases.json`.
2. `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh` pass on the five case files.
3. `live_tab.rs` holds no request counter, no pause field and no status rule. It holds no copy of the recent feeds
   request.
4. `cargo tree -p musicindex-api -e normal` shows no HTTP client.
5. The gate passes: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo build --workspace` and `cargo test --workspace`.

Visual: none in this task.

## Lib Choices

- The events give the Unix time in `unix_secs`, and the monotonic time in `now_ms`. `LiveTab.swift` uses two clocks
  in the same way.
- The 7-day limit uses the `unix_secs` of the start of the read, as `LiveTab.refresh` does.
- The view filters the rows by the follows, so a row of a feed that the listener stops to follow goes at once.
  `LiveTab.swift` filters when it reads.
- A private artist key gives no row and no failure. Rainbrook throws `privateItem`, and the tab then shows "musicindex
  is not available" at each read.
- The view does not give `needsFollow`. The app has the follow list, and the follows are app data.

## Shown Error Texts

No new text. The Live tab uses `UNAVAILABLE_TEXT`, "musicindex is not available". `LiveView.swift` shows the same text.

## Open Items

None.

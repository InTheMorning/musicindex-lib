# Task 012: The Followed Feeds Read And The Library Add Items

Owner: musicindex ADR 0117 R-CORE-1, ADR 0121 R-IO-1, ADR 0125 R-API-1 and R-VIEW-1 to R-VIEW-3. Rainbrook ADR 0044
item 15 (the add from a row) and Rainbrook ADR 0037 §The data source item 6 (a failed read keeps its feeds). The
source is `research_notes/client-apps/library-model-lib-brief.md` in musicindex-research at `ec846f4`, items 7
and 8.

This is the third Library task. Task 010 made `LibraryModel`, the stored form and the follows. Task 011 added the
lists, the sorts, the saved filter and the Library search. Task 013 adds the artist facts and the public data with
the public follow rows.

## Goal

The model gives the requests of the followed feeds as effects, and it makes the Library add items from the data of
a target. The app sends each request and gives each response back (ADR 0121 R-IO-1).

### The Followed Feeds

1. Port `FollowedFeeds` of `~/build/xcode/rainbrook/Rainbrook/Core/Follows.swift` into `LibraryModel`. The read
   interval is 3600 seconds. `is_due` is true when no full read occurred, or when one interval passed after the
   last full read.
2. A read sends the requests of the follows in sequence, one open request at a time, as in Swift:
   - `artistName`: the feeds by name of the artist key (`feedsByName(artistKey:)`), with each page. Use the URL
     functions and the paging of `api/src/url.rs`, `api/src/paging.rs` and `api/src/request.rs`.
   - `artistPublisher` and `curator`: the feed of the GUID (`feed(guid:)`). The values are the GUID, then the music
     feed GUID of each publisher row with the direction `publisher_to_music` or `publisher_to_playlist`.
   - `playlist`: no request. The value is the key.
3. The values of one follow have no duplicates and keep their sequence. A failed request keeps the earlier values of
   that follow. The read time changes only after a read with no failure. A follow that is not in the list loses its
   values.
4. The view gives `followed_feeds` (all values with no duplicates, in follow order), the read state and the read
   time. The app gives `followed_feeds` and the artist keys to `LiveTabEvent::Follows`.
5. The events: `ReadFollowedFeeds { now_ms, unix_secs, refresh }`, `Response { request, status, retry_after, body,
   now_ms }`, `NetworkFailed { request }`, `Clock { now_ms, unix_secs }`, and the `Closed`, `AppPaused` and
   `AppResumed` of task 010. Use the event and effect form of `LiveTabList` in `api/src/live_tab.rs`. A 429 answer
   pauses the read with `WakeAt`, as the other lists do. A `Follow` or `Unfollow` event during a read changes the
   list that the read uses next.
6. `LibraryEffect` gets `Send { request, url }` and `WakeAt { at_ms }`, with the fields of `ListEffect`.

### The Library Add Items

7. Port `LibraryAddTarget`, `LibraryAddItems` and `LibraryAddError` (`unplayableRelease` and `unresolvedTrack`) of
   `LibraryTrackSource.swift`.
8. The model does not read a feed page for an add. The app runs the `FeedPage` model of `api/src/feed_page.rs`, as
   now, and gives its `FeedPageView` to a function that gives `Result<LibraryAddItems, LibraryAddError>`:
   - `releaseFeed`: the release of the page view with its playable tracks, or `unplayableRelease`.
   - `track`: the item of the page view with the track GUID, with the release data, or `unresolvedTrack`.
   - `release` and `tracks`: the given value, with no page view.
9. A second function gives the tracks of a list of queue items, with one page view for each feed GUID (the rule of
   `LibraryTrackSource.tracks`). It gives `unplayableRelease` for a page with no release and `unresolvedTrack` for
   an item that gives no track.
10. Make each `LibraryRelease` and `LibraryTrack` with `library_track` and `FeedPageRelease` of
    `api/src/feed_page.rs`. Do not copy them. Port the Swift initializers `LibraryRelease(feedGuid:release:rows:)`
    and `LibraryTrack(item:release:)` on top of them.
11. The event `Add { items }` adds the result of item 8 or 9 with the rules of task 010.

### The Binding

12. Add the new events, effects, view fields and functions to `ffi/src/library.rs`.

## Files

- Read: the brief, `Follows.swift`, `LibraryTrackSource.swift`, `LibraryStore.swift` (the initializers), the
  Rainbrook tests `FollowsTests.swift`, `LibraryTrackSourceTests.swift` and `LibraryAddTargetTests.swift`, and
  `api/src/library/`, `api/src/live_tab.rs`, `api/src/request.rs`, `api/src/paging.rs`, `api/src/url.rs`,
  `api/src/feed_page.rs` and `ffi/src/library.rs`.
- Change: `api/src/library/`, `api/src/url.rs` only if a URL function is missing, the Library case files and
  `api/tests/library_cases.rs`, `ffi/src/library.rs`, the Swift and Kotlin case runners, and this file (the section
  "Result").
- Do not change `AGENTS.md`, `fetch/`, `fetch-guard/`, `tags/` or a file in `~/build/xcode`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Library model | extend | api/src/library/mod.rs | Tasks 010 and 011 made it. This task adds the read and the add. |
| Request effects and pause | reuse | api/src/request.rs | `ListEffect`, `ListState` and the 429 rule. |
| Paging | reuse | api/src/paging.rs | The page cursor and `retry_after_secs`. |
| URL functions | reuse | api/src/url.rs | The feeds by name and the feed URLs. |
| Feed page model | reuse | api/src/feed_page.rs | `FeedPage` reads the page of an add. `FeedPageRelease` and `library_track` make the items. |
| Event form with follows | reuse | api/src/live_tab.rs | The read, clock and pause events. |
| UniFFI binding | extend | ffi/src/library.rs | The Library module of task 010. |

## Acceptance Criteria

Mechanical:

1. The case file gives lists of events, and the effects and the view after each event (ADR 0125 R-VIEW-1 item 5).
   The Rust test, the Swift runner and the Kotlin runner run it.
2. The cases cover a read with a follow of each kind, a playlist follow that sends no request, the publisher row
   directions, duplicate values, a failed request that keeps the earlier values and does not change the read time,
   a removed follow, a 429 pause, `is_due` before the first read, before one interval and after one interval, and
   `AppPaused` during a read.
3. The cases cover each add target, `unplayableRelease`, `unresolvedTrack`, one page view for two queue items of
   one feed, and queue items that keep their sequence.
4. Each test of `FollowsTests.swift`, `LibraryTrackSourceTests.swift` and `LibraryAddTargetTests.swift` that tests a
   rule of this task has a case with the same values. A test of a file store is platform work.
5. `cargo tree -p musicindex-api -e normal` shows no HTTP client.
6. The gate of `project-baseline` passes in `api/` and `ffi/`: `cargo build && cargo test`,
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

Implemented on 2026-12-10, including the second review corrections. No commit was made.

`LibraryModel::with_base_url` sets the API base URL for followed feed reads.
The read uses `Requests`, `PagedRequest`, the generated response types and the URL encoder.
Each read sends one request at a time and keeps the earlier values when a follow read fails.
The view gives the feed GUIDs in follow sequence, the read state, the read time and the due flag.
The interval is 3600 seconds.

`library_add_items` resolves all four target kinds from supplied values or a `FeedPageView`.
`library_add_tracks` uses the supplied queue items and one page for each feed.
The conversions extend `LibraryTrack`, `LibraryRelease` and `LibraryArtistInputs`.
They use `library_track` and `FeedPageRelease`.
`Add` uses the existing Library add rules and save effects.
No new base component was needed.

A failed page gives `UnplayableRelease`, and the binding keeps the supplied page state.
A track read with status 404 after a 200 feed response gives `UnresolvedTrack`.
Removed follows lose their finished state and their open requests.
A follow added again during the read must complete a new read.
A restart during a 429 pause gives `WakeAt` for the pause end.

`Follow`, `Unfollow` and `Load` continue an active read and give its effects with the save effects.
Removing the active artist can complete the remaining playlist and set the read time.

`LibraryEvent::Filter` sets the saved catalog filter for followed feed reads.
Artist name requests use `optional_params` with `ListRoute::FeedsByName` on each page.
A blocked request clears the values of that follow without a failure.
Publisher and curator requests use no catalog filter.
The binding uses the existing filter parser in `ffi/src/api.rs`.

Private artist and curator keys send no request and keep earlier values.
Their failed reads keep the earlier full read time.
The private key check and the feed paths use shared functions in `api/src/url.rs`.
Invalid artwork URLs become `None`. Audio URLs must be absolute.

The binding exports the events, effects, view fields, add targets, add items and the two add functions.
Its `LibraryAddError` also reports invalid JSON in a supplied Library value.
This check preserves the existing binding check for JSON fields.

`api/cases/library-read-add-cases.json` has 18 read and mutation cases with 107 event steps.
It also has 23 add cases, with the Swift track and queue examples.
The cases check active follow removal, replacement through `Load`, filter parameters on each page and blocked filters.
Each release feed case opens its page without a track GUID.
A release feed case reads tracks `t` and `u` and returns both tracks in sequence.

The Rust, Swift and Kotlin Library runners read this file.
Each runner checks supplied request URLs and reads response statuses, with 200 as the default.
A Rust unit test also checks earlier values for each private follow type.

The Swift runner compares JSON bytes with sorted keys.
This avoids Foundation equality differences for nested Swift values.
The Swift fixture values keep their feed GUIDs and publisher directions.
The cases add fields required by the current OpenAPI schema.

Validation:

- The build and tests passed for `musicindex-api` and `musicindex-ffi`.
- Clippy passed for the two crates with `--all-targets -- -D warnings`.
- `cargo fmt --all -- --check` passed.
- `cargo build --workspace --all-targets` passed.
- `cargo tree -p musicindex-api -e normal` shows no HTTP client.
- The Kotlin script passed. The Library runner also passed after the last test additions.
- The complete Swift script passed with 69 Library cases and 23 add cases.

Main session corrections, 2026-12-10, after a third review by `gpt-6-astra -e high`:

- An artist read keeps the filter parameters of its start for each page, as Swift `MusicIndexClient.all` does.
  A filter change applies to the next follow read. The case "A filter change keeps the parameters of an open
  artist read" shows this.
- For an `artistName` follow, a blocking filter gives an empty value before the private key check, as Swift
  `page` does. The unit test `a_blocking_filter_reads_a_private_artist_key_as_empty` shows this.
- The main session ran the gate in `api/` and `ffi/`, `cargo build --workspace --all-targets`, `cargo tree` and the
  Swift and Kotlin scripts. Each passed, with 69 Library cases and 23 add cases.


## Review Corrections

Complete on 2026-12-09. The main session and `gpt-6-astra -e high` reviewed the first result on 2026-12-09.
The corrections below are implemented. The Swift files are the source of truth for each item.

1. A failed page gives `unplayableRelease`. `library_add_items` and `library_add_tracks` give `UnplayableRelease`
   when the `FeedPageView` has the state `Failed`, for each target kind and each queue item. This is the rule of
   Swift `ListRunner.resolved` in `SearchListRunner.swift`. A page with a failed track request also has the
   state `Failed` ([api task 018](api-task-018.md)). A track with status 404 gives `UnresolvedTrack`. The binding in
   `ffi/src/library.rs` must keep the state of the supplied page view. It must not change the state to `Idle`.
2. Removed follows during a read. When a follow leaves the list during a read, remove it from the finished follows
   of the read. If the open request is for that follow, stop that request: the model ignores its response and sends
   no further page or retry for it. Thus a follow that is removed and then added again during a read is read again.
   The read time changes only when each follow of the current list has a value from this read.
3. A read that starts during a 429 pause gives a `WakeAt` effect for the end of the pause. Use the `wake` call of
   `Requests`, as `LiveTabList` does in `api/src/live_tab.rs`.
4. A follow with a local key sends no request. When the key of an `artistName`, `artistPublisher` or `curator`
   follow starts with `private:`, the read sends nothing for it and counts it as a failed follow. The earlier values
   stay and the read time does not change. This is the rule of Swift `MusicIndexRoute.holdsPrivateKey` (musicindex
   ADR 0124 R-PRIVATE-3). Use one shared function for the prefix check with `api/src/recent_feeds.rs`.
5. URL values. An artwork URL of a release or a track that `url::Url::parse` refuses becomes `None`. An audio URL
   must be an absolute URL, as now.
6. Move `feed_path` and `track_path` of `api/src/feed_page.rs` into `api/src/url.rs`. The followed feed read and
   `feed_page.rs` use them. Do not keep a second copy of the path code.
7. The case runners. The Rust runner, the Swift runner and the Kotlin runner read a response status from each add
   case response, with 200 when the case gives no status, and they compare each request URL that the case gives.
   Add cases with the values of `LibraryAddTargetTests.testFailedReadsThrow`: a 500 answer to the first feed request
   for a track target and for a release feed target gives `unplayableRelease`, and a 200 feed answer then a 500
   track answer gives `unresolvedTrack`. The request paths are `/v1/feeds/r`, then `/v1/feeds/r/tracks/t`. Change
   the case for a missing page to the Swift result. Change the failed second feed case to give a 500 answer.
8. Add read cases for items 2, 3 and 4: remove and add again a playlist follow during an open artist request, a
   restart during a 429 pause, and a private artist key with an earlier value.
9. Change the section "Result" for the new behavior and the new case counts.

Main session choice, 2026-12-09, open for the operator: an audio URL stays an absolute URL, also where Swift `URL(string:)` accepts a relative
URL. The app cannot play a relative audio URL.

Main session choice, 2026-12-09, open for the operator: a page item with an audio URL that is not valid gives no track. Thus a release page with
only such items gives `unplayableRelease`. Swift gives a release with no tracks in this case.

Checks: the gate of `project-baseline` in `api/` and `ffi/`, `ffi/tests/swift/run.sh`, `ffi/tests/kotlin/run.sh` and
`cargo build --workspace --all-targets`. Do not commit. Write comments in ASD-STE100
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). If an item cannot be done as written, stop and report it.

## Second Review Corrections

Complete on 2026-12-10. `gpt-6-astra -e high` reviewed the corrected result on 2026-12-10. The corrections below are implemented.

1. A follow change during a read continues the read. After a `Follow`, `Unfollow` or `Load` event changes the
   follow list, call `drive` and give its `Send` and `WakeAt` effects with the save effects. Example: a read with
   the artist `artist-key` and then the playlist `playlist-guid`. When the artist is removed before its response,
   the playlist gets its value, the read ends and the read time changes.
2. The saved catalog filter. Add the event `LibraryEvent::Filter { filter: Option<ListFilter> }`, with the form of
   `LiveTabEvent::Filter` in `api/src/live_tab.rs`. The `artistName` requests add the parameters of
   `optional_params` in `api/src/list_filter.rs` with `ListRoute::FeedsByName`. When the filter state blocks the
   request, the follow sends no request and gets an empty value list with no failure. This is the rule of Swift
   `MusicIndexClient.all` and `page` in `MusicIndexAPI.swift`. The `artistPublisher` and `curator` requests take no
   filter. Add the event to the binding.
3. The release feed cases. A `release_feed` target opens its page with no track GUID, as Swift
   `LibraryTrackSource.items` does. Remove the track GUID from these cases. Add a case with a release page of two
   tracks, `t` and `u`, that gives a release with the two tracks.
4. Add read cases for items 1 and 2: the removal of the active follow, a filter that adds a parameter, and a filter
   that blocks the request.
5. Change the section "Result" for the new behavior and the new case counts.

Main session choice, 2026-12-10, open for the operator: the read cache keeps the kind and key identity of a follow,
as the follow add and remove rules do. Swift also compares the follow name, so a renamed follow loses its earlier
values in Swift.

Checks: the gate of `project-baseline` in `api/` and `ffi/`, `ffi/tests/swift/run.sh`, `ffi/tests/kotlin/run.sh` and
`cargo build --workspace --all-targets`. Do not commit. Write comments in ASD-STE100
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). If an item cannot be done as written, stop and report it.

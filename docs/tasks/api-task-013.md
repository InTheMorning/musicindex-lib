# Task 013: The Artist Facts And The Public Follow Rows Of The Library

Owner: musicindex ADR 0117 R-CORE-1, ADR 0121 R-IO-1, ADR 0125 R-API-1 and R-VIEW-1 to R-VIEW-3, and ADR 0128
R-QUERY-27. Rainbrook ADR 0044 item 13 (the publisher facts for the dots). The source is
`research_notes/client-apps/library-model-lib-brief.md` in musicindex-research at `ec846f4`, items 5 and 7.

This is the fourth Library task. Tasks 010 to 012 made `LibraryModel`, its lists, the followed feeds read and the
Library add items. This task adds the two lists that need node data. They are the artist rows with the publisher
facts, and the public follow rows with the curators and the public playlists.

## Goal

### The Artist Facts

1. Port `LibraryArtists.Data`, `LibraryArtists.Data.read` and the cache of `LibraryArtistData` of
   `~/build/xcode/rainbrook/Rainbrook/Core/LibraryArtists.swift`. The data is the publisher facts rows and
   `playlistLinks`.
2. The app gives the node options in the event `NodeOptions { options }`, with `NodeOptions` of
   `api/src/node_options.rs`. When `link_facts` is false, the facts are `None`, and the model sends no request.
3. The event `ReadArtistFacts { now_ms, unix_secs, refresh }` reads all pages of the artist facts route (the route
   of `.artistFacts` in Rainbrook `MusicIndexRoute`). The model keeps the facts for 3600 seconds, unless `refresh`
   is true. A failed read gives `None`, as in Swift. A read that the app stops (`Closed`) keeps the earlier facts.
4. The artist list of task 011 uses the facts, with the rule of `LibraryArtists.rows` with `data`. The publisher
   title rule is the facts, then the link, then the follow, then the GUID.
5. `SetArtistInputs` of task 010 stays the event that adds the artist inputs of `missing_feed_guids`. The app reads
   those feeds, as now.

### The Public Follow Rows

6. Port `LibraryLists.PublicData`, `LibraryLists.FollowRow`, `LibraryLists.publicRows` and
   `publicPlaylistRows` of `LibraryLists.swift`.
7. When the node options have no `playlist_links`, the public data is `None`.
8. The event `ReadPublicData { now_ms, unix_secs }` reads all pages of the playlist publishers route (the route of
   `.playlistPublishers`) with the saved catalog filter of the `Filter` event of task 012. The `SavedFilter` event of
   task 011 is the Library text filter, and it does not apply here. The filter state of the curators is the rule of
   `MusicIndexRoute.playlistPublishers.filterParams`. Use `list_filter_params` and `filtered_request` of
   `api/src/list_filter.rs`. Do not copy them.
9. The public playlists come from `RecentFeedsList` of `api/src/recent_feeds.rs` with `artistKey` none, `medium`
   `musicL` and the limit 200, as in Swift. Run a `RecentFeedsList` inside the model and forward its effects and its
   responses, or give the rows to the model in an event. Select the method that does not copy the paging of
   `RecentFeedsList`, and record the selection in the section "Result".
10. The data applies only to the saved catalog filter that it was read with (the rule of `PublicData.matching`). A
    `Filter` event that changes the filter starts a new read. An open read keeps the filter parameters of its start
    for each page, as the followed feeds read of task 012 does.
11. A `FollowRow` gives its ID, title, sort name, sort date, the curator data, the note, the artwork URL,
    `is_followed` and the route data. `detail(timeZone:)` formats a date with `DateFormatter`, so it stays in Swift.
    The row gives the parts of the detail: the curator label, the count and the newest playlist date as Unix
    seconds. `entityColor` stays in Swift.
12. The view gives the public rows in the sort of a new `LibraryList::Playlists` (default `Newest`). Curators come
    before playlists.

### The Effects And The Binding

13. Use the `Send`, `WakeAt`, `Response`, `NetworkFailed`, `Clock`, `AppPaused` and `AppResumed` form of task 012.
    The artist facts read, the public data read and the followed feeds read can be open at the same time. Each
    response goes to its own read by the request number. Each read gets a `WakeAt` effect when it starts during a
    429 pause, as in task 012.
15. Use the shared functions of task 012 in `api/src/url.rs`: `feed_path`, `track_path` and `is_private_key`. A
    request with a `private:` key is not sent (musicindex ADR 0124 R-PRIVATE-3).
14. Add the new events, the view fields and the rows to `ffi/src/library.rs`.

## Files

- Read: the brief, `LibraryArtists.swift`, `LibraryLists.swift`, the Rainbrook files that define `MusicIndexRoute`
  (`.artistFacts` and `.playlistPublishers`), `PlaylistsSections.swift`, and the Rainbrook tests
  `LibraryArtistsTests.swift` and `LibraryListsTests.swift`. Also read `api/src/library/`, `api/src/node_options.rs`,
  `api/src/recent_feeds.rs`, `api/src/list_filter.rs`, `api/src/request.rs`, `api/src/paging.rs`, `api/src/url.rs`,
  `api/src/generated.rs` (the facts and the publisher rows) and `ffi/src/library.rs`.
- Change: `api/src/library/`, `api/src/url.rs` only if a URL function is missing, the Library case files and
  `api/tests/library_cases.rs`, `ffi/src/library.rs`, the Swift and Kotlin case runners, and this file (the section
  "Result").
- Do not change `AGENTS.md`, `fetch/`, `fetch-guard/`, `tags/` or a file in `~/build/xcode`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Library model | extend | api/src/library/mod.rs | Tasks 010 to 012 made it. This task adds the facts and the public rows. |
| Node options | reuse | api/src/node_options.rs | `NodeOptions` has `link_facts` and the list options. |
| Recent feeds list | reuse | api/src/recent_feeds.rs | `RecentFeedsList` reads the public playlists. |
| List filter parameters | reuse | api/src/list_filter.rs | `list_filter_params`, `filtered_request` and `FilterState`. |
| Request effects and pause | reuse | api/src/request.rs | `ListEffect`, `ListState` and the 429 rule. |
| Paging | reuse | api/src/paging.rs | The page cursor. |
| Generated response types | reuse | api/src/generated.rs | The facts rows and the publisher rows. |
| UniFFI binding | extend | ffi/src/library.rs | The Library module. |

## Acceptance Criteria

Mechanical:

1. The case file gives lists of events, and the effects and the view after each event (ADR 0125 R-VIEW-1 item 5).
   The Rust test, the Swift runner and the Kotlin runner run it.
2. The cases cover the facts read with two pages, the cache before and after 3600 seconds, `refresh`, a failed read,
   no `link_facts`, and the artist rows with facts.
3. The cases cover the public rows: curators first, a curator with details, a followed playlist that a followed
   curator links, public playlists with no follows, each sort, no `playlist_links`, a failed read, and a saved
   filter change that starts a new read.
4. Each test of `LibraryArtistsTests.swift` and `LibraryListsTests.swift` that task 011 did not cover has a case with
   the same values: the same inputs, with no added items, and the same results. A test of `DateFormatter` text is platform work.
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

The Library model reads publisher facts and public data. The facts cache lasts 3600 seconds.
The same time limit applies when a read gives no facts.
`Closed` keeps the earlier facts. Artist rows use the facts for the title, artist group and artwork.

The model runs `RecentFeedsList` after the curator route completes. It forwards the effects and responses and requests each next page.
This selection reuses its paging, row conversion, filter and 429 pause. The model gives each request a unique number across all reads.

`LibraryList::Playlists` has its own sort, with `Newest` as the default. `LibraryListsView.public_rows` gives the public follow rows.
The curator data gives the role label, roles, playlist count and newest playlist date. Date formatting and entity colors stay in Swift.
The public data matches only its saved catalog filter. A changed `Filter` starts a new read.

The Library model, artist rows, sorted lists and UniFFI binding are extended. The request, paging, filter and generated response components are reused.
No new base component was needed. `public.rs` and `remote.rs` are private modules of the Library model.

The new case file is `api/cases/library-public-cases.json`. The Rust test, Swift runner and Kotlin runner read it.
It includes the remaining Swift artist facts and public list cases, with the same rows and values.
The response fixtures also give the required OpenAPI transport fields.
The direct Swift playlist rows use response fields that produce the same credit lines.
More cases cover concurrent reads, private keys, canceled reads and filter changes.

Validation passed:

- `cargo build -p musicindex-api -p musicindex-ffi`
- `cargo test -p musicindex-api -p musicindex-ffi`
- `cargo clippy -p musicindex-api -p musicindex-ffi --all-targets -- -D warnings`
- `cargo fmt --all -- --check`
- `ffi/tests/swift/run.sh`
- `ffi/tests/kotlin/run.sh`

Each binding runner passed 87 Library cases and 23 Library add cases. The new file has 18 cases and 130 steps.
`cargo tree -p musicindex-api -e normal` showed no HTTP client. The base component guard and the diff whitespace check passed.
The shared STE checker examined the changed prose. Its dictionary findings included technical terms, which were reviewed.

No commit was made. No command wrote to `.git`.

### Review And Corrections

An independent review (gpt-6-astra, high) gave three findings. The main session examined each in
the code and in the Swift source.

1. The followed, facts and public reads each had a different 429 pause. Swift has one pause in
   `MusicIndexClient`. Correction: `Requests::share_pause` gives the longest pause to each owner,
   before and after each `LibraryModel::update`. The unit test
   `a_429_pause_covers_the_followed_facts_and_public_reads` fails without the correction.
2. The facts interval used `unix_secs`. Swift uses `systemUptime` for the facts and for the
   followed feeds. The followed read of task 012 had the same defect. Correction: the two intervals
   use `now_ms`, and the unit test is `the_read_intervals_use_elapsed_time`.
   `artist_facts_read_at` and `followed_feeds_read_at` stay in Unix seconds.
3. The generated response types refuse the short Swift fixtures, because the OpenAPI document
   requires more fields. Main session choice, open for the operator: the model keeps the generated
   types as the server contract, and the fixtures give the required fields. Criterion 4 is met for
   the rows and values, not for the exact response bytes.

The review also found that two cases do not examine the page IDs. The unit test
`the_paged_reads_keep_each_page` examines the facts IDs `a`, `b` and the curator IDs `c1`, `c2`.

After the corrections, the main session ran the gate in `api/` and `ffi/`, the workspace build,
`cargo tree` and both binding runners. All passed.


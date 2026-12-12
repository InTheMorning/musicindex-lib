# Task 028: Personal Playlists And Private Feeds

Owner: musicindex ADR 0117 R-CORE-1, ADR 0121 R-IO-1 to R-IO-3, ADR 0124 and ADR 0125, Rainbrook ADR 0044 items 38
to 43, ADR 0045 and ADR 0046 items 17 to 19, and musicindex ADR 0139 R-NOTICE-2. The brief is
`research_notes/client-apps/playlists-private-feeds-lib-brief.md` in musicindex-research (commit e26f200). The
orchestrator sent this task on 2026-12-11 as parity step 3.

## Goal

Rainbrook for Android must make, edit, reorder and delete personal playlists, and add and refresh private feeds in
the Library. Move these Swift rules from `~/build/xcode/rainbrook/Rainbrook/Core/` into `api/src/library/`, with the
Swift and Kotlin bindings:

- `PersonalPlaylists.swift` lines 4 to 96.
- `PlaylistsSections.swift` lines 5 to 35, and `personalPlaylistRows` in `LibraryPresentation.swift` lines 31 to 38.
- `PrivateFeedLibrary.swift` lines 4 to 165.
- `PrivateFeedFetch.swift` lines 22 to 99, except the protocol `PrivateFeedHTTP` and the HTTP call.
- `PrivateFeedText.swift`: `rowMark`, `alertTitle`, the four error texts, `Row` and the two `row` functions.
- The refresh loop of `Rainbrook/LibraryModel.swift` lines 108 to 124: the apply of an outcome and the removal of
  the single tracks that the refresh removed.

The crate makes no network call, makes no identifier and reads no clock. The app gives each new identifier and the
time in an event.

## Files

- Read: the Swift files above, `Rainbrook/PersonalPlaylistsModel.swift`, the Swift `LibraryTrack` initializer with a
  `source` argument, Swift `ListOrder`, `api/src/library/` (each file), `api/src/live_tab.rs`,
  `feed/src/private.rs`, `relay-client/src/live_value.rs`, `publisher/src/row_text.rs`, `ffi/src/library.rs`,
  `ffi/src/feed.rs`, `ffi/src/station.rs`, `api/cases/library/make-fixtures/` and the Library runners in
  `api/tests/`, `ffi/tests/swift/api/` and `ffi/tests/kotlin/api/`.
- Change: `api/Cargo.toml`, `api/src/library/mod.rs`, `api/src/library/stored.rs` (only if necessary),
  `api/src/lib.rs`, the new `api/src/library/playlists.rs` and `api/src/library/private_feed.rs`, the new case files
  below, `api/cases/library/make-fixtures/main.swift`, the Rust case tests in `api/tests/`, `ffi/src/library.rs`, the
  new `ffi/src/playlists.rs`, `ffi/src/lib.rs`, and the Swift and Kotlin api runners.
- Do not change a file in `~/build/xcode`. Do not change `AGENTS.md`. The main session changes it.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Private feed parse | reuse | feed/src/private.rs | `parse_private_feed` and the type `PrivateFeed`. Add `musicindex-feed` to `api/Cargo.toml`. |
| Library track and release | reuse | api/src/library/stored.rs | A playlist entry holds a `LibraryTrack`. The stored form already has `source`, `valueBlocks`, `match`, `itemGuid` and `channelValueBlocks`. |
| Library model, `Load` and `Save` effects | extend | api/src/library/mod.rs | Private feeds live in `library.json`. Add the private feed events. |
| View model form | reuse | api/src/live_tab.rs | The playlist model uses the same event, effect and view form (ADR 0125). |
| List sort | reuse | api/src/library/lists.rs | `ListSort::sorted` sorts the playlist rows. |
| Filter state | reuse | api/src/list_filter.rs | `FilterState` gives the curator note and the public note. |
| Personal playlist kind of a page | reuse | api/src/feed_page.rs | `PageKind::PersonalPlaylist` exists. Do not change it. |
| Type words and credit lines | reuse | publisher/src/row_text.rs | `release_type_word`, `item_type_word`, `release_credit_line` and `track_credit_line`. |
| Payable destination and payload | reuse | relay-client/src/live_value.rs | `payable_destination` and `on_demand_payload` give the value play and the payload. |
| Personal playlist state and store | new | api/src/library/playlists.rs | Searched `api`, `feed` and `ffi` on 2026-12-11: no personal playlist type and no `playlists.json` reader. |
| Private feed rules | new | api/src/library/private_feed.rs | Searched `api`, `feed` and `ffi` on 2026-12-11: no private release builder, no fetch decision and no private row text. |
| Library binding | extend | ffi/src/library.rs | The new Library events, the view field and the private feed functions. |
| Private feed binding records | reuse | ffi/src/feed.rs | The binding `PrivateFeed` record. Add the conversion back to the crate type if it is missing. |
| Playlist binding | new | ffi/src/playlists.rs | Searched `ffi/src` on 2026-12-11: no playlist object. The module follows `ffi/src/station.rs`. |
| Library fixture tool | extend | api/cases/library/make-fixtures/main.swift | It writes the iPhone files with the Swift encoder. |

## Design

### Personal Playlists

1. `PersonalPlaylists`, `PersonalPlaylist` and `PersonalPlaylistEntry` are the stored form of `playlists.json`, with
   the Swift keys `playlists`, `id`, `name`, `created`, `entries` and `track`. `created` is the Swift default date
   form: seconds after 2001-01-01 as a JSON number. Keep it as `serde_json::Number`, as the Library keeps its dates.
   An entry track is `LibraryTrack<Number>`.
2. `PlaylistsModel` has `update(event) -> Vec<PlaylistsEffect>`, `view() -> PlaylistsView` and
   `contents() -> &PersonalPlaylists`. The one effect is `SavePlaylists { json: Vec<u8> }`. An event gives the
   effect only when the contents change, as `PersonalPlaylistsModel.change` does.
3. Events. Dates in an event are Unix values. Tracks in an event are `LibraryTrack<i64>`, as in `AddTrack`.
   - `Load { json: Option<Vec<u8>> }`. No file gives empty contents. A file that the model cannot read gives the
     same result as a bad `library.json` gives in `LibraryModel`.
   - `Create { id, name, entries, now_ms }`. `entries` is a list of `{ id, track }`. The model trims the name with
     Rust `trim`. An empty name changes nothing. `created` is `now_ms` in the Swift date form.
   - `Add { playlist_id, entries }` adds each entry at the end, with duplicates.
   - `Move { playlist_id, from: Vec<u32>, to: u32 }` does what Swift `move(in:from:to:)` does.
   - `Remove { playlist_id, entry_ids }` and `Delete { playlist_id }`.
   - `Restore { before: PersonalPlaylists }` does what Swift `restoring` does. The app keeps `before`, as
     `PersonalPlaylistsModel` does. A missing playlist identifier in each event changes nothing.
4. `PlaylistsView { playlists }` gives each playlist with Unix dates, its id, name, `created` in Unix seconds and its
   entries.
5. `playlists_sections(playlists, library: &LibraryView, sort: ListSort) -> PlaylistsSectionsView` does what
   `PlaylistsSections` does. `personal` is sorted with `ListSort::sorted` by name and `created`. Compare it with Swift
   `ListOrder.sorted` and report each difference. A filter state has a note when it is `Partial`, `NoRow` or
   `TooManyExclusions`. `PlaylistsSection` has `Yours`, `Curators` and `PublicList`, and `title()` gives the Swift
   title.

### Private Feeds

6. `PrivateFeedSource { url, etag, last_modified, last_fetch, last_result }` with the Swift keys `url`, `etag`,
   `lastModified`, `lastFetch` and `lastResult`. `last_fetch` is `f64` seconds after 2001-01-01, because a Swift
   `Date` is a `Double`. `last_result` is `added`, `changed`, `notModified` or `failed`. The stored `source` value of
   a private item is `{"privateFeed":{"_0":{...}}}`. Give a read and a write of that value. Omit each `None` field,
   as the Swift encoder does.
7. The stored value blocks use the keys of `StoredPrivateFeedValueBlock` and `StoredPrivateFeedRecipient`.
8. The release builder does what `PrivateFeedLibrary.release` does. The app gives the identifiers:
   - An add gives `release_id` and `track_ids`. The release key is `private:` and `release_id`.
   - A refresh keeps the release key. A new track key is `private:` and the next entry of `track_ids`.
   - `track_ids` has one entry for each feed item, in item sequence. A track that keeps its old key does not use its
     entry. When the list is too short, the event changes nothing.
   - An item enclosure URL that `url::Url::parse` refuses gives no track. Report this difference from Swift
     `URL(string:)`. The artwork URL follows the same rule.
9. The fetch decision is a step function with no state:
   - `PrivateFeedFetch::add(url, now_ms) -> PrivateFeedStep` and
     `PrivateFeedFetch::refresh(source, now_ms) -> PrivateFeedStep`.
   - `PrivateFeedStep` is `Done(PrivateFeedOutcome)` or `Request(PrivateFeedRequest)`. The request has `url`,
     `headers`, `adding` and the source after the start of the fetch.
   - A refresh within 3,600 s of `last_fetch` gives `Done` with `skipped: true` and the same source.
   - A URL that is not HTTPS or that has no host gives `Done` with the error `Unreadable` and `last_result: failed`.
   - A refresh sends `If-None-Match` and `If-Modified-Since` only when the source has the value. An add sends no
     validator header.
   - `PrivateFeedFetch::finish(request, response) -> PrivateFeedOutcome`. The response is `Http { status, etag,
     last_modified, body }` or `NetworkFailed`. Follow the Swift sequence for 304, a status other than 200, the
     validators, the UTF-8 check and the parse errors.
   - The Swift actor map `attempts` does not move. The Library model stores the source of each outcome, so the next
     refresh reads the latest attempt.
   - The HTTPS redirect policy stays in the app.
10. `PrivateFeedFetchError` is `Unreadable`, `NoMedium`, `NoAudioEnclosure` or `Network`. `text()` gives the Swift
    text. Also give `ALERT_TITLE` and `ROW_MARK`.
11. `private_release_row(release)` and `private_track_row(track)` give `PrivateFeedRow { title, second_line,
    is_private, mark }`, as the two Swift `row` functions do.
12. `private_value_play(track, play_id)` and `private_value_payload(track, play_id)` do what Swift `valuePlay` and
    `valuePayload` do. The app gives `play_id` as text.
13. Library events:
    - `AddPrivateFeed { feed, source, release_id, track_ids }` adds the release, as the Swift add flow does.
    - `ApplyPrivateFeed { feed_guid, outcome, downloaded_track_keys, track_ids }` does what Swift `applying` does,
      and then removes each single track that the refresh removed from the release, as `LibraryModel.swift` lines
      116 to 121 do. A missing or public release changes nothing.
    - Each change gives `SaveLibrary`.
14. `LibraryView.private_feeds` gives each private release in stored sequence, with its `feed_guid` and its source.

### Binding

15. `ffi/src/playlists.rs`: the object `PlaylistsModel` with `update`, `view`, `snapshot` and `restore`. `snapshot`
    gives an object that holds the current `PersonalPlaylists`, and `restore` takes it. Export `playlists_sections`
    and `playlists_section_title`.
16. `ffi/src/library.rs`: the two new events, `private_feeds` of the view, `private_feed_add`,
    `private_feed_refresh`, `private_feed_finish`, `private_feed_error_text`, `private_feed_alert_title`,
    `private_feed_row_mark`, `private_release_row`, `private_track_row`, `private_value_play` and
    `private_value_payload`.
17. No function of the crate or the binding has a path to a panic from an input that the app can give (R-IO-3).

### Rules That Stay In Swift

The protocol `PrivateFeedHTTP`, the HTTP call, the redirect policy, the store of `playlists.json`, the download
check and the sheet labels `addRow`, `sheetTitle`, `urlLabel`, `add` and `copyURL` stay in Swift. List each other
rule that you leave in Swift in the result, with the cause.

## Cases

- `api/cases/playlists-cases.json`: each event, a move with more than one selected entry, a move with an index out of
  range, a missing playlist identifier, an empty name, the restore after a removal and after a delete, and the
  sections with each filter state.
- `api/cases/private-feed-cases.json`: each fetch decision (too early, not HTTPS, no host, a 200 answer, a 304 answer
  on a refresh and on an add, an HTTP error, a network failure, a body that is not UTF-8 and each parse error), the
  add of a release, the refresh with a kept track, a removed track, a downloaded track and a removed single track,
  the value play and payload, and the two rows.
- Extend `make-fixtures/main.swift`. It writes `api/cases/library/iphone-playlists-current.json` with the Swift
  encoder, and `api/cases/library/iphone-library-private.json` with a private release from
  `LibraryRelease(privateFeed:source:makeKey:)`. Use example data only. Run `make-fixtures/run.sh`. Do not change the
  existing fixture files.
- A case reads each of the two fixtures and writes the same JSON value. The private source and the value blocks stay.
- Each case has `name`, `owner` and `source`. The source is the Swift file and line.
- The Rust test, the Swift runner and the Kotlin runner read each new case file.

## Checks

Mechanical:

1. `cargo test -p musicindex-api` passes and runs each new case file.
2. `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh` pass and run each new case file.
3. `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt -- --check` pass in the
   workspace.
4. `cargo tree -p musicindex-api` shows no HTTP client.
5. The existing Library, feed page and player cases keep their meaning.

## Rules For The Delegate

- Write prose in Simplified Technical English. Read `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Do not commit. Leave the change in the working tree and report it.
- Do not make an architecture decision. If the design does not fit the code, stop and report.
- Write the result below: what changed, the checks and their output, the binding names, each difference from Swift
  and each rule that stays in Swift.

## Result

### Implementation

Implemented the playlist model, the private feed rules and the Swift and Kotlin bindings. The app supplies each identifier and each time.
The crate makes no network call and reads no clock.

Extended components:

- `LibraryModel`, its events and its view, with the existing `SaveLibrary` effect.
- The Library binding and the private feed record conversions.
- The Swift fixture tool and the Rust, Swift and Kotlin case runners.

New components:

- `library::playlists`: stored playlists, the event model, snapshots through the binding, restoration and sections.
- `library::private_feed`: fetch steps, release construction, refresh changes, rows and private value plays.
- `ffi::playlists`: type conversions and the playlist object.

The code reuses the feed parser, stored Library items, list sort, filter states, publisher text and relay value functions.
The two case files contain 12 playlist cases and 20 private feed cases.
The new iPhone fixtures use example data. The existing fixtures have no change.
The fixture tool uses the current Rainbrook track encoding and a Swift release record with the stored keys.
Rainbrook no longer exports the earlier `LibraryContents` type.

### Binding Names

- `PlaylistsModel`: `update`, `view`, `snapshot` and `restore`.
- `PlaylistsEvent`, `PlaylistsEffect`, `PlaylistsView`, `PersonalPlaylist`, `PersonalPlaylistEntry` and `PlaylistsSnapshot`.
- `playlists_sections`, `playlists_section_title`, `PlaylistsSectionsView` and `PlaylistsSection`.
- `LibraryEvent::AddPrivateFeed`, `LibraryEvent::ApplyPrivateFeed` and `LibraryView.private_feeds`.
- `PrivateFeedSource`, `PrivateFeedFetchResult`, `PrivateFeedFetchError`, `PrivateFeedOutcome`, `PrivateFeedRequest`,
  `PrivateFeedHeader`, `PrivateFeedResponse`, `PrivateFeedStep`, `PrivateFeedRow` and `LibraryPrivateFeed`.
- `private_feed_add`, `private_feed_refresh`, `private_feed_finish`, `private_feed_error_text`, `private_feed_alert_title`
  and `private_feed_row_mark`.
- `private_release_row`, `private_track_row`, `private_value_play` and `private_value_payload`.

### Differences From Swift

- `ListSort::sorted` uses the shared `order_key`. Swift `ListOrder.sorted` uses `localizedStandardCompare` for names.
  Foundation on Linux gave these results:
  - Folded names keep their input sequence in Rust. For input `ä, a`, Rust gives `ä, a`, and Swift gives `a, ä`.
  - The same difference occurs for `Ø, O`, `æ, AE` and `ß, ss` in the test sample.
  - Rust collapses white space for the key. Swift puts a leading space before the other sample names.
  - Rust puts non-Latin names before Latin names. Swift puts `一` and `曲` after `z` in this sample.
  - Rust pads numeric runs to 20 digits. Rust puts `Song 123456789012345678901` before `Song 22345678901234567890`. Swift gives the opposite sequence.
  The locale can change the Swift name sequence. These observations do not include each possible name or locale.
- Playlist views use integer Unix seconds. Creation dates in one second can have equal sort dates.
  Swift compares its full `Date` values. The stored playlist date keeps its JSON number.
- The builder rejects enclosure and artwork URLs that `url::Url::parse` refuses.
  Swift accepts relative URLs, such as `/relative.mp3`. Rust omits that track or artwork.
  Accepted URL text stays unchanged in Rust. Swift can encode spaces in `URL.absoluteString`.
- Names use Rust `trim`, as this task requires. Swift uses `whitespacesAndNewlines`.
- The app supplies identifiers, times and downloaded track keys. Swift made identifiers in the builders before this change.
- The fetch step has no actor or `attempts` map. The Library stores each applied outcome source for the next refresh.
- A short identifier list changes nothing. Swift made identifiers as each new track was built before this change.

### Rules That Stay In Swift

These rules remain app work, as musicindex ADR 0117 R-CORE-4 and ADR 0121 R-IO-1 require:

- `PrivateFeedHTTP`, the HTTP call and the HTTPS redirect policy use the platform network layer.
- The app reads and writes `playlists.json` and `library.json`. It handles write failures and observable state.
- The app makes identifiers and reads its clock. Events carry those values into the crate.
- The app checks downloaded files and starts downloads. The crate receives the downloaded track keys.
- The app opens the Library refresh, runs the refresh loop and handles cancellation and stale responses.
- The app keeps the undo snapshot and controls the undo pill through the existing pill model.
- The sheet labels `addRow`, `sheetTitle`, `urlLabel`, `add` and `copyURL` remain in the app.
- The app keeps sheets, progress indicators, alerts, clipboard access and navigation. Platform controls supply these functions.
- The app keeps payment scheduling, wallet calls and boost records. This task moves only private value construction.

### Checks

- `bash api/cases/library/make-fixtures/run.sh`: passed. The two new fixture files were generated.
- `cargo build`: passed.
- `cargo test -p musicindex-api`: passed, with 62 passed tests.
- `cargo test`: passed. The workspace reported 430 passed tests and no failed or ignored tests.
  This includes the API cases, Library cases, feed page cases, player cases and binding unit tests.
- `cargo clippy --all-targets -- -D warnings`: passed.
- `cargo fmt -- --check`: passed.
- `cargo tree -p musicindex-api`: no HTTP client dependency.
- `bash ffi/tests/kotlin/run.sh`: passed. The updated runner ran each new case file.
- `bash ffi/tests/swift/run.sh`: passed. The updated runner ran each new case file.
  Output: "Swift binding: playlist cases pass." and "Swift binding: private feed cases pass."
- Kotlin output: "Kotlin binding: playlist cases pass." and "Kotlin binding: private feed cases pass."
- `check_base_components.py docs/tasks/api-task-028.md`: passed.
- `git diff --check`: passed.
- The STE checker reported existing task prose and technical terms. Confirmed defects in added prose were corrected.
- The new binding unit test checks invalid track JSON, maximum indices and recovery from a poisoned lock.

No commit was made. No Git metadata was changed. `AGENTS.md` and Rainbrook source files have no change.

## Review

The main session read the diff of the private feed module, the playlist module, the Library model and the fixture
tool. An independent review by Astra found three more differences from Swift. The main session records them and
does not change the code:

- `private_value_play` reads a split with Rust `parse`. Swift `Double` also reads a hexadecimal split, for example
  `0x1.8p2`. A feed does not usually write a split in that form.
- A playlist and entry identifier is text in the crate. Swift compares UUID values, so the two cases of one UUID are
  equal in Swift and not equal in the crate. The app gives the identifiers that the view gives, so the text agrees.
- The fetch check uses `url::Url::parse`. A URL with a backslash after the host, for example
  `https://example.org\feed`, gives a request in the crate. Swift `URL(string:)` refused it in the review on
  Linux. The result of `URL(string:)` can change with the Foundation version.

The Swift track encoder of `playlists.json` goes through the Library model of the crate. Thus a track date in the
playlist fixture is a whole number of seconds after 2001-01-01.

The main session added doc comments to the new Library event variants and the view field.

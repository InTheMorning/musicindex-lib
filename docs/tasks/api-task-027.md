# Task 027: The Live Tab Segments And The Station List

Owner: musicindex ADR 0140 R-LIVETAB-1 to R-LIVETAB-3 and R-STATION-1 to R-STATION-4 (musicindex `de32f20`).
musicindex ADR 0121 R-IO-1 and R-IO-2, ADR 0125 R-VIEW-1 and R-VIEW-4, and ADR 0128 R-QUERY-26 also apply.
Rainbrook ADR 0017 §The station and ADR 0048 item 10 give the typed station and the undo record.

The request is from the orchestrator session on 2026-12-11. The plan is
`research_notes/client-apps/live-tab-stations-plan.md` in `../musicindex-research` at commit `bbc1ec3`, section
"Handoff: lib". The orchestrator corrected check 14 of ADR 0140: the limit of 20 applies to the two kinds together.

The Swift sources are in Rainbrook `226681e`: `Rainbrook/Core/Station.swift`, `Rainbrook/Core/StationStore.swift`,
`Rainbrook/Core/StationList.swift` and `Rainbrook/Core/StreamAddress.swift`. The Swift tests are
`Tests/RainbrookCoreTests/StationTests.swift`, `StationStoreTests.swift` and `StationListTests.swift`.

## Goal

`LiveTabList` gives the three segments **My Stations**, **Music** and **Podcasts**. A new model `StationList` holds
the stations of the two kinds. It reads the feed route of a station from a feed with a `Send` effect, and it gives the
stream of the station from the answer. The apps keep the storage, the player and the words.

## Files

- Change `api/src/live_tab.rs`, `api/src/lib.rs` and `api/tests/live_tab_cases.rs`. Add cases to
  `api/cases/live-tab-cases.json`.
- New in `api/`: `src/station.rs` (a folder `src/station/` is permitted), `cases/station-cases.json` and
  `tests/station_cases.rs`.
- Change in `ffi/`: `src/api.rs` (the Live tab), a new `src/station.rs`, `src/lib.rs`, `tests/swift/api/main.swift`,
  `tests/kotlin/api/ApiCases.kt`, and the two `run.sh` files when a new file needs it.
- Write only `## Result` in this file. Do not change `AGENTS.md`. Do not commit.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Live tab list | extend | api/src/live_tab.rs | `LiveTabList` gets the segments. ADR 0140 R-STATION-4 item 1 forbids a second list. |
| Section read | extend | api/src/live_tab.rs | `SectionRead` gets the medium group, so it reads `/v1/live-items` or `/podcast/v1/live-items`. |
| Saved filter of a list | reuse | api/src/list_filter.rs | `optional_params` with `ListRoute::LiveItems` gives the Music fields. `filtered_request` with an empty field set gives the Podcasts state. |
| Request state | reuse | api/src/request.rs | `Requests` and `PagedRequest` give the send, the 429 pause and the list state of each read. |
| Feed route answer | reuse | api/src/generated.rs | `FeedDetailPage` and `LiveItemResponse` are the answer of the feed route. `FeedDetailPage` already implements `Page`. |
| URL builder | reuse | api/src/url.rs | `url` makes each request URL. |
| Live value tag | reuse | relay-client/src/live_item.rs | `LiveValueTag` holds each live value of a row and of a station. |
| Relay event parse | reuse | relay-client/src/event.rs | `parse_relay_event` checks the event address of a typed station. |
| Model lock of a binding | reuse | ffi/src/lib.rs | `crate::lock` gives the model of a binding object. |
| Station list | new | api/src/station.rs | Searched api/src, ffi/src, relay-client/src, stream/src and fetch-guard/src on 2026-12-11. No station type, stream address check or station store exists. `fetch-guard` `check_url` refuses nonpublic hosts, which the Swift check accepts. |

## Design

### The medium group: `MediumGroup`

An enum `Music` and `Podcast` in `api/src/station.rs`, exported from the crate root. `path()` gives `/v1` or
`/podcast/v1`. The serde names are `music` and `podcast`.

### The Live tab

1. Add the enum `LiveSegment` with `MyStations`, `Music` and `Podcasts`.
2. The list starts on `Music` (R-LIVETAB-1 item 2). The new event `Segment { segment, now_ms, unix_secs }` selects a
   segment. The app stores the last selected segment and sends `Segment` before or after `Open`. A `Segment` event
   when the tab is closed only sets the segment.
3. Each segment reads only while it shows, when it opens and each 60 s (`READ_INTERVAL_MS`) after its last read start
   (R-LIVETAB-2 item 2). **My Stations** reads the followed sections as `LiveTabList` does now. **Music** reads
   `/v1/live-items?view=now` and `?view=upcoming` with all their pages. **Podcasts** reads the same two views from
   `/podcast/v1/live-items`. Each segment has its own read time, its own state and its own `WakeAt`. An error of
   one segment does not change the other segments (R-LIVETAB-2 item 6).
4. The availability of **Podcasts** is unknown, present or absent. `view().segments` gives **Podcasts** only when it
   is present. A 2xx answer of a `/podcast/v1/live-items` read makes it present. A 404 answer makes it absent: the
   podcast read stops, and a selected **Podcasts** goes to **Music** and starts the Music read (R-LIVETAB-1 item 3).
   When the availability is unknown, each `Open` also starts the Podcasts read, so the app can show the third
   segment. Any other failure keeps the availability unknown.
5. The sort of **Music** and **Podcasts** (R-LIVETAB-2 item 3): **Live now** has the newest `scheduled_start` first.
   **Starting soon** has the earliest `scheduled_start` first. A row with no `scheduled_start` comes last. Use a
   stable sort, so rows with the same key keep the order of the index. Do not change the sort of the followed
   sections.
6. The saved filter (R-LIVETAB-2 item 5): **Music** uses `optional_params(saved, ListRoute::LiveItems, None)`, as the
   followed sections do. **Podcasts** sends no filter parameter. Its state is the state of `filtered_request` with
   `IndexFilters::default()` and an empty field set: `Off` with no saved filter, else "not fully filtered" with each
   saved token. A state that blocks (`NoRow` or `TooManyExclusions`) blocks the read of that segment only.
7. `LiveTabRow` gets `group: MediumGroup`, `status: String` (the `status` of the index row) and `added: bool`. The
   followed sections have the group `Music`.
8. The new event `Stations { feed_guids }` gives the feed GUIDs of the station list. A row whose `feed_guid` is in
   that list gives `added: true` (R-LIVETAB-3 item 3). The app sends the event after each change of the station
   list, and the view applies it to each row with no new read.
9. A row of **Music** or **Podcasts** gives `shows_live_dot` only when `status` is `live` (R-LIVETAB-3 item 4). The
   followed sections keep the current rule. `can_play` stays "the row has a stream URL" (R-LIVETAB-3 item 1).
10. `LiveTabView` keeps each current field for **My Stations**. Add `segments: Vec<LiveSegment>`,
    `segment: LiveSegment`, `music: LiveSegmentView` and `podcasts: LiveSegmentView`. `LiveSegmentView` has
    `filter`, `live_now`, `starting_soon`, `state` and `read_at_ms`.
11. The existing 19 cases keep their meaning. Add a first step `Segment { MyStations }` where a case needs the
    followed read, and add the new view fields to the expected views when the runner compares them. Update the
    doc example of the module.

### The station list: `StationList`

1. `Station { id: String, source: StationSource }`. `StationSource::Feed { feed_guid, group, live_item_guid, title,
   image_url }` and `StationSource::Typed { name, stream, alternate_stream, track_info }`. The app makes each id.
   A station from a feed keeps no stream URL and no live value (R-STATION-2 item 1).
2. `MAXIMUM_STATION_COUNT = 20` applies to the two kinds together (R-STATION-1 item 2, check 14 as corrected). An add
   at 20 stations gives the error `ListFull` and changes nothing.
3. The typed station validation is the Swift validation of `Station.init` and `StreamAddress`, with the same results
   and the same stored text. Do not normalize the URL text (the `url` crate adds a `/` path, Swift does not): keep
   the trimmed text when it passes the checks. The checks are:
   - The text is not empty and has no whitespace.
   - The scheme is `http` or `https`, with any case.
   - The host is not empty.
   - The text has no user, no password and no fragment.
   - A port is from 1 to 65535.

   An empty name gives the host. A name keeps at most 40 characters. Swift counts each `Character`. Use grapheme
   clusters only if a crate of the workspace already has them, else `chars()`. Record the choice in `## Result`. An
   empty alternate gives `None`, and an alternate equal to the stream gives `SameStreams`. An empty event address gives
   `None`, and an address that `parse_relay_event` refuses gives `TrackInfo`.
4. `StationError`: `Stream(AddressError)`, `AlternateStream(AddressError)`, `SameStreams`, `TrackInfo`, `ListFull`.
   `AddressError`: `Empty`, `InvalidUrl`, `Credentials`, `Fragment`. A function `station_error_text(error, app_name)`
   gives the Swift texts. The Swift empty stream text names "Rainbrook": use `app_name` there.
5. Events of `StationList::update`:
   - `AddFeed { id, feed_guid, group, live_item_guid, title, image_url }`. A feed GUID that is already in the list
     changes nothing and gives no error.
   - `AddTyped { id, name, stream, alternate_stream, track_info }` (the four texts of the editor).
   - `UpdateTyped { id, name, stream, alternate_stream, track_info }`. It validates, and it replaces the typed station
     with the same id at its position. An unknown id or a station from a feed changes nothing.
   - `Delete { id }`. It gives `StationDeletion { station, index, was_selected }`, and clears the selection when the
     station was selected. An unknown id changes nothing.
   - `Restore { deletion }`. It inserts at `min(index, count)` and selects again when `was_selected`. An id that is
     in the list changes nothing. A restore that makes 21 stations changes nothing.
   - `Select { id }`. An unknown id changes nothing.
   - `Open { now_ms }`. **My Stations** opens: send one feed route read for each station from a feed
     (R-STATION-2 item 2).
   - `Play { id, now_ms }`. A typed station gives `play` in the result at once, with no effect (check 13). A station
     from a feed sends its feed route read, and the `Response` of that read gives `play` when the station has a
     stream.
   - `Response { request, status, retry_after, body, now_ms }`, `NetworkFailed { request }` and
     `Clock { now_ms }`, with the 429 pause of `Requests`.
6. The feed read is `GET {base}{group.path()}/feeds/{guid}` with the GUID as one path segment. It gets no saved filter
   (R-STATION-2 item 7). Two reads of the same station at the same time send one request.
7. The refresh (R-STATION-2 items 3 to 5, R-STATION-4 item 3) is a pure function
   `feed_station_state(live_item_guid, &FeedResponse)`, and the model calls it. It selects the live item with the
   stored GUID. When the feed has no such item, it selects the first item with the status `live`, else the first
   item with the status `pending`. The streams are `enclosure_url`, then each `alternate_enclosures` URL by
   `position`. The live values are `live_values` as `LiveValueTag`. The state gives the selected live item GUID and
   its status. With no selected item, or a selected item with no `enclosure_url`, the state is off air and the
   station cannot play. The stored `live_item_guid` does not change.
8. `StationResult { changed, error, deletion, play, effects }`. `changed` is `true` when the stored list or the
   selection changed, so the app writes them. `play` holds the id, the streams, the live values and the
   `track_info` of the station to play.
9. `StationListView { rows, selected, feed_guids, is_full }`. A row has the id, the kind with its group and feed GUID,
   the name (the typed name or the feed title), the image URL, the state, the streams, the live values, the
   `track_info`, `can_play` and `shows_live_dot` (status `live`). The state of a station from a feed is `Unread`,
   `Loading`, `Ready { live_item_guid, status }`, `OffAir` or `Failed { text }`. A typed station is always `Ready`
   with its typed streams and has `can_play: true`. A 404 of the feed route gives `OffAir`.
10. The stored form. `StationList::read(base_url, json, selected)` and `to_json()`. The JSON is an array. A typed
    station has the Swift keys `id`, `name`, `stream`, optional `alternateStream` and optional `trackInfo`, and no
    `kind`, so the current Swift value `rainbrook.stations` reads with no loss (R-STATION-3 item 2). A station from
    a feed has `kind: "feed"`, `id`, `feedGuid`, `group`, `liveItemGuid`, `title` and optional `imageUrl`. A nil value
    is not written. The read refuses a value it cannot read with a `StationReadError`. The app keeps the selected id
    in its own key.

### Cases

Each case names its owner. Make one or more cases for each of the 15 mechanical checks of ADR 0140.
Give the check number in the case name:

- `live-tab-cases.json`: checks 1 to 7 and 15. Check 4 uses a 404 for `/podcast/v1/live-items`. Check 5 uses a
  `Clock` event at the 60 s point. Check 6 uses a saved filter with a `host:` exclusion.
- `station-cases.json`: checks 8 to 14. Check 9 has one case for each of `pending`, `live` and `ended`. Check 14 has
  one case with 20 typed stations, one with 20 stations from a feed and one with a mix, each with a 21st add of each
  kind. Also port each test of `StationTests.swift`, `StationStoreTests.swift` and `StationListTests.swift` as a
  case, and read an iPhone value from the Swift JSON encoder (escaped `/` in the URL text) and write it again.

The Rust test, the Swift runner and the Kotlin runner run each case of both files.

## Checks

```bash
cargo build && cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt -- --check
ffi/tests/swift/run.sh
ffi/tests/kotlin/run.sh
```

Write the prose of `## Result` and each doc comment in ASD-STE100 (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
A delegate does not commit. Leave the change in the working tree and report it.

## Result

Implemented the three Live tab segments in `LiveTabList`.
`SectionRead` uses the medium group to select the Music or Podcasts path.
Each segment keeps its own rows, read time, and read state.
The catalog sections use a stable time sort and read all pages.
The earlier 19 cases keep their followed-section checks.

Added `StationList` for feed stations and typed stations.
The model gives selection, deletion, undo, feed refresh, and playback commands.
The app keeps storage and playback.
Feed stations store no stream URL or live value.
Typed stations keep the Swift JSON keys and the trimmed URL text.
The shared JSON file includes a value from the Swift JSON encoder with escaped slashes.

`StationList` uses `unicode-segmentation` to count grapheme clusters in names, as `stream/` does.
The count matches Swift for an emoji with more than one code point.

The code reuses `Requests`, `PagedRequest`, `FeedDetailPage`, the URL builder, the saved filter helpers, and the relay event parser.
The new station model and the extended Live tab have Swift and Kotlin bindings.
The player adapters and their cases accept the three new fields of `LiveTabRow`.

The shared files contain 30 Live tab cases and 57 station cases.
The tests examine all 15 mechanical criteria of musicindex ADR 0140 and the earlier Swift station tests.
The Rust, Swift, and Kotlin runners read these files.

Checks that passed:

- `cargo build`
- `cargo test`
- `cargo clippy --all-targets -- -D warnings`
- `cargo fmt -- --check`
- `ffi/tests/swift/run.sh`
- `ffi/tests/kotlin/run.sh`

The task table guard and `git diff --check` also passed.
Commit `b791ee5` changed the stream bindings during validation.
The bindings were rebuilt against that commit.
This task has no commit.

## Review

The main session read the diff, and an independent review by Astra found six points.
The main session corrected three points:

- A catalog segment reads its two views each time it opens (musicindex ADR 0140 R-LIVETAB-2 item 2).
  A selection of the segment that already shows does not start a read.
- An empty name gives the percent-decoded host, as Swift `URLComponents.host` gives it.
  The stored stream text does not change.
- The case of a hidden segment now has a next page. The page waits until the segment shows again.

These points stay open:

- The My Stations read and the Music read can send the same `live-items` request at the same time.
  The two reads keep separate states, and the crate does not join them.
- The `url` crate refuses an IPv6 address with a zone identifier, for example `https://[fe80::1%25en0]/`.
  Swift accepts it.
- Rust `trim` removes the Unicode `White_Space` characters.
  The character set of Swift `.whitespacesAndNewlines` was not examined on an Apple system.

Orchestrator choice on 2026-12-11 for the zone identifier and the trim set: no change.
The refusal of `https://[fe80::1%25en0]/` is the shared rule for the two apps.

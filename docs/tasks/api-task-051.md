# API Task 051: A Library Add Reads The Page Of Its Medium Group

Owner: musicindex ADR 0149 R-PODSEARCH-5 items 1 and 4
(`~/build/musicindex/docs/adr/0149-the-phone-search-finds-podcasts.md`). The medium group has the meaning of
musicindex ADR 0106 and Stophammer ADR 0110. The form of the code is musicindex ADR 0121: no network call, no clock
and no panic. The lookup of the group stays in the crate (musicindex ADR 0117 R-CORE-1).

Source: a message from the orchestrator session on 2026-12-19. Rainbrook for Android commit 6637995 found the
fault. `LibraryAddTarget.Track` has no group. Thus the add of a selected track that is not in the Library reads
a page in the group `music`, not in the group of the source page. A podcast feed is only on `/podcast/v1`.

Status: done.

## Decisions

Operator choice, 2026-12-19, through the orchestrator session: the crate corrects the add, not each app.

- `LibraryAddTarget::ReleaseFeed` and `LibraryAddTarget::Track` get `group: MediumGroup`. The binding field is not
  optional, as in api task 050.
- The crate gives the page opens, so the app does not select the group:
  `LibraryAddTarget::page_open` for one target, and `library_add_track_page_opens` for a list of items.
- `library_add_items` and `library_add_tracks` accept a page only in the group of the target or the item. A page
  in a different group gives `UnplayableRelease`.

## Files

- Read: the ADR above, `api/src/library/add.rs`, `api/src/feed_page.rs`, `ffi/src/library.rs`, `ffi/src/api.rs`.
- Change: `api/src/library/add.rs`, `api/src/library/mod.rs`, `ffi/src/library.rs`, `ffi/src/api.rs`,
  `api/cases/library-read-add-cases.json`, `api/tests/library_cases.rs`, `ffi/tests/swift/library/main.swift`,
  `ffi/tests/kotlin/library/LibraryCases.kt` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Medium group | reuse | api/src/station.rs | `MediumGroup` has the paths `/v1` and `/podcast/v1`. |
| Feed page open | reuse | api/src/feed_page.rs | `FeedPageEvent::Open` has `group`. |
| Library add | extend | api/src/library/add.rs | The targets get the group, and two functions give the page opens. |
| Binding open event | extend | ffi/src/api.rs | `open_event` converts a crate open for `row_target_page_open` and the two new exports. |
| Library add binding | extend | ffi/src/library.rs | The binding targets mirror the group. |
| Add case file | extend | api/cases/library-read-add-cases.json | The add cases get the optional key `group` and the key `pages_from_target`. |

## Design

1. `LibraryAddTarget::page_open(&self) -> Option<FeedPageEvent>` gives a release open in the group of the target.
   A `Track` target also gives its track GUID. `Release` and `Tracks` need no page and give `None`.
2. `library_add_track_page_opens(items: &[FeedPageItem]) -> Vec<FeedPageEvent>` gives one release open for each
   different pair of feed GUID and group, in item sequence. One feed GUID in two groups gives two opens.
3. `library_add_items` and `library_add_tracks` compare `FeedPageView.group` with the group of the target or the
   item.
4. The binding exports `library_add_page_open(target)` and `library_add_track_page_opens(items)`.

## Case File

`api/cases/library-read-add-cases.json`, section `add_cases`:

- A page script, a queue item and a `release_feed` or `track` target can have `"group": "podcast"`. With no key,
  the group is `music`.
- `"pages_from_target": true` tells the runner that the page scripts are the opens that the crate gives. The runner
  compares `page_open` or `library_add_track_page_opens` with the opens of the scripts. Each page script also has
  the expected request URL, so the case proves the path of each read.

New cases:

1. A music track and a podcast track each read the page of their own group: `/v1/feeds/m` and
   `/podcast/v1/feeds/p`.
2. One feed GUID in two groups reads two pages.
3. A podcast queue item with only a music page is not resolved.
4. A podcast track target with a music page is not resolved.
5. A podcast track target reads the podcast page.
6. A podcast release feed target with a music page is not resolved.

## Acceptance Criteria

Mechanical:

1. The Rust test `library_add_cases` passes each add case, with the six new cases.
2. The Swift runner and the Kotlin runner of the subject `library` pass each add case. They compare the crate opens
   for each case with `pages_from_target`.
3. The binding targets `LibraryAddTarget.ReleaseFeed` and `LibraryAddTarget.Track` have a field `group` that is not
   optional.
4. `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass for `musicindex-api`
   and `musicindex-ffi`. `api/Cargo.toml` gets no HTTP client dependency.

Visual: none in this repository. The apps check the add of a podcast episode on a device.

## Findings Outside The Add Path

The search of 2026-12-19 found these reads with a feed GUID and no group. They are not in the add path, so this
task does not change them. Each is open for the orchestrator.

1. `track_value_url` (`api/src/boost/track_value.rs`) and the binding `boost_track_value_url` (`ffi/src/boost.rs`)
   always read `/v1/feeds/{feed}/tracks/{track}?include=payment_routes`. A podcast queue item can get to this read.
2. The followed feed reads in `api/src/library/followed.rs` (`/v1/feeds/by-name` and `feed_path(follow.key)`) have
   no group. A follow has no group field.
3. The binding `FeedPageEvent.Open.group` is optional, and `None` gives `music` (`ffi/src/api.rs`). An app that
   gives no group reads a music page. A change to a field that is not optional changes each app call site.

## Changes For The Apps At The Pin

- `LibraryAddTarget.ReleaseFeed(feedGuid, group)` and `LibraryAddTarget.Track(feedGuid, trackGuid, group)`: give the
  group of the source page or record.
- Open the page of a target with `libraryAddPageOpen(target)`, and the pages of a queue add with
  `libraryAddTrackPageOpens(items)`. Do not make the open events in the app.
- A page in a different group no longer resolves a target or a queue item.

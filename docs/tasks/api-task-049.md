# Task 049: The Feed Page Opens A Show Or An Episode In The Group Podcast

Owner: musicindex ADR 0149 R-PODSEARCH-1 item 5 ("A row of the group podcast opens its page in the group podcast"),
with musicindex ADR 0106 for the group podcast. The client logic moves to the crate by musicindex ADR 0117 R-CORE-1.

Source: three messages from the orchestrator session on 2026-12-18. The item about the default of
`SearchListOptions.podcasts` came from the session of Rainbrook for Android.

Status: done on 2026-12-18.

## Goal

A Show row and an Episode row of the scope Podcasts ([api task 047](api-task-047.md)) have no page in the crate.
`FeedPage` reads only the paths of the group music. The crate gives a group to the feed page, and it gives the open
event of each row target. Then the app opens the page of a podcast row with no logic of its own.

## Files

- Read: musicindex ADR 0149 and ADR 0106, `api/src/feed_page.rs`, `api/src/station.rs`, `api/src/search_list.rs`.
- Change: `api/src/feed_page.rs`, `api/src/page_header.rs`, `api/tests/feed_page_cases.rs`, `api/tests/library_cases.rs`,
  `api/tests/search_list_cases.rs`, `api/cases/feed-page-cases.json`, `api/cases/page-header-cases.json`,
  `api/cases/search-list-cases.json`,
  `ffi/src/api.rs`, `ffi/src/station.rs`, `ffi/tests/swift/api/main.swift`, `ffi/tests/kotlin/api/ApiCases.kt` and
  `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Medium group | reuse | api/src/station.rs | `MediumGroup` gives the path prefix `/v1` or `/podcast/v1` of the Live tab. |
| Feed page | extend | api/src/feed_page.rs | The open event takes the group, and each path uses its prefix. |
| Row target | extend | api/src/feed_page.rs | `RowTarget::page_open` gives the open event of each target. |
| Page total text | extend | api/src/page_header.rs | `page_total_text` takes the group and counts episodes for the group podcast. |
| Feed page cases | extend | api/cases/feed-page-cases.json | The task adds three cases. |
| Search list cases | extend | api/cases/search-list-cases.json | The task changes the default of the option `podcasts` and adds one case. |
| Page binding | extend | ffi/src/api.rs | The open event takes an optional group, and the binding exports `row_target_page_open`. |

## Design

1. `FeedPageEvent::Open` has the field `group: MediumGroup`. The group sets the prefix of the feed path, the track
   path and the track batch path: `/v1` for `Music` and `/podcast/v1` for `Podcast`. The node answers
   `/podcast/v1/feeds/{guid}`, `/podcast/v1/feeds/{guid}/tracks/{track}` and `/podcast/v1/track-batch` with the same
   include list as the group music (api.musicindex.org on 2026-12-18).
2. The group also sets the medium of the type word and of the credit lines. A show page is a `Release` page with the
   group `Podcast`, so its type word is "Show".
3. An `Open` with the same kind and GUIDs and a different group is a new page.
4. `RowTarget::page_open` gives the open event of a row target. `Release` opens a release, `Playlist` a public
   playlist, `Curator` a curator page and `ArtistPublisher` an artist page, each in the group `Music`. `Show` opens a
   release in the group `Podcast`. `Episode` opens the same page with its track GUID, so the view gives only the
   episode row. `ArtistName` and `Search` have no feed page and give `None`.
5. In the binding, `FeedPageEvent.Open` has the optional field `group` with the default `None`, and `None` is
   `Music`. Thus each current caller does not change. `row_target_page_open(target)` gives the open event.
   `MediumGroup` is `Equatable` in Swift.
6. The rows and the pages of the group podcast use the words Show and Episode (musicindex ADR 0149 R-PODSEARCH-1
   item 6, as the revision of 2026-12-18 states it). `page_total_text(durations, group)` gives "1 episode" and
   "N episodes" for the group podcast, and "1 track" and "N tracks" for the group music. `FeedPage` gives the group of
   its page. In the binding, `group` is an optional argument with the default `None`, and `None` is the group music.
   Thus each current call of `pageTotalText` does not change.

Operator choice: the default of the option `podcasts` is `true` in all places. The orchestrator session asked for one
default on 2026-12-18. `SearchListOptions::default` in the crate and the UniFFI record gave `true`, and the
Rust, Swift and Kotlin runners read a missing option as `false`. musicindex ADR 0149 shows the scope Podcasts by
default, the node states no capability for it, and a `404` answer removes it (R-PODSEARCH-2 item 1). Thus the case
file reads a missing option `podcasts` as `true`. Each earlier case without the scope gives `"podcasts": false`.
The Swift and Kotlin runners leave out the argument when a case has no option, so the run tests the binding
default.

## Open

These two items are open points 3 and 4 of musicindex ADR 0149. Until a record decides them, the crate keeps this
behavior:

1. The header of a show page keeps the release actions, with the auto boost and the right icon `library`.
2. `FeedPageView.release` of a show page is the release record that the Library saves. The Library keeps a show as a
   release.

## Acceptance criteria

Mechanical:

1. `api/cases/feed-page-cases.json` has a show page and an episode page on fixed `/podcast/v1` answers, and a music
   page with the group `music` that reads `/v1`.
2. The test `row_target_page_open` checks the event of each row target.
3. `api/cases/page-header-cases.json` has `page_total_text` cases for the group podcast and for the group music. The
   feed page cases of a show and of an episode give "1 episode".
4. `api/cases/search-list-cases.json` has a case with no option that shows the scope Podcasts.
5. The Rust, Swift and Kotlin runners pass on the two case files. The Swift and Kotlin runners check
   `rowTargetPageOpen` for a show, an episode, a release and a search, and they call `pageTotalText` with no group
   when a case gives none.
6. The gate passes: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and
   `cargo test --workspace`.
7. `scripts/check-rust-version.sh` passes.

Visual: none in this repository. The app sessions own the check of a show page and an episode page.

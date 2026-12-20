# API Task 065: The Library Keeps Podcasts In Their Own Segment

Owner: musicindex ADR 0151 R-LIBPOD-1 to R-LIBPOD-7. musicindex ADR 0117 R-CORE-1 owns the rule that the app only
draws. musicindex ADR 0121 R-IO-1 owns the rule that the crate makes no network call.

Source: the request of the orchestrator session on 2026-12-20, for musicindex ADR 0151 R-LIBPOD-6 item 1
(musicindex 16a3309).

Status: done.

## Decisions

1. The publish date of a stored Library track is the field `pub_date`, with the stored key `pubDate`. It is optional,
   and a write gives the key only when the field has a value. It comes from `TrackResponse.pub_date` through
   `FeedPageItem.pub_date` to `LibraryTrack::from_page`. A private feed track gets the date of its item. A record from
   before this change has no date, and the crate does not read the network to find one. Orchestrator decision under
   ADR 0151 R-LIBPOD-5 item 2, 2026-12-20.
2. The save order is the sequence of `LibraryView.all_tracks`: the tracks of the saved releases in stored sequence,
   then the single tracks. The stored file has no save time. Open for the operator.
3. The saved catalog filter of musicindex ADR 0128 does not apply to the two podcast lists. Open for the operator.
4. The Library search does not change (ADR 0151 open point 5).
5. The model keeps the podcast view in memory, as it keeps the sorts. A new model opens "Shows". Open for the
   operator.
6. A private feed keeps the group `music`, as before. Thus a private show stays in the music segments.
7. A show row of a show with no saved release takes the title, the host and the artwork of its first saved episode.
   When a row has no artwork, it takes the artwork of the next episode that has one.
8. The empty state is a flag for each view. The app gives the words.
9. The independent review found that the save sequence of decision 2 is not always the sequence of the saves. An
   episode that the person saved before its show can come after the episodes of the show. A correct sequence needs a
   save number in each stored track. This is open for the operator.
10. `LibraryContents::all_tracks` keeps one track for each track GUID. A music track and an episode with the same track
    GUID thus show only once. This rule is older than this task, and a feed GUID and an item GUID are unique in
    practice.

## Rules

- Rule S: `LibraryListsView.segments` gives the five segments in the sequence of R-LIBPOD-1 item 1.
- Rule M: the music lists and the Artists list read only the records with the group `music` (R-LIBPOD-2).
- Rule P: `LibraryListsView.podcasts` gives the views and the open view. It gives the Shows rows from A to Z, the
  Episodes with the newest first, and an empty flag for each view (R-LIBPOD-3 to R-LIBPOD-5). `show_episodes` gives the episode
  list of a show page in the same order (R-LIBPOD-4 item 3).

## Files

- Read: `api/src/search_sort.rs` (`SearchSort::sorted_by`), `docs/adr/0151-*.md` in musicindex.
- Change: `api/src/library/lists.rs`, `api/src/library/artists.rs`, `api/src/library/mod.rs`,
  `api/src/library/stored.rs`, `api/src/library/add.rs`, `api/src/library/private_feed.rs`, `api/src/feed_page.rs`,
  `ffi/src/library.rs`, `ffi/src/api.rs`, `api/tests/library_cases.rs`, `api/tests/feed_page_cases.rs`,
  `api/tests/player_cases.rs`, `api/cases/library-podcast-cases.json`, `api/cases/library-read-add-cases.json`,
  `api/cases/playlists-cases.json`, `api/cases/library/playlist-episode.json`,
  `ffi/tests/swift/library/main.swift`, `ffi/tests/kotlin/library/LibraryCases.kt`, `AGENTS.md` and this file.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Library lists | extend | api/src/library/lists.rs | The view gets the segments, the group filter and the podcast lists. |
| Library artists | extend | api/src/library/artists.rs | The rows read only the music records. |
| List sort | reuse | api/src/library/lists.rs | `ListSort::AToZ` and `ListSort::Newest` give the two orders with no change. |
| Stored Library track | extend | api/src/library/stored.rs | The track gets the optional field `pub_date`. |
| Feed page item | extend | api/src/feed_page.rs | The item carries the publish date of the track response. |
| Binding Library model | extend | ffi/src/library.rs | The binding gets the new types, the event and `show_episodes`. |
| Library runners | extend | api/tests/library_cases.rs | Each runner reads the key `podcasts` of a view and the event `podcast_view`. |

## Case File

`api/cases/library-podcast-cases.json` has two cases:

- "The Library keeps podcasts in their own segment" loads a Library with two music records, two saved shows and
  episodes of four shows. The data has an episode with no date, two episodes with no date, three episodes with the
  same date, a show with only saved episodes, a person with a music record and a show, and hosts with only podcast
  records. Then the event `podcast_view` selects "Episodes", and a removal of a saved show keeps the view and the row
  of the show from its saved episodes. The save of that step has no `pubDate` key for a track with no date.
- "An empty Library gives the two empty states and opens Shows".

`library-read-add-cases.json` has the add case "A saved episode keeps the publish date of its item".
`playlists-cases.json` has the case "A playlist keeps an episode with its group and publish date" (R-LIBPOD-2 item 3).
The test `iphone_files_keep_each_stored_value` shows that a file from before this change reads and writes with no
change.

## Acceptance Criteria

Mechanical:

1. The Rust test `library_cases` and the Swift and Kotlin library runners pass each case of
   `library-podcast-cases.json` (rules S, M and P).
2. The Rust test `playlists_private_cases` and the Swift and Kotlin api runners pass the playlist episode case.
3. The add case with the publish date passes in Rust, Swift and Kotlin.
4. `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass for the workspace.
   `api/Cargo.toml` gets no HTTP client dependency.

Visual: none in this repository. The visual checks of ADR 0151 stay open in the two apps.

## Changes For The Apps At The Pin

- The Library view shows `LibraryListsView.segments` in their sequence. The segment "Podcasts" shows
  `LibraryListsView.podcasts`: `views`, `view`, `shows`, `episodes`, `shows_empty` and `episodes_empty`.
- A selection of a view sends `LibraryEvent::PodcastView`. A tap on a show row opens the Library page of the show
  with `LibraryModel.show_episodes(feed_guid)`.
- The binding records `LibraryTrack`, `FeedPageItem` and `FeedPageLibraryTrack` have the optional field `pub_date`
  with the default `None`. An app that makes a `LibraryTrack` itself keeps the field from the page item.
- The app does not filter, merge or sort a Library list (R-LIBPOD-6 item 3).

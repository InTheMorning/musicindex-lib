# Task 011: The Library Lists, The Sorts, The Saved Filter And The Library Search

Owner: musicindex ADR 0117 R-CORE-1, ADR 0125 R-VIEW-1 to R-VIEW-3, ADR 0128 R-QUERY-27 (the Library is filtered)
and stophammer ADR 0090 §2 (the order key). Rainbrook ADR 0044 items 10 to 12 (the lists and the sorts) and ADR 0048
(the saved filter on the Library). The source is `research_notes/client-apps/library-model-lib-brief.md` in
musicindex-research at `ec846f4`, items 5 and 6.

This is the second Library task. Task 010 made `LibraryModel`, the stored form and the follows in
`api/src/library/`. Task 012 adds the followed feeds read and the Library add from a target. Task 013 adds the
artist facts and the public data with the public follow rows.

Open choice of 2026-12-09, for the operator: the A to Z and Z to A sorts use `order_key` of `musicindex-search`
(stophammer ADR 0090 §2), not `localizedStandardCompare`. The two rules sort numbers by value. They are different
for some punctuation and for some letters with no decomposition. Kotlin has no `localizedStandardCompare`. Thus the
two apps can have one rule only with the shared key. Equal keys keep the Library sequence (a stable sort).

## Goal

Add the Library lists of `LibraryLists.swift`, `LibraryArtists.swift` and `ListSort.swift` of
`~/build/xcode/rainbrook/Rainbrook/Core/` to `LibraryModel`. The view gives each list in the current sort, with the
saved filter applied.

### The Sorts

1. Add `ListSort` with `Newest`, `Oldest`, `AToZ` and `ZToA`, and `LibraryList` with `Artists`, `Releases` and
   `Tracks`. Each list has its own sort. The default sort of `Artists` is `AToZ`. The default of the other lists is
   `Newest`. The sort menu sequence of each list is the rule of `ListID.sorts`.
2. `AToZ` and `ZToA` compare `order_key` of the sort name (the operator choice above). `Newest` and `Oldest` compare
   the date. A row with no date is last in the two date sorts. Rows that are equal in the sort keep their Library
   order. Do not copy the sort code of `SearchSort` in `api/src/search_list.rs`. Move the shared part into one
   function that the two sorts call, or extend `SearchSort`, and keep the cases of the search list green.
3. Each row of the A to Z and Z to A sorts has the section letter of `ListOrder.letterSections`: the first character
   of `order_key`, as an upper case letter from A to Z, or `#`. The sections are in the direction of the sort.
4. The event `Sort { list, sort }` sets the sort of one list. It gives no effect. The app keeps the sort in its own
   preferences, as now.

### The Saved Filter

5. The event `SavedFilter { text }` sets the saved filter text. Parse it with `SavedFilter::parse` of
   `musicindex-search`. Text that does not parse is the empty filter, as `library_filter` in `ffi/src/search.rs`
   does now.
6. The release list and the track list keep only the rows that `keeps_library_row` keeps (the rule of
   `libraryFiltered`). The view gives the fields that the filter did not apply (`library_missing`), as `missing`.
   The artist list does not use the saved filter, as now in `LibraryView.swift`.
7. Make the `LibraryItem` rows of `musicindex-search` from the contents with the rule of `librarySearchItems`. Do
   not make a second Library item type. If the Swift rule needs a field that `LibraryItem` does not have, extend
   `LibraryItem`.

### The Lists

8. The release list: the releases that the saved filter keeps, in the sort of `Releases`.
9. The track list: the rule of `LibraryLists.tracks` with the tracks that the saved filter keeps. A private show
   track (`isPrivateShow`) is not in the list.
10. The artist list: the rule of `LibraryArtists.rows` with no artist facts (`data` is `nil`), in the sort of
    `Artists`. Each row has its ID, title, kind, sort date, feed GUIDs and its route data. Give the route as a
    model value with the kind and the key or the feed GUID and the name, so the app makes its `BrowserRoute`. "Unknown
    artist" is last. Also give `needs_facts` and `missing_feed_guids` (the rules of `LibraryArtists.needsFacts` and
    `missingFeedGuids`). Task 013 adds the facts.
11. A function or a view field gives the release IDs and the single track IDs of one artist row (the rule of
    `Row.items(in:)`).

### The Library Search

12. The event `Search { text }` sets the search text. The view gives the rows and the missing fields of
    `librarySearchResult` with the limit 5 and the saved filter text of item 5. Use `library_match` of
    `musicindex-search`. A release row has the first matched track title or none, as in Swift.
13. The event `SearchMessage { shown }` gives the rule of `librarySearchVisibleRows`. While a message shows, the
    search rows are only the rows that were in the view before the message.

### The Binding

14. Add the new events, the list rows, the sorts and the functions to `ffi/src/library.rs`. Use the form of task 010.

## Files

- Read: the brief, `LibraryLists.swift`, `LibraryArtists.swift`, `ListSort.swift`, `LibraryView.swift` lines 55 to
  80, `SearchView.swift` lines 110 to 130 and 320 to 330, and the Rainbrook tests `LibraryListsTests.swift`,
  `LibraryArtistsTests.swift` and `LibrarySearchTests.swift`. Also read `api/src/library/`, `api/src/search_list.rs`,
  `api/src/artist_names.rs`, `search/src/library_match.rs`, `search/src/saved_filter.rs`,
  `search/src/name_order.rs`, `ffi/src/library.rs` and `ffi/src/search.rs`.
- Change: `api/src/library/`, `api/src/search_list.rs` (item 2 only), `search/src/library_match.rs` (item 7 only),
  `api/cases/library-cases.json` or a new case file next to it, `api/tests/library_cases.rs`, `ffi/src/library.rs`,
  the Swift and Kotlin case runners, and this file (the section "Result").
- Do not change `AGENTS.md`, `fetch/`, `fetch-guard/`, `tags/` or a file in `~/build/xcode`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Library model and stored form | extend | api/src/library/mod.rs | Task 010 made `LibraryModel`. This task adds the lists. |
| Name order key | reuse | search/src/name_order.rs | `order_key` is the shared A to Z key. |
| Sort with missing dates last | extend | api/src/search_list.rs | `SearchSort::sorted` has the date and name sorts. Share it, do not copy it. |
| Library item and match | reuse | search/src/library_match.rs | `LibraryItem` and `library_match` are the Library search rule. |
| Saved filter | reuse | search/src/saved_filter.rs | `SavedFilter::parse`, `keeps_library_row` and `library_missing`. |
| Artist row rule | reuse | publisher/src/row_text.rs | The Swift `releaseArtistRow` calls the publisher rule through the binding. |
| UniFFI binding | extend | ffi/src/library.rs | The Library module of task 010. |

## Acceptance Criteria

Mechanical:

1. The case file gives lists of events, and the effects and the view after each event (ADR 0125 R-VIEW-1 item 5).
   The Rust test, the Swift runner and the Kotlin runner run it.
2. The cases cover each sort of each list, a row with no date in each date sort, equal names that keep the Library
   order, and the section letters of A to Z and Z to A, with a name that starts with a digit and a name with an
   accent.
3. The cases cover the saved filter on the release list and on the track list, a field that the filter cannot
   apply (`missing`), text that does not parse, and the artist list that the filter does not change.
4. Each test of `LibraryListsTests.swift`, `LibraryArtistsTests.swift` and `LibrarySearchTests.swift` that tests a
   rule of this task has a case with the same values. A test that needs artist facts or public data is for task
   013. A test that needs a request is for task 012 or 013.
5. The cases of the search list in `api/cases/` pass with no change.
6. `cargo tree -p musicindex-api -e normal` shows no HTTP client.
7. The gate of `project-baseline` passes in `api/`, `search/` and `ffi/`: `cargo build && cargo test`,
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

Implemented on 2026-12-09. No commit was made.

`LibraryModel` gives the sorted lists and the Library search in `LibraryView.lists`.
The raw contents and the stored JSON stay available.
Each list has its own sort, with the menu sequence of `LibraryList::sorts`.
`SearchSort::sorted_by` gives the shared stable sort for Search and the Library.

The lists reuse `LibraryItem`, `library_match` and `SavedFilter` without a new item type.
Artist rows reuse the publisher artist rule.
They give route values, item IDs, fact needs and missing feed GUIDs.
The saved filter applies to releases, tracks and search, while artist rows use the full Library.
`SearchMessage` keeps new search rows hidden until the message closes.

The binding gives the new events and `LibraryListsView` through `LibraryModel`.
`library_list_sorts` gives the sort menu sequence.
The Swift and Kotlin Library runners also read `api/cases/library-list-cases.json`.
Its 30 cases have expected effects and complete views for each event step.
The cases include the Swift examples that need no facts or requests.

Review on 2026-12-09 (main session and `gpt-6-astra -e high`):

- Artist rows join by canonical Unicode equality with `same_key`, as the Swift `==` does.
  An NFC name and an NFD name give one row. The unit test `canonically_equal_names_give_one_row` shows this.
- Two cases have the exact inputs of the Swift tests: a name follow with one release, and
  `title:sun release:rain` with only the release.
- The open choice for `order_key` above stays open.

Validation:

- `cargo build` and `cargo test` passed for `musicindex-api`, `musicindex-search` and `musicindex-ffi`.
- Clippy passed for those crates with `--all-targets -- -D warnings`.
- `cargo fmt -- --check` passed.
- The Kotlin script passed with all 51 Library cases.
- The Swift script passed with all 51 Library cases.
- `cargo build --workspace --all-targets` passed.
- `cargo tree -p musicindex-api -e normal` shows no HTTP client.


# Phone Lists Task 001: The Lists That The App Holds Get A Sort And A View

Each section of an artist page, the group page of singles, the episodes of a show and a personal playlist get their
controls. The owner is ADR 0122 in `/home/citizen/build/musicindex/docs/adr/`. Read R-CLIENT-6, R-CLIENT-7, "The Phone
Lists" and its mechanical checks first. Also read ADR 0169 R-SINGLES-5 and R-SINGLES-6, ADR 0151 R-LIBPOD-7 item 2, ADR
0053 R-LIST-12 and ADR 0054 R-LIST-13. Task 002 adds the lists that the node sorts.

## Work

1. `api/src/library/lists.rs`: `ListSort` gets `PageOrder` and `PageOrderReversed`. Do not make a second sort type.
   `LibraryList::sorts` does not change. `LibraryEvent::Sort` with a sort that the list does not give has no effect.
   `ListSort::sorted` gives the source sequence for `PageOrder` and its reverse for `PageOrderReversed`.
2. New module `api/src/phone_list.rs`:
   - `PhoneList`: `AlbumsAndEps`, `Singles`, `SinglesGroup`, `Episodes`, `BrowseReleases`, `BrowsePodcasts`,
     `BrowseArtists`, `BrowseBackstage`. Its functions give the sorts and the layouts of "The Phone Lists". The first
     sort is the default. `Episodes` has only the layout Rows.
   - `ListLayout { Rows, Tiles }`.
   - `ListSelections`: the saved sort and layout of each `PhoneList`, and the default layout that the app gives for
     Browse **Releases** and **Podcasts**. It has the functions `read(json: Option<&[u8]>, browse_layout)`, `write() ->
     Vec<u8>`, `select_sort`, `select_layout`, `sort(list)` and `layout(list)`. The app stores the bytes of `write`. An
     entry that this version does not know keeps only that entry at its default. `write` does not contain the default
     layout of the app. Bytes that are not JSON give the defaults.
   - `ListMenu`: the group titles "Sort" and "View", the entries of each group with label and check mark, the name of the
     current sort, the current layout and the accessible name. A group with fewer than two entries is empty.
   - `ListArrangement { order: Vec<u32>, layout: ListLayout, menu: Option<ListMenu> }`. `order` has the index of each row
     in the shown sequence.
   - `list_arrangement(list, rows: &[ListRowFacts], complete, page_order, selections, language)`, public and in the
     binding. `ListRowFacts` has the name and the date in Unix seconds.
3. The rules of `list_arrangement`:
   - With `complete` equal to `false`, the sort group is empty and `order` is the source sequence.
   - `PageOrder` and `PageOrderReversed` occur only when `page_order` is `true`, and only for the two sections.
   - A saved sort that the list cannot give at this time shows the default and stays saved (R-CLIENT-6 item 7). The
     saved layout always applies.
   - A list with fewer than two rows has no menu. A menu with two empty groups is `None`.
   - Rows that are equal in the sort keep the source sequence. A row with no date is last in each direction. Use
     `ListSort::sorted`, not a second sort function.
4. `api/src/release_sections.rs`: each `ReleaseSection` gets `layout` and `menu`, and `rows` follows the saved sort of its
   kind. A list that is not complete keeps the present sequence, with the newest first in the rows that it has. The page
   of an artist, a label or a Backstage feed, and the page of an artist name use this function. On a publisher page,
   `page_order` is `true` when each row of the section comes from a link with `publisher_lists_music`. On the page of an
   artist name it is `false`.
5. `FeedPageEvent` and `RecentFeedsEvent` get `Lists { selections: ListSelections }`. The value stays after `Closed` and
   sends no request in this task.
6. `PageWorks::listed` keeps the feed sequence. Its document tells that Play, Shuffle and the downloads use `listed` and
   `artist_play_items`, and not the rows of a section (R-CLIENT-6 item 8).
7. The group page: the app calls a function `singles_page_list(page: &SinglesPage, selections, language)` that gives the
   `ListArrangement`. The page stays a copy. "Play n Singles" plays the shown sequence (ADR 0169 R-SINGLES-6 item 2), and
   the document tells it.
8. The episodes of a show:
   - `FeedPageView` gets `episodes: Option<ListArrangement>`. It has a value only for a release page of the group
     `Podcast`. The rows of the view and `page_queue` keep the feed sequence.
   - The Library show page gets the same through a function that takes the tracks of `LibraryModel::show_episodes`.
9. `api/src/page_header.rs`:
   - `REVERSE_FROM` is 2. `has_reverse` is also `true` for a personal playlist. Its accessible name uses the texts of
     Playlist Order.
   - `can_move_rows(kind, reversed) -> bool` is `true` only for a personal playlist that is not reversed.
   - `page_actions` gives no **Reverse order** on a show page, because Newest and Oldest are its controls. Add the
     group of the page as a parameter.
   - Correct the documents that name the limit of 8 and the personal playlist. The current owner is ADR 0122 R-CLIENT-6
     item 3 and "The Phone Lists".
10. Texts in `language/texts/en.ftl` and `fr.ftl`, with messages in `language/src/lib.rs`: "Sort", "View", "Rows", "Tiles",
    "Newest", "Oldest", "A to Z", "Z to A", "Page Order", "Page Order, Reversed", "Sort and View, now Newest, Rows", "Sort,
    now Newest" and "View, now Rows". The last two are for a menu with one group. French: « Trier », « Affichage »,
    « Lignes », « Vignettes », « Plus récents », « Plus anciens », « De A à Z », « De Z à A », « Ordre de la page », « Ordre
    de la page, Inversé ». Use the form of the present French Reverse texts for "now". Use an existing message when its
    text and its meaning are the same.
11. `ffi/`: bind the types, the functions and the events. Run the shared cases in the Rust, Swift and Kotlin runners.
12. `api/README.md`: describe the selections, the menu and the steps of the app. Do not change `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| List sort | extend | api/src/library/lists.rs | `ListSort` gets the page order. |
| Row sort | reuse | api/src/search_list.rs | `SearchSort::sorted_by` has the date rule and the name rule. |
| Release sections | extend | api/src/release_sections.rs | Each section gets its menu and its sequence. |
| Reverse toggle | extend | api/src/page_header.rs | The limit changes and the personal playlist gets it. |
| Group page | reuse | api/src/singles_group.rs | `SinglesPage` keeps the rows. |
| Menu and saved selection | new | api/src/phone_list.rs | Searched `api/src/library/lists.rs`, `api/src/search_list.rs`, `api/src/page_header.rs` and `api/src/artist_browse.rs`. No component gives a sort menu with labels or stores a selection. |

## Acceptance criteria (mechanical)

Put the cases in `api/cases/`, so that the three runners use them.

1. The entries of the menu for each list with one row and with two rows, for a list that is not complete, and for links
   with and without the page order.
2. A change of the sort and the layout of "Singles" does not change "Albums and EPs". `write` and `read` give the same
   selection. A page with no page order shows Newest and keeps the saved Page Order.
3. Rows with equal dates, no date, and numbers and accents in the name have the correct sequence in each sort.
4. `artist_play_items` with the releases in the sequence of `listed` gives the same items before and after a sort.
5. Each menu gives the name of the current sort, the current layout and the accessible name, in English and French.
6. A show page gives Newest and Oldest, one layout and no **Reverse order**. A page that still reads gives no menu.
7. A personal playlist with two entries has **Reverse order**. The reversed order does not change the stored playlist, and
   `can_move_rows` is `false`. With one entry there is no Reverse.
8. The stored value with an unknown list, an unknown sort or incorrect JSON loads.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` in
`language/`, `api/` and `ffi/`. The main session runs the Swift and Kotlin runners. Obey the skill
`/home/citizen/.agents/skills/rust-dev/SKILL.md`. Write comments and documents in Simplified Technical English
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Put temporary files of more than 100 MB in `target/`.
If two rules disagree, stop and report.

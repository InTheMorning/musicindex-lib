# Task 023: The Shared Logic Of The Browse Lists

Owner: musicindex ADR 0117 R-CORE-1 items 4 and 5. Rainbrook ADR 0050 items 18 to 30 give the behavior.

The request is from the orchestrator session on 2026-12-11. The two copies are Rainbrook `0cb061a` and Rainbrook for
Android `deec151`.

## Goal

The crate decides when a list loads a page again at a visible edge. It also gives the letters of the letter rail and
the groups of rows below each letter heading. The two client apps then delete their copies.

## Files

- New: `api/src/letter_rail.rs`, `api/cases/letter-rail-cases.json`, `api/tests/letter_rail_cases.rs`, this file.
- Change in `api/`: `src/lib.rs`, `src/request.rs`, `src/search_list.rs`, `src/recent_feeds.rs`,
  `src/recent_tracks.rs`, `src/artist_browse.rs`, and the case file and the case test of each of these four lists.
- Change in `ffi/`: `src/api.rs`, `tests/swift/api/main.swift`, `tests/swift/run.sh`, `tests/kotlin/api/ApiCases.kt`
  and `tests/kotlin/run.sh`.
- Change: `AGENTS.md`. The main session does this change.
- Do not change a file in a different repository.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Request state | extend | api/src/request.rs | `PagedRequest` knows if a page is open, failed or read before. |
| Search list | extend | api/src/search_list.rs | `needs_more` reads the rows of one scope. |
| Recent feeds list | extend | api/src/recent_feeds.rs | `needs_more` reads the last row. |
| Newest tracks list | extend | api/src/recent_tracks.rs | `needs_more` reads the last row. |
| Artist browse list | extend | api/src/artist_browse.rs | It holds the rows, the heading of each row and the last jump. |
| Heading letter | reuse | search/src/name_order.rs | `heading_letter` and `ORDER_KEY_OTHER_GROUP` give the letter of a row. |
| Case runners | extend | ffi/tests/swift/api/main.swift | The runners read the new keys and the new case file. The Kotlin runner is `ffi/tests/kotlin/api/ApiCases.kt`. |
| Letter groups | new | api/src/artist_browse.rs | Searched `sections` in api/src/library/lists.rs. It puts all rows of one letter in one section, and the sequence of the node can repeat a letter. |
| Letter rail | new | api/src/letter_rail.rs | Searched api/src, search/src and publisher/src. No code gives the 27 letters in sequence. |

## Design

### Page loading

A list edge is visible, and the app knows the row at that edge. Each list tells if the app must ask for one more page:

- `SearchList::needs_more(&self, scope: SearchScope, last_row: Option<&str>, rows: u32) -> bool`
- `RecentFeedsList::needs_more(&self, last_row: Option<&str>) -> bool`
- `RecentTracksList::needs_more(&self, last_row: Option<&str>) -> bool`
- `ArtistBrowseList::needs_more(&self, last_row: Option<&str>) -> bool`
- `ArtistBrowseList::needs_earlier(&self, first_row: Option<&str>) -> bool`

`last_row` and `first_row` are the ID of the edge row when the app saw the edge. `None` is a list with no row. `rows` is
the number of rows of the scope at that time. On `true`, the app sends `LoadMore` or `LoadEarlier`.

The result is `true` only when these two conditions are true:

1. The request of that edge is idle, and the node has a next page that the list did not read before. Thus a load, a
   failure and a page that the node repeats give `false`. A request of that edge that waits for a 429 pause also gives
   `false`. The pause of a different edge or scope does not. `LoadMore` then waits for the end of the pause.

   `PagedRequest` keeps the cursor of each page that it read. Its new method `can_continue` gives this condition.
   `can_load_more` does not change. The first page of earlier rows has no `PagedRequest`. For it, `can_load_earlier`
   gives the condition.
2. The list has no row, or the edge row is the same row. For the search list, the number of rows is also the same.

The search list needs the number of rows, because a sort can put a new row above the last row. The three other lists
keep the sequence of the node, so each new row at an edge changes the edge row. The number of rows is not correct for
the artist browse list, because earlier rows also change it.

Each method examines condition 1 first, because condition 2 of the search list copies and sorts the rows. With no open
list, the result is `false`.

### Letter headings

`ArtistBrowseView` gets two new last fields:

- `groups: Vec<ArtistBrowseGroup>`, in the sequence of the rows. A group has `id: String`, `letter: String`,
  `first_row: u32` (the index in `rows`) and `rows: u32` (the number of rows).
- `shows_letter_rail: bool`.

`OpenBrowse` keeps the groups. It adds each new row to the group at its side when the letter is the same. Else it makes a
new group. The first group of a letter has the letter as its ID. Each subsequent group of that letter has the letter,
`-` and the number of the group, for example `A-2`. The number is in the sequence in which the list made the groups.

A group keeps its ID while the list gets more rows at the two edges. The IDs start again when the list opens at a new
position (`Filter`, `Sort` or a `Jump` that reads the list again). The rows of `Newest` have no heading and no group.

`shows_letter_rail` is `true` with `AToZ` when the list has a row, or when the open list has a jump.

In the binding, the two fields have the UniFFI defaults `[]` and `false`. Thus the source code of the apps that makes an
`ArtistBrowseView` continues to compile.

### Letter rail

`api/src/letter_rail.rs` has pure functions. The letters are `#` and then `A` to `Z`.

- `rail_letters(positions: u32) -> Vec<char>`: the letters to show. The number of letters is `positions`, with a minimum
  of 2 and a maximum of 27. Letter `i` of `n` is the letter with the index `i * 26 / (n - 1)`, rounded to the nearest
  integer, and a half goes up. Use integer arithmetic.
- `rail_letter_at(fraction: f64) -> char`: the letter at a fraction of the height from the top. Each of the 27 letters
  has the same part of the height. A value below 0 and NaN give `#`, and a value of 1 or more gives `Z`.
- `rail_marked_letter(letter: &str, positions: u32) -> Option<char>`: the shown letter to mark for `letter`. A hidden
  letter gives the shown letter before it. A text that is not one of the 27 letters gives `None`.
- `rail_letter_step(letter: &str, offset: i32) -> char`: the letter at `offset` from `letter`, with a stop at each end. A
  text that is not one of the 27 letters starts at `#`. The function must not overflow for `i32::MIN` and `i32::MAX`.

The binding exports the four functions with `String` in place of `char`.

### Cases

- Each step of the case files of the four lists can have the key `needs`. It is a list of checks after the event. A check
  has `edge` (`end` or `start`), `row` (an ID or `null`) and `expected`. A check of the search list has also `scope` and
  `rows`. The Rust test and the two runners examine each check. A runner must fail on a wrong `expected`.
- Each view in `artist-browse-cases.json` gets `groups` and `shows_letter_rail`. Keep the line format of the file.
- `letter-rail-cases.json` has one list for each function. The two runners get the file as a new argument.

## Differences between the two copies

| Subject | iPhone | Android | Choice |
| --- | --- | --- | --- |
| New row | Compares all rows | Compares the number of rows | The edge row, and the number in the search list. |
| Lists that continue | Search list and recent feeds | All four lists | All four lists (ADR 0050 item 18). |
| Repeated page | Asks again with no end | Asks again with no end | `false`. No ADR states it. |
| Hidden letter | Marks the shown letter before it | Marks no letter | The iPhone rule, from ADR 0050 items 26 and 27. |
| Rail after a failed jump with no row | Shows | Does not show | Shows, so that the person can select a different letter. No ADR states it. |
| Group ID | The letter, which can repeat | The ID of the first row, which can change | The ID in this task. |
| Rows with no heading | One section with the ID `""` | No heading | No group. |
| Step | An offset with limits | An absolute position | The offset. `rail_letters(27)` gives the letter at a position. |

## Operator choices

The orchestrator session can change these choices of the main session:

- The four lists give `false` for a page that the node repeats. `LoadMore` from a new row appearance can read it.
- The rail shows after a failed jump with no row.
- The state of the selected letter stays in each app. The two copies keep the selected letter for a different time,
  and the request does not name it. ADR 0050 item 26 supports the iPhone rule: after a jump to a letter with no
  artist, the rail marks the letter of the first visible row.

## Acceptance Criteria

Mechanical, in the case file of the list unless the line names a different file:

1. `needs_more` gives `true` for a search scope with no visible row, and for a scope whose page gave no new row.
2. `needs_more` gives `false` during a load, after a failure, after the last page and after a new row. It also gives
   `false` while its request waits for a 429 pause.
3. In the search list, a new row above the last row gives `false`, and a changed sort with a different last row gives
   `false`.
4. A page that the node repeats gives `false` in the search list, the recent feeds list and the newest tracks list.
5. `needs_earlier` gives `true` after a jump when the first row is the same, and `false` when earlier rows came. New rows
   at the end do not change its result.
6. The groups agree with the rows in each view. A letter that occurs again gives a group with a different ID.
7. A group keeps its ID when earlier rows extend it, and when an earlier group with the same letter comes in.
8. `Newest` gives no group and no rail. The rail shows with rows, and during and after a jump that has no row.
9. The four rail functions agree with `api/cases/letter-rail-cases.json`: 2, 3, 14, 26 and 27 positions, 0 and 100
   positions, each limit of the fraction, a hidden letter and a step past each end.
10. The gate of `project-baseline` passes in the workspace. `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh` pass.

Visual: none in this repository. The app sessions do the visual checks of Rainbrook ADR 0050.

## Result

The main session ran these checks on the final tree, and each check passed:

- `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt -- --check`.
- `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`.

The change only adds to the API. The two new fields of `ArtistBrowseView` have default values in the bindings. The
main session did not build the two apps with the new binding.

`gpt-6.1-sol` wrote the code, and `gpt-6-astra` did the independent review. The review found one difference between
the text and the code. `needs_more` and `needs_earlier` can give `true` in the 429 pause of a different scope or edge.

Operator choice: the code stays, and the text now says this. The two app copies also examine only the state of their
edge. The crate keeps the request and sends it one time after the pause. A case in
`api/cases/search-list-cases.json` proves this sequence for `needs_more`. `needs_earlier` uses the same condition and
has no case for this sequence.

# Task 021: The Artist Browse List

Owner: musicindex ADR 0138 R-ARTIST-3. These records also give rules for the list:

- musicindex ADR 0050 R-SITE-9 item 5, for the sort Newest.
- musicindex ADR 0122 R-CLIENT-2, for the text and the letter that the crate owns.
- musicindex ADR 0125 R-API-1 and R-VIEW-3, for the requests and the view.
- Rainbrook ADR 0050 items 12, 15, 18, 19, 22, 23 and 24, for the jump, the second line and the page with no row.

The request is from the orchestrator session on 2026-12-10. The plan is
`research_notes/client-apps/browse-tabs-plan.md` in `musicindex-research` at `324a5a2`.

## Goal

A client app shows all the artists of the node in one list. The person scrolls to the last artist, or goes to a
letter and scrolls in both directions.

## Files

- New: `api/src/artist_browse.rs`, `api/cases/artist-browse-cases.json`, `api/tests/artist_browse_cases.rs`, this file.
- Change in `api/`: `src/artist_names.rs`, `src/lib.rs`, `src/node_options.rs`, `src/request.rs`, `src/search_list.rs`,
  `cases/node-options-cases.json`, `tests/node_options_cases.rs`, `tests/search_list_cases.rs`.
- Change in the other crates: `search/src/name_order.rs`, `publisher/src/row_text.rs`, `ffi/src/api.rs` and the
  Swift and Kotlin API runners.
- Change: `AGENTS.md`.
- Do not change a file in a different repository.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Request state | extend | api/src/request.rs | `ended` tells that the node gave its last page. |
| Artist group | reuse | publisher/src/kind.rs | `artist_group` gives the kind of each row. |
| Row text | extend | publisher/src/row_text.rs | It gets the type word, the dot and the second line of an artist row. |
| Name sequence | extend | search/src/name_order.rs | `heading_letter` gives the heading letter of an order key. |
| Saved filter | reuse | api/src/list_filter.rs | `optional_params` gives the parameters of the route `artist-names`. |
| Row ID | reuse | api/src/artist_names.rs | The field panel and the browse list use one ID form. |
| Row target | extend | api/src/search_list.rs | `RowTarget::ArtistName` opens the page of a name with no feed. |
| Node options | extend | api/src/node_options.rs | `artist_newest` tells that the node gives the sort Newest. |
| Artist browse list | new | api/src/artist_browse.rs | Searched `artist_names.rs`, `recent_feeds.rs` and `search_list.rs` in api/src. None reads two directions, and the panel keeps its eight rows. |

## Design

`ArtistBrowseList::new(base_url, artist_newest)` makes a list that is not open. Each request is
`GET /v1/artist-names` with `limit=200` and `include=link_facts`. The sort Newest adds `sort=date`.

The rows are always one part of the full list with no gap. `Jump` has two results:

- The rows hold the position of the letter. The list keeps its rows and sends no request.
- The rows do not hold it. The list opens again with `from` and the letter, and the old rows go away.

The rows before the letter come from `reverse=true` with `from` and the letter before it. The node gives each row of
that letter and the letters before it. Thus the two parts have no gap and no repeated row.

`jump` in the view has a number and a row ID. It is `None` until the row is known. Each `Jump` event gives a new
number, so an app scrolls one time for each number.

## Operator choices

The orchestrator session can change these choices of the main session:

- The automatic read after a page with no visible row has no limit of 10 pages. Rainbrook ADR 0050 item 18 says that
  the list continues until the node has no more rows. The plan named `PAGE_LIMIT` here. The read stops at a page that
  gives no new row ID. Thus a node that repeats a page cannot keep the list in a loop.
- A jump to `#` opens the list at its start. It has no earlier rows.
- `Filter`, `Sort` and a jump that sends a request remove the old rows at once.
- The sort stays after `Closed`.
- A playlist link gives no artist group, so the list does not use the capability `playlist_links`.

## Acceptance Criteria

Mechanical, in `api/cases/artist-browse-cases.json` unless the line names a different file:

1. The list reads 12 pages to the last row.
2. The three kinds come between each other by name and by date. Each kind has its dot and its type word (ADR 0138
   checks 1 and 2).
3. A jump to K with loads in both directions gives the rows of the full list one time.
4. A jump to a letter with no artist goes to the next artist. With no next artist, it goes to the last row.
5. A late answer for an earlier letter changes nothing.
6. The target of a name with no feed has the artist key and the name.
7. A page with no visible row continues with no event, in both directions and past 10 pages.
8. The second line has "1 release" for one release, and only the type word for no count.
9. Newest has no heading letter. Without the capabilities, `sorts` has only A to Z. The cases for the capabilities are
   in `api/cases/node-options-cases.json`.
10. The saved filter is in each request.
11. Status 429 gives a pause, and then the list sends each request again.
12. The gate of `project-baseline` passes in `search/`, `publisher/`, `api/` and `ffi/`. `ffi/tests/swift/run.sh` and
    `ffi/tests/kotlin/run.sh` pass.

Visual: none in this repository. The app sessions do the visual checks of ADR 0138 and Rainbrook ADR 0050.

## Result

The main session made the change and ran the gate. All checks passed. Each binding runner passed 17 artist browse
cases with 181 steps. The Astra review found no runtime defect. It found that no case read more than 10 pages of
earlier rows, and the case of criterion 7 now reads 13. No test used a live node.

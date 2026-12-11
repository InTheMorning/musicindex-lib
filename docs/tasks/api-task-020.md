# Task 020: The Search Scopes Read Past Ten Pages

Owner: musicindex ADR 0125 R-API-1, which owns the paging. The request is from the orchestrator session on 2026-12-10.
It follows the result for the search scopes in [api task 019](api-task-019.md).

## Goal

A person who scrolls a search scope gets each page of the node. A read that the crate continues automatically keeps
`PAGE_LIMIT`.

## Files

- Change: `api/src/search_list.rs`, `api/src/paging.rs`, `api/cases/search-list-cases.json`,
  `AGENTS.md`, this file, and the old rule in the files of api tasks 001 and 019.
- Do not change a file in a different repository.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Request state | reuse | api/src/request.rs | `with_page_limit(None)` removes the limit of one request. |
| Search list | extend | api/src/search_list.rs | Its requests have no page limit. |
| Search list case file | extend | api/cases/search-list-cases.json | The limit case becomes a case that reads 12 pages. |

## Design

`SearchList` makes each `EntityList`. There are three: the feed, the track and the publisher request. Only
`SearchListEvent::LoadMore` from the app gets their next page, and the crate has no code that sends this event.
Thus `EntityList::new` sets no page limit, and no `EntityList` keeps the limit.

These reads of `PagedRequest` continue automatically and keep `PAGE_LIMIT`:

- The three sections of the live tab (`api/src/live_tab.rs`).
- The feed page (`api/src/feed_page.rs`).
- The followed feeds (`api/src/library/followed.rs`).
- The publisher facts, the public curators and the public playlists (`api/src/library/remote.rs`).

## Acceptance Criteria

Mechanical:

1. The search list case "LoadMore reads past ten pages of one scope to the last page" reads 12 pages of Releases. The
   rows of pages 11 and 12 are in the view. After page 12, `LoadMore` gives no effect.
2. The live tab, feed page and Library cases for the limit pass with no change.
3. The gate of `project-baseline` passes in `api/` and `ffi/`. `ffi/tests/swift/run.sh` and
   `ffi/tests/kotlin/run.sh` pass.

Visual: none in this repository.

## Result

The main session made the change and ran the gate. All checks passed. Each binding runner passed 20 search list cases
with 130 steps. With the limit, the case of criterion 1 failed at page 10. The Astra review found no defect. No test
used a live node.

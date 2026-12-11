# Task 019: The Recent Feeds List Reads Past Ten Pages

Owner: musicindex ADR 0125 R-API-1, which owns the paging. The request is from the orchestrator session on 2026-12-10.
The plan is `research_notes/client-apps/browse-tabs-plan.md` in `../musicindex-research`, commit `37771e4`,
"Handoff: lib", item 5. The operator approved the design on 2026-12-10.

## Goal

A person who scrolls the recent releases gets each page of the node. The limit `PAGE_LIMIT` stays for a read that the
crate continues with no action by the person.

## Files

- Change: `api/src/request.rs`, `api/src/recent_feeds.rs`, `api/src/paging.rs`, `api/src/library/remote.rs`,
  `api/cases/recent-feeds-cases.json`, `api/cases/library-public-cases.json`, `AGENTS.md`, this file, and the old rule
  in [api task 003](api-task-003.md).
- Do not change a file in a different repository.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Request state | extend | api/src/request.rs | `PagedRequest` gets a page limit that can be absent. |
| Recent feeds list | extend | api/src/recent_feeds.rs | The public list has no limit. The Library list keeps the limit. |
| Library public read | extend | api/src/library/remote.rs | It continues `RecentFeedsList` automatically, so it selects the limit. |
| Recent feeds case file | extend | api/cases/recent-feeds-cases.json | The limit case becomes a case that reads 12 pages. |
| Library public case file | extend | api/cases/library-public-cases.json | It gets a case for the limit of the automatic read. |

## Design

1. `RecentFeedsList::new` gives a list with no page limit. `can_load_more` is true while the node gives `has_more` and
   a cursor.
2. `Open` with a new query and `Filter` keep this rule.
3. The public playlist read of the Library sends `LoadMore` from the crate. It uses `RecentFeedsList::automatic`,
   which stops after `PAGE_LIMIT` pages.
4. The live tab, the feed page, the followed feeds and the publisher facts keep the limit.
5. The public types and the binding do not change.

## The Search Scopes

This task does not change the search scopes. They had the same stop, and [api task 020](api-task-020.md) removes it.

## Acceptance Criteria

Mechanical:

1. The recent feeds case "LoadMore reads past ten pages to the last page" reads 12 pages. The rows of pages 11 and 12
   are in the view. After page 12, `LoadMore` gives no effect.
2. The Library case "The public playlist read stops at ten pages" gives no request after page 10.
3. The gate of `project-baseline` passes in `api/` and `ffi/`. `ffi/tests/swift/run.sh` and
   `ffi/tests/kotlin/run.sh` pass.

Visual: none in this repository. The app sessions examine the list of releases past 200 rows.

## Result

The main session made the change and ran the gate. All checks passed. Each binding runner passed 21 recent feeds cases
with 118 steps and 89 Library cases. With the old limit, the case of criterion 1 failed. With no limit for the
automatic read, the case of criterion 2 failed. The Astra review found no defect. No test used a live node.

The text of ADR 0125 R-API-1 does not change. Item 1 gives the page limit to the crate. It states no number and no
list for the limit.

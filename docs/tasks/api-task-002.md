# Task 002: The Sort And The Scope "All" Of The Search List

Owner: musicindex ADR 0125 R-VIEW-1 and R-API-1. The sort and the scope "All" are list state.

The source is the orchestrator decision of 2026-12-08 on open item 1 of [api task 001](api-task-001.md). The rules
come from `Rainbrook/Core/BrowserSearch.swift`, `Rainbrook/Core/ListSort.swift` and `Rainbrook/SearchView.swift` at
Rainbrook `ad915ba`.

## Goal

The sort of the rows and the scope "All" move from Rainbrook into `musicindex-api`, with the same results. Rainbrook
can then remove each part of its search list logic in one change. The API of `33b6b6a` stays, and this task only
adds to it.

## Files

- Read: `BrowserSearch.swift`, `ListSort.swift` and `SearchView.swift` at Rainbrook `ad915ba`, and
  `search/src/name_order.rs`.
- Change: `api/src/search_list.rs`, `api/src/lib.rs`, `api/cases/search-list-cases.json`,
  `api/tests/search_list_cases.rs`, `ffi/src/api.rs`, `ffi/tests/swift/api/main.swift`,
  `ffi/tests/kotlin/api/ApiCases.kt`, `AGENTS.md`, `docs/tasks/api-task-001.md` and this file.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Search list step function | extend | api/src/search_list.rs | The event `Sort` and the view `all` go into the same list. |
| Name order key | reuse | search/src/name_order.rs | `order_key` is the name order of the suite (Stophammer ADR 0090). It sorts a number by its value. |
| FFI binding of the list | extend | ffi/src/api.rs | It adds `SearchListSort`, the event `Sort` and `SearchListAllView`. |
| Case runners | extend | api/tests/search_list_cases.rs | The Rust, Swift and Kotlin runners read the keys `all` and `sort` of a step. |

## Lib Choices

- The event `SearchListEvent::Sort { sort }` sets the sort. It gives no effect. The sort stays for each subsequent
  "Open" of the list, as `SearchView.swift` keeps `search.sort` for a new search.
- `SearchSort` has the values of `BrowserSearch.Sort`: `Relevance`, `AToZ`, `ZToA`, `Newest` and `Oldest`.
  `SearchSort::ALL` gives them in the sequence of the sort menu.
- The view of each scope gives its rows in the sort. `Relevance` keeps the sequence of the node.
- "A to Z" and "Z to A" compare the titles by `order_key` of `musicindex-search`. Swift used
  `localizedStandardCompare`, which changes with the locale. The crate cannot read a locale (ADR 0121 R-IO-1).
  `order_key` is the name order of the suite. It ignores case and accents, and it sorts a number by its value.
  Thus "track 2" comes before "track 10", as in Swift.
- "Newest" and "Oldest" compare the `pub_date`. A row with no date is last, as in `ListOrder.sorted`.
- Rows that are equal in the sort keep their sequence of the node, because the Rust sort is stable.
- The view has the new field `all` of the type `SearchAllView`. Its fields `releases` and `tracks` are the first 5
  rows (`ALL_ROW_LIMIT`) of the two scopes in the sort. The field `publishers` gives the first 5 publisher rows in the
  sort, also a row with no artist or label role, as `BrowserSearch.shown(.all)`. The field `note` is the note of the
  text, and a scope note does not apply to "All".
- The view has the new field `sort`, so the sort menu can show the selected sort.
- The field `publishers` of the view stays, with each publisher row in the sequence of the node.

## Acceptance Criteria

Mechanical:

1. The case file has a case for each sort on one scope, with two rows that are equal in the sort. It also has a case
   for the first 5 rows of each group of "All" in three sorts. Each step of the other cases gives its `all` view.
2. `cargo test -p musicindex-api` passes each case.
3. `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh` pass on the case file (ADR 0117 R-CORE-5 item 2).
4. The gate of musicindex-lib passes: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D
   warnings`, `cargo build --workspace` and `cargo test --workspace`.

Visual: none in this task.

## Open Items

1. Closed: the orchestrator accepted the sort by `order_key` on 2026-12-08. `order_key` and
   `localizedStandardCompare` can give a different sequence for punctuation and for some letters of other scripts.
   The sort stays because the two apps then give the same sequence, and the suite name order of Stophammer ADR 0090 is the
   durable rule.

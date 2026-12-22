# Task 004: The Library Match Of A Query

Owner: musicindex ADR 0117 R-CORE-1, and design B item P-9 in
`research_notes/ui-design/design-b/README.md` of `../musicindex-research` at a185f5b.
The orchestrator session sent this task on 2026-12-09. Rainbrook and Rainbrook for Android use the function.

## Goal

In the scope "All", Search shows the section "In your Library" first, then the Index rows (board Q2). Move the
match of the query to the local Library rows into the crate `musicindex-search` and the UniFFI binding.

- The input is a parsed query and a list of Library rows. Each row has a title, an artist name, a release title
  (empty for a release) and an id from the app.
- A row matches when each included term is in the title, the artist or the release title.
- An excluded term removes each row that has it in one of those fields.
- The compare ignores case and diacritics. "Beyonce" matches "Beyoncé".
- The output is the ids of the matching rows, in the input sequence. The app sorts and groups them.

## Operator Choices

The orchestrator asked this session to select the field filters. The orchestrator gets each choice below.

- Operator choice (text fields): `title:`, `artist:` and `release:` read only their field. `release:` reads the title
  of a row with no release title, because that row is a release. With `-`, the field removes the row.
- Operator choice (other fields): the function does not apply `kind:`, `after:`, `before:`, `duration:`, `host:`,
  `role:`, `is:`, `playlist:` or `has:`. The row has no data for them. The app applies them with its own data, for
  example with `host_keeps_row` of `search/src/host.rs`.
- Operator choice (scope): `in:index` and the scope `Conflict` give no id, because the query then asks for no Library
  row. `in:library` does not change the match.
- Operator choice (no content): a query that `SearchQuery::has_runnable_content` refuses gives no id. An empty query
  and a query with only exclusions are examples. A query with only `kind:album` has runnable content, so the function gives each
  id and the app applies `kind:`.
- Operator choice (term): a word or a phrase with no alphanumeric character applies nothing, the same as in
  `QueryTerm::can_run`. A term matches a part of a word. A phrase matches as one text.
- Operator choice (fold): the fold is step 1 of `order_key` (Stophammer ADR 0090 §2). It lowercases the text, removes
  each combining mark after NFKD decomposition and changes `ø`, `æ`, `œ`, `ß`, `ł`, `đ`, `ð`, `þ` and `ı`. The
  function `fold_marks` of `search/src/name_order.rs` holds the step, and `order_key` calls it. The match then applies
  the punctuation rules of the node search in `fold_match_text` ([api task 083](api-task-083.md)).
- Operator choice (case file): the cases are in `search/cases/library-match-cases.json`, not in
  `query-text-cases.json`. The website has no Library, so the JavaScript module test does not read them.
- Operator choice (binding): `library_match` of the binding takes the query text, the same as each other search
  function, so the binding keeps no state. The Swift name is `libraryMatch(text:items:)`. The Kotlin name is
  `libraryMatch(text, items)`. The row type is `SearchLibraryItem`.

## Files

- Read: design B item P-9 and board `boards/Q2.png` in `../musicindex-research`, and `search/src/query.rs`.
- Change: `search/src/library_match.rs`, `search/src/lib.rs`, `search/src/name_order.rs`,
  `search/cases/library-match-cases.json`, `search/tests/library_match_cases.rs`, `ffi/src/search.rs`,
  `ffi/tests/swift/search/main.swift`, `ffi/tests/swift/run.sh`, `ffi/tests/kotlin/search/SearchCases.kt`,
  `ffi/tests/kotlin/run.sh`, `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Query parse and scope | reuse | search/src/query.rs | `SearchQuery::parse`, `terms`, `scope` and `has_runnable_content` give the terms and the scope. |
| Case and diacritic fold | extend | search/src/name_order.rs | Step 1 of `order_key` moves into `fold_marks`, and `fold_match_text` starts with it. |
| Library match | new | search/src/library_match.rs | Searched search/src/host.rs, search/src/query.rs, search/src/plan.rs, publisher/src and api/src. No function matches a query to Library rows. `host.rs` applies only `host:`. |
| Search binding | extend | ffi/src/search.rs | Adds `SearchLibraryItem` and `library_match`. |
| Swift runner | extend | ffi/tests/swift/search/main.swift | Runs the library match cases. |
| Kotlin runner | extend | ffi/tests/kotlin/search/SearchCases.kt | Runs the library match cases. |

## Acceptance Criteria

Mechanical, proved by `cargo test -p musicindex-search`, `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`:

1. The case file has a case for each rule of the goal and of the operator choices.
2. The case file has an empty query, a term in two fields of one row and two terms in two fields.
3. The case file has a case that ignores case and a case that ignores a diacritic.
4. The case file has an excluded term in each of the three fields.
5. The crate, the Swift binding and the Kotlin binding give the ids of each case.

Visual: none. The Library section of board Q2 is a check of each phone app.

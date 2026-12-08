# Task 001: The Search List Of The musicindex API Client

Owner: musicindex ADR 0125 R-VIEW-1 to R-VIEW-3 and R-API-1 to R-API-3. The ADR is in musicindex `36be61b`, and
the list sequence is in `40d54d9`.

Other owners: musicindex ADR 0121 R-IO-1 to R-IO-3, ADR 0117 R-CORE-1, R-CORE-3 and R-CORE-5, ADR 0122 R-CLIENT-2
to R-CLIENT-4, ADR 0049 and ADR 0087.

The source is
`research_notes/client-apps/api-search-list-brief.md` in musicindex-research at `5db9e48`.

## Goal

The search list of the API client moves to a musicindex-lib crate in the view model form. The crate holds the route,
the paging, the 429 pause, the join of equal requests and the list state. Each app sends the HTTP requests, runs the
timers and shows the view.

- The new crate `musicindex-api` in `api/` gives the step function `SearchList::update` and the view
  `SearchList::view`.
- The response types come from the stophammer OpenAPI document at `5dcde7e`. The generated Rust is
  `api/src/generated.rs`. The tool crate `musicindex-api-codegen` in `api-codegen/` writes it, and its test fails
  when the file is not current.
- `musicindex-ffi` exports the list. The Rust test and the Swift and Kotlin runners run the case file
  `api/cases/search-list-cases.json`.

## Files

- Read: ADR 0125, ADR 0121, the brief, `Rainbrook/Core/MusicIndexAPI.swift`, `Rainbrook/Core/BrowserSearch.swift`
  and `Rainbrook/Core/CachedLoads.swift` at Rainbrook `ad915ba`, `search/src/`, `publisher/src/row_text.rs`,
  `ffi/src/search.rs` and `ffi/src/publisher.rs`.
- Change: `Cargo.toml` (the workspace members), `Cargo.lock`, `api/` (new), `api-codegen/` (new), `ffi/Cargo.toml`,
  `ffi/src/lib.rs`, `ffi/src/api.rs` (new), `ffi/tests/swift/api/main.swift` (new),
  `ffi/tests/kotlin/api/ApiCases.kt` (new), `ffi/tests/swift/run.sh`, `ffi/tests/kotlin/run.sh`, `AGENTS.md` and
  this file.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Query text and search plan | reuse | search/src/plan.rs | `IndexSearchPlan::for_query_with` and `IndexSearchRequest::for_entity` give the request of each entity type (musicindex ADR 0049). |
| Search notes | reuse | search/src/note.rs | `search_note_with` and `scope_note` give the note of each scope, as `BrowserSearch.swift` uses them. |
| Filter parameters | reuse | search/src/request.rs | `index_filter_pairs` gives the parameters of a request. |
| Row text | reuse | publisher/src/row_text.rs | `search_row_type_word`, `track_credit_line` and `release_credit_line` (ADR 0122 R-CLIENT-2). |
| FFI binding | extend | ffi/src/lib.rs | One module for the new subject (ADR 0117 R-CORE-3). It uses the records `SearchPlanOptions`, `SearchNote`, `SearchRowEntity` and `RowDotColor` of `ffi/src/search.rs` and `ffi/src/publisher.rs`. |
| Mutex of a bound object | reuse | ffi/src/lib.rs | `lock` gives the value of a poisoned lock (ADR 0121 R-IO-3). |
| Swift case script | extend | ffi/tests/swift/run.sh | It compiles and runs the new runner. |
| Kotlin case script | extend | ffi/tests/kotlin/run.sh | It compiles and runs the new runner. |
| Search client logic | extend | ../xcode/rainbrook/Rainbrook/Core/MusicIndexAPI.swift | The source of the rules. The crate takes the route, the cursor, `has_more`, the page limit and the 429 rule. Rainbrook deletes its copy when it moves (R-API-2). |
| API types and list step function | new | api/src | Searched search/src, publisher/src, fetch/src, feed/src, relay-client/src, value/src, nwc/src and ffi/src on 2026-12-08. No crate holds a `/v1` path, a `/v1` response type, a 429 rule or a list state. |
| Type generator | new | api-codegen/src | Searched the workspace members and their `Cargo.toml` files on 2026-12-08. No crate generates code from a JSON Schema or an OpenAPI document. |
| URL encoder | new | api/src/url.rs | Searched search/src, fetch/src, feed/src and relay-client/src on 2026-12-08. `musicindex-fetch` gets its URLs from the app and encodes none, and no crate has a percent encoder of a query value. |

## Lib Choices (ADR 0125 What This Record Leaves Open)

- The crate is `musicindex-api` in `api/`. Reason: ADR 0125 names the subject "the API client". The other crates of
  the workspace have the name of their subject. The search list is the first list, and the other lists of R-VIEW-4
  item 2 go into the same crate.
- The generator tool is `typify` 0.10 (Oxide Computer, Apache-2.0), in the tool crate `musicindex-api-codegen`.
  Reasons: it is a Rust library, so the gate and CI need no Java, Node or Python tool. It reads JSON Schema, and the
  schemas of an OpenAPI 3.1 document are JSON Schema. It makes a required field a plain value and a field with the
  type `null` an `Option`. It does not make each field optional.
- The tool crate is not a dependency of `musicindex-api` or of `musicindex-ffi`, so an app build runs no generator (R-API-3 item 2).
- The tool reads each schema of `components.schemas` and the inline `200` schema of each operation that the crate
  uses. It gives the inline schema a name: `SearchPage` for `GET /v1/search`. It changes each
  `#/components/schemas/` reference to `#/definitions/`, and it removes `propertyNames`, because `typify` reads only
  a string key of a map.
- A field that the document does not mark as required is an `Option` or an empty list. The inline schema of
  `/v1/search` marks `data`, `pagination` and `meta` as required, so the generated type has no `Option` for them. A
  `200` body with no `pagination` does not parse, and the crate treats it as a body that is not valid.
- The copy of the document is `api/openapi/openapi.json`. The revision is the constant `STOPHAMMER_REVISION` of the
  tool crate and the first line of `api/src/generated.rs`.
- The check of R-API-3 is the test `api-codegen/tests/generated_is_current.rs`. `cargo test --workspace` runs it in
  the gate and in the CI job `search`. A second test changes a copy of the document and expects a different result.
- One `SearchList` holds one search screen: the requests for the feed, the track and the publisher, and the four
  scopes Releases, Tracks, Artists and Labels of `BrowserSearch.swift`. Artists and Labels use the rows of one
  publisher request, and the role of each row selects its scope. Reason: Rainbrook can then delete
  `BrowserSearch.swift` (R-API-2 item 2), and the two scopes join on one request.
- The time comes in the events `Response`, `Clock` and `AppResumed` as `now_ms`. The crate reads no clock
  (R-VIEW-1 item 4). The app gives the milliseconds of one monotonic clock.
- A network failure is the event `NetworkFailed` with the request ID. The brief lists no event for it, and a failed
  request gives no status.
- After a 429, the crate sends no request until the time of `Retry-After`. It then sends again each request that
  waits. The Swift client gave an error and sent no request again.
- After "app paused", the crate keeps each request that the app gives in a queue. After "app resumed", it sends the
  queue. A response of a request that was open before the pause is used.
- "Load more" of a scope that failed sends the failed page again. "Open" with the text of the open search sends
  again only the requests that failed.
- A new "Open" with a different text forgets each open request. Their late responses are ignored (ADR 0121 R-IO-2
  item 3).
- The ID of a row is `entity_type:feed_guid:entity_id`, as in `BrowserSearch.swift`. The crate adds no row with an
  ID that is already in the scope. Thus each ID is unique, and it stays the same after a new page.
- The path of each request replaces the path, the query and the fragment of the base URL. The Swift client does
  the same with `URLComponents`.
- An "Open" in a 429 pause gives the wake time again, because the app can stop its timer when the screen closes.
- The page limit is 10 pages for each request, as `MusicIndexClient.all` (line 534). The view gives `has_more` (the
  node has more rows) and `can_load_more` (the crate sends a request for "load more").
- The sort of the rows and the scope "All" are in [api task 002](api-task-002.md).

## Error Texts

These texts need glossary rows before an app ships them (musicindex ADR 0087). The orchestrator sends them to
`website`.

1. "musicindex is not available": a network failure, a status that is not 200, 400 or 429, or a body that is not
   valid. Rainbrook shows this text today (`BrowserPages.swift` line 161 and `SearchView.swift` line 77).
2. "musicindex cannot run this search": a status 400.

## Acceptance Criteria

Mechanical:

1. The case file gives a list of events and expects the effects and the view after each event. It has each case of
   the brief:
   - one page and a load of more pages
   - a 429 with a valid `Retry-After`, and a 429 with a missing value (30 seconds)
   - a response after closed, and a pause and a resume
   - two equal opens, a body that is not valid and a network failure.

   It also has the page limit and a case that expects the same row IDs after a new page (ADR 0125 §How This
   Decision Is Checked).
2. `cargo test -p musicindex-api` passes each case.
3. `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh` pass on the case file (ADR 0117 R-CORE-5 item 2).
4. `api-codegen/tests/generated_is_current.rs` fails when `api/openapi/openapi.json` changes and
   `api/src/generated.rs` does not.
5. `cargo tree -p musicindex-api -e normal` shows no `reqwest`, no `hyper` and no other HTTP client.
6. The gate of musicindex-lib passes: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D
   warnings`, `cargo build --workspace` and `cargo test --workspace`.

Visual: none in this task.

## Review

The independent review used `gpt-6-astra` with the effort `high` on 2026-12-08. It found two defects, and the main
session confirmed and corrected them:

1. Important: a base URL with a path or a query gave a URL that was not correct. `api/src/url.rs` now keeps only the
   scheme and the authority of the base URL. A unit test covers five base URLs.
2. Nit: the Kotlin runner changed each number to a `Double`, so it could not find a difference in a large integer.
   It now uses `BigDecimal`.

The main session found one more defect: an "Open" in a 429 pause gave no `WakeAt` effect. The case "an open in a 429
pause gives the wake time again" covers it.

## Open Items

1. Closed: the orchestrator moved the sort and the scope "All" into the crate on 2026-12-08
   ([api task 002](api-task-002.md)).
2. Closed: stophammer `5dcde7e` marks `data`, `pagination` and `meta` as required in the `200` schema of each query
   envelope. The generated type has no `Option` for them.

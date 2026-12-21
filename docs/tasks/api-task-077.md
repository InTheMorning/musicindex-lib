# API Task 077: The Binding Runners Check The Sequence Of The Search Scopes

Owner: musicindex ADR 0158 R-AGREED-3 item 7. The orchestrator session sent the task on 2026-12-21.

Status: done.

## Defect

R-AGREED-3 item 7 gives the sequence of the search scopes in Rainbrook and Rainbrook for Android: "All",
"Releases", "Tracks", "Artists", "Backstage", "Podcasts". The two apps show the scopes in the sequence of
`SearchListView.scopes`, after the scope "All" (the field `SearchListView.all`).

The Swift runner `ffi/tests/swift/api/main.swift` and the Kotlin runner `ffi/tests/kotlin/api/ApiCases.kt` check
the titles of their own local list `scopes`. They do not check the sequence that the binding gives. `actualView`
finds each scope with `first(where:)`, so a binding that gives the scopes in a different sequence passes.

## Decisions

1. In each runner, `actualView` (Kotlin: the function that does the same task) checks the sequence of `view.scopes`:
   `["All"] + view.scopes.map(searchScopeTitle)` is equal to the list of item 7. When the view has no Podcasts scope,
   the list is item 7 without "Podcasts". The binding has no title function for "All". The runner gives the word
   "All" as a literal.
2. The failure message names the owner and the fix, for example: "musicindex ADR 0158 R-AGREED-3 item 7: the search
   scopes must be All, Releases, Tracks, Artists, Backstage, Podcasts. Change SearchScope::ALL in
   api/src/search_list.rs."
3. Keep the present check of the local list titles, or replace it with the new check. Do not keep two checks that
   prove the same thing.
4. Do not change a file in `api/src` or `ffi/src`. Do not change a case file.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Swift API runner | extend | ffi/tests/swift/api/main.swift | `actualView` gets the sequence check. |
| Kotlin API runner | extend | ffi/tests/kotlin/api/ApiCases.kt | The same check as the Swift runner. |
| Scope title function | reuse | ffi/src/api.rs | `search_scope_title` gives the title of each scope. |

## Acceptance Criteria

Mechanical:

1. `ffi/tests/swift/run.sh` exits 0.
2. `ffi/tests/kotlin/run.sh` exits 0.
3. With a temporary change of `SearchScope::ALL` in `api/src/search_list.rs` (Artists before Tracks), each of the two
   runners fails with the message of decision 2. Remove the temporary change after the check.

## Brief

A delegate does not commit. Leave the change in the working tree and report it. The main agent reads the diff, runs
the checks and commits. Write each comment and the report in Simplified Technical English. The skill is at
`/home/citizen/.agents/skills/asd-ste100/SKILL.md`. Put no file of more than 100 MB in `/tmp`. Use `target/` for
build output. Delete your temporary files at the end of the task.

## Report

Give the changed files and the exit status of each check.

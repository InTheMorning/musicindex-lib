# API Task 079: A Curator Row Of The Backstage Browse List Opens The Curator Page

Owner: Rainbrook ADR 0050 item 19 (`../xcode/rainbrook/docs/adr/`). The orchestrator session sent the task on
2026-12-21, from the reviews of HitIt `ff78a44` and Rainbrook `e3eb5a2`.

Status: done.

## Defect

Rainbrook ADR 0050 item 19 says: "A tap on a row does the same as a tap on that kind of row in the search results."

`list_row` in `api/src/search_list.rs` gives `RowTarget::Curator` for a publisher row whose type word has the dot
`RowDot::Role(KnownRole::Curator)`. `browse_row` in `api/src/artist_browse.rs` gives `RowTarget::ArtistPublisher` for
each publisher row. Thus the same curator feed opens the Playlists page from the search and the Releases page from
the Backstage browse list.

## Decisions

1. In `browse_row`, a publisher row whose type word has the dot `RowDot::Role(KnownRole::Curator)` gets
   `RowTarget::Curator { feed_guid, name }`. Each other publisher row keeps `RowTarget::ArtistPublisher`. A name row
   keeps `RowTarget::ArtistName`.
2. Use the same condition as `list_row`. If the two places can share one small function without a change of a public
   type, share it. Do not copy a longer rule.
3. Add a case to `api/cases/artist-browse-cases.json` with `owner` "Rainbrook ADR 0050 item 19": a Backstage list
   with a curator feed that has an agreed role and a confirmed playlist link, so that its row has the curator dot.
   The expected target is the curator target. Add a second row in the same case that keeps the publisher target.
4. Correct each existing case whose expected target changes. Name each such case in the report.
5. The Swift runner `ffi/tests/swift/api/main.swift` and the Kotlin runner `ffi/tests/kotlin/api/ApiCases.kt` must
   read the curator target of a browse row. Change a runner only if it cannot.
6. Do not change `ffi/src`, `publisher/src` or a public type. If the fix needs such a change, stop and report it.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Browse row | extend | api/src/artist_browse.rs | `browse_row` gives the curator target. |
| Search row target rule | reuse | api/src/search_list.rs | `list_row` has the condition. |
| Type word and dot | reuse | publisher/src/row_text.rs | `search_row_type_word` gives the curator dot. |

## Acceptance Criteria

Mechanical:

1. `cargo fmt --all -- --check` exits 0.
2. `cargo clippy --workspace --all-targets -- -D warnings` exits 0.
3. `cargo test --workspace` exits 0, with the case of decision 3.
4. `ffi/tests/swift/run.sh` exits 0. Then `ffi/tests/kotlin/run.sh` exits 0. Do not run the two at the same time.

## Brief

A delegate does not commit. Leave the change in the working tree and report it. The main agent reads the diff, runs
the checks and commits. Write each comment and the report in Simplified Technical English. The skill is at
`/home/citizen/.agents/skills/asd-ste100/SKILL.md`. Put no file of more than 100 MB in `/tmp`. Use `target/` for
build output. Delete your temporary files at the end of the task.

## Report

Give the changed files, the exit status of each check and each existing case that changed.

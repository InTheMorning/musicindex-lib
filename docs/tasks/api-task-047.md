# Task 047: The Search List Has The Scope Podcasts

Owner: musicindex ADR 0149 (musicindex `df1da12`). This task is the musicindex-lib part of that record.
It is R-PODSEARCH-3, with R-PODSEARCH-1 items 1 to 6 and R-PODSEARCH-2 items 1 and 2 in the view.

Source: a message from the orchestrator session on 2026-12-18.

Status: done on 2026-12-18.

## Goal

The search list of both phone apps has a fifth scope, Podcasts, after the four music scopes. Its rows come from
`GET /podcast/v1/search`, and the section "Podcasts" of "All" shows them. A node with no group podcast shows the
four music scopes as before.

## Files

- Read: the ADR above, musicindex ADR 0118 R-QUERY-9, musicindex ADR 0140 R-LIVETAB-1 item 3 and
  `api/src/search_list.rs`.
- Change: `search/src/plan.rs`, `search/src/note.rs`, `search/src/saved_filter.rs`, `api/src/search_list.rs`,
  `api/src/node_options.rs`, `api/tests/search_list_cases.rs`, `api/tests/list_filter_cases.rs`,
  `api/tests/feed_page_cases.rs`, `api/cases/search-list-cases.json`, `ffi/src/api.rs`,
  `ffi/tests/swift/api/main.swift`, `ffi/tests/kotlin/api/ApiCases.kt` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Search plan | extend | search/src/plan.rs | `IndexEntity::Podcast` gives the request of the podcast path. |
| Scope note | extend | search/src/note.rs | The note of a field that the podcast path cannot search. |
| Saved filter fields | extend | search/src/saved_filter.rs | The fields of the podcast request. |
| Search list | extend | api/src/search_list.rs | The fifth scope, its request, its rows and the 404 rule. |
| Medium group path | reuse | api/src/station.rs | `MediumGroup::Podcast.path()` gives `/podcast/v1`. |
| Row text | reuse | publisher/src/row_text.rs | `release_type_word` and `item_type_word` give "Show" and "Episode". |
| Search list cases | extend | api/cases/search-list-cases.json | The cases of ADR 0149 are added. |
| Search list binding | extend | ffi/src/api.rs | The binding exports the scope, the targets and the section. |

## Design

1. `SearchScope::Podcasts` is the fifth scope, after Labels (R-PODSEARCH-1 item 1). The section "Podcasts" of
   "All" comes after the music sections, with the same row limit and the same link to the full scope.
2. The scope sends one request `GET /podcast/v1/search` with no `type`. The node then gives feed rows and track rows
   with one cursor. The query text and the parameters are the same as for the music scopes.
3. A feed row has the type word "Show" and the target `RowTarget::Show`. A track row has the type word "Episode"
   and the target `RowTarget::Episode`. The app opens each target in the group podcast (R-PODSEARCH-1 item 6).
4. The count of the scope comes from its rows and `has_more`, as for each other scope (musicindex ADR 0118
   R-QUERY-9).
5. A 404 answer on the podcast request removes the scope and the section, and the list sends no podcast request
   again (R-PODSEARCH-2 item 1). `SearchAllView.podcasts` is then `None`. Each other failure gives the list error
   in the scope Podcasts only (R-PODSEARCH-2 item 2).
6. The podcast path cannot search the fields `kind:`, `duration:` and `role:`. On 2026-12-18 the live node gave
   status 400 for `min_duration`, `max_duration` and `role` with no `type`. A text with one of these fields gives
   the note of a scope with no request, for example "kind:album does not apply to podcasts". The case
   "podcast scope notes" names the fields. The path drops `-role:` with no note, as a feed request and a track
   request do.
7. The saved filter fields of the podcast request are the fields that the capabilities answer lists for both
   `feed` and `track`.
8. `SearchListOptions.podcasts` turns the scope on. Its default is `true`, and `node_options` sets it. In the case
   file, a case with no option `podcasts` has the four music scopes, so the earlier cases do not change.

Operator choice: the orchestrator session asked for one request for the scope and for the 404 rule of ADR 0140
R-LIVETAB-1 item 3 on 2026-12-18. Items 2, 6 and 7 are choices of this task.

## Open

1. `IndexEntity::Podcast` is a new variant of a public enum of `musicindex-search`. HitIt and Studio need an arm for
   it in each exhaustive match when they update their pin.

## Acceptance criteria

Mechanical:

1. `api/cases/search-list-cases.json` has a case with a podcast answer, a case with a 404 answer, a case with a
   failure, and a case with the field notes. Each case gives the owner "musicindex ADR 0149".
2. The case with a podcast answer checks the path `/podcast/v1/search` and the rows "Show" and "Episode".
3. The Rust, Swift and Kotlin runners pass on the case file.
4. The gate passes: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and
   `cargo test --workspace`.
5. `scripts/check-rust-version.sh` passes.

Visual: the visual check of ADR 0149 on each phone. The app sessions own it.

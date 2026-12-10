# Task 017: A Release Add Needs A Complete Page

Owner: musicindex ADR 0125 R-API-1 and R-VIEW-1, and Rainbrook ADR 0044 items 15 and 45. The request is from the
orchestrator session on 2026-12-10. It is a defect correction, so it has no decision record.

`library_add_items` with `LibraryAddTarget::ReleaseFeed` refused only a Failed page. A Loading or Paused page, or a
page with a pending row, thus gave a release with only the tracks that were available at that time. The Library then
saved a partial release with no error.

## Goal

A release add gives a release only from a complete page. The view tells the app when this is possible.

## Files

- Change: `api/src/library/add.rs`, `api/src/library/mod.rs`, `api/src/feed_page.rs`, `ffi/src/api.rs`,
  `ffi/src/library.rs`, `api/cases/library-read-add-cases.json`, `api/cases/feed-page-cases.json`, the Rust, Swift
  and Kotlin runners of these two case files, `AGENTS.md` and this file.
- Do not change a file in a different repository.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Library add items | extend | api/src/library/add.rs | It gets one rule function for a complete release. |
| Feed page view | extend | api/src/feed_page.rs | The view gets one field from the same rule function. |
| Add case file | extend | api/cases/library-read-add-cases.json | It gets seven cases and two script keys. |
| Feed page case file | extend | api/cases/feed-page-cases.json | Each view gets the new field. |
| UniFFI binding | extend | ffi/src/api.rs | The view record gets the new field with a default value. |

## Design

- `can_add_release` is the rule. The state is `Idle`, the page has a release, and no row is pending. The row count is
  equal to `track_count`. One row or more has an absolute audio URL.
- A row that ended without a track is not pending. The add continues without it.
- The row count is in the rule because a page with one selected track is `Idle` with one row. A release add from that
  page also gave a partial release.
- `library_add_items` calculates the rule from the state and the rows. It does not read
  `FeedPageView.can_add_release`, because an app can make a `FeedPageView` itself.
- `FeedPageView.can_add_release` has the default `false` in the binding. Thus the constructor calls in the apps
  do not change.
- The `Track` target does not change. It refuses only a Failed page, and it needs a loaded row.
- The add case script has two new keys. `end_state` names the page state after the last response, and it permits open
  effects. `replace_state_with_idle` changes the state of the view to `Idle`. The model does not give an `Idle` page
  with a pending row, so a case needs this key.

Operator choice (open): the error stays `UnplayableRelease`, with the text "The page has no complete release with a
playable track". A new variant would break each exhaustive switch in the apps.

Operator choice (open): `track_count` is the number of entries that the page received. The feed read stops after
`PAGE_LIMIT` pages, or when the node gives `has_more` with no cursor. The release is then not complete, but the rule
accepts it. This behavior is from before this task. A refusal would prevent each add of such a long release.

## Acceptance Criteria

Mechanical:

1. Cases in `api/cases/library-read-add-cases.json` refuse a release add from each of these pages:
   - A Loading page.
   - A Paused page.
   - An `Idle` page with a pending row.
   - A page with one selected track.
2. A case gives a release from a page with one track that is not indexed. The release has only the other track.
3. Two cases give a track from a Loading page and from a Paused page. The Failed cases and the complete page cases
   stay.
4. Each view in `api/cases/feed-page-cases.json` has `can_add_release`, and the three runners compare it.
5. The gate of `project-baseline` passes in `api/` and `ffi/`. `ffi/tests/swift/run.sh` and
   `ffi/tests/kotlin/run.sh` pass.

Visual: none.

## Result

The main session made the change. With the old rule, the four cases of criterion 1 failed. The cases of criteria 2
and 3 passed with the old rule, so they protect behavior that stays.

The expected `can_add_release` values come from the state, the release and the rows of each expected view, not from
the model output. 20 of the 233 steps have the value `true`.

The main session ran the gate in `api/`, `api-codegen/` and `ffi/`, the workspace build and `cargo tree`, and all
passed. Each binding runner passed 53 feed page cases, 88 Library cases and 30 Library add cases.

The Astra review found one defect, the feed page limit. It is the second open choice in the Design section.
No test used a live node.

# API Task 064: The Recent Feed Row Gives Its Type Word

Owner: musicindex ADR 0122 R-CLIENT-2 and musicindex ADR 0080 R-WORD-1. musicindex ADR 0124 R-PRIVATE-4 item 3 gives
the word of a feed that is not music. musicindex ADR 0117 R-CORE-1 owns the rule that the app only draws.

Source: the request `docs/tasks/browse-type-word-task-001-lib-request.md` in Rainbrook (Rainbrook 36e9853), from
the orchestrator session on 2026-12-20. The tiles and the rows of the Search browse tabs **Releases** and
**Podcasts** show the type dot with no type word.

Status: done.

## Decisions

1. The count is `episode_count` of the recent feed item. The response has no other track count.
2. A row with the medium `musicL` or `publisher` is not a release row, so it gets no word in each group. The crate
   already gives these rows the credit line of a named artist.
3. Each other row of the group podcast gives the medium `podcast` to `release_type_word`, also when the item has no
   `raw_medium` or a stated kind. The podcast route gives only shows.
4. The Live tab section "New releases" uses `RecentFeedRow`, so its rows also have the field. Its case rows have
   `type_word` `null`, because their items have no medium, no kind and no count.

## Rules

- Rule G: `RecentFeedRow.type_word` comes from `release_type_word` of `musicindex-publisher`. The crate adds no
  second rule for the word.

## Files

- Read: `publisher/src/row_text.rs`.
- Change: `api/src/recent_feeds.rs`, `ffi/src/api.rs`, `api/tests/recent_feeds_cases.rs`,
  `api/cases/recent-feeds-cases.json`, `api/tests/live_tab_cases.rs`, `api/cases/live-tab-cases.json`,
  `ffi/tests/swift/api/main.swift`, `ffi/tests/kotlin/api/ApiCases.kt`,
  `AGENTS.md` and this file.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Release type word | reuse | publisher/src/row_text.rs | `release_type_word` gives the word with no change. |
| Recent feed row | extend | api/src/recent_feeds.rs | The row gets the field `type_word`. |
| Binding recent feed row | extend | ffi/src/api.rs | The record gets the field with the default `None`. |
| Recent feeds runners | extend | api/tests/recent_feeds_cases.rs | Each runner writes the key `type_word` of a row. |

## Case File

Each row of `api/cases/recent-feeds-cases.json` gets the key `type_word`. Two new cases follow the case "Podcasts
browse tab reads the shows of the node":

- "A release row gets the type word of release_type_word": the kind `album` gives "Album", no kind and no count give
  `null`, a count of 1 gives "Single", and a `musicL` row with the kind `album` gives `null`.
- "A podcast row gets the word of a show, also with a stated kind": a row with no medium and a row with the kind
  `album` each give "Show".

## Acceptance Criteria

Mechanical:

1. The Rust tests `recent_feeds_cases` and `live_tab_cases` and the Swift and Kotlin api runners pass each case
   of `recent-feeds-cases.json` and `live-tab-cases.json` (rule G).
2. `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass for the workspace.
   `api/Cargo.toml` gets no HTTP client dependency.

Visual: none in this repository. The visual check of the request stays open in Rainbrook.

## Changes For The Apps At The Pin

- Rainbrook and Rainbrook for Android: the binding record `RecentFeedRow` has the field `typeWord`. The app gives
  it to the label of the browse row. The Kotlin binding needs no code change other than a new build of the binding.

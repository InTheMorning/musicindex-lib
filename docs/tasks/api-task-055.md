# API Task 055: A Selection Add Uses The Page Row Of Each Track

Owner: Rainbrook ADR 0044 items 15 and 45 (the Library add of a selection). The crate side of the add is
[api task 012](api-task-012.md) and [api task 051](api-task-051.md).

Source: a message from the orchestrator session on 2026-12-19. The Android session found the defect, and the
orchestrator read `api/src/library/add.rs`.

Status: done.

## Defect

`library_add_tracks` reads the release page of each feed, but it made each `LibraryTrack` from the `FeedPageItem`
of the selection. If one selected item had no audio candidate, for example a playlist row with data that is not
current, the full add gave `UnresolvedTrack`. The page row of the same track can have the candidate. The earlier app path
used the page rows.

## Decisions

Operator choices, 2026-12-19, through the orchestrator session:

1. `library_add_tracks` uses the row of the read page with the same group, feed GUID and track GUID. It uses the
   given item only when the page has no such row.
2. The binding signature does not change.
3. The feed include list of a full feed read is one constant, `FEED_INCLUDE` in `api/src/url.rs`. The track value
   feed read and the followed feed read use it. The URLs do not change.

## Open Point

No record states the rule for the add of a selection where one track cannot play. Rainbrook ADR 0044 item 17 says
only that a gray track cannot be selected. musicindex ADR 0126 gives the icon states and no add rule. Thus the add
keeps the error `UnresolvedTrack` for an item with no page row and no candidate. The orchestrator records the open
point.

## Files

- Read: `api/src/library/add.rs`, `api/src/url.rs`, `api/src/library/followed.rs`, `api/src/boost/track_value.rs`,
  `api/tests/library_cases.rs`.
- Change: `api/src/library/add.rs`, `api/src/url.rs`, `api/src/library/followed.rs`,
  `api/src/boost/track_value.rs`, `api/cases/library-read-add-cases.json` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Library add of a selection | extend | api/src/library/add.rs | `library_add_tracks` finds the page row of the item before `LibraryTrack::from_page`. |
| Library track from a page | reuse | api/src/library/add.rs | `LibraryTrack::from_page` makes the track from the row or the item. |
| Feed include list | extend | api/src/url.rs | `FEED_INCLUDE` holds the list that was in two places. |
| Add cases | extend | api/cases/library-read-add-cases.json | Two queue cases use the page of the case "Track target uses release data". |

## Case File

`api/cases/library-read-add-cases.json` gets two queue cases:

- A selected item with no candidate and the title "Old title" gives the track of the page row, with its title
  and its candidates.
- A selected item with no candidate and no page row gives `unresolved_track`.

## Acceptance Criteria

Mechanical:

1. The Rust library test passes each add case, with the two new cases.
2. The Swift and Kotlin library runners pass the two new cases. The runners read the case file, and their code
   does not change.
3. The track value cases and the followed feed cases pass with no change.
4. `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass for `musicindex-api`
   and `musicindex-ffi`. `api/Cargo.toml` gets no HTTP client dependency.

Visual: none in this repository. The apps check the add of a playlist selection on a device.

## Changes For The Apps At The Pin

None. A selection add now takes the candidates of the page rows.

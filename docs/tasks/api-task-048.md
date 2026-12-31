# Task 048: The Crate Gives The Reverse Order Of A Page

Owner: musicindex ADR 0117 R-CORE-1 item 4. The rules are musicindex ADR 0054 R-LIST-13 item 7 and R-LIST-14 items 1
to 3, and Rainbrook ADR 0048 item 35.

Source: a message from the orchestrator session on 2026-12-18. The proposal came from the session of Rainbrook for
Android.

Status: done on 2026-12-18.

musicindex ADR 0122 R-CLIENT-6 item 3 and "The Phone Lists" own the current phone Reverse controls.
The current limit is two entries, also for personal playlists. A show page uses Newest and Oldest.
The design and checks below describe Task 048 as it was on 2026-12-18.

## Goal

Each phone app has a copy of the logic that reverses the track sequence of a page. Rainbrook has it in `TrackSection.swift`, and
Rainbrook for Android has it in `page/PageHeaderText.kt` (`TrackOrder`). The crate gives this logic, and the two
apps can remove their copies.

## Files

- Read: the rules above, `api/src/page_header.rs` and the two app files above.
- Change: `api/src/page_header.rs`, `api/src/lib.rs`, `api/src/feed_page.rs`, `api/tests/feed_page_cases.rs`,
  `api/cases/page-actions-cases.json`, `api/cases/feed-page-cases.json`, `ffi/src/api.rs`,
  `ffi/tests/swift/api/main.swift`, `ffi/tests/kotlin/api/ApiCases.kt` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Page actions | extend | api/src/page_header.rs | `page_actions` takes the track count. |
| Feed page header | extend | api/src/feed_page.rs | The header gives the count of its rows to `page_actions`. |
| Page action cases | extend | api/cases/page-actions-cases.json | The track count and the reverse cases are added. |
| Page binding | extend | ffi/src/api.rs | The binding exports the three new functions. |

## Design

1. `has_reverse(kind, track_count)` is true for a release and for a public playlist with 8 or more tracks
   (`REVERSE_FROM`). A personal playlist has no Reverse, because the listener edits its order.
2. `page_actions` takes the track count as its fourth argument. The menu has `ReverseOrder` only when
   `has_reverse` is true and the page can play. `FeedPage` gives the count of its rows.
3. `track_order(kind, track_count, reversed)` gives the index of each track in the shown order. The reversed order
   reverses all tracks, and each row keeps its number (R-LIST-13 item 7). A page with no Reverse keeps the usual
   order.
4. `reverse_item(kind, track_count, reversed)` gives the visible word "Reverse", the accessible name and the pressed
   state, or `None` (R-LIST-14 items 1 to 3). The name is "Reverse, now Track Order" for a release and
   "Reverse, now Playlist Order" for a public playlist, with ", Reversed" in the reversed order.
5. The binding names are `page_actions` with the argument `track_count`, `page_has_reverse`, `page_track_order`,
   `page_reverse_item` and the record `PageReverseItem`.

Operator choice: the orchestrator session accepted the proposal of item 2 on 2026-12-18.

## Open

1. The limit of 25 rows and the text "Show all N" of `TrackSection.swift` stay in Rainbrook. The request did not
   name them.

## Acceptance criteria

Mechanical:

1. `api/cases/page-actions-cases.json` has menu cases for a release and a public playlist with 7 and 8 tracks, and
   for a personal playlist with 8 tracks.
2. The section `reverse_cases` has the order and the item of a release, a public playlist, a personal playlist and
   an artist page, with 7, 8 and 9 tracks.
3. The Rust, Swift and Kotlin runners pass on the case file.
4. The gate passes: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and
   `cargo test --workspace`.
5. `scripts/check-rust-version.sh` passes.

Visual: none in this repository. The app sessions own the check of the Reverse toggle.

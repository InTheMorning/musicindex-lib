# Private Page Menu Task 001: The Menu Of A Private Release Has Stop Downloads And Remove From Library

The ⋯ menu of a private release page has no **Stop Downloads** and no **Remove from Library**.
The owner is musicindex ADR 0179 R-LIBRARY-7 items 6 and 8.

Orchestrator choice, 2026-12-31, open for the operator: ADR 0179 applies to the private page. This replaces the limit to
public pages in `release-page-menu-task-001.md`.

## Work

1. `api/src/page_header.rs`, function `page_actions`:
   - A release page gives `StopDownloads` and `RemoveFromLibrary`, public or private. The conditions and the positions
     do not change.
   - `AddToLibrary` stays absent on a private page, also when `can_add` is true.
   - `remove_blocked_failure` stays true on each private page. A private page with no release in the Library has no
     button, so its menu must keep the remove entry.
   - No other page kind gets one of these entries.
   - Add one line to the documentation of `page_actions`: a private release page never gives `AddToLibrary`.
2. `api/cases/page-actions-cases.json`: do not format the file again. Copy the form of the case
   `private-release-in-library-with-running-download`.
   - Change that case. The owner is `musicindex ADR 0179 R-LIBRARY-7`, and the source is `Private Page Menu Task 001`.
     Its menu is `play_next`, `add_to_queue`, `stop_downloads`, `remove_downloads`, `add_to_playlist`, `follow`,
     `auto_boost`, `select`, `share`, `remove_from_library`. Its `stop_downloads_word` is "Stop Download".
   - Add `private-release-in-library-with-no-download`: one track with the state `in_library`. The menu has `download`
     and `remove_from_library`, and no stop entry. The download word is "Download".
   - Add `private-release-not-in-library`: `in_library` false, `can_add` true, and one track with the state
     `not_in_library`. The menu has no Library entry.
   - Add `private-release-not-in-library-with-blocked-failure`: `in_library` false, `can_add` false, `can_play` false,
     and one track with the state `failed` and a play block. The menu keeps `remove_downloads`. Copy the form of the play
     block from an existing case. If the current code hides the entry for this input, stop and report it.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Page menu | extend | api/src/page_header.rs | `page_actions` gives the menu of each page. |
| Menu cases | extend | api/cases/page-actions-cases.json | The Rust, Swift and Kotlin runners read it. |

## Acceptance criteria (mechanical)

1. Each case passes in the Rust runner.
2. `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass in `api`.

## Constraints

Do not commit. Change only the two files of "Work".
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).

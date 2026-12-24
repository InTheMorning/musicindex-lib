# Media Source Task 002: The Kept Position Of The Main Recording

Owner: musicindex ADR 0165 R-SELECT-3 item 2 (musicindex `f2bdb4a`).

## Goal

A format that the listener selects after a version starts at the kept position of the main recording. The crate gives
the start position and the position to keep, so the two apps do not write this rule.

## Operator choices

This choice is from this session, and the operator can change it:

- The app holds the kept position between two selections, and the crate calculates it. The function has no state.
- When a selected version fails and the main recording then plays, it starts at the kept position (orchestrator choice,
  open for the operator). The app calls the same function with the group `Format`. The crate does not decide if the main
  recording plays or if a load error shows, because open point 4 of ADR 0165 is open.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| The start position | extend | `api/src/player/source_selection.rs` | `selection_start` owns the rule. |
| The start position binding | extend | `ffi/src/player.rs` | It has the binding of the function. |
| The start cases | extend | `api/cases/player/source-selection-cases.json` | Rust, Swift and Kotlin run them. |

## Work

1. In `api/src/player/source_selection.rs`, change the function to this signature:

   ```rust
   pub fn selection_start(
       item: SelectionItem,
       group: SourceGroup,
       position: f64,
       kept_position: Option<f64>,
   ) -> SelectionStart
   ```

   `SelectionStart` is a new public struct with `start: Option<f64>` and `kept_position: Option<f64>`.
   `position` is the play position of the source that plays. The input `kept_position` is the value of the last
   selection, and it is `None` when no version plays. `main` below is `kept_position.unwrap_or(position)`.
   - A track and a format: `start` is `Some(main)`, and `kept_position` is `None`.
   - A track and a version: `start` is `Some(0.0)`, and `kept_position` is `Some(main)`.
   - A live item or a typed station: the two values are `None`. A `start` of `None` is the live position.
   The comments of the struct fields and of the function say this.
2. Export `SelectionStart` from `api/src/player.rs`. Add the record and the new parameter to `ffi/src/player.rs`, with
   no default.
3. In `api/cases/player/source-selection-cases.json`, replace the list `starts`. Each entry has `name`, `item` and
   `steps`. Each step has `group`, `position`, `expected_start` and `expected_kept`. The test gives the
   `kept_position` of one step to the next step, and starts with none. Keep one step on one line. The cases are:
   - A selected format starts at the play position: format at 48.5, start 48.5, kept null.
   - A selected version starts at zero, and the position is kept: version at 48.5, start 0, kept 48.5.
   - A format after a version: version at 48.5, then format at 12, start 48.5, kept null.
   - A second version keeps the position of the main recording: version at 48.5, then version at 12 (start 0, kept
     48.5), then format at 7, start 48.5, kept null.
   - A format after that format uses the play position again: version at 48.5, format at 12, then format at 60, start
     60, kept null.
   - A live item gives no start position: version at 48.5, then format at 12, each with start null and kept null.
4. Change `api/tests/source_selection_cases.rs`, `ffi/tests/swift/player/main.swift` and
   `ffi/tests/kotlin/player/PlayerCases.kt` for the new list and the new function.

## Not in this task

- The files that are in the Git index now (explicit task 004). Do not change them and do not change the index.

## Acceptance criteria (mechanical)

1. Each case of Work item 3 passes in Rust, Swift and Kotlin.
2. The other cases of the file do not change.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and
`cargo test -p musicindex-api -p musicindex-ffi`. The main session runs the Swift and Kotlin checks. Write comments in
Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Put temporary files
of more than 100 MB in `target/`.

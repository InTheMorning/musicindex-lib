# Queue Row Task 001: A Tap On A Queue Row Plays It, And Two More Sections Get Row Actions

The owner is musicindex ADR 0170 (`8e3ba83`), R-QUEUEROW-1, R-QUEUEROW-2 and R-QUEUEROW-4 items 1 and 2. This task gives
its mechanical checks 1 to 5. Rainbrook ADR 0034 and ADR 0035 own the queue model.

Read `~/.agents/skills/asd-ste100/SKILL.md` before you write prose. Do not commit. Do not edit a different repository.
Change only the files that this task names. Do not change `docs/tasks/episode-songs-task-002.md` or `.claude/`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Queue model | extend | `api/src/player/queue.rs` | It holds the context, Up Next, the history and each queue event |
| Track row actions | extend | `api/src/download/track_actions.rs` | It gives the actions of a track row in a list |
| Player binding | extend | `ffi/src/player.rs` | It binds `QueueEvent` and `QueueOrigin` |
| Download binding | extend | `ffi/src/download.rs` | It binds `TrackRowPlace` |
| Queue cases | extend | `api/cases/player/queue-cases.json` | The Rust, Swift and Kotlin runners read them |
| Row action cases | extend | `api/cases/download/track-actions-cases.json` | The Rust, Swift and Kotlin runners read them |

## Work

1. `api/src/player/queue.rs`:
   - Add the enum `QueueSection` with `UpNext`, `Context` and `History` (JSON `up_next`, `context`, `history`).
   - Add the event `QueueEvent::PlayRow { section: QueueSection, index: u32 }` (JSON type `play_row`). The index is the
     index in the list of `QueueView` for that section. For `Context`, it is thus the index in the full context.
   - Add the origin `QueueOrigin::History` (JSON `history`). It identifies a current item that plays from the history.
2. The effect of `PlayRow`:
   - An index outside the list changes nothing and gives `QueueResult::None`.
   - `Context`: a row at `context_position`, while the current origin is `Context`, is the current row. A tap on it
     changes nothing and gives `None`. Each other row sets `context_position` to the index, with the origin `Context`.
     The rows that the tap passes do not go into the history. `up_next` does not change.
   - `UpNext`: only that row leaves `up_next`. The origin is `UpNext`. `context_position` does not change.
   - `History`: the row stays in the history. The origin is `History`. `context_position` and `up_next` do not change.
   - Take the row before `record_current`, because `record_current` moves the indices of the history.
   - The previous current item goes into the history. `resume_seconds` becomes 0. The result is `Play` with the item.
3. `previous`: an entry from an earlier context gets the origin `UpNext` at this time, so a second **Previous** puts it
   into `up_next`. Keep `UpNext` only when the entry has the origin `UpNext`. For each other entry of an earlier context,
   set the origin `History`. An entry of the present context keeps its rule. Write the reason in one comment that names
   musicindex ADR 0170 R-QUEUEROW-1 item 8.
4. `api/src/download/track_actions.rs`: add the places `Context` and `History` to `TrackRowPlace`. They give the same
   result as `List`, and `trailing_full` is thus `None`. The other places do not change.
5. Export `QueueSection` next to `QueueEvent` in `api/src/player.rs`. Bind each new value in `ffi/src/player.rs` and
   `ffi/src/download.rs`, in the form of the adjacent code.
6. Runners: read the new values in `ffi/tests/swift/player/main.swift`, `ffi/tests/swift/download/main.swift`,
   `ffi/tests/kotlin/player/PlayerCases.kt` and, if necessary, `ffi/tests/kotlin/download/DownloadCases.kt`.

## Tests

Add cases to the two case files. The `owner` of a new case is musicindex ADR 0170 and its rule. Keep the format of the
file. Do not reformat a present case.

Queue cases:

1. A tap in `context` on a later row and on an earlier row. `up_next` has two items, and the passed rows are not in the
   history.
2. A tap in `context` while an item from `up_next` is the current item. Include a tap on the row at `context_position`,
   which plays.
3. A tap on the second of three rows in `up_next`.
4. A tap in `history` on a row that is not the newest one. The row stays in the history.
5. A tap on the current context row gives `none` and changes nothing.
6. An index outside each of the three lists gives `none` and changes nothing.
7. **Next** and **Previous** after a tap in each section. After a tap in `history`, **Previous** does not put the item
   into `up_next`.
8. A tap in `history`, then `roundtrip`: the stored queue keeps the origin `history`.
9. The resume position goes to 0 after a tap.

Change the expected `current_origin` of the case `earlier-context` to `history`, only in the steps after **Previous**.
Add a second **Previous** to a new case with an earlier context: the item does not go into `up_next`. No other expected
value of a present case can change. If a different one changes, stop and report it.

Row action cases: for each present case with the place `list`, a Rust test in `api/tests/download_cases.rs` finds the same
actions for `context` and `history`, with no Remove. Add also one case for each new place to the case file, so that the
Swift and Kotlin runners read the two names.

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`. Do
not run the Swift and Kotlin checks. The main session runs them.

## Choices Of This Session

The musicindex-lib session made these choices on 2026-12-26. They are open for the operator:

1. The history keeps its limit of 50 rows (Rainbrook ADR 0034). When it is full, a tap on its oldest row removes that row
   from the history, because the item that played goes into it. The tapped item plays.
2. An item from an earlier context has the origin `history` after **Previous**. A second **Previous** does not put it into
   Up Next. Rainbrook ADR 0035 §Previous and Next of a track item 2 gave the origin **Up Next**.

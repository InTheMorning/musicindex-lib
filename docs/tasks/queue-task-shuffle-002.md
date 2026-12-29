# Queue Task: The Shuffle Of Queue And The Idle Player

Owner: Rainbrook ADR 0034 §The parts of the queue.
Operator decision, 2026-12-29: "A shuffle button on the queue view should shuffle the queue." The orchestrator session relayed it.
Operator decision, 2026-12-29: one Shuffle, for the section **Queue** only. An event for **Next from** is not necessary.
Rainbrook ADR 0034 at `0fe42e6` has the text. This task replaces Change 2 of [task 001](queue-task-shuffle-001.md), and it changes Change 3.

## Goal

1. `QueueEvent::ShuffleUpNext { seed: u64 }` mixes the items of Up Next one time, with the smart sequence of task 001.
2. `ShuffleContext` goes away.
3. `PlayNext` and `AddToQueue` start playback only when nothing plays.

## Rules For The Delegate

- Read `AGENTS.md`, task 001 and `/home/citizen/.agents/skills/asd-ste100/SKILL.md`. Write all comments in Simplified Technical English.
- Do not commit. The working tree has the changes of task 001. Keep them.
- Use the private code that `ShuffleContext` has for the keys and the sequence. Do not write a changed copy.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Smart sequence | reuse | `api/src/shuffle.rs` | Task 001 makes it. |
| Queue model | extend | `api/src/player/queue.rs` | It has Up Next, `Next` and the start of an idle player. |
| Queue binding | extend | `ffi/src/player.rs` | It has the binding type of the event. |
| Queue cases | extend | `api/cases/player/queue-cases.json` | The three runners read it. |

## Change 1: the event

Remove `ShuffleContext`, `can_shuffle_context`, the change of the history positions, their bindings, cases, tests and document lines. Then add
`ShuffleUpNext`:

1. The current item is the item before the list, for each origin. With no current item, there is no item before the list.
2. Each item keeps its `id` and its data. The current item, its origin, the resume position, the context, its position and History stay.
3. With fewer than two items in Up Next, nothing changes. The result is `QueueResult::None` in all cases.
4. The method `can_shuffle_up_next(&self) -> bool` is `true` for two or more items in Up Next. Bind it also.
5. The doc comment tells the app to give a new random seed for each tap.

Cases: a mix of 6 items with two artists, with a context that stays. A mix with one item. A mix with no current item.
In the Rust tests, also test that the first mixed item has a different artist than the current item when one is available.

## Change 2: nothing plays

1. Rename the field `page_tap` to `start_if_idle`. The app gives its playback state for **Play Next** and **Add to Queue** of the Play button of a
   page: the tap and the menu of the button. It gives `None` for ⋯, for a row and for each other action.
2. The queue starts the first item of Up Next only when the two conditions are true:
   - `can_stop()` is `false` for the state. A source that plays, connects or is in a pause thus stays. This includes a station and a live item.
   - The queue has no current item, or the queue ended.
3. The queue ended when `next` gave `Cue`, `PlayStation` or `EndOfQueue`. Keep this as a private field of `PlaybackQueue`.
   - Each event that gives a new current item clears it.
   - After `Cue`, `SetResumeSeconds` with more than 0 seconds also clears it, because the listener started the item that the app showed.
   - The read of a stored file still moves a position at the end of the item to 0.
   - The stored file has the field only when the queue ended. A file with no field reads as "not ended". A present stored file keeps its bytes.
4. A track that stopped before its end is a current item. The items then wait in Up Next, and the result is `None`.

Change the cases of task 001 to these rules. Add cases: the start after each of the three end results, a `Cue` that the listener played and then
stopped, a stopped track with a current item, a station that plays with no current item, and a stored file for each value of the field.

## Checks

In `api/` and `ffi/`: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`.
Then `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`. If a sandbox stops a check, report it. There is no visual criterion.

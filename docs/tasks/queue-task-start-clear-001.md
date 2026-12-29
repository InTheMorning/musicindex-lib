# Queue Task: A New Context Can Clear Queue

Owner: Rainbrook ADR 0034 §Start, add and remove. Musicindex ADR 0174 R-NOTICE-2 owns the undo.
Operator choice, 2026-12-29: a tap on the Play button of a release starts the new context and removes all items of **Queue**, with an undo.

## Goal

`QueueEvent::StartContext` has a choice to clear Up Next. The removed items use the same undo data as `ClearUpNext`.

## Rules For The Delegate

- Read `AGENTS.md` and `/home/citizen/.agents/skills/asd-ste100/SKILL.md`. Write all comments in Simplified Technical English.
- Do not commit. Do not change a file that is not in the list below. Put temporary files in `target/`, and delete them.
- Do not write a changed copy of the code of `ClearUpNext`. Use one private function for the two events.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Queue model | extend | `api/src/player/queue.rs` | It has `StartContext`, `ClearUpNext` and `RestoreUpNext`. |
| Queue binding | extend | `ffi/src/player.rs` | It has the binding type of the event. |
| Queue cases | extend | `api/cases/player/queue-cases.json` | The three runners read it. |

## Change

1. `StartContext` gets the field `clear_up_next: bool`. In `api`, a missing JSON value is `false`, and `false` is not written. In `ffi`, the
   field has the default `false`, as `ffi/src/api.rs` does for a record field, so the present calls of the apps compile.
2. With `false`, the behavior and the result stay the same.
3. With `true`, the context starts as now and Up Next becomes empty. The result is `Removed` with the items and their indices, as for `ClearUpNext`.
   With no item in Up Next, the result is `None`, so the app shows no pill.
4. The doc comment tells the app: start `view().current` for each of the two results, and send the removed items with `RestoreUpNext` for **Undo**.
5. The Swift and Kotlin case runners (`ffi/tests/swift/player/main.swift`, `ffi/tests/kotlin/player/PlayerCases.kt`) read the field, with
   `false` for a missing value.

## Cases

Add these cases to `queue-cases.json`, in its present form and with no change to the format of the other cases:

- Clear with three items in Up Next, and then `restore_up_next` with the removed items: the three items are back in sequence, and the new context,
  its position and the current item stay.
- The same, with a `play_next` between the two events.
- The same, with a current item that came from Up Next before the start. This item goes to History and does not come back to Up Next.
- Clear with an empty Up Next: the result is `none`.
- The choice is off: Up Next stays, and the result is `none`.

## Checks

In `api/` and `ffi/`: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`.
Then `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`. There is no visual criterion.

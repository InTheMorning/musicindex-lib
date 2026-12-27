# Undo Of The Bell

## Goal

**Undo** in the bell pill puts back the stored choice from before the bell changed to on (musicindex ADR 0172 R-PUSH-11
item 4). Only the crate knows that choice.

## Files to read

- `~/.agents/skills/asd-ste100/SKILL.md`, for each comment that you write
- `api/src/push.rs`, `api/tests/push_cases.rs`, `api/cases/push-cases.json`
- `ffi/src/push.rs`, `ffi/tests/swift/push/main.swift`, `ffi/tests/kotlin/push/PushCases.kt`
- `api/src/pill.rs`, for `PillEvent::BellOn` and `UndoEnd::PutBack`

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Push choices | extend | api/src/push.rs | It keeps one earlier choice and gets one event. |
| Push binding | extend | ffi/src/push.rs | It gets the same event. |

## Rules

1. Add `PushEvent::UndoBell { feed_guid: String }`.
2. `PushChoices` keeps one earlier choice in memory: the feed GUID, and the stored bell from before the event or no
   stored bell. It is not in the JSON.
3. Each valid `SetBell` with `on` as `true` replaces the earlier choice, also when the stored bell does not change. The
   pill of the new bell replaces the pill of the earlier one.
4. `SetBell` with `on` as `false` does not change the earlier choice. It shows no pill, and the pill of the earlier tap
   can still show.
5. `RemoveBell` of the same feed deletes the earlier choice. `RemoveBell` of a different feed does not.
6. `UndoBell` for the feed of the earlier choice puts that choice back with its group and its title, or removes the
   stored bell when there was none. It then deletes the earlier choice. `update` gives `true` only when the store
   changes.
7. `UndoBell` for a different feed, or with no earlier choice, changes nothing and gives `false`.
8. The other events do not change the earlier choice.
9. The documentation of `UndoBell` says when the app sends it: after `UndoEnd::PutBack` with the number of a bell pill.
10. Do not copy a stored bell when a move is sufficient.

## Cases

The three runners get the event `undo_bell` with `feed_guid`. No present value changes. Add these cases, each with the
views, the bell states and the JSON:

- `undo_bell` after `set_bell` with `on` as `true`, for three start states: no stored bell, a stored bell with `on` as
  `true` and an old title, and a stored bell with `on` as `false`
- for the start state with no stored bell: the artist switch then changes to on, and the feed of the followed artist is
  in `notified_feeds`
- for the start state with `on` as `false`: the station switch is on, and the feed stays silent after the undo
- on, off, and then the undo of the same feed: the state from before the first event comes back
- a bell of feed A, a bell of feed B, and then the undo of A: no change. The undo of B operates.
- a bell of feed A, `set_bell` with `on` as `false` for feed B, and then the undo of A: it operates
- a second undo of the same feed: `save` is `false`
- `remove_bell` of the same feed before the undo: `save` is `false`
- the undo with no earlier choice, after a read of the store
- an `inputs` event between the bell and the undo

One case can cover more than one line.

Do the full task. Do not stop for a gap.
At the end of the report, give a list of the gaps with the selected behavior.

## Checks

All criteria are mechanical. Run `cargo fmt -p musicindex-api -p musicindex-ffi`,
`cargo clippy --workspace --all-targets -- -D warnings` and `cargo test -p musicindex-api -p musicindex-ffi`, with
`CARGO_BUILD_JOBS=4`. Do not run the Swift and Kotlin scripts. The main session runs them.

- Do not commit. Do not change `docs/tasks/`, `.claude/`, `AGENTS.md` or a different repository.
- Put temporary files of more than 100 MB in `target/`.

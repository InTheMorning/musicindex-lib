# Remove Clears The Bell Choice

## Goal

**Remove** in the list **Shows with the bell on** puts the show back under the two switches (musicindex ADR 0172
R-PUSH-11 item 8). Operator choice, 2026-12-27.

## Files to read

- `~/.agents/skills/asd-ste100/SKILL.md`, for each comment that you write
- `api/src/push.rs`, `api/tests/push_cases.rs`, `api/cases/push-cases.json`
- `ffi/src/push.rs`, `ffi/tests/swift/push/main.swift`, `ffi/tests/kotlin/push/PushCases.kt`

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Push choices | extend | api/src/push.rs | It gets one event that clears a stored bell. |
| Push binding | extend | ffi/src/push.rs | It gets the same event. |

## Rules

1. Add `PushEvent::RemoveBell { feed_guid: String }`. It removes the stored bell of that feed, with `on` as `true` or
   `false`. `update` gives `true` only when a stored bell existed.
2. After the event, only the two switches control the feed.
3. `SetBell` does not change. With `on` as `false`, it stays stronger than the two switches.
4. Correct the documentation of `PushView.bells` in the two crates: **Remove** sends `PushEvent::RemoveBell` with the
   feed GUID of the entry, and the show is then under the two switches again. Delete the text about `SetBell` there.
5. The documentation of `SetBell` says that a choice is stronger than the two switches.

## Cases

The three runners get the event `remove_bell` with `feed_guid`. In `push-cases.json`, change the name of the case
"Remove clears a bell with both switches on" to "A bell that changes to off is stronger than both switches". No other
present value changes. Add these cases, each with the views, the bell states and the JSON:

- `remove_bell` for a station feed with the station switch on: the feed leaves `bells`, it stays in `notified_feeds`,
  and its bell state is `true`
- the same for a feed of a followed artist with the artist switch on
- `remove_bell` for these feeds with the two switches off: no feed is notified, and the bell state is `false`
- `remove_bell` for a feed that has only its own bell: it leaves the two lists
- `remove_bell` for a stored bell with `on` as `false`: the switch controls the feed again, and `save` is `true`
- a second `remove_bell`, and one for an unknown feed: `save` is `false`
- `remove_bell` with no push sender and with no permission: the stored choice goes away

One case can cover more than one line. Use `read_saved` for one of them.

Do the full task. Do not stop for a gap.
At the end of the report, give a list of the gaps with the selected behavior.

## Checks

All criteria are mechanical. Run `cargo fmt -p musicindex-api -p musicindex-ffi`,
`cargo clippy --workspace --all-targets -- -D warnings` and `cargo test -p musicindex-api -p musicindex-ffi`, with
`CARGO_BUILD_JOBS=4`. Do not run the Swift and Kotlin scripts. The main session runs them.

- Do not commit. Do not change `docs/tasks/`, `.claude/`, `AGENTS.md` or a different repository.
- Put temporary files of more than 100 MB in `target/`.

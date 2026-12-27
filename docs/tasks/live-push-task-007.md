# The List Of The Shows With The Bell On

## Goal

`PushView` gives the list **Shows with the bell on** (musicindex ADR 0172 R-PUSH-11 items 8 and 9).

## Files to read

- `~/.agents/skills/asd-ste100/SKILL.md`, for each comment that you write
- `api/src/push.rs`, `api/tests/push_cases.rs`, `api/cases/push-cases.json`
- `ffi/src/push.rs`, `ffi/tests/swift/push/main.swift`, `ffi/tests/kotlin/push/PushCases.kt`
- `search/src/name_order.rs`, and its use in `api/src/library/`

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Push choices | extend | api/src/push.rs | A stored bell gets a title, and the view gets the list. |
| Push binding | extend | ffi/src/push.rs | It gets the new record and the new fields. |
| Name order | reuse | search/src/name_order.rs | `sort_key` gives the sequence of the titles. |

## Rules

1. `PushEvent::SetBell` gets the field `title: String`. `BellChoice` stores it.
2. A stored bell with no `title` stays readable. Its title is empty. Use the serde default of that one field.
3. A `SetBell` that changes only the title changes the store, and `update` gives `true`.
4. Add the record `PushBell { feed_guid: String, group: MediumGroup, title: String }`, exported from the crate as
   `PushFeed` is. `PushView` gets the field `bells: Vec<PushBell>`.
5. `bells` has each stored bell with `on` as `true`. A feed that is on only through a switch is not in it. A bell that
   the person turned off is not in it, also when a switch has the feed.
6. `bells` does not use the inputs for its members. It is the same with no push sender, with no system permission,
   before the first `Inputs` event, and with `show_explicit` off.
7. The `group` of an entry is the result of `PushChoices::group`, as for `notified_feeds`.
8. When the stored title is empty or has only white space, the `title` of the entry is the feed GUID. The store does not
   change.
9. The sequence is the `sort_key` of the shown title, then the feed GUID.
10. The documentation of `bells` says that **Remove** of a row is `PushEvent::SetBell` with `on` as `false` and the
    three values of the entry. It also says that this choice is stronger than the two switches.
11. The binding only changes types.
12. `push_bell_label(title, language)` gives the spoken name of the bell button, `Notifications for { $title }`. The name
    has no state. The main session wrote this part.

## Cases

Add `title` to each present `set_bell` event, and `bells` to each present expected view in `push-cases.json`. No other
present value changes. Each runner compares the three fields of each entry in sequence, for each view. Add these cases:

- three bells with titles that are not in the GUID sequence, with a difference in letter case or an article, and two
  bells with the same title
- the list with no push sender, with no permission, before the first `Inputs` event, and with `show_explicit` off
- a feed that is on only through each of the two switches is not in the list
- **Remove** of a bell whose feed is also a station with the station switch on: it leaves the list and
  `notified_feeds`, and `bell` gives `false`
- a stored choice with no title: it is readable, it shows the GUID, and a `set_bell` with a title corrects it
- the same `set_bell` two times: the second gives no change. A different title gives a change.
- the title is in the JSON of the store and comes back after a read

The Rust test, the Swift runner and the Kotlin runner run each case. When a runner makes sure of the number of cases,
correct that number.

Do the full task. Do not stop for a gap.
At the end of the report, give a list of the gaps with the selected behavior.
Prefer small code, because the library has a size limit.

## Checks

All criteria are mechanical. Run `cargo fmt -p musicindex-api -p musicindex-ffi`,
`cargo clippy --workspace --all-targets -- -D warnings` and `cargo test -p musicindex-api -p musicindex-ffi`, with
`CARGO_BUILD_JOBS=4`. Do not run the Swift and Kotlin scripts. The main session runs them.

- Do not commit. Do not change `docs/tasks/`, `.claude/`, `AGENTS.md` or a different repository.
- Put temporary files of more than 100 MB in `target/`.

# Bell Off Pill Task 001: The Pill Of A Bell That Goes Off, And The Empty Feed Title

Owner: musicindex ADR 0172 R-PUSH-11 items 4 and 11, and musicindex ADR 0140 R-LIVETAB-5 items 5 and 8.

## Goal

The pill "Notifications on for ..." leaves when the bell of its show goes off. A Live row gives no feed title for an
empty or blank value.

Choice of the `lib` session: the event has the feed GUID. The app thus sends it for each bell that goes off, and does
not find the pill of the bell itself. A bell of a different show does not change the pill, because its **Undo** still
applies.

## Rules For The Delegate

- Read `/home/citizen/.agents/skills/asd-ste100/SKILL.md` and `/home/citizen/.agents/skills/rust-dev/SKILL.md` first.
- Write each comment and case name in Simplified Technical English.
- Do not commit, push or change a file outside this repository.
- Do not change `docs/`, `AGENTS.md`, `README.md` files, `.claude/` or `.mcp.json`. The main session changes them.
- `/tmp` uses memory. Put large files in `target/`. Delete your temporary files at the end.
- Change only the lines that the task needs. Edit the case files as text. Do not write a case file again with a JSON
  serializer, because that changes the text of the other cases.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Pill model | extend | `api/src/pill.rs` | It has the bell pill and `finish_pill`. |
| Row of a live item | extend | `api/src/live_tab.rs` | `row` makes each `LiveTabRow`, also for `play_item`. |
| Pill binding | extend | `ffi/src/api.rs` | It changes only the types. |
| Pill cases | extend | `api/cases/pill-cases.json` | The Rust, Swift and Kotlin runners use this file. |
| Live tab cases | extend | `api/cases/live-tab-cases.json` | The Rust, Swift and Kotlin runners use this file. |

## Change 1: The Event

- `PillEvent::BellOn` gets the field `feed_guid: String` after `undo`. `PillContent::BellOn` keeps it.
- Add `PillEvent::BellOff { feed_guid: String, now_ms: u64 }`. Doc comment: "A bell changes to off, in each location of
  the app. It closes the pill of the same feed, with no undo operation."
- When the pill on the screen is a bell pill with the same `feed_guid`, call `finish_pill(Some(now_ms))`. The result is
  `None`, so the app does not put back the stored choice. A covered removal pill thus comes back, as after `Undo`.
- In each other condition, the event changes nothing and the result is `None`.

Make the same change in `ffi/src/api.rs`, with the conversion. Update the Swift and Kotlin runners.

## Change 2: The Feed Title

In `row` of `live_tab.rs`, `feed_title` is `None` when the value is empty or has only white space. A different value does
not change, also when it has white space at its start or its end. Change the doc comment of `LiveTabRow::feed_title` in
`api/` and `ffi/`: "The feed title. `None` for a missing, empty or blank title."

## Cases

Give each existing `bell_on` event the `feed_guid` "show". Add these pill cases, with the owner "musicindex ADR 0172
R-PUSH-11 item 4" and the source "Bell off pill task 001":

- The bell goes off while its pill shows: no pill, result `null`. A later `undo` with the number of the bell gives
  `null`.
- The bell of a different show goes off: the pill stays.
- The bell goes off while its pill covers a removal pill: the removal pill comes back for the rest of its time, and its
  undo stays.
- The bell goes off while a removal pill shows, while an Up Next pill shows, and with no pill: no change.
- The bell goes off while its pill has no end time.
- Two bells: the pill shows the second one. Off for the first keeps the pill, and off for the second closes it.

Add rows to a Live tab case: a feed title `""`, a feed title of spaces, and a title with a space at its end that stays
the same. The first two give `feed_title` `null`. Add a feed page case where the feed title is empty, and `play_item` has
`feed_title` `null`. A case that exists can get the new value if it proves nothing else with that value.

## Checks

Mechanical:

1. In `api/`, `ffi/` and each other crate that you change: `cargo build`, `cargo test`,
   `cargo clippy --all-targets -- -D warnings` and `cargo fmt -- --check`.
2. `git diff` shows no change in an existing case, except where a rule of this file changes it.

The main session runs the Swift and Kotlin runners, the library size and the lowest Rust version.

Visual: none.

## Report

Give the list of the changed files, the result of each check, each existing case that you changed with its reason, and
each rule that you could not obey.

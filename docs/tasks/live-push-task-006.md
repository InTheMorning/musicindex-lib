# The Pill Of A Bell And The Start Time Of A Show

## Goal

- Part 1: the pill model shows "Notifications on for Homegrown Hits" with **Undo** after a bell changes to on (musicindex
  ADR 0172 R-PUSH-11 item 4).
- Part 2: one function gives the start time text of a row of **Starting soon** (musicindex ADR 0172 R-PUSH-11 item 2).

## Files to read

- `~/.agents/skills/asd-ste100/SKILL.md`, for each comment that you write
- `api/src/pill.rs`, `api/tests/pill_cases.rs`, `api/cases/pill-cases.json`
- `ffi/src/api.rs`, the types of the pill model
- `ffi/tests/swift/api/main.swift`, `ffi/tests/kotlin/api/ApiCases.kt`
- `api/src/player/play_time.rs`, for the form of a text function
- `language/src/lib.rs`, `language/texts/en.ftl`, `language/texts/fr.ftl`

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Pill model | extend | api/src/pill.rs | A bell gives one more short pill, with an undo of its own. |
| Pill binding | extend | ffi/src/api.rs | It gets the new event and the new field. |
| Texts | extend | language/texts/en.ftl | It gets the new messages. |
| Start time text | new | api/src/start_time.rs | Searched api/src, language/src and ffi/src. No function gives a text for a day or a start time. |

## Part 1: rules

1. Add `PillEvent::BellOn { undo: u64, title: String, time: UndoPillTime, now_ms: u64 }`. The app gives a different
   `undo` number to each event, also different from the numbers of the removals.
2. The text is `Notifications on for { $title }`, in French `Notifications activées pour { $title }`. `Pill.undo` has the
   number of the event, and `undo_word` has the present word **Undo**.
3. The time of the pill is the time of a removal pill, with the same three values of `UndoPillTime`.
4. The pill covers a pending removal as a short pill of Up Next does. The removal keeps its undo. Its pill comes back for
   the rest of its time when the bell pill leaves.
5. `PillView.undo` stays the number of the pending removal, or no value. It never has the number of a bell.
6. The undo of the bell ends when its pill leaves. The end of a bell undo gives no `Discard`, because the app keeps no data.
7. `PillEvent::Undo` gets the new field `now_ms`. With the number of the bell pill on the screen, it gives
   `PutBack { undo }`, and the covered removal pill comes back for the rest of its time. With the number of the pending
   removal, it does the present behavior, and a bell pill on the screen stays.
8. A new bell pill or a pill of Up Next replaces a bell pill. The pending removal and the rest of its time stay. A new
   removal replaces the bell pill, and `Background` clears all.
9. `Action` removes a bell pill with no end time. The covered removal pill comes back when it has no end time also. When
   that covered pill has a rest of time, it does not come back. Its undo stays. Do not add a time to `Action`.
10. Use one function for the return of a covered pill. Do not copy the present code of `Clock`.

## Part 2: rules

1. Add the module `start_time` with this function, and export it from the crate:
   `start_time_text(start: &StartTime, language: Language) -> String`.
2. `StartTime` has these fields: `start_unix`, `now_unix` (`i64`, Unix seconds), `start_offset_seconds`,
   `now_offset_seconds` (`i32`, the offset of the phone from UTC at each of the two times), `clock: String` and
   `date: String`. The app formats `clock` ("20:00") and `date` ("Sat 2 Jan") in the language of its labels (musicindex
   ADR 0162 R-LANG-5 items 3 and 5).
3. The local day of a time is `(unix + offset).div_euclid(86_400)`. Use saturating additions.
4. The text has one of three forms:
   - the same local day: `Today 20:00`, in French `Aujourd’hui 20:00`
   - the next local day: `Tomorrow 18:00`, in French `Demain 18:00`
   - each other day, also an earlier day: the date and the clock, `Sat 2 Jan 21:00`
5. In the form for the same day, the text gets the part ` · in 40 min`, in French ` · dans 40 min`, when more than 0 and
   less than 3600 seconds remain. The number is the full minutes that remain, with a minimum of 1.
6. The forms for the next day and for a different day never have that part.
7. Use one message for each form in the two `.ftl` files, with the full sentence.
8. Add the record `StartTime` and the function `start_time_text(start: StartTime, language: String) -> String` in
   `ffi/src/api.rs`.

## Cases

In `pill-cases.json`, add `now_ms` to each present `undo` event. No present `result` or `view` changes. Add these cases:

- the bell pill in English and in French, and its end at 10,000 ms
- the undo of the bell, with no covered pill
- a bell pill over a removal pill: the pill comes back with the rest of its time, after the end and after the undo
- the undo of the covered removal while the bell pill shows
- the number of a bell after its pill left: the undo gives no value
- a second bell, a pill of Up Next and a removal after a bell pill
- `Action` and `Background` with a bell pill, and rule 9 with the two types of a covered pill
- the accessibility times

In the new file `api/cases/start-time-cases.json`, add cases in English and in French for each form. Also add these cases:

- 3600, 3599, 119, 59, 1, 0 and -1 seconds that remain
- a start after midnight in less than 60 minutes: `Tomorrow 00:20`
- a start on the day before, two days later and in a different year
- a negative offset, and two different offsets at a change to summer time

The Rust test, the Swift runner and the Kotlin runner run each case.

Do the full task. Do not stop for a gap.
At the end of the report, give a list of the gaps with the selected behavior.

Prefer small code, because the library has a size limit. A different run changes `api/src/library/`,
`api/src/info_menu.rs` and their cases in the same checkout at the same time. Do not change those files. When a build
error comes from them, wait one minute and try again.

## Checks

All criteria are mechanical. Run `cargo fmt -p musicindex-language -p musicindex-api -p musicindex-ffi`,
`cargo clippy --workspace --all-targets -- -D warnings` and
`cargo test -p musicindex-language -p musicindex-api -p musicindex-ffi`, with `CARGO_BUILD_JOBS=4`. Do not run the Swift
and Kotlin scripts. The main session runs them.

- Do not commit. Do not change `docs/tasks/`, `.claude/`, `AGENTS.md` or a different repository.
- Put temporary files of more than 100 MB in `target/`.

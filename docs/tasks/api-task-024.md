# Task 024: One Pending Undo And The Pill Texts

Owner: musicindex ADR 0139 R-NOTICE-2 and R-NOTICE-4 at musicindex commit `205339b`, and musicindex ADR 0117
R-CORE-1 item 4. R-NOTICE-4 items 3 and 5 give the return of the undo pill. Item 1 gives the texts of an addition.

The request is from the orchestrator session on 2026-12-11.

## Goal

The crate keeps the state of one pending undo and gives the pill that a phone app shows. Rainbrook and Rainbrook for
Android use it. The app keeps the timer, the pill on the screen and the data that it puts back.

## Files

- New: `api/src/pill.rs`, `api/cases/pill-cases.json`, `api/tests/pill_cases.rs`, this file.
- Change: `api/src/lib.rs`, `ffi/src/api.rs`, `ffi/tests/swift/api/main.swift`, `ffi/tests/swift/run.sh`,
  `ffi/tests/kotlin/api/ApiCases.kt` and `ffi/tests/kotlin/run.sh`.
- Change: `AGENTS.md`. The main session does this change.
- Do not change a file in a different repository. Do not commit.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Case runners | extend | ffi/tests/swift/api/main.swift | The runners read the new case file. The Kotlin runner is `ffi/tests/kotlin/api/ApiCases.kt`. |
| Lock of a model | reuse | ffi/src/lib.rs | `crate::lock` gives the model of a binding object. |
| Undo and pill state | new | api/src/pill.rs | Searched api/src, ffi/src and Rainbrook/Core/ActionMessage.swift. The Swift type keeps app data and has no pill time. |

## Design

`PillModel` has the form of the other models: `new()`, `update(event)` and `view()`. It also has `Default` and `Debug`.
The module reads no clock and starts no timer (musicindex ADR 0121 R-IO-1). All times come from one clock of the app,
in milliseconds, as `now_ms: u64`.

### Types

- `RemovedItem`: `Track`, `Release`, `Artist`, `Download`, `Playlist`, `Station`.
- `Removal { item: RemovedItem, title: String, count: u32 }`, with `pub fn text(&self) -> String`. The text uses
  `title` only when `count` is 1.
- `UndoPillTime`: `Usual`, `AtLeast { ms: u64 }`, `UntilNextAction`. `Usual` is 10 seconds. `AtLeast` is the larger
  value of 10 seconds and `ms`, for the accessibility settings of Android. `UntilNextAction` is for a screen reader.
- `UpNextPlace`: `Next`, `End`, with `pub fn text(self, tracks: u32) -> String`.
- `PillEvent`:
  - `Removed { undo: u64, removal: Removal, time: UndoPillTime, now_ms: u64 }`. The app gives a different `undo` to
    each removal, and keeps its data below that number.
  - `AddedToUpNext { place: UpNextPlace, tracks: u32, now_ms: u64 }`.
  - `Clock { now_ms: u64 }`. The app sends it at `ends_at_ms` of the pill.
  - `Action`. The person did an action that is not a removal, an addition to Up Next or an undo.
  - `Undo { undo: u64 }`.
  - `Background`.
- `UndoEnd`: `PutBack { undo: u64 }`, `Discard { undo: u64 }`. `update` gives `Option<UndoEnd>`. On `PutBack`, the app
  puts back the data and keeps the files. On `Discard`, the app deletes the data and the files of a removed download.
- `Pill { number: u64, text: String, undo: Option<u64>, ends_at_ms: Option<u64> }`. `undo` is `None` for the short
  pill. `ends_at_ms` is `None` for a pill that stays until the next action.
- `PillView { pill: Option<Pill>, undo: Option<u64> }`. `undo` is the pending undo, also after its pill leaves. The
  system undo of iPhone uses it.

The constants are `UNDO_PILL_MS = 10_000` and `SHORT_PILL_MS = 3_000`.

### Texts

| Change | One | More |
| --- | --- | --- |
| Track, release, artist | `Removed "Night Drive"` | `Removed 3 tracks`, `Removed 3 releases`, `Removed 3 artists` |
| Download | `Removed the download of "Night Drive"` | `Removed 3 downloads` |
| Playlist, station | `Deleted "Night Drive"` | `Deleted 3 playlists`, `Deleted 3 stations` |
| **Play Next** | `Plays next` | `3 tracks play next` |
| **Add to Queue** | `Added to Up Next` | `Added 3 tracks to Up Next` |

A text has no period at its end. **Clear** of Up Next uses `Track`.

### Rules

1. `Removed` gives `Discard` for the pending undo, if one exists. The new undo pill replaces the pill on the screen,
   also a short pill.
2. `AddedToUpNext` shows the short pill for 3 seconds and does not end the undo. A new short pill replaces an earlier
   short pill, and its 3 seconds start again.
3. The short pill covers an undo pill that shows. The time of the covered pill stops. When the short pill leaves, the
   undo pill comes back with the same `number` and with the time that remained when the short pill came. A pill with
   `UntilNextAction` comes back with no end time. An undo pill with no time left at that moment does not come back.
4. `Clock` removes the pill on the screen when `now_ms` is equal to or later than its `ends_at_ms`. The undo stays. An
   earlier `Clock` changes nothing.
5. `Action` removes an undo pill with `UntilNextAction` when that pill is on the screen. It changes no pill with an end
   time and no covered pill. The undo stays.
6. `Undo` with the number of the pending undo gives `PutBack`, and the undo pill leaves, also a covered one. A short
   pill stays. `Undo` with a different number changes nothing and gives `None`. It also operates after the pill left.
7. `Background` removes each pill and gives `Discard` for the pending undo.
8. `number` starts at 1 and increases for each new pill. Thus an app announces a pill one time, and not again when it
   comes back.

Use saturating arithmetic for each time. Model the state so that a covered undo pill cannot exist without a short pill
and a pending undo. Keep the code small.

### Binding

`ffi/src/api.rs` exports the same types and the object `PillModel` with the constructor `new()`, `update` and `view`.
The binding has no rule. Follow the form of the other objects in that file. It does not export `text`.

## Operator choices

The orchestrator session can change these choices of the main session:

- The time of a covered undo pill stops. If it continued, a short pill in the last 3 seconds would remove the only
  **Undo** on Android.
- With a screen reader, **Play Next** and **Add to Queue** do not count as the next action. The undo pill comes back.
- The texts for a removed download, a deleted playlist and a deleted station. ADR 0139 does not give them. The verbs
  are the verbs of Rainbrook ADR 0044 item 47.

## Acceptance Criteria

Mechanical, in `api/cases/pill-cases.json`:

1. Each text of the table is in a case, with the counts 1 and 3.
2. A removal gives one undo and its pill for 10 seconds. A second removal gives `Discard` for the first one.
3. `AtLeast` with a smaller value gives 10 seconds, and with a larger value gives that value.
4. `Clock` one millisecond before the end changes nothing. At the end, the pill leaves and `undo` stays.
5. After the pill left, `Undo` gives `PutBack`. An `Undo` with an old number gives nothing, and a second `Undo` gives
   nothing.
6. `Background` gives `Discard` with a pill, after the pill left and below a short pill. With no undo, it gives nothing
   and removes a short pill.
7. A short pill covers an undo pill, and the undo pill comes back with the same number and its remaining time. Two short
   pills in sequence keep that remaining time.
8. A short pill after the end time of an undo pill, with no `Clock` before it, does not bring the undo pill back.
9. A removal during a short pill shows the new undo pill, and no earlier pill comes back.
10. `Undo` below a short pill gives `PutBack`, the short pill stays, and no undo pill comes back.
11. A pill with `UntilNextAction` has no end time. It stays after `Clock`, leaves at `Action`, and comes back after a
    short pill. `Action` does not remove a pill with an end time or a covered pill.
12. The Rust test, the Swift runner and the Kotlin runner read the same case file, and the gate of `project-baseline`
    passes.

Each case has `name`, `owner`, `source` and `steps`. Each step has `event`, `result` and the complete `view`. A test
compares the complete view.

Visual: none in this repository. The app sessions do the visual checks of musicindex ADR 0139.

## Result

`api/src/pill.rs` holds the model and the texts, and `ffi/src/api.rs` holds the binding. The case file has 40 cases.

The main session read each case and the full diff. It ran `cargo build`, `cargo test`,
`cargo clippy --all-targets -- -D warnings`, `cargo fmt -- --check`, `ffi/tests/swift/run.sh` and
`ffi/tests/kotlin/run.sh`, and each one passed.

The review of `gpt-6-astra` found no defect in the code. It named three sequences with no case, and the case file now
has them.

### HitIt

The state fits musicindex ADR 0139 R-NOTICE-3. HitIt can send `Removed` with `UntilNextAction`, and send no `Action`
and no `Background`. `PillView.undo` then gives the undo for Ctrl+Z, and it has no timer.

But HitIt does not use `musicindex-api`, which also brings `musicindex-relay-client` and `musicindex-publisher`. One
`Option` with the data of the undo is sufficient in HitIt. The recommendation is that HitIt keeps its own small state.
The HitIt session decides.

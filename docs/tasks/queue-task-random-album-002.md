# Queue Task: The Pill And The Limit Of A Random Album

Owners: Rainbrook ADR 0034 §Add a random album items 2, 3 and 5, and musicindex ADR 0174 R-NOTICE-6 item 15.
This task replaces Change item 3 of [task 001](queue-task-random-album-001.md).

## Goal

1. The addition pill has a text with the title of an album that went to **Queue**.
2. `random_album` gives `None` when each album of the Library is in the queue.

## Rules For The Delegate

- Read `AGENTS.md` and `/home/citizen/.agents/skills/asd-ste100/SKILL.md`. Write all comments in Simplified Technical English.
- Do not commit. Do not change a file that this task does not name. Do not write a JSON case file again with a different format.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Pill model | extend | `api/src/pill.rs` | It has `AddedTo` and the addition pill. |
| Texts | extend | `language/texts/en.ftl` | The French text goes into `fr.ftl`, and the key into `language/src/lib.rs`. |
| Library model | extend | `api/src/library/mod.rs` | It has `random_album`. |
| Pill cases | extend | `api/cases/pill-cases.json` | The three runners read it. |
| Library cases | extend | `api/cases/library-list-cases.json` | The three runners read the key `random_album`. |

## Change 1: the pill

1. Add `AddedTo::UpNextAlbum { title: String }` after `UpNext` in `api/src/pill.rs` and `ffi/src/api.rs`. The JSON type is `up_next_album`.
   The doc comment says that this pill always shows with its undo, also for an album with one track.
2. Add the message `PillAddAlbum` with the key `pill-add-album`, after `pill-add-downloads`. It has no plural:
   - `en.ftl`: `Added "{ $title }" to Queue`
   - `fr.ftl`: `« { $title } » ajouté à la file d’attente`, with the same characters for spaces, quotation marks and the apostrophe as
     `pill-add-playlist` and `pill-up-next-add` have.
3. In `PillModel::update`, an addition with `UpNextAlbum` and `added` of 1 or more has the undo and the time of the undo pill for each value
   of `selected`. An addition of zero items still shows no pill. The other destinations keep their behavior.
4. Correct the doc comments of `selected` and `added` in the two crates, because this destination uses no count for the text.
5. Cases: `selected` 1 and `added` 1 in `en`, `fr` and `fr-CA`. `selected` 12 and `added` 12 in `en`, with **Undo**. A second album that
   ends the undo of the first album (`keep_addition`), and then the undo of the second album. Zero added items show no pill.
6. Add the new destination to the Swift and Kotlin runners: `ffi/tests/swift/api/main.swift` and `ffi/tests/kotlin/api/ApiCases.kt`.

## Change 2: the random album

1. `random_album` always removes the releases in `queue_feed_guids` from the candidates. With no candidate, it gives `None`.
2. Correct the doc comments in `api/src/library/mod.rs` and `ffi/src/library.rs`. They say that the control is not available for `None`.
3. The case "all albums are in the queue" now expects `null` and an empty `eligible` list. The case "an ineligible release does not prevent a
   repeat" also expects these values. Change its name to "an ineligible release is not selected when the album is in the queue".

## Checks

In `language/`, `api/` and `ffi/`: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`.
Then `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`. If a sandbox stops a check, report it. There is no visual criterion.

# Task 001: The Library Opens Artists When New Is Empty

Owner: musicindex ADR 0155 R-NEW-1 items 5 to 8 (operator decision, 2026-12-31, musicindex commit `06d03b8`).
musicindex ADR 0117 R-CORE-1 puts the rule in this crate.

Do this task only after the commit of `docs/tasks/node-options-read-task-001.md`.

## Goal

1. At the first show of the Library in an app run, the crate selects the first segment from the stored New rows. It is
   New with one or more rows. If not, it is Artists.
2. The selection does not change after that in the app run.
3. New stays the first segment in `LibraryListsView.segments`.

The apps keep the segment that the person selects. The crate gives only the segment for the first show.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Library model | extend | `api/src/library/mod.rs` | It has the follows and the mark `library_read`. |
| New rows | reuse | `api/src/library/new_items.rs` | `view` gives the rows and the count of New. |
| Segment type | reuse | `api/src/library/lists.rs` | `LibrarySegment` has New and Artists. |
| Library binding | extend | `ffi/src/library.rs` | It binds `LibraryModel` and `LibrarySegment`. |
| Case file of New | extend | `api/cases/new-items-cases.json` | It has the events that make New rows. |

## Read

- `/home/citizen/.agents/skills/asd-ste100/SKILL.md` for the prose of the comments.
- The files of the table, and the runners of `new-items-cases.json`.

## Change

- `api/src/library/mod.rs`: add
  `pub fn first_segment(&mut self) -> Option<LibrarySegment>` to `LibraryModel`, and a private field for the result.
  - Before the model applied `Load`, it gives `None` and keeps no result. The app then asks again after the load.
  - The first call after `Load` keeps the result. Each later call gives the same result, also after a new item, **Mark as
    Heard**, a removal and a second `Load`.
  - Use the same rows as `LibraryListsView.new`. Do not write a second rule for which items are New rows.
- `ffi/src/library.rs`: bind the method. The binding only changes types.
- Write in the doc comment that the app calls it at the first show of the Library, and that the segment that the person
  selects always wins.
- Add an operation for this method to the case format, and run it in the Rust, Swift and Kotlin runners. Cases:
  - stored New rows give New;
  - a Library with no New row gives Artists;
  - an empty Library gives Artists after `Load` with no stored files;
  - before `Load` the result is `None`, and after `Load` it is a segment;
  - Artists stays after a read finds a new item;
  - New stays after **Mark as Heard** clears the last row;
  - a second `Load` does not change the result;
  - `segments` still starts with New.

Do not change other source files. Do not commit. Put no file of more than 100 MB in `/tmp`.

## Checks

Mechanical:

- In `api` and `ffi`: `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test`.
- `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`, if the sandbox can run them. Report each check that did not run.

Visual: none in this repository. The phone app sessions do the check on a phone.

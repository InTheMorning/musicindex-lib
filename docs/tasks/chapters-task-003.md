# Chapters Task 003: Corrections From The Review Of The Chapter File

Status: complete.
Owner: Studio ADR 0389 items 30 and 32. Base: `docs/tasks/chapters-task-001.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Object read | extend | `chapters/src/lib.rs` | `read_object` reads the root and each chapter. |
| Cases | extend | `chapters/cases/chapters.json` | The same case form. |

## Changes

1. An object with the same field name two times loses a value through a read and a write. The read refuses a root or a
   chapter that has a repeated name. The error is `Json` for the root and `ChapterJson` with the position for a chapter.
   The error text names the field. Nested unknown objects do not change.
2. An error in a field name of a chapter, such as an unpaired surrogate, gives `ChapterJson` with the position. Now it
   gives `Json` with no position.
3. Add the song chapter of `exampleComplex.json` with its `value` field to the complex case. The file is in
   `../musicindex-research/sources/podcast-namespace/docs/examples/chapters/`.
4. Add a direct test of the typed fields after a read: `version`, `title`, `img`, `url`, `toc` and `end_time`, and `other`
   without these names.
5. `chapters/README.md` gives two limits of an unknown field. An integer outside the 64-bit range becomes an `f64` number.
   An object with the private marker name of `serde_json` does not keep its form.

## Files

Change only `chapters/src/lib.rs`, `chapters/cases/chapters.json`, `chapters/tests/chapters.rs` and `chapters/README.md`.
Keep the code small. Add no dependency.

## Acceptance criteria (mechanical)

- A file with `chapters` two times, and a chapter with `title` two times, each have a case with the error and the position.
- A chapter with an unpaired surrogate in a name has a case with its position.

## Checks

Run `cargo fmt -p musicindex-chapters -- --check`, `cargo clippy -p musicindex-chapters --all-targets -- -D warnings` and
`cargo test -p musicindex-chapters`. Write all prose in ASD-STE100 (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
Do not commit. Delete your temporary files.

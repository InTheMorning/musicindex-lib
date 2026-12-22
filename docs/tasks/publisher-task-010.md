# Publisher Task 010: The Roles Of A Raw `rel` In The Letter Case Of The Feed, And The Backstage Result

Owners: Stophammer ADR 0049 §6 (the division of a raw `rel`), and musicindex ADR 0158 R-AGREED-3 item 1 (Backstage)
and R-AGREED-5 item 1 (one case file for each client). The orchestrator session sent the two requests on 2026-12-21,
from the HitIt session and the website session.

Status: done.

The orchestrator session also asked that `normalized_role_values` is public, for HitIt. No code of Rainbrook or
Rainbrook for Android divides a role value, so the binding does not export it.

## Goal

1. HitIt shows the `rel` text of each side of a link with the words of the feed. It has its own division, only at
   commas. A public function of the crate replaces that copy.
2. The website runs the publisher case file. The file then also gives the result of `is_backstage`.

## Decisions

1. Add the public function `rel_roles(value: &str) -> Vec<String>` to `publisher/src/roles.rs`:
   - A value with a comma is a comma list. Each other value is a white space list.
   - Each role has no white space at its ends and one space between its words. The function drops an empty role.
   - It keeps the letter case and the sequence of the feed. It removes only an exact duplicate and keeps the first one.
2. `rel_set` calls `rel_roles`. Then it changes each role to small letters, sorts the roles and removes the
   duplicates. The results of `rel_set` do not change. The crate has one division rule.
3. No binding exports `rel_roles`, because HitIt uses the crate.

## Cases

In `publisher/cases/publisher-cases.json`:

- New section `rel_roles`. Each case has `name`, `owner` ("Stophammer ADR 0049 §6"), `rel` (a text) and `expected` (a
  list of texts):
  - "artist label" gives "artist" and "label".
  - "record label, zine" gives "record label" and "zine".
  - "Record Label" gives "Record" and "Label".
  - "Label artist label Label" gives "Label", "artist" and "label".
  - " , Record  Label ,," gives "Record Label".
- Each case of `kinds` with the `row_kind` "publisher" gets the field `backstage` in `expected`, with the result of
  `is_backstage` (`true` or `false`). Work out each value from the rule: at least one agreed role is not `artist`.
  Then let the test compare it. Do not write the output of the function into the file. Keep the format of each other
  line.
- In the text `note` of the file, add these sentences at the end: "Each client implementation runs this file
  (musicindex ADR 0158 R-AGREED-5 item 1). A missing field is the same as null, and a missing expected.other_roles is
  an empty list. A case of kinds with a row_kind that is not publisher checks only expected.group."

`publisher/tests/publisher_cases.rs` runs the new section, and the test of `kinds` compares `backstage`. A publisher
case with no `backstage` field fails.

## Files

- Change: `publisher/src/roles.rs`, `publisher/cases/publisher-cases.json` and `publisher/tests/publisher_cases.rs`.
- Do not change `AGENTS.md`, the task files, `ffi/` or `.claude/`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Raw `rel` division | extend | publisher/src/roles.rs | `rel_set` has the division, and the new function takes it. |
| Backstage test | reuse | publisher/src/kind.rs | `is_backstage` gives the result. |
| Case runner | extend | publisher/tests/publisher_cases.rs | The one Rust runner of the file. |

## Checks

- `cargo fmt --all -- --check`
- `cargo clippy -p musicindex-publisher --all-targets -- -D warnings`
- `cargo test -p musicindex-publisher`
- The main session runs the full gate with the Swift and Kotlin runners.
- Put large temporary files in `target/`, not in `/tmp`. Delete your temporary files at the end.
- Do not commit. Write prose in ASD-STE100 (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).

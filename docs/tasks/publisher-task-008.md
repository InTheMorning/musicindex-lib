# Publisher Task 008: Each Agreed Role Value Is One Role

Owners: Stophammer ADR 0126 item 14, Stophammer ADR 0049 §6 and musicindex ADR 0158 R-AGREED-1. The orchestrator
session confirmed the defect on 2026-12-21. The correction needs no decision record.

Status: done.

Main session choice, 2026-12-21: the `role` of a playlist link keeps `rel_set`, because its documentation says that it
is a `rel` value. Open: the node joins the roles of this field with ", ". A link with only the role "record label" has
no comma, so the crate still divides it.

## Defect

The node sends `agreed_roles` as role tokens. It divides the raw `rel` value one time, and a role of a comma list can
hold a space. For `rel="record label, zine"` the node sends `["record label", "zine"]`.

The crate applies `rel_set` to each value again. Thus "record label" gives the roles "record" and "label", and the
feed gets the label "Label · Record · Zine". The correct label is "Record label · Zine" with the neutral dot.

## Decisions

1. Each `agreed_roles` value is one token. The crate removes the white space at its two ends and changes it to small
   letters. It ignores an empty value. It does not call `rel_set` on the value.
2. This applies to `agreed_roles`, `known_roles` and `agreed_values_label` in `publisher/src/roles.rs`, and to
   `is_backstage` in `publisher/src/kind.rs`. Use one private or `pub(crate)` helper for the token.
3. A raw `rel` value keeps `rel_set`. Two callers give a raw value at this time, so each must call `rel_set` itself:
   - `work_type_word` in `publisher/src/row_text.rs` gives `music_rel` to `known_roles`.
   - `curator_rows` in `publisher/src/curators.rs` adds `link.role` to the agreed values. Its words come from
     `rel_set`, and the values of `item.agreed_roles` are tokens.
4. `agreed_words_label` can then have the same behavior as `agreed_values_label`. If so, keep only
   `agreed_values_label`.
5. Correct each doc comment that says that an agreed value is a `rel` value, also in `ffi/src/publisher.rs`. The
   signatures of the binding do not change.

## Cases

In `publisher/cases/publisher-cases.json`, the owner of each changed or new case is "Stophammer ADR 0126 item 14,
Stophammer ADR 0049 §6 and musicindex ADR 0158 R-AGREED-1".

- `kinds`, "a role value with two words gives two roles": the value " Artist label " gives one role that is not
  known, "artist label". Give the case a new name.
- `kinds`, "a role value with a comma gives two roles": delete it, because no token of the node has a comma.
- `kinds`, "empty agreed role values permit the name match": use only empty and white space values.
- `kinds`, "other roles in the kind are sorted and unique": "Zine studio" is one role.
- `role_labels`, "other roles are sorted and each appears once": use one role in each value.
- New in `role_labels`, `kinds` and `search_row_type_words`: `["record label", "zine"]` gives "Record label · Zine",
  no known role and the neutral dot.
- The cases with a raw link `rel` or a link `role` of two words, for example "Curator label", do not change.

Add a unit test for `is_backstage` with `["artist label"]`, which gives `true`. Change the unit tests in
`publisher/src/roles.rs` that put two words in one value. If a case in `api/cases/` changes, tell which one.

## Files

- Change: `publisher/src/`, `publisher/cases/publisher-cases.json`, `publisher/tests/publisher_cases.rs` if
  necessary, and the doc comments in `ffi/src/publisher.rs`.
- Do not change `AGENTS.md`, the task files or `.claude/`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Agreed role words | extend | publisher/src/roles.rs | The correction is in this function. |
| Raw `rel` words | reuse | publisher/src/roles.rs | `rel_set` stays the one function for a raw value. |
| Backstage test | extend | publisher/src/kind.rs | It reads the same tokens. |

## Checks

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- Do not run the Swift and Kotlin runners. The main session runs them.
- Put large temporary files in `target/`, not in `/tmp`. Delete your temporary files at the end.
- Do not commit. Write prose in ASD-STE100 (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).

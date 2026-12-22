# Publisher Task 009: The Role Of A Playlist Link Divides Only At Commas

Owners: Stophammer ADR 0049 §6 and Stophammer ADR 0126 item 14. The orchestrator session asked for the correction on
2026-12-21. It is the same defect as in [publisher task 008](publisher-task-008.md), and it needs no decision record.

Status: done.

## Defect

The node gives `confirmed_publisher.role` as a normalized value. In stophammer `81cda44`, `src/query.rs`,
`playlist_publishers_for_feed` copies the `role` of the publisher row. `resolve_role` makes that value from the output
of `normalize_rel`, which joins the roles with ", ". Thus a link with only the role "record label" has no comma.

`curator_rows` applies `rel_set` to this value. `rel_set` divides a value with no comma at white space, so the row
gets the roles "record" and "label".

## Decisions

1. Add the function `normalized_role_values` to `publisher/src/roles.rs`, with `pub(crate)`. It divides a normalized
   role value only at commas. It uses `agreed_role_token` for each part, and it ignores an empty part.
2. Its doc comment says that the input is a role value that the node normalized (Stophammer ADR 0049 §6). It also says
   that a raw `rel` value of a feed uses `rel_set`.
3. `curator_rows` in `publisher/src/curators.rs` uses the new function for `link.role`, and no longer uses `rel_set`.
4. Correct the doc comment of `PlaylistLink::role` in `publisher/src/curators.rs` and of `CuratorPlaylistLink::role`
   in `ffi/src/publisher.rs`: the field is the normalized role value of the link. No signature changes.

## The Input Of Each Caller

| Caller | Field | Input | Function |
| --- | --- | --- | --- |
| `ReleasePublisherRow::agreement` | `publisher_rel` and `music_rel` | Raw | `rel_set` |
| `ReleasePublisherRow::agreed_roles` | `publisher_rel` | Raw | `rel_set` |
| `work_type_word` | `music_rel` | Raw | `rel_set` |
| `curator_rows` | `link.role` | Normalized | `normalized_role_values` |

No other crate of this repository calls `rel_set`.

## Cases

In `publisher/cases/publisher-cases.json`, in the section of the curator rows:

- New: a link with the role "record label" and `role_agreement` "both" gives one role. The label is "Record label",
  the dot is neutral, `role` is null and `roles` is empty.
- "a link role with two words gives two roles": the link role "Curator label" now gives the one role "Curator label"
  and the neutral dot. The node sends small letters, so use "curator label" and give the case a new name.
- "a link role with a comma and a space gives two roles" does not change its result.
- The owner of the new case and the changed case is "Stophammer ADR 0049 §6 and Stophammer ADR 0126 item 14".

Add a unit test of `normalized_role_values` in `publisher/src/roles.rs`: "record label" gives one role, "label, record
label" gives two roles, and "" gives no role.

## Files

- Change: `publisher/src/roles.rs`, `publisher/src/curators.rs`, `publisher/cases/publisher-cases.json` and the doc
  comment in `ffi/src/publisher.rs`.
- Do not change `AGENTS.md`, the task files or `.claude/`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Role token | reuse | publisher/src/roles.rs | `agreed_role_token` trims a part and changes it to small letters. |
| Role value functions | extend | publisher/src/roles.rs | The new function goes next to `rel_set`. |
| Curator rows | extend | publisher/src/curators.rs | The defect is in this caller. |

## Checks

- `cargo fmt --all -- --check`
- `cargo clippy -p musicindex-publisher -p musicindex-ffi --all-targets -- -D warnings`
- `cargo test -p musicindex-publisher -p musicindex-api`
- The main session runs the full gate with the Swift and Kotlin runners.
- Put large temporary files in `target/`, not in `/tmp`. Delete your temporary files at the end.
- Do not commit. Write prose in ASD-STE100 (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).

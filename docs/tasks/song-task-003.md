# Song Task 003: A Text With No Content Is Not A Name

Status: complete.
Owner: HitIt ADR 0075 (`../HitIt/docs/adr/0075-metadata-ownership-and-completeness.md`) for the rule in HitIt. The
orchestrator session selected the rule for lib on 2027-01-02, and no ADR of the suite states it.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Placeholder text | new | `publisher/src/placeholder.rs` | Searched `publisher/src`, `feed/src`, `search/src` and `api/src`. Only `../HitIt/src/metadata.rs` has the rule, and it moves here. |
| Text selection | extend | `api/src/song.rs` | `first_text` ignores such a text. |

## Design

1. Move `source_text_is_placeholder` and its helpers from `../HitIt/src/metadata.rs` (lines 734 to 826) into
   `publisher/src/placeholder.rs`. The public function is `names::is_placeholder_text(text: &str) -> bool`. The result is
   the same for each text. HitIt deletes its copy later. Do not edit `../HitIt`.
2. Make the code smaller where the result stays the same. The function makes no lowercase copy of the remaining text for
   each character, because a description can be long.
3. An empty text and a text of only spaces give `true`, as in HitIt.
4. `first_text` ignores a text when `is_placeholder_text` is true. Its signature does not change.

## Cases

`publisher/cases/placeholder-text.json` has the examples of the HitIt test (`../HitIt/src/metadata.rs` lines 4170 to
4186), and these: "", " ", "..", ".", "<p></p>", "&NBSP;", "&hellip", "...And You Will Know Us", "A...", "!!!" and "….".
Use the result of the HitIt code for each. `api/cases/song-cases.json` gets a track artist "..." with a release artist, a
title "…" and a feed title "...". Each row type has these cases.

## Files

Add `publisher/src/placeholder.rs`, `publisher/cases/placeholder-text.json` and a test file in `publisher/tests/`. Change
`publisher/src/lib.rs`, `publisher/src/names.rs`, `publisher/README.md`, `api/src/song.rs`, `api/cases/song-cases.json`
and `api/README.md`. Change no other file, except a case that changes only because of rule 4. Report each such case.

## Checks

Run `cargo fmt --all --check`, `cargo clippy -p musicindex-publisher -p musicindex-api --all-targets -- -D warnings` and
`cargo test -p musicindex-publisher -p musicindex-api`. Write all prose in ASD-STE100
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Delete your temporary files.

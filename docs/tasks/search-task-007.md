# Search Task 007: No Field Row For An Empty Term

Owner: musicindex ADR 0118 R-QUERY-7 item 4 (a term with no letters gives no row) and ADR 0117 R-CORE-1 (the rule is
in the shared code). The orchestrator session sent this task on 2026-12-23.

Status: done on 2026-12-23. The filters of the apps stay correct, so no app must change at the same time.

The Rust, JavaScript, Swift and Kotlin runners pass. The Rust and JavaScript runners fail on the changed cases with
the code from before this task. The WebAssembly test did not run, because `wasm-bindgen` is not installed here. It
reads only `example_cases`, and this task does not change them.

## Goal

The apps remove the field rows of an empty term. Move that filter into the crate and the browser module.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Field list rows of the crate | extend | search/src/field_list.rs | An empty field name prefix gives no row. |
| Field list rows of the module | extend | search/web/query-text.mjs | `fieldListRows` gets the same rule. |
| Shared cases | extend | search/cases/query-text-cases.json | Each runner reads `cursor_cases`. |

## The Rule

1. When the text from the term start to the cursor is empty, `rows` has no field row. Examples are "", "foo ", "-",
   "foo -" and "haleen" with the cursor at the start.
2. `edit` and `error` do not change.
3. The value rows after `name:` with an empty value do not change, for example `kind:`.

## Files

- `search/src/field_list.rs`: in the arm `CursorPartial::FieldName` of `field_list_rows_with`, give no row for an empty
  prefix. Add the rule to the doc comment of `field_list_rows_with`. Do not change `fields_with_prefix`.
- `search/web/query-text.mjs`: the same change in `fieldListRows` and its head comment.
- `ffi/src/search.rs`: add the rule to the doc comment of `field_list_rows` in one sentence. Change no code.
- `search/cases/query-text-cases.json`, only the section `cursor_cases`, with the same format and indentation:
  - Set `rows` to `[]` in each of the four cases with an empty `edit.text` and field rows: "" with a Library, "" with
    no Library, "haleen " and "kind:single ".
  - After the case "kind:single ", add the cases "-" and "foo -" (cursor at the end) and "haleen" with an empty
    `before`. Each has the Library `present` and `rows` `[]`.
- Do not change a different file. Do not commit. Do not run the Swift or Kotlin scripts.
- Write each comment in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).

## Acceptance

Mechanical:

- `cargo test -p musicindex-search` and `node --test search/tests/query_text_module.test.mjs` pass.
- The Swift and Kotlin runners pass with the changed case file. The main session runs them.
- Without the change of the crate or of the module, its runner fails on the changed cases.

Visual: none.

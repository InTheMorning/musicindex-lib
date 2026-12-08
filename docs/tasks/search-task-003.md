# Task 003: The Text Edit Of A Field List Row

Owner: musicindex ADR 0117 R-CORE-1, and Rainbrook ADR 0042 item 17 for the range.
The orchestrator session sent this task on 2026-12-08. The source is Rainbrook `Core/SearchFields.swift`
`apply(row:to:)` at a20ed59, lines 46 to 59.

## Goal

Move the text edit of the search field panel into the crate `musicindex-search` and the UniFFI binding.

- A field row writes `field.token`.
- A value row writes `value.word` and a space. The value range does not include the field token.
- A name gets escapes and quotes, then a space.
- The new cursor is the start of the range plus the length of the replacement. The crate counts bytes. The binding
  gives UTF-16 units.

## Operator Choices

- Operator choice (parameters): `apply_field_row` takes no library and no plan options, because the range does not
  change with them. The Android session proposed the two parameters.
- Operator choice (quotes): the name uses `quote_field_value`. A name with a backslash and no space or quote gets no
  quotes. The parser reads it back as the same value. Swift also quotes such a name.
- Operator choice (round trip): the Rust test reads back each applied name. The binding exports no parser of a field
  value, so the Swift and Kotlin runners compare the text and the cursor only.
- Operator choice (website): the orchestrator asked on 2026-12-08 for `applyFieldRow` in `search/web/query-text.mjs`,
  because the website field panel has its own quote rule. The website session moves to the function.

## Files

- Read: Rainbrook `Core/SearchFields.swift` at a20ed59.
- Change: `search/src/field_list.rs`, `search/cases/query-text-cases.json`, `search/tests/query_text_cases.rs`,
  `ffi/src/search.rs`, `ffi/tests/swift/search/main.swift`, `ffi/tests/kotlin/search/SearchCases.kt`,
  `search/web/query-text.mjs`, `search/tests/query_text_module.test.mjs`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Field list rows and range | extend | search/src/field_list.rs | Adds `apply_field_row` on the range of `field_list_rows_with`. |
| Field value quotes | reuse | search/src/query.rs | `quote_field_value` gives the escapes and the quotes of a name. |
| Search binding | extend | ffi/src/search.rs | Adds `SearchFieldChoice`, `SearchTextEdit` and `apply_field_row`. |
| Case file | extend | search/cases/query-text-cases.json | Adds `apply_cases`. |
| Swift runner | extend | ffi/tests/swift/search/main.swift | Runs `apply_cases`. |
| Kotlin runner | extend | ffi/tests/kotlin/search/SearchCases.kt | Runs `apply_cases`. |
| JavaScript module | extend | search/web/query-text.mjs | Adds `applyFieldRow` on `fieldListRows`. |
| Module test | extend | search/tests/query_text_module.test.mjs | Runs `apply_cases`. |

## Acceptance Criteria

Mechanical, proved by `cargo test -p musicindex-search`, `ffi/tests/swift/run.sh`, `ffi/tests/kotlin/run.sh` and
`deno test -A search/tests/query_text_module.test.mjs`:

1. `apply_cases` has a field row, a value row and a name.
2. The names include a space, a quote, a backslash, an accent and an emoji.
3. One case has the cursor in the middle of the text.
4. The parser reads back each applied name as the same text value.
5. The crate, the Swift binding, the Kotlin binding and the module give each apply case.

Visual: none.

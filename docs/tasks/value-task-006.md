# Value Task 006: The Text Of A Percent Below 0.05

Status: complete.
Owner: musicindex ADR 0075 R-VALUE-5 item 1, with the operator decision of 2027-01-02.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Percent text | extend | `language/src/number.rs` | `percent` gives the text for `api/`, HitIt and Studio. |
| Cases | extend | `value/cases/percentages-cases.json` | The apps and the website compare their copies with this file. |

## Design

`number::percent(value: f64, language: Language) -> String` keeps its signature.

1. A value above 0 and below 0.05 gives "<", U+00A0 and the text of 0.1: `<\u00a00.1\u00a0%` in English and
   `<\u00a00,1\u00a0%` in French. Use the same `decimal` call for the number.
2. A value from 0.05 keeps the present rule, and 0.05 gives `0.1\u00a0%`.
3. A value of 0 gives `0.0\u00a0%`. Negative zero gives the same text with no sign.

Add one example to the code documentation of `percent`, and write rule 1 in its text.

## Cases

In `percent_text_cases`, change the text of 0.04 and add 0.01, 0.049 and 0.05. In `percent_text_language_cases`, add 0.01
and 0.05 in French. Keep the sequence of the values and the form of the file. Add the new rule to the text of `about`.
Test negative zero in a Rust test of `language/`, because JSON readers do not all keep its sign.

## Files

Change only `language/src/number.rs`, `value/cases/percentages-cases.json` and, for the test of negative zero, a test
in `language/`. `api/cases/boost/routes-cases.json` has one negative zero, and its text loses the sign.

## Acceptance criteria (mechanical)

- The two tests of `api/src/boost/routes.rs` that read the cases pass.
- Negative zero gives `0.0\u00a0%`.

## Checks

Run `cargo fmt --all --check`, `cargo clippy -p musicindex-language --all-targets -- -D warnings` and
`cargo test -p musicindex-language -p musicindex-api -p musicindex-value`. Write all prose in ASD-STE100
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Delete your temporary files.

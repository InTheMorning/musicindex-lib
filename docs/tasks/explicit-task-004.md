# Explicit Task 004: The Live Statement And The Contact Row

Owner: musicindex ADR 0164 R-EXPLICIT-7 and R-EXPLICIT-8 (musicindex `5d678d0`).

## Goal

The crate gives the two apps the statement for live shows and the words of the contact row of the About screen.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| The language texts | extend | `language/texts/en.ftl` | Two more texts. |
| The report module | extend | `api/src/report.rs` | It has the label of the report. |
| The report binding | extend | `ffi/src/report.rs` | It has the binding of the label. |
| The report cases | extend | `api/cases/report-cases.json` | Rust, Swift and Kotlin run them. |

## Work

1. `language/texts/en.ftl` and `language/src/lib.rs`, directly after the report texts:
   - `LiveNotReviewed` => `live-not-reviewed`: "Live shows are not reviewed. A show can have content that its feed does
     not mark as explicit." Write it on one line.
   - `ActionReportConcern` => `action-report-concern`: "Report a Content Concern"
2. `api/src/report.rs` gives `live_statement(language: Language) -> String` and
   `content_concern_label(language: Language) -> String`, in the form of `report_label`. `api/src/lib.rs` exports them.
   The comments name R-EXPLICIT-7 and R-EXPLICIT-8.
3. `ffi/src/report.rs` exports the two functions with `language: String`, in the form of `report_label`.
4. In `api/cases/report-cases.json`, each case gets the keys `live_statement` and `content_concern_label` after
   `label`. Do not change the format of the other lines. `api/tests/report_cases.rs`, `runReportCases` in
   `ffi/tests/swift/api/main.swift` and `runReportCases` in `ffi/tests/kotlin/api/ApiCases.kt` compare them.

## Not in this task

- The report menus do not change.
- The French texts. The French files are empty at this time (ADR 0162 R-LANG-6).
- The address `privacy@musicindex.org`. It is a constant of each app (R-EXPLICIT-6 item 4).

## Acceptance criteria (mechanical)

1. The report cases compare the two texts in Rust, Swift and Kotlin.
2. The other expected values of the report cases do not change.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and
`cargo test -p musicindex-api -p musicindex-language -p musicindex-ffi`. The main session runs the Swift and Kotlin
checks. Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not
commit. Put temporary files of more than 100 MB in `target/`.

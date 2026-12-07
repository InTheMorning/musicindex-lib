# Task 004: The Type Word Of A Release

Owner: musicindex ADR 0122 R-CLIENT-2 and ADR 0080 R-WORD-1. Also: ADR 0117 R-CORE-1 and R-CORE-5. The source is the
task of the orchestrator that the operator approved on 2026-12-07.

## Goal

Add the function `release_type_word` to the module `row_text` of `musicindex-publisher`, and export it in
`musicindex-ffi`. It gives the type word of a release from its stated kind and its track count. A search row, a
release page and a Library release use it. The search row function `search_row_type_word` calls it, so the crate
has one copy of the rule.

## Files

- Read: `publisher/src/row_text.rs`, `search/src/kind.rs`, and `Rainbrook/Core/PageHeader.swift` (`ReleaseTypeWord`)
  and `Rainbrook/Core/BrowserContext.swift` of Rainbrook.
- Change: `publisher/src/row_text.rs`, `publisher/cases/publisher-cases.json`, `publisher/tests/publisher_cases.rs`,
  `ffi/src/publisher.rs`, `ffi/tests/swift/publisher/main.swift`, `ffi/tests/kotlin/publisher/PublisherCases.kt` and
  `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Release kind | reuse | search/src/kind.rs | `ReleaseKind::resolve` and `label` give the kind and its word. |
| Row text module | extend | publisher/src/row_text.rs | The rule moves from the private feed function into the new public function. |
| Case file | extend | publisher/cases/publisher-cases.json | One new section `release_type_words`. |
| Case file test | extend | publisher/tests/publisher_cases.rs | One test for the new section. |
| Publisher binding module | extend | ffi/src/publisher.rs | The new function. |
| Swift case runner | extend | ffi/tests/swift/publisher/main.swift | It runs the new section. |
| Kotlin case runner | extend | ffi/tests/kotlin/publisher/PublisherCases.kt | It runs the new section. |

## Where Rainbrook And The Crate Do Not Agree

- With no stated kind, `ReleaseTypeWord` of Rainbrook gives "Release". The crate uses the track count: one track
  gives "Single", and each other count gives "Album".
- With no stated kind and no count, the crate gives no word (ADR 0080 R-WORD-1 items 2 and 7).
- `ReleaseTypeWord` reads "album", "ep" and "single". The crate reads the stated kind with no case and with no white
  space at its ends.

## Acceptance Criteria

Mechanical, proved by `cargo test -p musicindex-publisher`, `ffi/tests/swift/run.sh`, `ffi/tests/kotlin/run.sh` and
the gate of `project-baseline`:

1. `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt -- --check` pass in the
   workspace.
2. The section `release_type_words` exists. The Rust test, the Swift runner and the Kotlin runner run each case. The
   two scripts exit with status 0.
3. The cases of `search_row_type_words` do not change, and they pass.
4. When one expected value of the new section changes, the Rust test and the two runners fail. The main session does
   this check.

Visual: none in this repository.

## Open Points

- Rainbrook keeps `ReleaseTypeWord` until it calls the function.

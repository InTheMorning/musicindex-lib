# Task 045: Remove The App Name Rules

Owner: musicindex ADR 0145 R-ABOUT-6 (musicindex `d4be518`). This task is the last step of item 4 of that rule.
[Task 044](api-task-044.md) is the first step.

Source: a message from the orchestrator session on 2026-12-16. Rainbrook `75012ef` and Rainbrook for Android
`caac9b9` do not call the app name rules. The orchestrator ran the gate of each app on a clean copy.

Status: done on 2026-12-16.

## Goal

Remove the app name rules of the boost settings and their binding functions. The two phone apps no longer call them.

## Files

- Read: the ADR above, [task 044](api-task-044.md), `api/src/boost/settings.rs` and `ffi/src/boost.rs`.
- Change: `api/src/boost/settings.rs`, `ffi/src/boost.rs`, `api/tests/boost_cases.rs`,
  `api/cases/boost/settings-cases.json`, `ffi/tests/swift/boost/main.swift`, `ffi/tests/kotlin/boost/BoostCases.kt`
  and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Boost settings rules | extend | api/src/boost/settings.rs | Three rules are removed. |
| Boost binding | extend | ffi/src/boost.rs | Three binding functions are removed. |
| Boost settings cases | extend | api/cases/boost/settings-cases.json | The steps of the removed rules are removed. |

## Design

1. Remove `edit_app_name`, `stored_app_name` and `app_name` of `boost::settings`.
2. Remove `boost_edit_app_name`, `boost_stored_app_name` and `boost_app_name` of the binding.
3. Remove each case step with the operation `edit_app_name`, `stored_app_name` or `app_name`, and each case with no
   step after that. The Rust, Swift and Kotlin runners no longer read these operations.
4. These stay: `BoostSender.app_name`, `DEFAULT_APP_NAME`, `boost_default_app_name` and
   `BoostSettingsConstants.default_app_name`. The cases `constants` and `default_app_name` continue to test the
   default name.

## Open

None.

## Acceptance criteria

Mechanical:

1. No code in this repository names the removed rules or the removed binding functions.
2. The gate passes with Rust 1.99.1: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace`, and the Swift and Kotlin runners.
3. `scripts/check-rust-version.sh` passes.

Visual: none.

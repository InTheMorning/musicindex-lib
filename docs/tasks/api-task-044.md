# Task 044: Mark The App Name Rules For Removal

Owner: musicindex ADR 0145 R-ABOUT-6 (musicindex `d4be518`). This task is step 1 of item 4 of that rule.

Source: a message from the orchestrator session on 2026-12-16.

Status: done on 2026-12-16.

## Goal

ADR 0145 removes the **App name** setting of the two phone apps. musicindex-lib marks the app name rules for removal
first. Each app then stops the calls and pins the new revision. Then musicindex-lib removes the rules.

## Files

- Read: the ADR above, `api/src/boost/settings.rs`, `ffi/src/boost.rs` and `api/tests/boost_cases.rs`.
- Change: `api/src/boost/settings.rs`, `ffi/src/boost.rs`, `api/tests/boost_cases.rs` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Boost settings rules | extend | api/src/boost/settings.rs | Three rules get the `deprecated` attribute. |
| Boost binding | extend | ffi/src/boost.rs | Three binding functions get a note in their doc comment. |

## Design

1. `edit_app_name`, `stored_app_name` and `app_name` get `#[deprecated]` with a note that names ADR 0145 R-ABOUT-6.
2. The binding functions `boost_edit_app_name`, `boost_stored_app_name` and `boost_app_name` get the note in their
   doc comment. UniFFI copies the doc comment into the Swift and Kotlin bindings. A `deprecated` attribute on an
   exported function also warns in the code that UniFFI generates, and the gate denies warnings.
3. The calls that stay get `#[expect(deprecated)]` with a reason. The boost cases continue to test the rules.
4. The crate example of `boost::settings` uses `cut_name`, not `app_name`.
5. The boost record keeps `DEFAULT_APP_NAME` ("Rainbrook").

## Open

None.

Operator choice (orchestrator session, 2026-12-16): `BoostSender.app_name` stays. It carries the fixed name
`DEFAULT_APP_NAME` in the boost record. R-ABOUT-6 removes only the setting and its edit and store functions. The
orchestrator asks the `website` session to make the ADR text exact.

## Acceptance criteria

Mechanical:

1. The gate passes: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and the Swift and
   Kotlin runners. A new call to a deprecated rule fails clippy with `-D warnings`.

Visual: none.

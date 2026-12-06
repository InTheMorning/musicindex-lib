# Task 001: The Relay Client Crate

Owner: musicindex ADR 0117 R-CORE-1 and R-CORE-5. The rules of the subject are in the Rainbrook ADRs that the
Swift code cites. The design is [the relay client plan](../plans/relay-client-plan.md). The source is the brief
`research_notes/client-apps/relay-events-move-brief.md` at musicindex-research commit 83624fc, Step 1.

## Goal

Port eight Swift files of Rainbrook to the new crate `musicindex-relay-client` in `relay-client/`. Write the case
files from the Swift tests, and a Rust test that runs each case file. The crate has no network call, no thread,
no timer and no async runtime.

## Files

- Read: `docs/plans/relay-client-plan.md`, the Swift sources at Rainbrook commit b92c9bb in
  `~/build/xcode/rainbrook/Rainbrook/Core`: `RelayEvent.swift`, `RelayEventChange.swift`, `LiveValue.swift`,
  `SocketIOSongKeys.swift`, `EventStreamClient.swift`, `SocketIOEventClient.swift`, `EventStreamParser.swift`,
  `EngineIOPacket.swift`. Read the test files of the case table of the plan in
  `~/build/xcode/rainbrook/Tests/RainbrookCoreTests`.
  Read `publisher/` of this repository as the example of a crate with a case file and its test.
- Change: `Cargo.toml` (the workspace members), `relay-client/Cargo.toml`, `relay-client/src/*.rs`,
  `relay-client/cases/*.json`, `relay-client/tests/*.rs`. Do not change `ffi/`, `AGENTS.md` or a different crate.
  Do not change a file in a different repository.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| JSON reader | reuse | publisher/Cargo.toml | `serde_json` of the workspace. |
| URL parser | reuse | fetch-guard/Cargo.toml | The `url` crate of the workspace. |
| Case file test | reuse | publisher/tests/publisher_cases.rs | The same form: read the file, run each case, list each difference. |
| Relay client crate | new | relay-client | Searched musicindex-lib (all crates), HitIt `src/broadcast` and the relay: no Rust SSE, Engine.IO or Socket.IO client exists. `value/` has no payable destination rule. |

## Rules For The Port

- Follow the plan for the module names, the API form, the inputs, the commands, the tokens and the transition
  rules. Write a client case for each transition rule, and a case for each URL item of the plan. If the plan
  cannot give a behavior of the Swift code, stop and report the behavior and the Swift line. Do not select a
  different API.
- Keep each rule of the Swift code. Keep the error kinds of `RelayEvent` (scheme, path, event identifier). Do
  not copy the shown error text. It stays in the app.
- Each public item has a doc comment that names the Rainbrook ADR of the Swift comment.
- Use the skill `/home/citizen/.agents/skills/rust-skills/rust-dev/SKILL.md` for the Rust style.
  The crate has the lint set of `publisher/Cargo.toml`.
- Each case has `name`, `owner` and `source`. `owner` is the Rainbrook ADR. `source` is the Swift test name.
  Give each Swift test of the test files in the case table of the plan one case or more. When a test cannot become a case, add it to the
  list in the report with the reason.
- A client case has a configuration and a list of steps. Each step has one input and the full list of commands
  that the input gives, in sequence. The test compares the full list.
- The test of each case file fails when a section of the file is empty.
- Write each comment and the report in Simplified Technical English. The skill is
  `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Do not commit. The main session reads the diff, runs the checks and makes the commit.

## Acceptance Criteria

Mechanical, proved by `cargo test -p musicindex-relay-client` and the gate of `project-baseline`:

1. `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt -- --check` pass in
   the workspace.
2. Each of the eight case files of the plan exists, and its test runs each case.
3. When one expected value in a case file changes, the test of that file fails. The main session does this check.
4. The report gives the case count of each file, and the list of Swift tests with no case and the reason.

Visual: none.

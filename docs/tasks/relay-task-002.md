# Task 002: The Relay Client In The Binding

Owner: musicindex ADR 0117 R-CORE-3 and R-CORE-5 item 2. The design is
[the relay client plan](../plans/relay-client-plan.md). [Task 001](relay-task-001.md) made the crate
`musicindex-relay-client` and its case files.

## Goal

Expose the relay client subject in `musicindex-ffi`. The Swift and the Kotlin binding tests run the case files
of the subject that the binding exposes.

## Files

- Read: `docs/plans/relay-client-plan.md`, `relay-client/src/*.rs`, `relay-client/cases/*.json`,
  `relay-client/tests/*.rs`, `ffi/src/lib.rs`, `ffi/src/publisher.rs` (the example of a module), `ffi/tests/swift/`
  and `ffi/tests/kotlin/`.
- Change: `ffi/Cargo.toml`, `ffi/src/lib.rs`, `ffi/src/relay.rs` (new), `ffi/tests/swift/run.sh`,
  `ffi/tests/swift/relay/main.swift` (new), `ffi/tests/kotlin/run.sh`, `ffi/tests/kotlin/relay/RelayCases.kt`
  (new). Do not change `relay-client/`. If the crate must change, stop and report the reason.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Binding crate | extend | ffi/src/lib.rs | Adds the module `relay`. |
| Swift case runner | extend | ffi/tests/swift/run.sh | Adds the run of `relay/main.swift`. |
| Kotlin case runner | extend | ffi/tests/kotlin/run.sh | Adds the run of `relay/RelayCases.kt`. |
| Relay client crate | reuse | relay-client | The binding module only changes the types (R-CORE-1). |

## Rules

- The module `ffi/src/relay.rs` only changes the types. It has no rule of its own. Give each binding type the
  prefix `Relay` when the name is not clear without it.
- Each client machine is a UniFFI object with one method `handle(input) -> Vec<Command>`. The object keeps the
  machine in a `Mutex`. `SocketIoSongKeys` is a UniFFI object with the methods of the crate type.
- The Swift runner and the Kotlin runner run each case file of the plan with "Yes" in the column "Binding
  runners". They compare the full command list of each step. They fail when a section of a file is empty.
- Each runner prints one line for each case file with its case count, in the form of the other runners.
- Use the skill `/home/citizen/.agents/skills/rust-skills/rust-dev/SKILL.md` for the Rust code.
- Write each comment and the report in Simplified Technical English. The skill is
  `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Do not commit. The main session reads the diff, runs the checks and makes the commit.

## Acceptance Criteria

Mechanical, proved by `ffi/tests/swift/run.sh`, `ffi/tests/kotlin/run.sh` and the gate of `project-baseline`:

1. `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt -- --check` pass in
   the workspace.
2. The two scripts exit with status 0. The relay case count of each file is the same in Swift, Kotlin and Rust.
3. When one expected value in a relay case file changes, the two scripts fail. The main session does this check.

Visual: none.

# Task 001: The Read Of The Node Options As A Model

Owner: musicindex ADR 0125 R-API-4 items 1, 2 and 4, and R-VIEW-3 (musicindex commit `21563bf`).
musicindex ADR 0117 R-CORE-1 puts the rule in this crate. The orchestrator session accepted this form on 2026-12-31.

Do this task only after the commit of `docs/tasks/transport-repeat-task-001.md`.

## Goal

Each phone app has its own read of `/v1/node/capabilities`. After a failed read, `node_options` gives the same value as
for a node with no capability. The app then shows an available feature as "not available".

A new model does this read, with the repeat, the pause and the read at resume of the lists. An app can tell a failed read
from a node that does not have the capability.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Request state | reuse | `api/src/request.rs` | `PagedRequest` and `Requests` have the 429 pause, the repeat and the resume. |
| Node options | extend | `api/src/node_options.rs` | It has the URL and the parse function. |
| Binding of the lists | extend | `ffi/src/api.rs` | It has `NodeOptions`, `ListEffect` and `ReadFailure`. |
| Case file of the options | extend | `api/cases/node-options-cases.json` | The new cases use the same options view. |
| `NodeOptionsRead` | new | `api/src/node_options.rs` | Searched `api/src`, `node/src` and `ffi/src`. No model does this read. |

## Read

- `/home/citizen/.agents/skills/asd-ste100/SKILL.md` for the prose of the comments.
- The files of the table, `api/src/artist_names.rs` as the example of a small model, and the case runners.

## Change

### `api/src/node_options.rs`

```rust
pub enum NodeOptionsEvent {
    Open, Refresh,
    Response { request, status, retry_after, body, now_ms },
    NetworkFailed { request, .. }, Clock { now_ms }, AppPaused, AppResumed { now_ms }, Closed,
}
pub enum NodeOptionsState { Idle, Loading, Known, Failed { text: String, failure: ReadFailure } }
pub struct NodeOptionsView { pub options: Option<NodeOptions>, pub state: NodeOptionsState, pub is_reading: bool }
```

- Use the same fields for the shared events as the list events have.
- `NodeOptionsRead::new(base_url)`, `update(event) -> Vec<ListEffect>` and `view(language) -> NodeOptionsView`.
- `Open` sends the read when no options are known and no read is open or waiting. It also sends a new read after a failure.
- `Refresh` sends the read when no read is open or waiting, also when the options are known.
- Only a status 200 with a JSON object as the body gives known options. `node_options` then parses that body, so a missing
  `capabilities` list still gives the default options. Implement `Page` for a small type that holds the JSON object, and
  use `Requests::response`. Do not write a second copy of the 429 rule or of the parse.
- `options` is `None` until a read succeeds. `options` is not `None` only in the state `Known`.
- A failed refresh keeps the known options and the state `Known`. At resume, a refresh that failed from a transport error
  is sent again.
- `is_reading` is `true` while a read is open or waits. Thus an app can wait for the end of a refresh.
- `Closed` stops the read and ignores its late answer. It keeps the known options. After `Closed`, `AppResumed` and
  `Clock` send nothing. A later `Open` or `Refresh` works.
- Keep `node_options` and `node_options_url`. Their behavior does not change. Export the new types at the crate root.

### Binding and tests

- `ffi/src/api.rs`: the object `NodeOptionsRead` and the types for its event, state and view, in the form of the other
  models. A binding only changes types.
- Add shared cases to `api/cases/node-options-cases.json` with a marker that selects the model, and run them in the Rust,
  Swift and Kotlin runners. Compare the effects and the full view after each event. The present cases do not change.
- Conditions for the cases:
  - a good answer gives `Known` with one request;
  - a 200 with no capability gives `Known`, and not `Failed`;
  - one transport error and then a good answer gives `Known` with two requests;
  - two transport errors give `Failed` with `transport` and no options;
  - a 404, a 200 with invalid JSON and a 200 with a JSON list give one request and `Failed` with `answer`;
  - resume after a transport failure sends the read with its own repeat, and resume after a 404 sends nothing;
  - a transport error in the background sends the repeat only at resume;
  - `Open` in the background sends the read at resume;
  - a 429 gives the wake effect, and the read goes out after the pause;
  - a second `Open` or `Refresh` during a read, and `Open` with known options, send nothing;
  - `Open` after a failure sends the read;
  - `Refresh` replaces the options, and a failed refresh keeps them, also with a later resume;
  - `Closed` and then a late answer, a late `NetworkFailed` and `AppResumed` give no effect and no options.

Do not change other source files. Do not commit. Put no file of more than 100 MB in `/tmp`.

## Checks

Mechanical:

- In `api` and `ffi`: `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test`.
- `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`, if the sandbox can run them. Report each check that did not run.
- The main session runs `scripts/check-library-size.sh`. The limit is 13,500,000 bytes.

Visual: none in this repository. The phone app sessions do the check on a phone.

# Node Task 002: The Relay Base Of A Node

Owner: musicindex ADR 0157 R-NODE-2, R-NODE-4, R-NODE-5 items 2 and 4 and R-NODE-8 item 2, at musicindex commit
`63fb0cc`. The orchestrator session sent the task on 2026-12-21. HitIt uses the relay base for a live item that it
makes. A listener app still gets the relay address from the feed or the index (R-NODE-8 item 1).

Status: done.

## Decisions

1. `ServiceList` gets `pub relay: Option<String>`. The list field `relay` is optional and has the form of R-NODE-2
   item 3, so `check_base` checks it. A `null` value is no field. A bad value gives
   `ServiceListError::Base { service: Service::Relay, .. }`. The list version stays `1` (R-NODE-2 item 4).
2. `Service` gets the variant `Relay`, after `Lyrics`.
3. `Overrides` gets `pub relay: Option<String>`, with the rules of the other overrides (R-NODE-4). A bad relay
   override gives `ServicesError::Override { service: Service::Relay, .. }`. The function checks the overrides in the
   sequence index, image cache, lyrics, relay.
4. `Services` gets `pub relay: String`. It is the relay override, else the list field `relay`, else the index base.
   Main session choice, 2026-12-21: the index base here is the index base of the result, so an index override also
   gives the relay base when no relay base is set. A node with no list, or a list with no `relay`, thus gives the
   same relay base as the index base.
5. The binding `ffi/src/node.rs` copies each change. The Swift runner `ffi/tests/swift/node/main.swift` and the Kotlin
   runner `ffi/tests/kotlin/node/NodeCases.kt` compare the relay of each list and services case.
6. The case file `node/cases/node-cases.json`. Each `list` and `services` result gets the key `relay`. Add cases:
   - A list with a good `relay`, a list with `relay: null`, a list with a bad `relay` and a list with a `relay` that
     is a number.
   - A node with no list: the relay base is the node address.
   - A list with no `relay`: the relay base is the index base of the list.
   - A relay override with a list, a relay override with no list, an empty relay override and a bad relay override.
   - An index override with no relay base: the relay base is the index override.
7. The JavaScript module of `feed/web/` does not change.

## Files

- Change: `node/src/lib.rs`, `node/cases/node-cases.json`, `node/tests/node_cases.rs` if it needs a change,
  `ffi/src/node.rs`, `ffi/tests/swift/node/main.swift`, `ffi/tests/kotlin/node/NodeCases.kt`.
- Do not change other files. Do not change `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Service list and service bases | extend | node/src/lib.rs | The relay field, override and base. |
| Node binding | extend | ffi/src/node.rs | The new fields and the variant. |
| Node case file | extend | node/cases/node-cases.json | The relay cases. |

## Checks

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `ffi/tests/swift/run.sh`, and after it `ffi/tests/kotlin/run.sh`. Do not run the two at the same time.
- Put large temporary files in `target/`, not in `/tmp`. Delete your temporary files at the end.
- Do not commit. Write prose in ASD-STE100 (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).

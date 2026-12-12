# Task 005: The Relay Event Of A Live Item

Owner: Rainbrook ADR 0032 items 13 to 15 and rule 3, and relay ADR 0015 R-MI-2. Also: musicindex ADR 0117 R-CORE-1,
and ADR 0121 R-IO-1 and R-IO-3. The orchestrator sent this task on 2026-12-11 as parity step 4.

## Goal

Rainbrook for Android cannot play the live value of a station from a feed. Only Swift has the rules that give a
relay event from the live values. Move these Swift rules into `relay-client/src/live_item.rs`, with
`select_live_value` and `parse_live_item_document`:

- `LiveItemEvent.plan(values:)` in `~/build/xcode/rainbrook/Rainbrook/Core/LiveItemEvent.swift` line 26.
- `LiveItemEvent.resolve(status:body:documentURL:fallback:)` (line 51) with `isEventNotFound` (line 82).
- `LiveItemEvent.event(document:)` (line 62) and the private `event(uri:)` (line 78).
- `LiveSourceSelection.decide(status:body:)` in `Rainbrook/Core/LiveSourceSelection.swift` line 7.

The async adapter `resolve(document:fallback:fetcher:)` (line 39) and the protocol `DocumentFetching` stay in Swift.
The app fetches the document and gives the status, the body and the URL after each redirect.

## Files

- Read: the two Swift files above, `relay-client/src/live_item.rs`, `relay-client/src/event.rs`,
  `relay-client/tests/relay_cases.rs`, `ffi/src/relay.rs`, `ffi/tests/swift/relay/main.swift` and
  `ffi/tests/kotlin/relay/RelayCases.kt`.
- Change: `relay-client/src/live_item.rs`, `relay-client/cases/live-item-cases.json`,
  `relay-client/tests/relay_cases.rs`, `ffi/src/relay.rs`, `ffi/tests/swift/relay/main.swift` and
  `ffi/tests/kotlin/relay/RelayCases.kt`.
- Do not change `AGENTS.md`. The main session changes it.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Live item module | extend | relay-client/src/live_item.rs | It has `select_live_value` and `parse_live_item_document`. The new functions use them. |
| Relay address parser | reuse | relay-client/src/event.rs | `parse_relay_event` gives the `RelayEvent` of a `socket.io` uri. |
| URL parser | reuse | relay-client/Cargo.toml | The crate `url` replaces Swift `URL(string:)`. |
| JSON reader | reuse | relay-client/Cargo.toml | `serde_json` replaces `JSONSerialization`. |
| Live item case file | extend | relay-client/cases/live-item-cases.json | Four new sections. The file stays one case file. |
| Case file test | extend | relay-client/tests/relay_cases.rs | The test of the case file reads the new sections. |
| Relay binding module | extend | ffi/src/relay.rs | It already exports `RelayEvent`, `select_live_value` and `parse_live_item_document`. |
| Swift case runner | extend | ffi/tests/swift/relay/main.swift | It runs the new sections. |
| Kotlin case runner | extend | ffi/tests/kotlin/relay/RelayCases.kt | It runs the new sections. |

## Design

1. `LiveSource { Relay, SocketIo }` is the source of `LiveSourceSelection`.
2. `LiveItemEvent { event: RelayEvent, source: Option<LiveSource> }`. `None` means that rule 3 selects the source.
3. `LiveItemPlan`: `None`, `Event(LiveItemEvent)` or `Document { url: String, fallback: Option<LiveItemEvent> }`.
4. `plan_live_item(values: &[LiveValueTag]) -> LiveItemPlan` does what Swift `plan(values:)` does:
   - No selected value gives `None`.
   - The fallback is the event that `parse_relay_event` gives for the first `socket.io` value in feed sequence. When
     that uri does not parse, there is no fallback. Its `source` is `None`.
   - A selected `socket.io` value gives `Event(fallback)`, or `None` when there is no fallback.
   - A selected `musicindex` value gives `Document` with the selected uri when `url::Url::parse` reads it. Else it
     gives `Event(fallback)`, or `None`.
5. `resolve_live_item_document(status: u16, body: &[u8], document_url: &str, fallback: Option<LiveItemEvent>)
   -> Option<LiveItemEvent>`:
   - Status 404 with a body that is a JSON object whose `error` is the string `event_not_found` gives `None`.
   - Status 200 with a UTF-8 body that `parse_live_item_document` reads, and for which `live_item_event` gives an
     event, gives that event.
   - Each other answer gives the fallback.
6. `live_item_event(document: &LiveItemDocument) -> Option<LiveItemEvent>` does what Swift `event(document:)` does.
   `parse_relay_event` reads `socket_io_url`. Its event id must be equal to the document `event_id`, else `None`.
   The event is reserved when the document has a display URL and a display events URL. A reserved event has the
   form `LiveItems` and the source `Relay`. An other event has the form `EventQuery` and the source `SocketIo`.
   Copy each field as the Swift initializer does.
7. `decide_live_source(status: Option<u16>, body: Option<&[u8]>) -> LiveSource`: no status or no body gives
   `Relay`. A body that `serde_json` reads as a JSON value, a fragment included, gives `Relay`. Else `SocketIo`.
8. Binding: export the four functions with these names in `ffi/src/relay.rs`, with the records `LiveItemEvent`
   and the enums `LiveItemPlan` and `LiveSource`. Use the binding `RelayEvent` and `LiveItemDocument` that exist.
9. No function has a path to a panic from an input that the app can give (R-IO-3).

## Cases

Add four sections to `relay-client/cases/live-item-cases.json`: `plans`, `resolves`, `events` and `decisions`.
Each case has `name`, `owner` and `source`. The owner is Rainbrook ADR 0032 item 13, 14 or 15, rule 3, or relay
ADR 0015 R-MI-2. The source is the Swift file and line. The cases cover at least:

- `plans`: no value, a `socket.io` value, a `socket.io` value that `parse_relay_event` refuses, a `musicindex` value
  with a fallback, a `musicindex` value with no fallback, and a `musicindex` value with a uri that the URL parse
  refuses.
- `resolves`: a 404 with `event_not_found`, a 404 with a different body, a 200 that parses, a parse failure with a
  fallback and with no fallback, a body that is not UTF-8, and a 500 status.
- `events`: a reserved event, a Socket.IO event, and an event id that is not equal.
- `decisions`: no status, no body, a JSON object, a JSON fragment and a body that is not JSON.

The Rust test, the Swift runner and the Kotlin runner read each new section. Add the section names to the lists of
the two runners.

## Checks

Mechanical:

1. `cargo test -p musicindex-relay-client` passes and runs each new section.
2. `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh` pass and run each new section.
3. `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt -- --check` pass in the
   workspace.
4. `cargo tree -p musicindex-relay-client` shows no HTTP client.

## Rules For The Delegate

- Write prose in Simplified Technical English. Read `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Do not commit. Leave the change in the working tree and report it.
- Do not make an architecture decision. If the design does not fit the code, stop and report.
- Write the result below: what changed, the checks and their output, and each difference from Swift.

## Result

Implemented on 2026-12-11.

The live item module gives the plan, the document response event, the document event and the source selection.
The binding exports the four functions, `LiveItemEvent`, `LiveItemPlan` and `LiveSource`.
The existing live item case file has 40 new cases in `plans`, `resolves`, `events` and `decisions`.
The Rust, Swift and Kotlin runners read all six sections, with 69 cases in total.

The change extends the live item module, the case file, the Rust test, the relay binding and the Swift and Kotlin binding runners.
It reuses the live value selection, the document parser, the relay address parser, `url` and `serde_json`.
It adds no dependency or new base component.
The app owns the network call and the asynchronous adapter.

Differences from Swift follow the task design:

- The plan uses `url::Url::parse` and stores the selected URI as text.
  Swift uses `URL(string:)` and stores a Foundation URL.
  Rust refuses relative URLs, which Foundation can accept.
  The existing URL parsers can also give different URL normalization results.
- Status values use `u16` and optional `u16`, as specified. Swift uses `Int` and optional `Int`.
- JSON reads use `serde_json`, as specified. Foundation uses `JSONSerialization`.
  Their accepted encodings, number ranges and nesting limits can be different.
  The source selection accepts JSON fragments.
- UniFFI uses the named field `value` for the event variant.
  The Rust core keeps the specified tuple variant.

Checks:

| Command | Result and output |
| --- | --- |
| `cargo test -p musicindex-relay-client -- --nocapture` | Passed. `Rust: 69 cases of live-item-cases.json`. All 12 integration tests and four documentation tests passed. |
| `ffi/tests/swift/run.sh` | Passed. `Swift binding: 69 cases of live-item-cases.json pass.` |
| `ffi/tests/kotlin/run.sh` | Passed. `Kotlin binding: 69 cases of live-item-cases.json pass.` |
| `cargo build` | Passed with exit status 0. |
| `cargo test` | Passed. All workspace tests passed. |
| `cargo clippy --all-targets -- -D warnings` | Passed with exit status 0. |
| `cargo fmt -- --check` | Passed with no output. |
| `cargo tree -p musicindex-relay-client` | Passed. The direct dependencies are `serde_json` and `url`. The tree has no HTTP client. |
| `git diff --check` | Passed with no output. |
| Base component guard | Passed with no output. |

The STE checker examined the task result and the new Rust documentation.
Its remaining findings name technical terms: event, case and base component.
These terms keep their technical meanings. No full STE compliance claim applies.

## Review

The main session read the diff and ran the checks again. Design item 4 first had a defect: it permitted a later
`socket.io` value as the fallback. Swift uses only the first `socket.io` value. The main session corrected the design,
the code and the two plan cases that showed the defect. Now the fallback agrees with Swift.

Checks of the main session after the correction: `cargo build`, `cargo test`,
`cargo clippy --all-targets -- -D warnings`, `cargo fmt -- --check`, `ffi/tests/swift/run.sh` and
`ffi/tests/kotlin/run.sh` passed. Each runner reads 69 cases of `live-item-cases.json`.

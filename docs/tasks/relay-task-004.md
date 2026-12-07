# Task 004: The Live Value Of A Live Item And Its Discovery Document

Owner: Studio ADR 0323 item 4 (musicindex-studio fb510ee) and relay ADR 0015 R-MI-1 to R-MI-4
(musicindex-live-relay 0f8b5f5). Also: musicindex ADR 0117 R-CORE-1, and ADR 0121 R-IO-1 and R-IO-3. The source is the routing file
`research_notes/Live RSS metadata delivery paths/studio-adr-0323-routing.md` in musicindex-research.

## Goal

Give the client apps one selection of the live value and one parser of the `musicindex` discovery document:

- `select_live_value`: from the list of `podcast:liveValue` values in the sequence of the feed, the first
  `musicindex` value, else the first `socket.io` value, else no value.
- `parse_live_item_document`: from the body and the URL of the document, the event id and each resolved URL
  (RFC 3986 §5). The function makes no network call. The app fetches the document.

Export the two functions in `musicindex-ffi`. The Rust test and the Swift and Kotlin runners run the new case file.

## Files

- Read: relay ADR 0015 and Studio ADR 0323, `relay-client/src/event.rs`, `ffi/src/relay.rs` and the relay runners.
- Change: `relay-client/src/live_item.rs` (new), `relay-client/src/lib.rs`, `relay-client/cases/live-item-cases.json`
  (new), `relay-client/tests/relay_cases.rs`, `ffi/src/relay.rs`, `ffi/tests/swift/relay/main.swift`,
  `ffi/tests/kotlin/relay/RelayCases.kt`, `ffi/tests/swift/run.sh` (only the comment) and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Relay address parser | reuse | relay-client/src/event.rs | `parse_relay_event` reads a `musicindex` uri in the form `/v1/liveitems/{id}`. The app uses it for the address, not for the document. |
| URL resolver | reuse | relay-client/Cargo.toml | The crate `url` resolves each reference with `Url::join`. |
| Case file test | extend | relay-client/tests/relay_cases.rs | One test for the new case file. |
| Relay binding module | extend | ffi/src/relay.rs | The two functions, their records and their error. |
| Swift case runner | extend | ffi/tests/swift/relay/main.swift | It runs the new case file. |
| Kotlin case runner | extend | ffi/tests/kotlin/relay/RelayCases.kt | It runs the new case file. |
| Live item module | new | relay-client/src/live_item.rs | Searched relay-client/src, stream/src and ffi/src. No crate selects a live value or reads the discovery document. |

## Rules

- Each case has `name`, `owner` and `source`. The owner is Studio ADR 0323 item 4 for a selection, and relay ADR
  0015 R-MI-2 or R-MI-3 for a document.
- No function of the crate or the binding has a path to a panic from an input that the app can give (R-IO-3).

Operator choice (the session selected it, open for the operator): the module is in the crate
`musicindex-relay-client`, because that crate already reads the relay addresses. The placement stays in one
crate under ADR 0117 R-CORE-1, so no new record is necessary.

Operator choice (the session selected it, open for the operator): these points of the two functions:

- The protocol is read with no case and with no white space at its ends.
- A value with an empty `uri` is not a value.
- Each resolved URL must be HTTPS and must have a length of 65,536 bytes or less. The function does not compare the
  origin of a URL with the origin of the document.
- The function does not compare the `event_id` of the document with the event id in the document URL.
- A `version` that is not a whole number is a field error. A whole number other than 1 is a version error.
- A missing display field or a `null` display field is no display URL.

## Acceptance Criteria

Mechanical, proved by `cargo test -p musicindex-relay-client`, `ffi/tests/swift/run.sh`,
`ffi/tests/kotlin/run.sh` and the gate of `project-baseline`:

1. `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt -- --check` pass in the
   workspace.
2. The file `relay-client/cases/live-item-cases.json` has the sections `selections` and `documents`. The Rust test,
   the Swift runner and the Kotlin runner run each case. The two scripts exit with status 0.
3. When one expected value in each section changes, the Rust test and the two runners fail. The main session does
   this check.

Visual: none in this repository.

## Open Points

- The app must give the URL of the response after each redirect as `document_url`.
- `Url::join` uses the WHATWG rules. A resolver of Foundation can give a different result for an unusual reference.
- A `404` with `event_not_found` is not a document. The app does not call the parser for it, and uses the static
  `podcast:value` (R-MI-2).
- Rainbrook and the Android client app do not call the functions yet.

# Relay Task 006: The Order Of The Live Values And Two More Address Forms

Owner: musicindex ADR 0150 R-LIVEORDER-1 and R-LIVEORDER-2
(`~/build/musicindex/docs/adr/0150-a-client-tries-each-media-source-and-each-live-value-in-order.md`). The form of
the code is musicindex ADR 0121: no network call, no clock and a step function.

Source: a message from the orchestrator session on 2026-12-18. The evidence is
`research_notes/alternate-sources/README.md` in `~/build/musicindex-research`.

Status: done.

## Goal

A client tries each usable live value of a live item in a fixed order, and changes to the next value after three
failed connections in a row. `parse_relay_event` also reads the thesplitkit share link and a Socket.IO server with no
event.

## Rules For The Delegate

- Read `/home/citizen/.agents/skills/asd-ste100/SKILL.md` and write each doc comment and each case text in STE.
- Do not commit. Leave the change in the working tree.
- Change only the files in "Files". Do not change `AGENTS.md`, `feed/`, `fetch/`, `api/`, `ffi/src/feed.rs` or the
  feed runners. A different run changes them at the same time.
- Put temporary files in `$TMPDIR` and delete them at the end. Use `target/` for build output.
- Keep each public function that exists now, with the same signature. `plan_live_item`, `select_live_value`,
  `resolve_live_item_document` and `live_item_event` keep their results for each existing case. The callers in
  Rainbrook and Rainbrook for Android move later.

## Files

- Read: the ADR above, `relay-client/src/event.rs`, `relay-client/src/live_item.rs`, `relay-client/src/change.rs`,
  `relay-client/src/socket_io.rs`, `ffi/src/relay.rs`, the relay tests in `relay-client/tests/`,
  `relay-client/cases/relay-event-cases.json`, `relay-client/cases/live-item-cases.json`,
  `ffi/tests/swift/relay/main.swift` and `ffi/tests/kotlin/relay/RelayCases.kt`.
- Change: `relay-client/src/event.rs`, `relay-client/src/live_item.rs`, `relay-client/src/lib.rs` if an export
  changes, the relay tests in `relay-client/tests/`, `relay-client/cases/relay-event-cases.json`,
  `relay-client/cases/live-item-cases.json`, `ffi/src/relay.rs`, `ffi/tests/swift/relay/main.swift` and
  `ffi/tests/kotlin/relay/RelayCases.kt`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Relay address | extend | relay-client/src/event.rs | `parse_relay_event` reads two more forms. |
| Live value plan | extend | relay-client/src/live_item.rs | `plan_live_values` and `LiveValueRotation` give the order and the change. |
| Relay binding | extend | ffi/src/relay.rs | The binding exports the new form, function and object. |
| Relay cases | extend | relay-client/cases/live-item-cases.json | The new sections hold the cases of ADR 0150. |

## Design

### R-LIVEORDER-2: Two more address forms in `parse_relay_event`

1. **thesplitkit.** The scheme is `https`, the host is `thesplitkit.com` or `www.thesplitkit.com` (no letter case),
   the authority has no port and no user, and the path is `/live/ID` or `/live/ID/` with no query. The result is the
   same as `parse_relay_event("https://curiohoster.com/event?event_id=ID")`: origin `https://curiohoster.com`, form
   `EventQuery`. The ID has the same check as now, and a bad ID gives `EventId`. An empty ID gives `Path`.
2. **A Socket.IO server with no event.** The scheme is `https`, the path is empty or `/`, and the address has no
   query (also no empty query `?`). The result has the new form `Form::Server`, the origin as now, `event_id` empty,
   `display_url`, `display_events_url`, `metadata_url` and `value_events_url` empty, and `socket_io_polling_url`
   `{origin}/socket.io/?EIO=4&transport=polling` with no `event_id`. The source has no display route
   (R-LIVEORDER-2 item 2).
3. Each other form gives the same error as now (R-LIVEORDER-2 item 3).
4. `artwork_url` gives `None` for an event with the form `Server`.
5. Examine `change.rs` and the Socket.IO client with an event of the form `Server`. If a function needs a change for
   an empty `event_id`, stop and report it. Do not change it.

### R-LIVEORDER-1: The order of the live values in `relay-client/src/live_item.rs`

```rust
pub enum LiveValuePlan { Document { url: String }, Event(LiveItemEvent) }
pub fn plan_live_values(values: &[LiveValueTag]) -> Vec<LiveValuePlan>
```

1. The list has each usable `musicindex` value in feed order, then each usable `socket.io` value in feed order
   (R-LIVEORDER-1 item 1). The protocol reads as `protocol_of` reads it now.
2. A `musicindex` value is usable when `Url::parse` accepts its `uri`, as in `plan_live_item`. It gives `Document`.
3. A `socket.io` value is usable when `parse_relay_event` accepts its `uri`. It gives `Event` with `source: None`.
   For the form `Server` the source is `Some(LiveSource::SocketIo)`, because the source has no display route.
4. `plan_live_item` and `live_item_event` also give `Some(LiveSource::SocketIo)` for an event of the form `Server`.
   Each other result of `plan_live_item` stays the same.

```rust
pub const LIVE_VALUE_FAILURES: u32 = 3;
pub enum LiveValueInput { Connected, ConnectionFailed }
pub struct LiveValueRotation { /* count of values, current index, failures in a row */ }
impl LiveValueRotation {
    pub fn new(value_count: u32) -> Self;
    pub fn current(&self) -> Option<u32>;               // None when value_count is 0
    pub fn step(&mut self, input: LiveValueInput) -> LiveValueChange;
}
pub struct LiveValueChange { pub current: Option<u32>, pub changed: bool }
```

1. The client starts with index 0 (R-LIVEORDER-1 item 2).
2. `ConnectionFailed` adds 1 to the failures in a row. At 3 failures, the index changes to the next value, and after
   the last value to index 0. The count then starts at 0, and `changed` is `true` (R-LIVEORDER-1 item 3). With one
   value, the index stays 0 and `changed` is `false`.
3. `Connected` sets the failures in a row to 0 (R-LIVEORDER-1 item 3).
4. A failed fetch of the document of a `Document` value is a failed connection. The app keeps the backoff of
   Rainbrook ADR 0032 item 6 between two connections.

### Binding `ffi/src/relay.rs`

- `RelayEventForm::Server`.
- Enum `LiveValuePlan` with `Document { url }` and `Event { event: LiveItemEvent }`, and the function
  `plan_live_values(values: Vec<LiveValueTag>) -> Vec<LiveValuePlan>`.
- Enum `LiveValueInput`, record `LiveValueChange`, and object `LiveValueRotation` with the constructor
  `new(value_count: u32)` and the methods `current()` and `step(input)`. Keep the state in a `Mutex`, and use the
  value of a poisoned mutex, as the other objects of the file do (musicindex ADR 0121 R-IO-3).
- Each binding function only changes the types.

### Cases

Each new case has `name`, `owner` (for example "musicindex ADR 0150 R-LIVEORDER-2 item 1") and `source`
("relay task 006").

`relay-client/cases/relay-event-cases.json`, section `addresses`:

1. `https://thesplitkit.com/live/ID` and `https://www.thesplitkit.com/live/ID` give the curiohoster event. Use the
   ID form of a real link, for example a UUID.
2. `https://vts.lightningthrashes.com` and `https://vts.lightningthrashes.com/` give the form `Server`.
3. Refused forms: `https://example.org/?x=1` (`Path`), `https://thesplitkit.com/live/` (`Path`),
   `http://thesplitkit.com/live/abc` (`Scheme`) and `https://thesplitkit.com/other/abc` (`Path`).

Each existing case keeps its expected value. A `Server` case gives each URL field as the crate gives it, with empty
texts. The runners in Rust, Swift and Kotlin compare the form name, so add the name `Server` to each runner.

`relay-client/cases/live-item-cases.json`, two new sections:

1. `value_plans`: two `socket.io` values give two `Event` entries in feed order. A `musicindex` value after a
   `socket.io` value comes first. A value with another protocol and a value that the parse refuses are not in the
   list. A `Server` value gives the source `socket_io`.
2. `rotations`: each case gives `value_count` and `steps`, each with `input` and the expected `current` and
   `changed`. Give these cases: two values, three failures change to index 1; three more failures change back to
   index 0; two failures, then `connected`, then two failures stay on index 0; one value stays on index 0; zero
   values give `current` null.

The Rust test of the relay cases, the Swift runner and the Kotlin runner read the two sections.

## Acceptance criteria

Mechanical:

1. The case files have the cases above, and the Rust, Swift and Kotlin runners pass on them.
2. Each existing case of `relay-event-cases.json` and `live-item-cases.json` passes with no change to its expected
   value.
3. `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and
   `cargo test --workspace` pass.
4. `bash ffi/tests/swift/run.sh` and `bash ffi/tests/kotlin/run.sh` pass. The Kotlin script downloads tools from
   `repo1.maven.org` on the first run.
5. `scripts/check-rust-version.sh` passes.

Visual: none. Rainbrook and Rainbrook for Android show the current value as they do now.

## Open

1. Rainbrook and Rainbrook for Android call `plan_live_item` and `parse_relay_event` now. They move to
   `plan_live_values` and `LiveValueRotation` in their own tasks. An app that reads an address of the form `Server`
   must use the Socket.IO source, because the display URLs are empty.

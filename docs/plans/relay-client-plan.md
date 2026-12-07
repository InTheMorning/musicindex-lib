# Plan: The Relay Client Crate

Date: 2026-12-06. Owner: musicindex ADR 0117 R-CORE-1, R-CORE-4, R-CORE-5 and R-CORE-6. Source: the brief
`research_notes/client-apps/relay-events-move-brief.md` at musicindex-research commit 83624fc, Step 1.

This plan is advisory. It states no rule. The rules of the subject are in the Rainbrook ADRs that the Swift code
cites (ADR 0008, 0012, 0018, 0026, 0028, 0032, 0036 and 0038). An app ADR or a musicindex ADR records the API form
when the orchestrator decides that it needs a record.

## The Crate

The crate is `musicindex-relay-client` in `relay-client/`. The brief proposed this name, and this plan confirms it.
The crate holds the client side of the live relay: the event address, the payloads, the SSE and Engine.IO
frames, and the client state. The relay server is not in the crate.

The crate ports eight Swift files of `~/build/xcode/rainbrook/Rainbrook/Core` at Rainbrook commit b92c9bb:

| Swift file | Rust module | In the binding |
| --- | --- | --- |
| `RelayEvent.swift` | `event.rs` | Yes |
| `RelayEventChange.swift` | `change.rs` | Yes |
| `LiveValue.swift` | `live_value.rs` | Yes |
| `SocketIOSongKeys.swift` | `song_keys.rs` | Yes |
| `EventStreamClient.swift` | `event_stream.rs` | Yes |
| `SocketIOEventClient.swift` | `socket_io.rs` | Yes |
| `EventStreamParser.swift` | `sse.rs` | No. `event_stream.rs` uses it. |
| `EngineIOPacket.swift` | `engine_io.rs` | No. `socket_io.rs` uses it. |

`RelayMessage.swift` is the Nostr message set of NWC. It is not in this subject.

The crate has no network call, no thread, no timer and no async runtime. Its dependencies are `serde_json` and
`url`. Other crates of the workspace use the two crates.

## The API Form: A Step Function

Each client is a state machine. The app gives one input, and the machine gives a list of commands. The app does
each command in sequence. The machine does not call the app.

Reasons:

- A UniFFI callback interface calls the app from Rust. The app must then make each call safe for the thread of
  the call, and a call can come back into the machine. A step function does not have these problems.
- A case file can state a client test as a list of inputs and the commands that each input gives. The Swift, the
  Kotlin and the Rust runners run the same file with no clock and no network.
- The tokens below replace `Task.isCancelled` and the generation number of the Swift clients.

### Tokens

Each command that starts an operation has a `token`, a `u64` from one counter of the machine. An operation is
a request, a line stream or a timer. The app gives the same token in each input that the operation causes. The
machine keeps the tokens of its open operations. It ignores an input with a different token and gives no command
for it. Thus a late answer of a stopped attempt changes nothing.

The command `Cancel { token }` tells the app to stop the operation and to send no more input for it. After
`Cancel`, the app can still deliver an input that was already in its queue. The machine ignores that input.

### The Event Stream Client

Configuration: `snapshot_url`, `stream_url`, `event_name`, `replay_count` (0 gives no replay), `continue_codes`
and `watchdog_seconds` (35).

Inputs:

| Input | When the app sends it |
| --- | --- |
| `Start` | One time, at the start. A second `Start` gives no command. |
| `SnapshotResponse { token, status, body }` | The snapshot GET gave a response. |
| `SnapshotFailed { token }` | The snapshot GET gave no response. |
| `StreamResponse { token, status }` | The stream GET gave its status line. |
| `StreamFailed { token }` | The stream GET gave no response. |
| `Line { token, line }` | One line of the stream, with no line terminator. |
| `StreamEnded { token }` | The stream ended or failed. |
| `TimerFired { token }` | A timer ended. |
| `NetworkChanged` | The network path changed. |
| `Stop` | The app stops the client. |

Commands: `FetchSnapshot { token, url }`, `OpenStream { token, url, last_event_id }`,
`StartTimer { token, seconds }`, `Cancel { token }` and `Update(EventStreamUpdate)`.

`EventStreamUpdate` has the four values of the Swift type: `Snapshot(body)`, `Event(ServerSentEvent)`,
`Replay(ServerSentEvent)` and `Status(EventStreamStatus)`. The status values are `Connecting`, `Live`,
`Waiting { seconds }` and `Stopped(reason)`, with the reasons `Requested`, `NotFound` and `NotReserved`.

The watchdog is a timer. The machine starts it when the stream status is 200. Each line cancels it and starts a
new one. When it fires, the attempt ends as a retry, as in Swift. The backoff sequence is 1, 2, 4, 8, 16 and 30
seconds.

### The Socket.IO Client

Configuration: `polling_url`, `namespace` ("/event") and `event_name` ("remoteValue").

Inputs: `Start`, `HttpResponse { token, status, body }`, `HttpFailed { token }`, `TimerFired { token }`,
`NetworkChanged` and `Stop`.

Commands: `Get { token, url, timeout_seconds }`, `Post { token, url, body, timeout_seconds }`,
`StartTimer { token, seconds }`, `Cancel { token }` and `Update(EventStreamUpdate)`. The machine makes each
polling URL with its `sid` and its `t` counter, as in Swift. It sends a pong and waits for its answer before it
reads the next packet of the same answer.

### The Transition Rules

These rules come from the Swift clients. Each rule needs a case in the client case files.

- Backoff index. The index increases only after a backoff timer fires. A canceled wait does not change it. The
  event stream client sets it to 0 after a snapshot 200 or a snapshot 404 with a continue code, before the
  stream opens (`EventStreamClient.swift` line 211). The Socket.IO client sets it to 0 when the namespace connect
  packet arrives, also when a close packet follows in the same answer (`SocketIOEventClient.swift` line 145). An
  HTTP 200 alone does not set it to 0.
- Watchdog. Each line restarts the watchdog, also a comment line and an empty line. When the watchdog fires, the
  machine cancels the stream before the retry.
- Replay. The parser stays for the full life of the machine. When the parser has a last event ID, also an empty
  one, the machine sends it. Else, with a snapshot `seq` and a replay count above 0, it sends
  `max(0, seq - replay_count)`. Only that attempt gives `Replay` for an event with a whole-number ID of `seq` or
  less. A new attempt with a stored ID gives each event as `Event`.
- Continue codes. A continue code applies only to the JSON `error` text of a snapshot 404. The machine then gives
  no `Snapshot` and opens the stream. A stream 404 stops with `NotFound`. A 409 stops with `NotReserved`.
- Network change of the event stream client. The client has four phases: snapshot, stream open, open stream and backoff wait.
  In each phase, it cancels each open operation and starts a snapshot at once. The backoff index does not change.
- Network change of the Socket.IO client. The client has five
  phases: handshake GET, connect POST, poll GET, pong POST and backoff wait. In each phase, it cancels each open
  operation and gives `Status(Connecting)`. It forgets the session and the packets that remain, and starts a
  handshake. The backoff index does not change.
- Stop. In each phase, the machine cancels each open operation, gives `Status(Stopped(Requested))` and gives no
  command after that. `Stopped` is the last update. A `Stop` before `Start` gives no update, and a `Start` after
  it gives no command. A second `Stop` gives no command.
- Packets. The Socket.IO client reads the packets that remain in the handshake answer after the connect POST
  gives 200. A pong answer that is not 200 ends the connection.
- Update order. The event stream client gives `Connecting`, then `Snapshot`, then `Live`.

### The Duties Of The App

The app adapter does these items. The crate cannot do them, and a case file cannot prove them. The adapter
tests of each app stay.

- The app starts each command in sequence and does not wait for a request to end before the next command. It
  gives the inputs to the machine from one serial queue. It does not give an input while a list of commands is
  in progress.
- The app maps the cancel of its update consumer to `Stop`, and ends its update stream after `Stopped`.
- The app sends the SSE headers and sets the content type of each POST (`URLSessionEventStream.swift`). The
  snapshot timeout is 15 seconds, and the stream timeout is 60 seconds.
- The line reader keeps empty lines, removes one trailing CR and gives the last line that has no terminator.

## The Pure Functions

- `parse_relay_event(uri)` gives a `RelayEvent` or an error kind: `Scheme`, `Path` or `EventId`. The record has
  `origin`, `event_id`, `form` and the URLs of the Swift type. `artwork_url(event, sha256)` gives the artwork URL, or no URL when the origin or the event identifier of the record is not a parse result.
  The shown error text stays in the app (musicindex ADR 0087).
- `relay_event_change(current, new, playback_active, client_exists)` gives `clears_relay` and `starts_client`.
- `decode_live_value(body)` gives a payload, no payload for `{}`, or an error. `decode_metadata_snapshot(body)`
  gives no payload for `{"metadata":{}}`, and an error for `{}` or a body with no `metadata` object. The payload record has the fields `is_dead_block` and `is_payable`, because a UniFFI record has no
  computed property.
- `payable_destination(...)` and `on_demand_payload(...)` take plain values. The app gives the fields of its own
  track type.
- `SocketIoSongKeys` is an object with the methods of the Swift type.
- `decode_track_display(body)` gives a display state, no state for `{"track": null}`, or an error. A support link
  has the field `shown_text`, because a UniFFI record has no computed property. The date text of a publication
  day stays in the app, because it uses the locale.
- `relay_support_link(url, label)` gives one support link with the check of a funding entry, or no link. The
  limit of 3 links applies to the relay key `funding` only, so it stays in `decode_track_display`.
- `relay_block_type(payload)`, `relay_song_key(track, block_type, selection)` and `remote_value_track(payload)`
  keep the rules of `RemoteValueDisplay.swift`.
  The fields of `RelayBlockSelection` have defaults. Thus a new record with no arguments gives the default
  selection, music only (Rainbrook ADR 0038). The app does not keep a copy of the default.
- `display_delay_milliseconds(buffered_ahead)` gives the display delay in whole milliseconds, with a maximum of
  60 seconds.

## The Case Files

The case files are in `relay-client/cases/`. Each case has `name`, `owner` (the Rainbrook ADR) and `source` (the
Swift test). A client case has a configuration and a list of steps. Each step has one input and the commands
that it gives.

| File | Swift source | Binding runners |
| --- | --- | --- |
| `relay-event-cases.json` | `RelayEventTests` | Yes |
| `relay-event-change-cases.json` | `RelayEventChangeTests` | Yes |
| `live-value-cases.json` | `LiveValueTests`, `OnDemandValueTests` | Yes |
| `song-key-cases.json` | `SocketIOSongKeysTests` | Yes |
| `event-stream-client-cases.json` | `EventStreamClientTests` | Yes |
| `socket-io-client-cases.json` | `SocketIOEventClientTests` | Yes |
| `track-display-cases.json` | `TrackDisplayTests` | Yes |
| `remote-value-display-cases.json` | `RemoteValueDisplayTests` | Yes |
| `display-timing-cases.json` | `DisplayTimingTests` | Yes |
| `sse-cases.json` | `EventStreamParserTests` | No, the Rust test only |
| `engine-io-cases.json` | `EngineIOPacketTests` | No, the Rust test only |

A Swift test that depends on `AsyncStream` alone, for example the cancel of the consumer, gets no case. The task
report names each such test and its reason. The adapter tests of the app keep that behavior.

## Known Differences Of The URL Parser

The crate keeps the result of `URLComponents` for each item below. Each item needs a case.

- Path. `url::Url` removes dot segments, so `/v1/liveitems/x/../abc` becomes valid. Swift rejects it. The crate
  reads the path from the text, decodes it one time, and then compares it.
- Port. `url::Url` removes an explicit port 443. Swift keeps it in `origin`, and `origin` is part of the event
  equality. The crate keeps an explicit port of the text.
- Query. The crate uses the first `event_id` item and rejects an empty value. `query_pairs` changes `+` to a
  space, and `URLComponents` does not. The event identifier check rejects both characters, so the result is
  the same.
- IPv6. The origin keeps one pair of brackets and a port that is not the default.
- Whitespace. Swift removes `.whitespacesAndNewlines` at the two ends. The crate uses `str::trim`, which removes
  Unicode white space. A case with a Unicode space examines it.

## HitIt

`~/build/HitIt/src/broadcast/live_value.rs` makes a listener address from an endpoint and an event identifier.
Rainbrook parses an address. The two differ in the scheme (HitIt also accepts `http`), in the event identifier
characters and in the error kinds. HitIt cannot use `parse_relay_event` without a rule change. The report gives
the differences to the orchestrator.

## The Tasks

1. `docs/tasks/relay-task-001.md`: the crate, the case files and the Rust tests.
2. `docs/tasks/relay-task-002.md`: the binding module in `musicindex-ffi`, and the Swift and the Kotlin runners.

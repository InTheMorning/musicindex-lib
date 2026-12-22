# Task 003: The Nostr Relay Messages And The NWC Session

Owner: musicindex ADR 0121 R-IO-1 and R-IO-2, and musicindex ADR 0123 R-NWC-2 items 5 and 6 and R-NWC-3. Rainbrook ADR 0007 §Connection
test and ADR 0012 §The payment name the sequence. The source is the task L2 of the orchestrator session of
2026-12-12, for the Android plan `docs/plans/parity-step-6-payments-plan.md` at rainbrook-android `3c7dbaf`.

Source of the move into the crate: musicindex ADR 0117, revised on 2026-12-11 (musicindex `fd482ba`). Logic for
the two phone apps starts in musicindex-lib, and the parse of a relay event is an example of client logic.

Record: musicindex ADR 0123 at musicindex `bad5620`. R-NWC-2 items 5 and 6 add the relay messages and the
session. R-NWC-3 gives the app only the socket, the wake timer, the URI store and the screen labels.

Status: the code, the tests and the bindings are complete.

## Orchestrator Choices, 2026-12-12

- The orchestrator accepts choice A. The session gives `MakeRequest`, and the app calls `nwc_request_event` and
  gives `RequestMade`.
- The orchestrator accepts the other lib choices of "Design":
  - The fixed subscription ids.
  - `CLOSED` of `info` has the effect of `EOSE`.
  - `CLOSED` of a request subscription gives at once the outcome of the time limit.
  - The info limit of `pay` starts at `Start`.
  - The limit values of the iPhone.

## Files

- Read: in `~/build/xcode/rainbrook/Rainbrook/`: `Core/RelayMessage.swift`, `Core/NWCClient.swift`,
  `Core/NWCPayment.swift`, `WalletSettingsModel.swift` (line 73) and `BoostModel.swift` (line 593). In this
  repository: `nwc/src/wallet.rs`, `nwc/src/text.rs`, `ffi/src/nwc.rs`, and as the example of a step function with
  a wake time: `api/src/download/model.rs` and `ffi/src/download.rs` (lines 448 to 640).
- Change: `nwc/src/relay.rs` (new), `nwc/src/session.rs` (new), `nwc/src/lib.rs`, `nwc/cases/nwc-cases.json`,
  `nwc/tests/nwc_cases.rs`, `ffi/src/nwc.rs`, `ffi/tests/swift/nwc/main.swift`, `ffi/tests/kotlin/nwc/NwcCases.kt`
  and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Wallet information read | reuse | nwc/src/wallet.rs | `wallet_info` reads each `EVENT` of the info subscription. |
| Request event | reuse | ffi/src/nwc.rs | The app calls `nwc_request_event` on the effect `MakeRequest` (choice A). The session does not sign. |
| Response read | reuse | nwc/src/wallet.rs | `response` reads each `EVENT` of the response subscription. |
| Test failure | reuse | nwc/src/text.rs | `TestFailure` is the failure of a connection test. Its `text` gives the words. |
| Relay messages | new | nwc/src/relay.rs | Searched `relay-client/src`, `ffi/src`, `nwc/src` and `api/src` on 2026-12-12. No module builds `REQ`, `CLOSE` or `EVENT`, or reads `EOSE`, `OK` or `CLOSED`. `relay-client` holds the SSE and Socket.IO clients of the musicindex relay, not NIP-01. |
| NWC session | new | nwc/src/session.rs | Searched `relay-client/src/socket_io.rs`, `relay-client/src/event_stream.rs`, `api/src/download/model.rs` and `nwc/src` on 2026-12-12. Each step function there holds a different protocol. The session uses their form: an input with `now_ms`, a list of effects and `WakeAt`. |
| NWC binding | extend | ffi/src/nwc.rs | A new object `NwcSession` with the input, effect and outcome types. |
| Case file and runners | extend | nwc/cases/nwc-cases.json | New sections, which the Rust test and the Swift and Kotlin runners read. |

`relay-client` does not hold a part of this task. Its step functions hold the SSE and Socket.IO protocols, and
the crate has no Nostr dependency. The NWC session goes in `nwc`, next to the message functions that it calls.

## Design

### Relay messages (`relay.rs`)

- Client messages: `["REQ",ID,FILTER]`, `["CLOSE",ID]` and `["EVENT",EVENT]`, as compact JSON. The info filter is
  `{"kinds":[13194],"authors":[KEY],"limit":1}`. The response filter is
  `{"kinds":[23195],"authors":[KEY],"#e":[REQUEST_ID]}`.
- Relay messages: `EVENT`, `OK`, `EOSE`, `NOTICE` and `CLOSED`, with the shapes of `RelayMessage.swift` lines 81 to
  127. A text that is not a JSON array, or a known type with the wrong shape, is malformed. A different first item
  is an unknown type. The session ignores both. The `EVENT` gives the event object as JSON text.
- Subscription ids: `info` for the info subscription and `request-N` for the request N, from 1. The iPhone uses
  16 random characters. NIP-01 requires a unique id only in one connection, and each session opens its own
  connection. Lib choice: fixed ids, so that each case gives the same text.

### Inputs

Each input except `RequestMade` has `now_ms`, the monotonic time of the app in milliseconds.

- `Start { now_ms }`: starts the session.
- `Opened { now_ms }`: the WebSocket is open.
- `Received { text, now_ms }`: one text message from the relay.
- `ConnectionFailed { now_ms }`: the WebSocket failed or closed.
- `Wake { now_ms }`: the wake time of the last `WakeAt` is at its end. An earlier time has no effect.
- `RequestMade { number, result, now_ms }`: the result of `nwc_request_event` for the request `number`. `result`
  is the event or the `NwcError`. A `number` of a request that is not open has no effect (ADR 0121 R-IO-2 item 3).

### Effects

- `Open { relay }`: open a WebSocket to the first relay of the URI. The iPhone uses only the first relay.
- `Send { text }`: send one text message.
- `MakeRequest { number, request, info }`: call `nwc_request_event(uri, info, request, created_at)` with the
  clock of the app in seconds, then give `RequestMade`.
- `WakeAt { at_ms }`: replace the earlier wake time. The app gives `Wake` at that time.
- `Close`: close the WebSocket.
- `TestFinished { result }`: the result of a connection test. A success gives the alias, the methods and the
  cipher. A failure gives a `TestFailure`.
- `PaymentsFinished { result }`: one outcome for each payment, in order, or a failure before the first payment
  (`NoInfoEvent`, `UnsupportedEncryption`, `Timeout` or `RelayConnection` of `TestFailure`).

After a `*Finished` effect, the session ignores each input.

### Session kinds and time limits

- `test(uri)`: the connection test of Rainbrook ADR 0007. It sends one `get_info` request. The complete
  sequence has the limit of 10 seconds from `Start`, as `getInfo` (`NWCClient.swift` line 75). At the limit, the
  result is `Timeout`.
- `pay(uri, payments)`: the payments of ADR 0012, in order, over one connection. The info read has the limit of
  30 seconds from `Start`. Each request has the limit of 30 seconds from its `RequestMade`. These are the values of
  `BoostModel.swift` line 593 and of `pay(_:requestTimeout:)`. An empty list gives `PaymentsFinished` with no
  outcome and no `Open`.
- The crate owns the three limits. The app gives no limit.
- Lib choice: the info limit of `pay` starts at `Start` and includes the open of the WebSocket. The iPhone starts it
  after the connect, and the connect has no limit of its own.

### States and transitions

1. `Idle`. `Start` gives `Open` and `WakeAt`.
2. `Opening`. `Opened` gives `Send` of the info `REQ`.
3. `ReadingInfo`. Each `EVENT` of `info` goes to `wallet_info`, until the first event that gives a result. A
   success or `UnsupportedEncryption` is that result. An event that is not valid is ignored. An `EOSE` of `info`
   gives `Send` of `CLOSE info`, then:
   - no result: the failure `NoInfoEvent`;
   - `UnsupportedEncryption`: that failure;
   - a success: the first request.
   Lib choice: a `CLOSED` of `info` has the effect of an `EOSE`. The iPhone ignores it and waits for the limit.
4. `Making { number }`. The session gives `MakeRequest`. `RequestMade` with an event gives `Send` of the `REQ` of
   `request-N`, then `Send` of the `EVENT` (the subscription before the request), and `WakeAt` for a payment.
   With `Unsupported`, the payment outcome is `Unsupported` and the next payment starts. With another error, see
   "Failures".
5. `Waiting { number }`:
   - an `OK` with the request id and `false`: the test failure `RelayRejected`, or the payment outcome
     `WalletError { code: "RELAY_REJECTED", message }`. An `OK` with `true` or another id is ignored;
   - an `EVENT` of `request-N` goes to `response`. `NotForRequest` is ignored. `Success` gives the test success or
     `Paid`. `WalletError` gives the test failure `WalletError { code }` or the outcome `WalletError`.
     `InvalidResponse` gives `InvalidResponse`;
   - lib choice: a `CLOSED` of `request-N` gives at once the outcome of the time limit. The iPhone ignores it and
     waits for the limit, with the same outcome;
   - an `EVENT` of a different subscription, `EOSE`, `NOTICE`, a malformed text and an unknown type are ignored.
6. After each payment outcome: `Send` of `CLOSE request-N`, then the next payment. After the last payment:
   `Close` and `PaymentsFinished`. After the test result: `Close` and `TestFinished`. The iPhone does not close
   the response subscription of the test, and it closes the connection.

### Failures

- `ConnectionFailed` before the first request, or an error of `RequestMade` in the test: `Close`, then the failure
  `RelayConnection`.
- `ConnectionFailed` while the session waits for `RequestMade` of a payment, or an error that is not
  `Unsupported` in `RequestMade` of a payment: the app sent nothing for that payment. Thus that payment and each
  payment after it get `NotSent`, and they do not count against the daily limit. Then `Close` and
  `PaymentsFinished`. The iPhone has no such state, because it signs and sends in one step. Orchestrator choice
  of 2026-12-12, after the review of the same day.
- `ConnectionFailed` while a payment waits for its response: that payment gets `Timeout`, each payment after it
  gets `NotSent`, then `Close` and `PaymentsFinished`. This is ADR 0012 §The limits: the result of the request in
  flight is not known, so it counts against the daily limit. The iPhone does the same (`NWCClient.swift` lines
  317 to 327).
- `Wake` at the limit: the test failure `Timeout`; in the info read of `pay`, the failure `Timeout`; for a
  payment, the outcome `Timeout` and the next payment.

### Payment outcomes

`Paid`, `Unsupported`, `WalletError { code, message }`, `Timeout`, `InvalidResponse` and `NotSent`, as
`NWCPaymentOutcome` in `NWCPayment.swift`.

### Choice A: the app signs each request

The session gives `MakeRequest`, and the app calls `nwc_request_event`. The reason: the encryption of the request
uses a random nonce, so the event id is random. A case file cannot then hold a signed response that refers to the
request. With choice A, a case gives `RequestMade` with a fixed event id, and the existing signed responses of the
section `responses` refer to it. The app also gives the clock for `created_at`. The cost is one more call in the
app for each request.

The alternative is that the session signs the request with `created_at` from the input. The binding runners can
then not test a response, a wallet error or `Paid`. Only the Rust test can, with a fixed nonce.

## Binding

- `NwcSession` is a `uniffi::Object` with a `Mutex`, as `DownloadModel` in `ffi/src/download.rs`.
- Constructors: `test(uri)` and `pay(uri, payments: Vec<NwcRequest>)`. Each returns `NwcError` for a URI that does
  not parse.
- Method: `step(input: NwcSessionInput) -> Vec<NwcSessionEffect>`.
- New types: `NwcSessionInput`, `NwcSessionEffect`, `NwcTestResult` (success with alias, methods and cipher, or
  `NwcTestFailure`), `NwcPaymentOutcome` and `NwcPaymentsResult`.
- No input that the app can give makes a panic (ADR 0121 R-IO-3).

## Case file plan

- New section `relay_messages` in `nwc/cases/nwc-cases.json`: each relay message type, a wrong shape and an unknown
  type, with the parsed result. Only the Rust test reads it, because the binding does not expose the parser. The
  app sends and reads relay text only through the session.
- New section `sessions`: each case has `kind` (`test` or `pay`), `uri`, `payments` for `pay`, and `steps`. Each
  step has one `input` and the expected `effects`. The Rust test and the Swift and Kotlin runners read it. The
  runners map each input to `NwcSessionInput` and compare each effect.
- The cases use the URI of the section `responses` and its signed events. `RequestMade` gives the event id
  `1f1f…1f`. A case with two payments needs a response that refers to a second id. A temporary Rust generator
  makes it with the secrets 3 and 5 of task 001, and is deleted after.
- The cases (each one cites `NWCClient.swift` or `RelayMessage.swift` as the source):
  1. Test: the complete sequence to a success with the alias and the methods.
  2. Test: `EOSE` with no info event gives `NoInfoEvent`.
  3. Test: an info event that is not valid, then a valid one, then `EOSE`: the valid one applies.
  4. Test: `UnsupportedEncryption`.
  5. Test: `OK` false gives `RelayRejected`. `OK` true and `OK` of another id are ignored.
  6. Test: `Wake` before the limit has no effect. `Wake` at the limit gives `Timeout`.
  7. Test: `ConnectionFailed` gives `RelayConnection`.
  8. Test: a wallet error and a response that is not valid.
  9. Test: an `EVENT` of a different subscription and a response of a different request are ignored.
  10. Pay: an empty list.
  11. Pay: two payments, both `Paid`, with the `CLOSE` after each.
  12. Pay: `Unsupported`, then `Paid`.
  13. Pay: a time limit of the first payment, then `Paid` for the second.
  14. Pay: `ConnectionFailed` while the first payment waits gives `Timeout` and `NotSent`.
  15. Pay: `OK` false gives `WalletError` with the code `RELAY_REJECTED`.
  16. Pay: no info event gives the failure `NoInfoEvent` and no `MakeRequest`.
  17. Pay and test: `CLOSED` of `info` and `CLOSED` of a request subscription.
  18. `RequestMade` with the number of a request that is not open has no effect.

## Acceptance criteria

Mechanical:

1. The Rust test runs each case of `relay_messages` and `sessions`.
2. The Swift and Kotlin runners run each case of `sessions` and print the count.
3. The commit gate passes: fmt, clippy with `-D warnings`, the workspace tests, the two runners, and the HTTP
   client count 0 for `musicindex-api` and `musicindex-publisher`.
4. `nwc/Cargo.toml` gets no network crate (ADR 0123 R-NWC-1, manual check in review).
5. A review of the diff finds no timer, thread, clock read or network call in `nwc/src` (ADR 0121 R-IO-1, manual
   check).

Visual: none. Slice 3 of the Android plan has the visual check of **Test Connection**.

## Rules For The Delegate

- Read `/home/citizen/.agents/skills/asd-ste100/SKILL.md`. Write each doc comment and each new line of `AGENTS.md`
  in Simplified Technical English.
- Do not commit. Leave the change in the working tree. The main session reads the diff, runs the gate and commits.
- Put each scratch file in `target/` of this repository, not in `/tmp`. Delete the temporary fixture generator and
  each scratch file at the end.
- Do not change a file outside the list in "Files", except `Cargo.lock` if a build changes it. Do not change
  another repository. Do not touch the folder `.claude/`.
- Run: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p
  musicindex-nwc`, `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`. Report the result of each command.
- If a rule of this file is not clear, stop and report. Do not make an architecture choice.

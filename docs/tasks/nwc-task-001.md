# Task 001: The NWC Message Crate

Owner: musicindex ADR 0123 R-NWC-1 to R-NWC-3 (musicindex 2593899 and e7b5f26). Also: musicindex ADR 0117 R-CORE-1
and R-CORE-5, and ADR 0121 R-IO-1 and R-IO-3. The source is
`research_notes/client-apps/nwc-shared-crate-comparison.md` in musicindex-research at ed54313, and the Swift code
and tests of Rainbrook at d3523b9.

## Goal

Give the client apps one copy of the Nostr Wallet Connect (NIP-47) messages:

- `parse_nwc_uri`: the wallet key, the relays, the `lud16` address and the canonical URI, or the part of the URI
  that is not correct.
- `nwc_wallet_info`: the methods and the cipher from the wallet information event of kind 13194.
- `nwc_request_event`: the signed request event of `get_info`, `pay_invoice` or `pay_keysend` with TLV records.
- `nwc_response`: the result of a relay event for one request.

The functions make no network call, start no timer and keep no state. Export them in `musicindex-ffi`. The Rust
test and the Swift and Kotlin runners run the new case file.

## Files

- Read: ADR 0123, `NWCConnection.swift`, `NWCClient.swift`, `NWCPayment.swift`, `NWCConnectionTests.swift` and
  `NWCClientTests.swift` of Rainbrook, and `src/nips/nip47.rs` of `nostr` 0.45.10.
- Change: `Cargo.toml` (the workspace members), `nwc/` (new), `ffi/Cargo.toml`, `ffi/src/lib.rs`,
  `ffi/src/nwc.rs` (new), `ffi/tests/swift/nwc/main.swift` (new), `ffi/tests/kotlin/nwc/NwcCases.kt` (new),
  `ffi/tests/swift/run.sh`, `ffi/tests/kotlin/run.sh` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Keys, event, signature and ciphers | reuse | nwc/Cargo.toml | `nostr` 0.45 with `nip47` gives `Keys`, `EventBuilder`, `Event::verify` and `Nip47Ciphers` (ADR 0123 R-NWC-1). |
| NIP-47 request content | reuse | nwc/src/wallet.rs | `Request::get_info`, `Request::pay_invoice` and `Request::pay_keysend` of `nostr` give the content in the key sequence of Rainbrook. |
| URL parser | reuse | relay-client/Cargo.toml | The crate `url` reads the URI and each relay, as in `musicindex-relay-client`. |
| Binding crate | extend | ffi/src/lib.rs | One module for the new subject. |
| Swift case script | extend | ffi/tests/swift/run.sh | It compiles and runs the new runner. |
| Kotlin case script | extend | ffi/tests/kotlin/run.sh | It compiles and runs the new runner. |
| NWC URI and message crate | new | nwc/src/lib.rs | Searched relay-client/src, stream/src, value/src and ffi/src, and the `Cargo.lock` of musicindex-studio. No crate of this repository reads an NWC URI or an NWC event. The URI parse and the response type of `nostr` do not keep the rules of Rainbrook (ADR 0123 Alternatives). |

## Rules

- Each case has `name`, `owner` and `source`. The owner is ADR 0123 R-NWC-2 item 1 to 4.
- No function of the crate or the binding has a path to a panic from an input that the app can give (R-IO-3).
- The binding runners cannot decrypt a request. They compare the kind, the key, the tags, the time and the event id.
  The Rust test also decrypts each request with the wallet secret and compares the content.

Operator choice (the session selected it, and the operator accepted it on 2026-12-07): these points of the
four functions:

- The wallet key is 64 hexadecimal characters with no check of the curve, as in Rainbrook ADR 0007. The key
  `abcdef0123456789...` of the Rainbrook tests is not a point. A request with such a key gives the error
  `encrypt`, and an event cannot come from it.
- A secret that `nostr` cannot read, for example 64 `f` characters, gives the error `secret`. Rainbrook does not
  check this.
- A `+` in the query stays a `+`, as in the query items of Foundation. A relay keeps its text. The crate does not
  add a slash to it.
- The wallet information event must have the kind 13194, and the response event the kind 23195. Rainbrook asks
  the relay for these kinds and does not check them again.

## Acceptance Criteria

Mechanical, proved by `cargo test -p musicindex-nwc`, `ffi/tests/swift/run.sh`, `ffi/tests/kotlin/run.sh` and the
gate of `project-baseline`:

1. `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt -- --check` pass in the
   workspace.
2. The file `nwc/cases/nwc-cases.json` has the sections `uris`, `wallet_infos`, `requests` and `responses`. The
   Rust test, the Swift runner and the Kotlin runner run each case. The two scripts exit with status 0.
3. A parse of each canonical URI gives an equal value. The Rust test and the two runners check it.
4. When one expected value in each section changes, the Rust test and the two runners fail. The main session does
   this check.

Visual: none in this repository.

## Open Points

- ADR 0123 item 5: a cross build of `secp256k1-sys` for iOS and Android. The runners build only on Linux. The
  first Rainbrook build of the crate does this check.
- A temporary Rust generator made the signed events of the cases with the secrets 3, 5 and 7. The generator is
  deleted. To change an event, write a new generator.
- Rainbrook and the Android client app do not call the functions yet.

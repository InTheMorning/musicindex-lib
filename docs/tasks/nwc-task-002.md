# Task 002: The Wallet Summary And The Wallet Texts

Owner: musicindex ADR 0117 R-CORE-1 and musicindex ADR 0123 R-NWC-2. Rainbrook ADR 0007 §Settings and
§Connection test name the values and the texts. The source is the task L1 of the orchestrator session of
2026-12-12, for the Android plan `docs/plans/parity-step-6-payments-plan.md` at rainbrook-android `3c7dbaf`.

## Goal

The crate gives the wallet summary and each text of the Wallet section of Settings. Rainbrook and Rainbrook for
Android then show the same values and the same words. No app keeps a Swift or Kotlin copy of the rules. The
texts are the words of the iPhone app at xcode `933c95b`.

## Files

- Read: in `~/build/xcode/rainbrook/Rainbrook/`: `Core/WalletSummary.swift`, `Core/WalletStatusText.swift`,
  `Core/NWCConnection.swift`, `Core/NWCClient.swift` (lines 46 to 53 and 126 to 154) and
  `WalletSettingsView.swift` (line 176). In this repository: `nwc/src/uri.rs`, `nwc/src/wallet.rs` and
  `ffi/src/nwc.rs`.
- Change: `nwc/src/text.rs` (new), `nwc/src/lib.rs`, `nwc/cases/nwc-cases.json`, `nwc/tests/nwc_cases.rs`,
  `ffi/src/nwc.rs`, `ffi/tests/swift/nwc/main.swift`, `ffi/tests/kotlin/nwc/NwcCases.kt` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| NWC URI parser | reuse | nwc/src/uri.rs | `Connection::parse` checks the URI. The summary reads `Connection`, so the crate has one parser. |
| URI error | extend | nwc/src/uri.rs | `UriError` gets the method `text` with the four iPhone parse texts. |
| Wallet response | reuse | nwc/src/wallet.rs | `Response::Success` gives the alias and the methods of the connected text. |
| Wallet texts | new | nwc/src/text.rs | Searched `nwc/src/uri.rs`, `nwc/src/wallet.rs`, `ffi/src/nwc.rs`, `api/src/` and `publisher/src/row_text.rs` on 2026-12-12. No module gives a wallet text. The `Display` text of `UriError` is a developer text, not a user text. |
| NWC binding | extend | ffi/src/nwc.rs | New binding types and functions call the crate. `NwcError` gets a text function. |
| Case file and runners | extend | nwc/cases/nwc-cases.json | New sections, which the Rust test and the Swift and Kotlin runners read. |

## Design

- `wallet_summary(&Connection) -> WalletSummary { relay_host, wallet_key_prefix, lud16 }`:
  - `relay_host` is the host of the first relay. The parser accepts only a `wss` relay with a host, so the host
    always exists. The iPhone gives an empty text when it has no host.
  - `wallet_key_prefix` is the first 8 characters of the wallet key. The key is lowercase after the parse.
  - `lud16` is the Lightning address of the URI. The summary does not hold the secret or the URI.
- `UriError::text`, the four texts of `NWCConnection.ParseError.errorDescription` (lines 12 to 19):
  - `Scheme`: "This is not a Nostr Wallet Connect link."
  - `PublicKey`: "The wallet key in the link is not correct."
  - `Relay`: "The link must contain a secure relay address (wss)."
  - `Secret`: "The secret in the link is not correct."
- `NOT_A_WALLET_CONNECTION`: "This QR code is not a wallet connection." This is the text of a scanned text that
  does not parse (`WalletSettingsView.swift` line 176).
- `connected_text(alias, method_count)`: "Connected to ALIAS. N methods available.", or "Connected to the wallet.
  N methods available." when the wallet gives no alias (`WalletStatusText.swift` lines 7 to 15). One method gives
  "1 method available." The iPhone gives "1 methods available.", which is a defect (orchestrator correction of
  2026-12-12).
- `keysend_warning(methods)`: "This wallet does not support keysend. Streaming payments need keysend." when the
  methods do not contain `pay_keysend`, else none (lines 18 to 21).
- `STORAGE_FAILURE`: "Rainbrook cannot access the saved wallet connection." The iPhone text on line 24 has the
  word "Keychain". Choice 2 removes it.
- `TestFailure`, the failures of the connection test, with the method `text` (lines 34 and 37 to 51):
  - `NoInfoEvent`: "The wallet did not publish its information. Examine the connection in your wallet."
  - `UnsupportedEncryption`: "The wallet uses an encryption that Rainbrook does not support."
  - `RelayRejected`: "The relay did not accept the request."
  - `WalletError { code }`: "The wallet returned the error CODE."
  - `InvalidResponse`: "Rainbrook cannot read the response of the wallet."
  - `Timeout`: "The wallet did not answer in 10 seconds."
  - `RelayConnection`: "Rainbrook cannot connect to the relay." This is the iPhone text of each other error.
- The binding gives `NwcWalletSummary`, `NwcTestFailure` and the functions `nwc_wallet_summary(uri)`,
  `nwc_error_text(error)`, `nwc_test_failure_text(failure)`, `nwc_connected_text(alias, method_count)`,
  `nwc_keysend_warning(methods)`, `nwc_not_a_wallet_connection_text()` and `nwc_storage_failure_text()`.
  `nwc_wallet_summary` parses the URI again, as the other binding functions do.

## Choices

1. Orchestrator choice of 2026-12-12: `nwc_error_text` gives a text for each value. The four URI errors give the
   parse texts. `UnsupportedEncryption` gives "The wallet uses an encryption that Rainbrook does not support."
   (`WalletStatusText.swift` line 42). `Unsupported` gives "The wallet does not support this payment."
   (`BoostHistory.swift` line 427), because the wallet answered. `InvalidEvent` and `Encrypt` give "Rainbrook
   cannot connect to the relay." (`WalletStatusText.swift` line 34).
2. Orchestrator choice of 2026-12-12: the storage text is "Rainbrook cannot access the saved wallet connection."
   for the two apps. "Keychain" is an Apple word, and Android uses the Keystore (Android ADR 0011). Rainbrook
   changes its text when it moves to the lib function. The name "Rainbrook" stays in the texts.
3. Orchestrator choice of 2026-12-12: the relay host is the host of the `url` crate. For a domain, it is the iPhone
   host in lowercase. An IPv6 host keeps its brackets, for example `[::1]`.

## Acceptance Criteria

Mechanical:

1. The `wallet_summaries` cases give the host, the key prefix and the Lightning address. The cases have one relay,
   two relays, a relay with a port and a path, an IPv6 relay, and a URI with no `lud16`.
2. The `wallet_texts` cases give each text of the design. Each case names its source file and line in the iPhone
   app at xcode `933c95b`.
3. The `error_texts` cases give the text of each `NwcError` value.
4. The Rust test, the Swift runner and the Kotlin runner read the new sections.
5. The gate passes: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace`, `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`.

Visual: none in this repository. The Wallet section of each app shows the texts.

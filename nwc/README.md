# Nostr Wallet Connect

`musicindex-nwc` gives NIP-47 messages and wallet session state.
musicindex ADR 0123 owns the rules.
Research: `research_notes/client-apps/nwc-shared-crate-comparison.md` in `../musicindex-research`.

## App boundary

The app owns the socket, wake timer, URI store and screen labels.
The app gives each input to the session and performs its effects.
The app signs each requested event and returns it as `RequestMade`.
`musicindex-ffi` exports the subject. `musicindex-wasm` does not export it.

## Signed event cases

No tool in the repository makes the signed events of `cases/nwc-cases.json`. They use the test secrets 3, 5 and 7.
A change of a signed event needs a new generator.
The apps check the cross build of `secp256k1-sys` for iOS and Android.

## Check

Run `cargo test -p musicindex-nwc` from the repository root.

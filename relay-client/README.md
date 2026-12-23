# Relay client

`musicindex-relay-client` gives relay parsing and client state machines.
musicindex ADR 0117 and ADR 0150 own the shared client rules.
The modules name the applicable Rainbrook, Studio and relay ADRs.
Research: `research_notes/client-apps/relay-events-move-brief.md` in `../musicindex-research`.

## App boundary

The app gives an input to a client and performs its commands.
The app owns network calls, timers and the live item document fetch.
The app formats publication days for its locale.
`musicindex-ffi` exports the subject. `musicindex-wasm` does not export it.

## Open choices of `live_item`

These choices of the crate are open for the operator:

- The read of the protocol name ignores case and the white space at its ends.
- A value with an empty `uri` is not a live value.
- Each resolved URL must be HTTPS and have a maximum of 65,536 bytes.
- The crate does not compare the origin or the `event_id` of a document.
- A `version` that is not a whole number is a field error. A whole number other than 1 is a version error.
- The app gives the URL after the redirects as `document_url`.
- A 404 answer with `event_not_found` is not a document.

## Check

Run `cargo test -p musicindex-relay-client` from the repository root.

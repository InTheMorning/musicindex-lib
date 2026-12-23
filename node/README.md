# Node services

`musicindex-node` checks service bases and selects node services.
musicindex ADR 0157 owns the rules.
Research: `research_notes/client-apps/configurable-endpoints.md` in `../musicindex-research`.

## App boundary

The app sends the service list request and supplies its result to the crate.
The app keeps the last good service bases after a failure.
The crate makes no network calls.
`musicindex-ffi` exports the node address check and service selection.

## Check

Run `cargo test -p musicindex-node` from the repository root.

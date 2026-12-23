# Publisher

`musicindex-publisher` gives publisher, artist, curator and link views.
musicindex ADR 0117, ADR 0122, ADR 0143 and ADR 0158 own the rules.
Research: `research_notes/client-apps/row-rules-scope-brief.md` in `../musicindex-research`.

## App boundary

The app supplies the feed and link records for each view.
HitIt, Studio and the phone apps use the crate. The website keeps its own copy until it moves to the crate.
`musicindex-ffi` exports the subject. `musicindex-wasm` does not export it.
Each client implementation of the role label runs the shared publisher cases.

## Open choice

A text with only white space is not empty. This choice of the crate is open for the operator.

## Check

Run `cargo test -p musicindex-publisher` from the repository root.

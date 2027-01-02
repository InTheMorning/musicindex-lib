# Publisher

`musicindex-publisher` gives publisher, artist, curator and link views.
musicindex ADR 0117, ADR 0180, ADR 0143 and ADR 0158 own the rules.
Research: `research_notes/client-apps/row-rules-scope-brief.md` in `../musicindex-research`.

## App boundary

The app supplies the feed and link records for each view.
HitIt, Studio and the phone apps use the crate. The website keeps its own copy until it moves to the crate.
`musicindex-ffi` exports the subject. `musicindex-wasm` does not export it.
Each client implementation of the role label runs the shared publisher cases.

## Placeholder text

`names::is_placeholder_text` applies the placeholder test from HitIt ADR 0075.
It treats empty text and text with only whitespace as placeholders.
The cases in `cases/placeholder-text.json` cover ellipses, selected HTML tags and entities, and text with content.
The orchestrator session selected this rule for the crate on 2027-01-02.

If a credit has placeholder text, a music row shows "Unknown artist" in English.
Other rows omit a credit with placeholder text. A credit with a name keeps its text.

## Open choice

Some publisher views treat text with only whitespace as nonempty. The operator has an open decision on this rule.

## Check

Run `cargo test -p musicindex-publisher` from the repository root.

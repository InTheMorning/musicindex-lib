# Value

`musicindex-value` gives value shares, payment splits and short addresses.
musicindex ADR 0075, ADR 0076 and ADR 0114 own the rules.
Research: `research_notes/podcast-apps/value-split-fee-2026-11-15.md` in `../musicindex-research`.

## Copies

Studio keeps a JavaScript copy of the percentage function.
The decision to move that copy stays open in musicindex ADR 0075.
The website keeps a JavaScript copy of the percentage function in `search.html`.
These copies must pass `value/cases/percentages-cases.json`. A copy that differs is a defect of the copy.

A half in the percent text rounds up. A JavaScript copy rounds the digits of `String(percent)`, the shortest decimal
text, because `toFixed(1)` rounds the binary value.

Apps with a JavaScript short-address function test it against the shared vectors.
Rainbrook keeps a byte-identical copy of the amount cases.

## Check

Run `cargo test -p musicindex-value` from the repository root.

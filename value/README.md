# Value

`musicindex-value` gives value shares, payment splits and short addresses.
musicindex ADR 0075, ADR 0076 and ADR 0114 own the rules.
Research: `research_notes/podcast-apps/value-split-fee-2026-11-15.md` in `../musicindex-research`.

## Copies

Studio keeps a JavaScript copy of the percentage function.
The decision to move that copy stays open in musicindex ADR 0075.
The website keeps a JavaScript copy of the percentage function in `search.html`.
These copies must pass `value/cases/percentages-cases.json`. A copy that differs is a defect of the copy.

Apps with a JavaScript short-address function test it against the shared vectors.
Rainbrook keeps a byte-identical copy of the amount cases.

## Open choices

- The rounding of a half in the percent text. For 6.25, `musicindex-api` gives "6.2 %", and the two JavaScript
  copies give "6.3 %". musicindex ADR 0075 R-VALUE-5 item 1 gives one decimal place and no rounding rule. The case
  file does not test this value.
- An episode with no valid recipient, and songs with a `remotePercentage` of only 0. `split_amount` then pays no
  song. musicindex ADR 0114 owns the rule, and no case tests it.

## Check

Run `cargo test -p musicindex-value` from the repository root.

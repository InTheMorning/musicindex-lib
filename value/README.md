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

- The percent text of a half that a binary number cannot hold, such as 1.15. A half rounds up (operator choice,
  2026-12-23). `musicindex-api` rounds the decimal text and gives "1.2 %". The two JavaScript copies round the binary
  value and give "1.1 %". musicindex ADR 0075 R-VALUE-5 item 1 owns the text, and the case file does not test this
  value.

## Check

Run `cargo test -p musicindex-value` from the repository root.

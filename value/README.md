# Value

`musicindex-value` gives value shares, payment splits and short addresses.
musicindex ADR 0075, ADR 0076 and ADR 0114 own the rules.
Research: `research_notes/podcast-apps/value-split-fee-2026-11-15.md` in `../musicindex-research`.

## Song Part

`amount::song_part_result` gives the boost percents for the song and each show recipient.
It also gives the smallest boost in full sats that pays each show recipient 1 sat.
The function uses the millisat division of `split_amount` to find that boost.
musicindex ADR 0114 R-AMOUNT-8 and R-AMOUNT-9 own the rules.
Studio and HitIt can use the result to show the effect of each method.
The cases are in `value/cases/song-part.json`.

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

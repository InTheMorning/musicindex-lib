# Value Task 002: The Song Gets The Full Amount, And The No-Break Space

Two operator choices of 2026-12-23, relayed by the orchestrator session. The main session changed the case files
`value/cases/amounts.json` and `value/cases/percentages-cases.json`. Do not change these two files.

## Work

1. `value/src/amount.rs`, `split_amount` (musicindex ADR 0114): when no episode entry has a valid fraction, the song
   blocks divide the full feed pool. The feed pool is the amount less the app parts.
   - The weight of a song block is its `remotePercentage`. A block with no valid share total has the weight 0.
   - The part of a block is `take(feed, weight, total of the weights)`. One song with 50 % thus gets the full pool.
   - Songs with the percents 60 and 20 get 75 % and 25 % of the pool. A total weight of 0 gives 0 to each song.
   - The validation of the percents does not change. The result does not change when an episode entry is valid.
   - Correct the doc comment of `split_amount`, and each other comment in the repository that states the old rule.
2. `api/src/boost/routes.rs`, `percentage`: put U+00A0 between the number and "%", with the escape `\u{a0}`
   (musicindex ADR 0082 R-ROUTES-4 item 4). The test of `percent_text_cases` compares the text with no change of the
   space. Delete the replacement of U+00A0 in that test.
3. `api/cases/boost/routes-cases.json`: in each expected text, replace the U+0020 between a number and "%" with
   the JSON escape `\u00a0`. Do not change a case name, an input or a different space. Find other expected texts of
   `BoostRoutes` in `api/tests`, `ffi/tests` and `wasm/tests`, and change them in the same way.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Split of a payment | extend | value/src/amount.rs | The function gets the new rule. |
| Fraction of a share | reuse | value/src/lib.rs | `fractions` tells if a block has a valid share. |
| Percent text | extend | api/src/boost/routes.rs | The text gets the no-break space. |

## Acceptance criteria (mechanical)

1. Each case of `amounts.json` passes in Rust, Swift, Kotlin and JavaScript.
2. Each entry of `percent_text_cases` passes with no change of the space.
3. Each case of `routes-cases.json` passes in Rust and Swift.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` and
`ffi/tests/swift/run.sh`. The main session runs the Kotlin and JavaScript checks. Write comments in Simplified
Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Put temporary files of more
than 100 MB in `target/`.

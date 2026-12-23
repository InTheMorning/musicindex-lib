# Value Task 003: A Half Rounds Up, And A Song With 0 Percent

Two operator choices of 2026-12-23, relayed by the orchestrator session. The main session changed the case files
`value/cases/amounts.json` and `value/cases/percentages-cases.json`. Do not change these two files.

## Work

1. `api/src/boost/number.rs` and `api/src/boost/routes.rs`: in the percent text, a half rounds up. For 6.25, the text
   is `6.3\u{a0}%` (musicindex ADR 0075 R-VALUE-5 item 1). `percentage` keeps the rounding of the shortest decimal
   text, so 1.15 stays 1.2. The other callers of `decimal` (the share, the total and the sats) keep the half to
   even rule. Extend `decimal` with a parameter for the rule. Do not make a second copy of the digit code.
2. `api/cases/boost/routes-cases.json`: correct only the expected percent texts that change because of an exact half,
   for example 0.05 and 12.25. Do not change an input or a share text. Name each changed text in the report.
3. `value/src/amount.rs`, `split_amount` (musicindex ADR 0114): when no episode entry has a fraction and the total
   weight of the songs is 0, each song block with a valid recipient gets the weight 1. One song thus gets the full
   feed pool, and more songs get equal parts. A block with no valid recipient keeps the weight 0. The result does
   not change in a different condition. Correct the doc comment, which now says that each song block gets 0.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Decimal text | extend | api/src/boost/number.rs | The function gets a parameter for the rounding rule. |
| Percent text | extend | api/src/boost/routes.rs | A half rounds up. |
| Split of a payment | extend | value/src/amount.rs | The weights get the rule for a total of 0. |

## Acceptance criteria (mechanical)

1. Each case of `amounts.json` and each entry of `percent_text_cases` passes.
2. Each case of `routes-cases.json` passes, and only percent texts of an exact half are different.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
The main session runs the Swift, Kotlin and JavaScript checks. Write comments in Simplified Technical English
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Put temporary files of more than 100 MB in
`target/`.

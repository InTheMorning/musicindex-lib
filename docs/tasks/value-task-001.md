# Value Task 001: Run The Percentage Cases

Goal: each implementation and each binding of the percentages runs `value/cases/percentages-cases.json`. The file is
complete. Do not change it. Do not change the behavior of a crate. If a case fails, stop and report it.

Owners: musicindex ADR 0075 R-VALUE-5, musicindex ADR 0082 R-ROUTES-4 item 4 and musicindex ADR 0117 R-CORE-5 item 2.

## Work

1. `value/tests/percentages.rs`: add a test that runs `percentages_cases`. It gives each text to `parse_share` and the
   list to `percentages`. Compare the length, the null items and each number to 1e-9. The failure message names the
   case and musicindex ADR 0075 R-VALUE-5. Test that the list is not empty.
2. In the same file, delete the tests that the case file replaces: `a_fee_of_10_with_two_shares_of_100_is_in_the_total`,
   `shares_of_100_and_150_give_40_and_60`, `the_example_of_the_specification_49_46_5_and_a_fee_of_1` and
   `r_value_5_item_6_the_two_examples`, with helpers that no test uses. Keep the other tests.
3. `api/src/boost/routes.rs`: add a unit test that runs `percent_text_cases` with the private function `percentage`.
   Do as `about` in the file says for U+00A0. Read the file with `include_str!`.
4. `ffi/tests/swift/value/main.swift`, `ffi/tests/kotlin/value/ValueCases.kt` and `wasm/tests/value_cases.test.mjs`:
   replace the direct check of `percentages` with a run of `percentages_cases`. Pass the path as a new last argument
   in `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`. Correct the comments and the count of cases. The
   bindings do not export the percent text, so they do not run `percent_text_cases`. In Swift and Kotlin, a JSON null
   must stay different from the number 0.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Share text and percentages | reuse | value/src/lib.rs | The cases test these functions. |
| Percent text | reuse | api/src/boost/routes.rs | The cases test this function. |
| Case readers of the bindings | extend | ffi/tests/swift/value/main.swift | It reads the case files of `value/`. |

## Acceptance criteria (mechanical)

1. Each entry of `percentages_cases` passes in Rust, Swift, Kotlin and JavaScript.
2. Each entry of `percent_text_cases` passes in Rust.

## Checks

Run `cargo fmt --all --check`, `cargo clippy -p musicindex-value -p musicindex-api --all-targets -- -D warnings`,
`cargo test -p musicindex-value`, `cargo test -p musicindex-api --lib` and `ffi/tests/swift/run.sh`. The main session
runs the Kotlin and JavaScript checks. Write comments in Simplified Technical English
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Put temporary files of more than 100 MB in `target/`.

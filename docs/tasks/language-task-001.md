# Language Task 001: The Crate For The Texts Of Each Language

This task makes the crate `musicindex-language` in the folder `language/`. musicindex ADR 0162 owns the rules
(`/home/citizen/build/musicindex/docs/adr/0162-each-client-shows-its-text-in-the-language-of-the-reader.md`).
Read R-LANG-1, R-LANG-2, R-LANG-4, R-LANG-5 and R-LANG-8 first. This task also moves the texts of
`api/src/boost/status_text.rs`, as the first example. Subsequent tasks move the other texts.

## Work

1. Add `language/` to the workspace. Copy the `edition`, `rust-version`, `license`, `publish` and `lints` form of
   `value/Cargo.toml`. The dependencies are `fluent-bundle = "0.16"`, `unic-langid = "0.9"` and
   `icu_decimal = "2.1"`. This requirement permits 2.1.1 in HitIt and 2.4.0 here.
2. `Language` is a small `Copy` type with the values `En` and `Fr`.
   - `Language::from_tag(tag: &str) -> Language` reads a BCP 47 tag. A tag with a region or a script gives the base
     language. `fr_CA` with a low line is also accepted, because Android can give it.
   - An incorrect tag, an unknown language and a language with an empty file give `En`.
   - `Language::tag(self) -> &'static str`.
3. `language/texts/en.ftl` and `language/texts/fr.ftl`, included with `include_str!`. `fr.ftl` has only a comment at
   this time: the French words wait for the glossary (R-LANG-6 item 3). `en.ftl` has the first message `count-sat`:
   "1 sat", "5,000 sats".
4. `Message` is one enum of all keys. One `macro_rules!` list gives each variant, its Fluent key and `Message::ALL`.
   Thus a key with no English text cannot pass the tests.
5. `Language::text(self, message: Message, values: &[(&'static str, Value<'_>)]) -> String`.
   - `Value` has `Text(&str)`, `Count(i64)` and `Decimal { value: f64, minimum: usize, maximum: usize, rounding: Rounding }`.
   - A number selects the plural form with the rules of the language, and shows in the number form of the language.
     Do not use `minimum_fraction_digits: Some(0)`: `fluent-bundle` 0.16.0 then gives a point at the end.
   - The formatter of `FluentBundle::set_formatter` gets a number as `f64`. A count above 2^53 must show each digit
     correctly.
   - When the language has no text for the key, the function gives the English text with the English number form.
   - Call `set_use_isolating(false)`. The texts have no bidirectional isolation marks.
   - Make each bundle one time, at the first use, in a `LazyLock`. Use `fluent_bundle::concurrent::FluentBundle`.
   - No call panics on a value from a client.
6. The number code: `language/src/number.rs` has the public functions `grouped` and `decimal` of
   `api/src/boost/number.rs`, with `language: Language` as the last parameter. `icu_decimal` gives the signs and the
   groups. Give it the shortest decimal text of the value, then round with the rule of `Rounding`. Keep the present
   text of NaN and infinity.

   Delete `api/src/boost/number.rs` and its digit code. The callers in `api` that this task
   does not translate give `Language::En`. Each English result stays the same.
7. The guard of R-LANG-8, in `language/tests/texts.rs`:
   - `en.ftl` has exactly the keys of `Message::ALL`.
   - Each other file has each key of the English file, when it has one message or more.
   - A message of another file uses only the named values of the English message.
   - The failure text for an absent key is:
     "ADR 0162 R-LANG-8: `fr` has no text for `count-sat`. Add the key to language/texts/fr.ftl."
   - The check is one function with the file text as input. One test proves with a small incorrect text that the
     check finds an absent key.
8. Unit tests with a small French test text prove: the counts 0, 1 and 2, the value 1.5, the number 1234567.5, the
   fallback of an absent key and the fallback of an unknown language.
9. `api/src/boost/status_text.rs`: each text function gets `language: Language` as its last parameter and uses
   `Language::text`. `NO_WALLET_TEXT` becomes the function `boost_no_wallet_text(language)`. `noun` and the English
   words go away when no caller needs them.
   - `count_text(count, unit: CountUnit, language)` replaces the two words. `CountUnit` has `Sat`, `Track`, `Release`
     and `Artist`, with one message for each unit.
   - A sentence is one message with named values. `boost_status_text` can give two or three full sentences. Each full
     sentence is one message. The message `sentences` puts one space between two sentences.
   - `boost_retry_text` is one message with the status text as a named value.
   - `BoostSkipReason::Never` has one message for each target, because the French article changes with the word.
   - A count in these sentences now has the group sign: "Boosted 5,000 sats." (R-LANG-5 item 1). Change such a case
     text only when this rule needs it, and name each changed case in the report.
10. `ffi/src/boost.rs`: `CountUnit` is an enum of the binding. `boost_count_text`, `boost_status_text`,
   `boost_retry_text`, `boost_skip_text` and `boost_no_wallet_text` get `language: String` as the last parameter. The
   parameter has no default value. The binding calls `Language::from_tag`.

   Change the Swift and Kotlin tests that
   call these functions. Update `ffi/notices/THIRD-PARTY-NOTICES.txt` with `UPDATE_NOTICES=1`.
11. `language/README.md` with the boundary, the commands and the open choices, in the form of `value/README.md`. Do not
   change `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Number text | extend | language/src/number.rs | It moves from `api/src/boost/number.rs`, and `icu_decimal` replaces the digit code. |
| Message file and plural rules | new | language/src/lib.rs | Searched all crates of this repository and HitIt. No crate uses a translation library or plural rules. |

## Acceptance criteria (mechanical)

1. Each test of items 7 and 8 passes.
2. Each existing case file passes. Only the group sign of item 9 changes a text. In `sheet-cases.json`, the steps of
   `count_text` have `unit` in place of the two words.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` and
`scripts/check-rust-version.sh`. Write comments in Simplified Technical English
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`), and follow `/home/citizen/.agents/skills/rust-dev/SKILL.md`. Do
not commit. Put temporary files of more than 100 MB in `target/`.

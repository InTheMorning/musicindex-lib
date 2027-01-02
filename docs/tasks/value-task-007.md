# Value Task 007: The Texts Of The App Facts

Status: complete.
Owner: musicindex ADR 0114 R-AMOUNT-9 and ADR 0163 R-DATE-1 item 1. The words are in `../musicindex/docs/glossary.md`, section
"Show Payment Options", in English and in French.

## Goal

Studio and HitIt show the facts of an app and select no words. They format no date and no cut.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Label texts | extend | `language/texts/en.ftl` | The French files have the same keys. `language/tests/texts.rs` has the checks. |
| Number text | reuse | `language/src/number.rs` | `decimal` gives the number of a cut. |
| Short date | new | `language/src/date.rs` | Searched `language/src`, `api/src/row_lines.rs` and `publisher/src`. Each gives seconds or a text from the client, and no code has month names. |
| App facts | extend | `value/src/song_apps.rs` | `FactSource::key` and `AppNote::key` exist. `AppCut` gets a key. |

## Design

The `value` crate uses `language` only in its tests, and this does not change.

1. `language/src/date.rs`, public as `musicindex_language::date`:
   `pub fn short_date(date: &str, language: Language) -> Option<String>`. The input is `YYYY-MM-DD`. An incorrect form, a
   month that is not 1 to 12 or a day that the month does not have gives `None`. English gives "Dec 4, 2026", and French
   gives "4 déc. 2026". The month names are janv., févr., mars, avr., mai, juin, juil., août, sept., oct., nov. and déc.
   The spaces in a date are U+00A0. Add no dependency.
   The texts live in the Fluent files, as `date-short` with the values `$day`, `$month` and `$year`. The month is a select
   on a text value. A day and a year have no digit groups and no zero in front.
2. `language::number::cut_percent(value: f64, language: Language) -> String` gives a whole number with no decimal place
   and a different number with one decimal place, then U+00A0 and "%": "5\u00a0%", "2.5\u00a0%", "2,5\u00a0%".
3. `AppCut::key(&self)` gives `kept` when `on_top` is false, and `added` when it is true.
4. New messages, with the words of the glossary:
   - `song-fact-source-test`, `song-fact-source-code`, `song-fact-source-operator`, with the value `$date`.
   - `song-fact-cut-kept`, `song-fact-cut-added`, with the value `$percent`. Use it as text, because it contains "%".
   - `song-fact-note-no-own-value-block`.
   Each message has a variant of `Message` in `language/src/lib.rs`. `fr-CA.ftl` does not change.

## Cases and files

Add `language/src/date.rs` with its tests: each month in the two languages, 2026-02-29, 2028-02-29, 2026-13-01, 2026-4-1, an empty text and a
text with characters that are not ASCII. Test `cut_percent` with 5, 2.5 and 3.0.
Extend `each_row_and_group_has_a_message` in `value/tests/song_options.rs` with each source, cut and note of `APP_FACTS`. In the
same file, one test makes the full text of a fact in English and in French.
Change `language/src/lib.rs`, `language/src/number.rs`, `language/texts/en.ftl`, `language/texts/fr.ftl`,
`value/src/song_apps.rs` and `value/README.md` (the keys and the two functions). Change no other file.

## Acceptance criteria (mechanical)

- Castamatic gives "The app adds 3 % for itself on top of the boost." with U+00A0 before "%".
- Podcast Guru gives "Tested on Dec 4, 2026" and "Testé le 4 déc. 2026", with U+00A0 in the dates.

## Checks

Run `cargo fmt --all --check`, `cargo clippy -p musicindex-language -p musicindex-value --all-targets -- -D warnings` and
`cargo test -p musicindex-language -p musicindex-value`. The crates must build with Rust 1.93. Write all prose in
ASD-STE100 (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Delete your temporary files.

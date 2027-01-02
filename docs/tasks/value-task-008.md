# Value Task 008: One Text For The Values Of A Show Payment Option

Status: complete.
Owner: musicindex ADR 0114 R-AMOUNT-10 and ADR 0162. The words are in `../musicindex/docs/glossary.md`, section "Show
Payment Options", rows "Song part 99 %, no fee" to "Song part 90 %, NAME and NAME are fees", in English and in French.

## Goal

Studio and HitIt show the song part and the fee recipients of each option with one text form. They select no words.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Texts | extend | `language/texts/en.ftl` | One message replaces the five preset labels. |
| Number text | reuse | `language/src/number.rs` | `decimal` formats the number. |
| Function module | new | `language/src/song_option.rs` | Searched `language/src` and `value/src`. No function makes this text, and `value` does not use `language`. |

## Design

1. Add `musicindex_language::song_option::values_text(song_part: f64, fee_names: &[&str], language: Language) -> String`.
   `fee_names` has the name of each recipient that is a fee, in the order of the recipients.
2. Add one message, `song-option-values`. Its values are `percent` (`Value::Text`), `count` (`Value::Count`), `first` and
   `second` (the first two names, or an empty text). The message selects the form from the exact number in `count`:
   - 0: `Song part 90 %, no fee`
   - 1: `Song part 90 %, NAME is a fee`
   - 2: `Song part 90 %, NAME and NAME are fees`
   - each other number: `Song part 90 %, 3 recipients are fees`

   French: `Part du morceau : 90 %, sans frais`, `NAME en frais`, `NAME et NAME en frais`, `3 destinataires en frais`.
   Keep the no-break spaces of the preset labels. In French, 0 and 1 are in one plural group, so select with exact
   numbers and not with the plural group only. If the message code cannot select an exact number, stop and report.
3. The number is the number that the user typed: a whole number has no decimal place, and a fraction keeps all its
   digits. U+00A0 comes before "%". Examples: `90 %`, `33.33 %`, `33,33 %` in French.
4. Delete the messages `song-option-song-99`, `song-option-song-99-fee`, `song-option-song-100-fee`,
   `song-option-song-95` and `song-option-song-95-fee` in the texts and in `messages!`. Keep `song-option-in-use` and
   `song-option-other`, which are the labels above the values. `OptionId` does not change.
5. In `value/tests/song_options.rs`, `each_row_and_group_has_a_message` examines the keys of `InUse` and `Other` only. Add
   a test that makes the text of each row of `song_options` from `SongOption::song_part` and `SongOption::fees`, and
   compares the presets with the texts of the five deleted messages.

## Cases

Tests in `language/src/song_option.rs`: 0, 1, 2, 3 and 21 fees in English, French and Quebec French; the numbers 90,
33.33, 100, 0.5 and 0; and a name with `{ $x }` in it, which stays as it is.

## Files

Change `language/src/lib.rs`, `language/src/song_option.rs`, `language/texts/en.ftl`, `language/texts/fr.ftl`,
`language/README.md`, `value/README.md` and `value/tests/song_options.rs`. Change no other file.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and
`cargo test -p musicindex-language -p musicindex-value`. Write all prose in ASD-STE100
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Delete your temporary files.

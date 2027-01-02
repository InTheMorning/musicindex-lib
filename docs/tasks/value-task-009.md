# Value Task 009: The Values Of The Row And Batch Payment Controls

Status: complete. The suite orchestrator accepted the types on 2027-01-02.
Owner: musicindex ADR 0114 R-AMOUNT-3, R-AMOUNT-4, R-AMOUNT-8, R-AMOUNT-9 and R-AMOUNT-11, and ADR 0162. The design is Studio ADR 0389
item 38. The words are in `../musicindex/docs/glossary.md`, section "Row And Batch Payment Controls", in English and in
French.

## Goal

Studio shows the result of one song, of a batch of songs and of a spoken chapter. It calculates no percent and selects no
words.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Payment split | reuse | `value/src/amount.rs` | `split` divides the boost for each new result. |
| Song part result | extend | `value/src/amount.rs` | `SongPartResult` gets two fields. |
| App facts | extend | `value/src/song_apps.rs` | It gets a second table for time splits with their own recipients. |
| Texts | extend | `language/texts/en.ftl` | It gets the labels of the glossary. |
| Value texts | extend | `language/src/song_option.rs` | It gets `pays_text`. |

## Design

1. Add `song_smallest_boost_sats: Option<u64>` and `show_percent: f64` to `SongPartResult`.
   - `show_percent` is the sum of the recipient percents. Do not subtract the song percent from 100.
   - `song_smallest_boost_sats` is the smallest boost in full sats that gives the song 1,000 millisats. It is `None` when
     the song percent is 0.
   - Extend the private `smallest_boost_sats` so that the caller selects the part to read. Do not make a second search.
2. Add `OwnRecipientsResult { own, own_percent, show, show_percent, fees_take_all }` with the same derives as
   `SongPartResult`. `own` and `show` are lists of `RecipientResult` in input order. Add `own_recipients_result(show: &[Entry], own: &[Entry]) -> OwnRecipientsResult`.
   - Use `split` with the show recipients as `episode`, and with one `SongBlock` of 100 percent that holds the own
     recipients. This gives the rules below with no new arithmetic.
   - The show fees come off the full boost first. The own recipients divide the remainder by their shares.
   - A show recipient that is not a fee gets 0. The `fee` flag of an own recipient has no effect.
     Say in the function documentation that no test of an app covers this flag.
   - `own_percent` and `show_percent` are the sums of the percents of each list.
   - `fees_take_all` has the same condition as `SongOption::fees_take_all`. Use one function for the two.
     The app must prevent a write of these recipients when it is set.
   - If the show block has no valid share, the own recipients divide the full boost.
   - The function returns no `Result`, because 100 percent is always valid.
3. In the documentation of `song_part_result`, add the use for a spoken chapter with no time split: a song part of 0 with
   `SongMethod::NoSongPayments`.
4. In `value/src/song_apps.rs`, add `OwnRecipientsGroup` (`PlaybackTime`, `ListenerSelects`, `ShowRecipients`, with
   `key()` in kebab case), `OwnRecipientsFact { group, app, source, date, cut }` and `OWN_RECIPIENTS_FACTS`:
   - `PlaybackTime`: Podcast Guru, test, 2026-12-04, cut of 5 percent that the app keeps (V4).
   - `ListenerSelects`: Castamatic, test, 2026-12-04, cut of 3 percent on top (C4, C6).
   - `ShowRecipients`: Podverse v5, test, 2026-12-04, no cut (P3).

   The labels of the three groups have the keys `own-recipients-apps-` plus `OwnRecipientsGroup::key`.
   Use one constant for the cut of Castamatic in the two tables. Add no other app.
5. Add these messages with the English and French words of the glossary: `song-result-show-gets`, `song-result-show`,
   `song-result-song`, `song-result-own-values`, `song-result-while-song`, `song-result-while-selected-songs` and
   `song-result-pays-show`.
6. Add the message `song-result-pays` and `song_option::pays_text(names: &[&str], language: Language) -> String`.
   - One to three names show in full: `Pays A`, `Pays A and B`, `Pays A, B and C`.
   - Four or more names show two names and the count of the others: `Pays A, B and 2 more`.
   - French: `Paie A`, `Paie A et B`, `Paie A, B et C`, `Paie A, B et 2 autres`.
   - An empty list gives an empty text. Select the form with `EXACT`, as `song-option-values` does.

## Cases

All criteria are mechanical.

- `value/cases/song-part.json`: each case gets `show_percent` and `song_smallest_boost_sats`. Calculate each expected
  value by hand from the shares. Do not copy it from the output of the code.
- A new file `value/cases/own-recipients.json` has these cases: no show fee with own shares 60 and 40 (60 percent from 2
  sats, 40 percent from 3 sats), a show fee of 1 percent, own shares 70 and 30 with show shares 90 and a fee of 10 (63 and
  27 percent, as test C4), a `fee` flag on an own recipient, a show fee that takes all, an empty show block, one own
  recipient with a share of 0, and own recipients with no valid share.
- The test proves each smallest boost: this boost gives 1,000 millisats or more, and 1 sat less gives less.
- `value/tests/song_options.rs`: each fact has a date and a source, and each message key of the facts exists.
- `language/src/song_option.rs`: `pays_text` with 0, 1, 2, 3, 4 and 23 names in English, French and Quebec French, and
  with `{ $x }` in a name.

## Files

Change only `value/src/amount.rs`, `value/src/song_options.rs`, `value/src/song_apps.rs`, `value/src/lib.rs`, `value/tests/song_part.rs`,
`value/tests/own_recipients.rs`, `value/tests/song_options.rs`, `value/cases/song-part.json`,
`value/cases/own-recipients.json`, `value/README.md`, `language/src/lib.rs`, `language/src/song_option.rs`,
`language/texts/en.ftl`, `language/texts/fr.ftl` and `language/README.md`.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and
`cargo test -p musicindex-language -p musicindex-value`. Write all prose in ASD-STE100
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Delete your temporary files.

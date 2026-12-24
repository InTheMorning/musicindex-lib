# Language Task 007: The French Texts

This task writes the French texts of the crate `musicindex-language`. musicindex ADR 0162 owns the rules, and
`docs/glossary.md` of musicindex owns the words (commit `79b3359`).

## Work

1. `language/texts/fr.ftl` has a text for each message of `en.ftl`.
2. `language/texts/fr-CA.ftl` has only the messages with a different word: "Liste de lecture", "Balado" and
   "Commanditaire".
3. `live-not-reviewed` and `action-report-concern` have the French sentences of musicindex ADR 0164 R-EXPLICIT-7 and
   R-EXPLICIT-8.
4. A no-break space (U+00A0) is before a colon, after « and before » (R-LANG-2 item 6).
5. `Language::from_tag` gives `Fr` or `FrCa` for each French tag.
6. The message `library-unverified-link` goes away. The row of a followed playlist with an unconfirmed publisher shows
   the message `link-row-claim`: "claim" in English and "revendication" in French. musicindex ADR 0143 R-LINKSTATE-2
   owns this word.
7. `search/scripts/write-module-texts.mjs` writes the French texts into `search/web/query-text.mjs`. The website copies
   this module.

## Texts That Stay English

A search of each crate on 2026-12-24 found no other English text that a listener sees.

- `NodeAddressError` and `LibraryAddError` have an English error text. The app must use the error value to select its
  own sentence.
- "Boost from NAME" and "LIVE on" are texts of a boost record (R-LANG-7 item 1).

## Session Choices, Open For The Operator

- `library-new-accessibility` ends with "Nouveauté", because the word "Nouveautés" names the list.
- `boost-retry` starts with "Renvoi", the noun of the button "Renvoyer".
- `boost-payments-footer` uses "Répartition" for the split of the full amount. The glossary word "Part" is the share of
  one recipient.
- The removal text of a track or a release uses the masculine form, as the glossary text "« Night Drive » retiré".

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Messages, tags and bundles | extend | language/src/lib.rs | A French tag gives French. |
| Text guard | reuse | language/tests/texts.rs | It finds an absent key and an equal `fr-CA` text. |
| Report cases | extend | api/cases/report-cases.json | One case for `fr` and one for `fr-CA`. |

## Acceptance criteria (mechanical)

1. The guard finds no absent key, no unknown value and no equal `fr-CA` text.
2. A unit test formats each message in the two French languages with the counts 0, 1, 2 and 1000000. It fails when a
   message uses the English fallback.
3. The report cases for `fr` and `fr-CA` pass in Rust, Swift and Kotlin.
4. `deno test -A search/tests/` passes. It compares the module texts with the Fluent files.
5. The phone library stays less than 1 MB above `2034e2d`.

## Acceptance criteria (visual, open)

1. A French reader examines `fr.ftl`.
2. A reader from Quebec examines `fr-CA.ftl` together with `fr.ftl`.

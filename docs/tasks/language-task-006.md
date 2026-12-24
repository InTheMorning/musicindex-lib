# Language Task 006: The French Of Quebec

This task adds the language `fr-CA` to the crate `musicindex-language`. Operator choice, 2026-12-24: the suite gets a
Quebec French text. musicindex ADR 0162 owns the rules
(`/home/citizen/build/musicindex/docs/adr/0162-each-client-shows-its-text-in-the-language-of-the-reader.md`).

## Work

1. `Language` gets the value `FrCa`, with the tag `fr-CA`.
2. `Language::from_tag` gives `FrCa` for French with the region `CA`. `fr_CA` and `fr-Latn-CA` are also such tags. Each
   other French tag gives `Fr`. While `fr.ftl` has no message, each French tag gives `En`, as now.
3. Add `language/texts/fr-CA.ftl`. It holds only the messages that differ from `fr.ftl`. At this time it has only a
   comment that states this rule.
4. The lookup sequence is `fr-CA`, `fr`, English. The bundle of `FrCa` gets the resource of `fr.ftl`, and then the
   resource of `fr-CA.ftl` with `add_resource_overriding`. Thus a message of `fr.ftl` also shows the numbers of `fr-CA`.
   An English fallback text keeps the English number form.
5. The number text and the plural rules use the ICU data of the exact tag. ICU gives U+00A0 or U+202F as the group sign.
   Do not write a group sign in the code.
6. `Language::number_formatter` gets `FrCa`.
7. Make a private function for the bundle with the file texts as input. The unit tests can then use small texts.

## Tests

1. The guard in `language/tests/texts.rs` reads `fr-CA.ftl` as the variant of `fr.ftl`, not as a full translation. A
   file with a region in its name is a variant of the file of its base language.
2. The guard finds each `fr-CA` message that has no `fr` message. Its text is:
   "ADR 0162 R-LANG-8: `fr-CA` has `count-sat`, but `fr` has no text for it. Add the key to language/texts/fr.ftl."
3. The guard finds a `fr-CA` message with the same content as the `fr` message, because the file holds only differences.
   Its text tells the author to remove the key from `language/texts/fr-CA.ftl`.
4. The guard finds a named value that the English message does not have, as for a full translation.
5. Tests with small incorrect texts prove items 2, 3 and 4.
6. Unit tests with small texts prove the lookup: a message in the two French files, a message only in `fr`, and a
   message only in English.
7. Unit tests prove the tags of item 2 of the work: `fr-CA`, `fr_CA`, `fr-Latn-CA`, `fr`, `fr-FR` and `fr-BE`.
8. The list of the number signs for `FrCa` and `Fr` is in a test with the number 1234567.5.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Messages, tags and bundles | extend | language/src/lib.rs | It gets one more language. |
| Text guard | extend | language/tests/texts.rs | It gets the check of a variant file. |

## Acceptance criteria (mechanical)

1. Each test of the section Tests passes.
2. Each existing test passes with no change of its result.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and
`cargo test -p musicindex-language -p musicindex-api`. The main session runs the other checks.
Change `language/README.md` only for the new file and the lookup sequence. Write comments and documents in Simplified
Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit.
Put temporary files of more than 100 MB in `target/`.

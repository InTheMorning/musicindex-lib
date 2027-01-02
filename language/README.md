# Language

`musicindex-language` gives clients the shared messages and number formats.
musicindex ADR 0162 owns the rules.
The client supplies a language tag and the named values for each message.
The apps own their labels.

## Message files

Use `NUMBER($name)` for a number in the text.
Use `PLURAL($name)` to select a text with the plural rules of the language.
Use `EXACT($name)` to select a text with numeric variants for small counts such as `[0]` and `[1]`.
English supplies the text and number format if the selected language has no message for the key.

The file `texts/fr-CA.ftl` contains only messages that differ from `texts/fr.ftl`.
For Quebec French, the crate looks for each message in `fr-CA`, then in `fr`, then in English.
The crate uses Quebec French number formats for messages from the two French files.

A client with its own Fluent files gives `Language::number_formatter` to `FluentBundle::set_formatter`.
Its messages then use `{ $name }`, and the functions `NUMBER` and `PLURAL` are not necessary.

## Credit roles

The `credit_roles` module gives the list of credit roles and groups and their names.
musicindex ADR 0162 R-LANG-10 owns the list and the rules for its names.
The function `find_group` finds the group of the list for the group text of a feed.
It finds "Video Post-Production" for `video-post-production`. An app uses it and does not compare group names itself.

A French name uses a neutral form where possible, for example "Batterie" (item 9).
A name with no neutral form gives the full pair, for example "Invité / Invitée". An app shows the pair as one name.

One item is open for the operator: in English, a listed role uses the capitals of its name in the list (item 4).

## Show payment options

`song_option::values_text` gives the text for the song part and the fee recipients.
Give the fee recipient names in recipient sequence.
The text gives the names for one or two fees and the count for three or more fees.
The song part keeps all the decimal digits of the input number.

`song_option::pays_text` gives the payment text for a spoken chapter with its own recipients.
Give the names in recipient sequence.
The text gives all names for one to three recipients.
For four or more recipients, the text gives two names and the count of the other recipients.
Use `song-result-pays-show` when the chapter pays the show recipients.

## Open choices

The texts in `texts/fr.ftl` and `texts/fr-CA.ftl` are a draft.
A French reader and a reader from Quebec must examine them (musicindex ADR 0162 R-LANG-6).
The glossary of musicindex (`docs/glossary.md`) owns the French words.
Its mark `[fr-CA: WORD]` gives the word for Quebec French.

## Check

Use this command from the repository root.

```sh
cargo test -p musicindex-language
```

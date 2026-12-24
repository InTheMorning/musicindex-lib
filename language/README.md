# Language

`musicindex-language` gives clients the shared messages and number formats.
musicindex ADR 0162 owns the rules.
The client supplies a language tag and the named values for each message.
The apps own their labels.

## Message files

Use `NUMBER($name)` for a number in the text.
Use `PLURAL($name)` to select a text with the plural rules of the language.
English supplies the text and number format if the selected language has no message for the key.

The file `texts/fr-CA.ftl` contains only messages that differ from `texts/fr.ftl`.
For Quebec French, the crate looks for each message in `fr-CA`, then in `fr`, then in English.
The crate uses Quebec French number formats for messages from the two French files.

A client with its own Fluent files gives `Language::number_formatter` to `FluentBundle::set_formatter`.
Its messages then use `{ $name }`, and the functions `NUMBER` and `PLURAL` are not necessary.

## Open choices

`texts/fr.ftl` and `texts/fr-CA.ftl` have no messages at this time, so each French tag gives English.
The glossary of musicindex (`docs/glossary.md`) owns the French words.
Its mark `[fr-CA: WORD]` gives the word for Quebec French.

Only the boost messages are in this crate at this time.
Subsequent tasks move the other shared messages.

## Check

Use this command from the repository root.

```sh
cargo test -p musicindex-language
```

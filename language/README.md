# Language

`musicindex-language` gives clients the shared messages and number formats.
musicindex ADR 0162 owns the rules.
The client supplies a language tag and the named values for each message.
The apps own their labels.

## Message files

Use `NUMBER($name)` for a number in the text.
Use `PLURAL($name)` to select a text with the plural rules of the language.
English supplies the text and number format if the selected language has no message for the key.

## Open choices

The French file needs the words in the glossary before it can ship.

The glossary of musicindex (`docs/glossary.md`) owns the French words.
Operator choice, 2026-12-24: "Track" is always "Piste", for example "1 piste". "Playlist" is "Liste de lecture".
"Titre" is only for a title, and "Song" stays "Morceau".

Only the boost status messages are in this crate at this time.
Subsequent tasks move the other shared messages.

## Check

Use this command from the repository root.

```sh
cargo test -p musicindex-language
```

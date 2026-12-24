# Language Task 005: The Search Texts And The Website Module

This task moves the texts of the search crate to the Fluent files. It also gives them to `search/web/query-text.mjs`.

## Rules For Each Text

musicindex ADR 0162 owns the rules
(`/home/citizen/build/musicindex/docs/adr/0162-each-client-shows-its-text-in-the-language-of-the-reader.md`).
`api/src/boost/status_text.rs` is the example.

- Each function or method that gives text gets `language: Language` as its last parameter. In `ffi`, the parameter is
  `language: String` with no default value. This includes a function that gives a view with text.
- A sentence is one message with named values. Do not join translated parts, and do not select a plural in the code.
  A sentence with two counts selects the two forms in the message. A sentence with an optional part is two messages.
- " · " can join independent parts of a line, because the line is a list.
- A constant with text becomes a function with the language.
- Each number in a text gets the number form of the language. Each English result stays the same, with one exception:
  a count from 1000 gets the group sign. Name each changed case in the report.
- The state of an object holds no translated text. It holds a code, and the view makes the text. If the state of an
  object must hold a text, stop and report it.
- An external error cause, a log line and a text of a boost record stay as they are (R-LANG-7).
- A doc comment with an example uses `Language::En`. A case file runs with `en`. No French text exists at this time.

## Work

1. `search/src`: `note.rs`, `field_list.rs`, `query.rs`, `plan.rs` and `saved_filter.rs`. This includes the field
   descriptions, the value descriptions, the placeholders and each error text.
   - A field token, a fixed value and an example query stay as they are (R-LANG-7 item 1). In an example such as
     `artist:"artist name"`, the words in quotation marks are the placeholder, so they are translated.
   - A token list is one named value. Its last separator is one message: "{ $first } and { $last }".
   - `scope_note` has one message for each scope, and the count of fields selects the verb.
   - `std::fmt::Display` of an error stays in English, for a log.
2. `search/web/query-text.mjs`: the texts are in one block between the lines `// BEGIN TEXTS` and `// END TEXTS`, with
   one object for each language. The orchestrator session accepted this form on 2026-12-24 (ADR 0162 Open Points
   item 6).
   - The script `search/scripts/write-module-texts.mjs` writes the block from `language/texts/*.ftl`. It takes only the
     keys that start with `search-` and `kind-`. It stops with an error for a Fluent form that it does not know.
   - A language with an empty file has no object.
   - `createQueryText({ language })` looks for each key in the object of the tag, then of its base language, then of
     English. Thus `fr-CA` uses `fr-CA`, then `fr`, then English, and `fr-BE` uses `fr`, then English. No `language`
     value gives English. A test proves this order with objects that the test supplies.
   - The number form is the form of the tag. For `fr-CA`, it is the Quebec French form also for a text from `fr`. If
     the French objects have no text, the number form is English, as in `Language::from_tag`.
   - `Intl.PluralRules` selects a plural form, and `Intl.NumberFormat` gives a number.
   - The result of `createQueryText` gets `fieldTable` and `kindLabel` in the selected language. Delete the exports
     `fieldTable` and `kindLabel` of the module, and change each test that uses them.
   - The module keeps no dependency and no build step.
3. `search/tests/query_text_module.test.mjs` runs the script in memory and compares the block. The failure text is:
   "ADR 0162 R-LANG-1: the texts of query-text.mjs differ from language/texts. Run
   node search/scripts/write-module-texts.mjs."
4. `ffi/src/search.rs` and `wasm/src/lib.rs` get the language for each function that gives text. An example query has no
   language when it has only field content.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Messages and number form | extend | language/src/lib.rs | It gets the messages of the search crate. |
| Website query module | extend | search/web/query-text.mjs | It gets the texts of each language. |
| Script for the block of texts | new | search/scripts/write-module-texts.mjs | Searched search/scripts and scripts. No script reads a Fluent file. |

## Acceptance criteria (mechanical)

1. `search/cases/query-text-cases.json` passes in Rust and in JavaScript with no changed English text.
2. The test of item 3 passes, and it fails when one character of the block changes.
3. The guard of ADR 0162 R-LANG-8 passes.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
The main session runs the Swift, Kotlin and JavaScript checks, but change their test sources for each new signature.
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit.
Put temporary files of more than 100 MB in `target/`.

Also run `deno test -A search/tests/`. The script and the tests must run with Node.js 22 and with Deno, because Node.js is
not installed on each computer.

# Language Task 002: The Other Boost Texts

This task moves the texts of the boost modules to the Fluent files. Language task 001 made the crate
`musicindex-language`.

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

1. `api/src/boost/heart.rs`: `auto_boost_line_before`, `auto_boost_heart` and `auto_boost_line_after`. The line with
   ", after 3:05 more" is a different message from the line without it. The line after a boost has one message with
   recipients and one without recipients.
2. `api/src/boost/history.rs`: `result_words`, `result_line`, `part_label`, `path_text` and `reason_text`. The marks
   "✓", "✕" and "?" stay. The code and the message of a wallet error are named values.
   - `path_text` gives a `String` for each part, and not an `Option`. The four texts are "Keysend", "Lightning address",
     "Lightning address, keysend" and "Lightning address, invoice". Each text is one message. The two phone apps now
     put the path in lowercase and join it to their own text (ADR 0162 R-LANG-4 item 2). With the full text, they show
     the result with no change.
   - The `path` values of the `part_texts` steps in `api/cases/boost/history-cases.json` change to these texts.
3. `api/src/boost/routes.rs`: `BoostRoutes::new`, with each text of the rows, the groups and the segments. The percent
   text is not a message, because its form is the same in each language (ADR 0075 R-VALUE-5 item 1). Make the public
   function `percent(value: f64, language: Language) -> String` in `language/src/number.rs`: one decimal place with
   `Rounding::HalfUp`, then U+00A0, then "%". A message gets this text as a named value.
   " fee" in the accessible name is part of one message. The sort uses the numbers and
   not a text.
4. `api/src/boost/settings.rs`: each `FieldEdit::Invalid` text. `edit_number` gets one message for the amount, one for
   the time and one for the limit. The parse functions do not change: they read what the person writes.
5. `api/src/boost/sheet.rs`: each text function and the two footers.
6. The same functions in `ffi/src/boost.rs`.
7. Do not change `record.rs`, `song_record.rs` and `lightning_address.rs`: their texts go into a boost record.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Messages and number form | extend | language/src/lib.rs | It gets the messages of the boost modules. |

## Acceptance criteria (mechanical)

1. Each case file of `api/cases/boost` and the list `percent_text_cases` of `value/cases/percentages-cases.json`
   pass. A new test beside the test of `percent_text_cases` runs the list `percent_text_language_cases` of the same
   file with the language of each entry. The test selects `Language::Fr` directly for `fr`, because `Language::from_tag`
   gives English while the French file has no message.
2. The guard of ADR 0162 R-LANG-8 passes.
3. `noun` in `api/src/boost/mod.rs` does not exist.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
The main session runs the Swift, Kotlin and JavaScript checks, but change their test sources for each new signature.
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit.
Put temporary files of more than 100 MB in `target/`.

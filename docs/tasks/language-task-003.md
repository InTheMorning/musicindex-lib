# Language Task 003: The Player, Wallet, Station And Page Texts

This task moves the texts of the modules below to the Fluent files.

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

1. `nwc/src/text.rs`: each text. `connected_text` has one message with an alias and one without an alias. Each message
   is the full text of two sentences.
2. `api/src/player/`: `end_action.rs` (`label`), `limits.rs` (the two end texts), `play_time.rs` (`behind_live` and
   `spoken`), `screen.rs` (each text of the views and the constants) and `transport.rs` (`status_text` and
   `error_message`). The clock text "3:05" does not change. A spoken duration has one message for each combination of
   hours, minutes and seconds. `log.rs` does not change, because it gives diagnostics text.
3. `api/src/station.rs`: the text of each error. The error stays a code.
4. `api/src/download/`: `item_state.rs` and `track_actions.rs`.
5. `api/src/info_menu.rs`: each title. "Nostr" is a name and stays.
6. `api/src/page_header.rs`: each word and text. The label "updated" and its date are one message: `PageLineDate` gets
   `updated: bool` in place of `label`. The reversed order is a different message from the usual order.
   `page_total_text` has one message for each combination of the unit and the time parts.
7. `api/src/pill.rs`: `Removal::text` and `UpNextPlace::text`, and the undo labels. The model keeps the `Removal`, and
   `PillModel::view(language)` makes the text.
8. `api/src/request.rs` and the scope titles in `api/src/lib.rs`. `ListState::Failed` and similar states hold a code
   in the model, and the view makes the text. Follow the callers in `api/src/search_list.rs`,
   `api/src/artist_browse.rs`, `api/src/recent_feeds.rs`, `api/src/recent_tracks.rs`, `api/src/artist_names.rs`,
   `api/src/live_tab.rs` and `api/src/feed_page.rs` only for these two items.
9. `stream/src/track_lines.rs`: `now_playing_artist` and the default artist "Live radio".
10. `PLACEHOLDER_TITLE` in `relay-client` does not change: the relay sends it, and code compares it.
11. The same functions, records and objects in `ffi/src`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Messages and number form | extend | language/src/lib.rs | It gets the messages of these modules. |

## Acceptance criteria (mechanical)

1. Each case file of the changed modules passes.
2. The guard of ADR 0162 R-LANG-8 passes.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
The main session runs the Swift, Kotlin and JavaScript checks, but change their test sources for each new signature.
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit.
Put temporary files of more than 100 MB in `target/`.

# Language Task 004: The Row, Page And Library Texts

This task moves the texts of the publisher crate, the lists, the feed page and the Library to the Fluent files.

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

1. `publisher/src`: `kind.rs`, `curators.rs`, `link_state.rs`, `roles.rs`, `row_text.rs`, `release_artist.rs` and
   `names.rs`, each function that gives a shown word. `ReleaseKind::label` in `search/src/kind.rs` also gets the
   language. `KnownRole::from_word` reads feed data and does not change.
2. `api/src/search_list.rs`, `artist_browse.rs`, `feed_page.rs`, `recent_feeds.rs`, `recent_tracks.rs`,
   `artist_names.rs` and `live_tab.rs`: each view gets the language. The model keeps the facts of a row, and the view
   makes the words. No sort and no comparison uses a translated word.
3. The stored type word. The Library file and the records `LibraryRelease` and `LibraryTrack` keep the English word in
   `type_word`, for example "Album". It is a stored value, and an app can give the record back to the Library. Thus it
   is never translated.
   - `LibraryTrack::from_page` and `LibraryRelease::from_page` make the English word from the group, the stated kind
     and the track count. They do not read the word of the page view.
   - A new function `stored_type_word_text(type_word: &str, language)` in `api/src/library/mod.rs` gives the shown
     word. An unknown word stays as it is. Add it to `ffi/src/library.rs`.
   - Each Library view that is not a stored record gives the translated text.
4. `api/src/library/new_items.rs`, `artists.rs`, `playlists.rs`, `public.rs`, `lists.rs` and `private_feed.rs`: each
   shown text. `track_count` in `new_items.rs` has one message for "tracks" and one for "new tracks". The group
   names such as "Today", the count "2 new items" and the VoiceOver label "…, New" are in `new_items.rs`. The error texts
   of a private feed get the language.
5. The stored title "Untitled feed" stays in English in the file. `private_release_row` shows the message of the
   language when the title is this text.
6. The texts of `api/src/library/add.rs` and `api/src/library/stored.rs` are errors for the developer. They stay.
7. The same functions, records and objects in `ffi/src`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Messages and number form | extend | language/src/lib.rs | It gets the messages of these modules. |

## Acceptance criteria (mechanical)

1. Each case file of the changed modules passes.
2. The guard of ADR 0162 R-LANG-8 passes.
3. A test proves that `from_page` stores the English word when the page view has a different word.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
The main session runs the Swift, Kotlin and JavaScript checks, but change their test sources for each new signature.
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit.
Put temporary files of more than 100 MB in `target/`.

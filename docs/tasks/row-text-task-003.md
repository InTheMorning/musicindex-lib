# Row Text Task 003: An Episode Row Has Three Lines And A Place For Its Listening State

An episode row of the two phone apps gets the show name on line two, and the date with the duration on line three.
The owner is musicindex ADR 0178 R-EPISODEROW-1 to R-EPISODEROW-4 (`../musicindex/docs/adr/0178-*.md`), with the lines of
musicindex ADR 0180 R-ROWTEXT-4. Read these rules first.

Task 002 made `row_lines`, `RowList` and `RowItem` in `api/src/row_lines.rs`. Extend them.

The store of plays has no design (ADR 0178 R-LISTEN-4 items 6 and 7). Thus each episode of the crate is "Not started" at this time.
Do not make a store, a file, a menu entry, the group **Show** or the rules of R-LISTEN-1 to R-LISTEN-6 and R-HIDEPLAYED-1.

## Work

1. `RowList` gets two values:

   | `RowList` | Line two | Line three |
   | --- | --- | --- |
   | `LibraryEpisodes` | feed name | date `Day`, duration |
   | `ShowPage` (the show page and the Library page of a show, public or private) | date `Day`, duration | None |

   An episode in `SearchLibrary` and in `SearchPodcasts` gets line three: date `Day`, duration. Its line two does not change.
2. Make `RowListening`, an enum with `NotStarted` (the default), `Started { position_secs: i64 }` and `Played`. `RowItem` gets
   `listening: RowListening`.
3. `RowPart` gets two variants: `TimeLeft { text: String }` and `Played { word: String }`. In the line with the date, the second part
   of an `Episode` is (R-EPISODEROW-3):
   - `NotStarted`: the duration.
   - `Started`: the time left. The remaining time is the duration minus the position. A part of a minute counts as a full minute, and the
     smallest value is 1 minute. The forms are "44 min left", "1 h 5 min left" and "2 h left". With no known duration, the
     part is absent.
   - `Played`: the word "Played", also with no known duration. The app draws the check mark before it.
   Only an `Episode` uses `listening`.
4. Make `RowListeningLook { progress: Option<f64>, played: bool }` and
   `pub fn row_listening_look(item: &RowItem) -> RowListeningLook`. `progress` is the played part of the duration, from 0 to 1. It is present
   only for a started episode with a known duration. `played` tells the app to use the secondary color for the title.
5. Add the texts to `language/texts/en.ftl` and `language/texts/fr.ftl`, in the way of the other texts of these files. The French
   texts are drafts: "44 min restantes", "1 h 5 min restantes", "2 h restantes" and "Écouté". Use the singular form for one unit.
6. `SearchListRow` and `FeedPageRow` get `listening: RowListeningLook`. Fill it with `row_listening_look`. Each row is `NotStarted`.
7. `FeedPageRow`: a page of a podcast has the list `ShowPage`, and its item is an `Episode`. The date is the publish date of the
   episode, also for a row with no media. A music release keeps `ReleasePage`, and a playlist keeps `PlaylistPage`.
8. `ffi/src/row_lines.rs` and the records of item 6 get the bindings. `listening` in `RowItem` has a UniFFI default.
9. `api/cases/row-lines-cases.json` gets cases, and the three runners run them. A case can have `look`, the expected result of
   `row_listening_look`. Make these cases:
   - for each of the two new lists: a full episode, no date, no duration, neither, and for `LibraryEpisodes` no show name.
   - `SearchLibrary` and `SearchPodcasts`: an episode with a date and a duration.
   - `LibraryEpisodes`, in English and in French: a started episode with 20 s, 44 minutes, 1 h 5 min and 2 h left. Add 43 min and 1 s, which
     gives "44 min left", and 59 min and 1 s, which gives "1 h left". Also add a started episode with no duration, a position
     after the end, and a played episode with and without a duration.
   - `Queue`: an episode with the state `Started` gives the same line as with `NotStarted`.

   Work out each expected line from the rules, not from the output of the code. Correct the present cases of task 002 for an
   episode in Search.
10. `api/tests/row_lines_cases.rs`: a test of `lines` for a show page and for an episode row of Search.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Row lines | extend | api/src/row_lines.rs | Task 002 made the function and the lists. |
| Row line cases | extend | api/cases/row-lines-cases.json | Three runners read it. |
| Texts | extend | language/texts/en.ftl | Each shown word of the crate is there. |
| Show page rows | extend | api/src/feed_page.rs | `FeedPageRow` has the row. |
| Search rows | extend | api/src/search_list.rs | `podcast_row` makes the episode row. |
| Listening look | new | api/src/row_lines.rs | Searched api/src/player, api/src/library and api/src/download. No type has the listening state of an item. |

## Acceptance criteria (mechanical)

1. Each case of item 9 passes in Rust, Swift and Kotlin.
2. The lines of `Queue` and of the playlist lists do not change.
3. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass.
4. `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh` pass. If a tool is not available, say so in the report.

## Constraints

Do not commit. Each new public item has documentation. Do not name musicindex ADR 0122 in new text.
Do not make a file of more than 100 MB in `/tmp`, and delete your temporary files.
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
In the report, name each place where this file and the code do not agree, and what you did.

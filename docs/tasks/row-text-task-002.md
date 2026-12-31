# Row Text Task 002: The Library Gives The Text Lines Of Each Row

The two phone apps make their own second line, and the lines differ. The crate must give the lines of each row.
The owner is musicindex ADR 0180 R-ROWTEXT-1 to R-ROWTEXT-4 (`../musicindex/docs/adr/0180-*.md`). Read these four rules first.

Do only the lines in the columns "Line two" and "Line three". Do not make a line that only the last column gives. That
column is open for the operator.

Task 001 made the types in `api/src/row_lines.rs`. Extend them. The next task adds line three of an episode, the Library view
"Episodes" and the show page, so do not make those here.

## Work

### 1. The types in `api/src/row_lines.rs`

1. Add these variants to `RowPart`:
   - `Credit { text: String, fallback: bool }`. `fallback` is `true` for "Unknown artist" (R-ROWTEXT-1 item 3).
   - `FeedName { text: String }`: the name of a show or of the feed of a live item.
   - `ItemTitle { text: String }`: the title of a matched track or of a live item.
   - `Count { kind: RowCountKind, value: u64, text: String }`. `RowCountKind` is `Track`, `Release`, `Playlist` or `Single`.
     `text` is the count with its word in the language of the labels, for example "3 releases". Use the `count-` messages of
     `language/`. For a group of singles, use the function that gives `SinglesGroup::count_text`.
   - `Duration { secs: i64 }`.
   - `DateRange { oldest: i64, newest: i64 }`, in Unix seconds.
   - `LiveNow { word: String }`. The word is the message `station-live-now`. The app draws the live dot before this part.
   - `StartTime { unix_secs: i64 }`: the scheduled start. The app writes it with the start time function of the crate.
2. Make `RowItem`, a record of facts with public fields. Derive `Clone, Debug, Eq, PartialEq`. Give it
   `RowItem::new(kind: RowItemKind)` with each other field empty. The fields:
   - `kind: RowItemKind`: `Release`, `Show`, `Track`, `Episode`, `Playlist`, `Publisher`, `SinglesGroup`, `Live`.
   - `type_word: Option<String>`: the word of a release or the role word of a publisher, with no state word.
   - `dot: Option<RowLineDot>`: the dot of a publisher or of a link state.
   - `link_state: Option<LinkState>`.
   - `credit: Option<String>`: the name in the feed. Never a fallback text.
   - `credit_unread: bool`: the item is not read yet or is not in the index. Then no fallback credit shows.
   - `feed_title: Option<String>`, `item_title: Option<String>`.
   - `count: Option<u64>`, `date: Option<i64>`, `oldest_date: Option<i64>`, `duration_secs: Option<i64>`.
   - `live: Option<RowLive>`, with `RowLive::Now` and `RowLive::Starts { unix_secs: i64 }`.
3. Make `RowList`, an enum with one value for each list below, and
   `pub fn row_lines(list: RowList, item: &RowItem, language: Language) -> Vec<RowLine>`.

### 2. The lines of each list

"type" is the type word with its dot. "state" is the state word of an unconfirmed link, from the helper of task 001.
The parts have the sequence of the table.

| `RowList` | Line two | Line three |
| --- | --- | --- |
| `LibraryArtists` | dot of the item, count `Release`, state | None |
| `LibraryReleases` | type, credit | None |
| `LibraryTracks` | credit, duration | None |
| `LibraryShows` | credit | None |
| `PersonalPlaylists` | count `Track` | None |
| `LibraryCurators` | count `Playlist`, date `Day` | None |
| `LibraryPublicPlaylists` | credit | None |
| `EntityPageReleases` (artist, artist name and Backstage page, with **Claims**) | dot, type, date `Year`, state | None |
| `CuratorPagePlaylists` | nothing for a confirmed link, else dot, state | None |
| `ReleasePage` | duration | None |
| `PlaylistPage` | credit, duration | None |
| `SinglesPage` | nothing | None |
| `SearchLibrary` | type, credit, duration. A track has the word "Track". An episode has type, feed name | `item_title` of a release, when present |
| `SearchReleases` | type, credit | None |
| `SearchTracks` | credit, duration | None |
| `SearchArtists` | dot of the item, count `Release`, state | None |
| `SearchBackstage` | dot of the item, role word, state | None |
| `SearchPodcasts` | a show: type, credit. An episode: type, feed name | None |
| `BrowseReleases { singles_only: bool }` | type, credit. With `singles_only`: credit | None |
| `BrowseSinglesGroups` | count `Single`, date range | None |
| `BrowseTracks` | credit, duration | None |
| `BrowseArtists` | dot of the item, count `Release`, state | None |
| `BrowseBackstage` | dot of the item, role word, count `Release`, state | None |
| `BrowsePodcasts` | credit | None |
| `Queue` (**Queue**, **Next from** and **History**) | credit | None |
| `LiveItems` (the Live tab, and the Live section of an artist page) | feed name | live now or start time |
| `LivePageRow` (the live row of a release page and a show page) | `item_title` | None |

Rules for each list:

1. A part with no value is absent, and a line with no dot and no part is absent (R-ROWTEXT-3 item 1). A text of white space, a
   duration of zero or less and a count of zero are not values.
2. A `Release` or a `Track` with no credit gives "Unknown artist" with `fallback: true` where the table has a credit, except with
   `credit_unread` (R-ROWTEXT-3 item 2). Each other kind with no credit has no credit part.
3. The dot of an item type shows only with its type word. A release and a show have `RowDot::Feed`, a track and an episode have
   `RowDot::Track`, and a playlist has `RowDot::Playlist`, all filled. A release with no type word shows no dot in
   the lists of this table, except `EntityPageReleases`, where the dot of a link state also shows (rule 4).
4. The dot of a link state also shows with no type word, and for `Confirmed` it is filled. `LinkState::Name` has no
   dot and no state word (musicindex ADR 0143 R-LINKSTATE-3).
5. The crate gives the words "Track", "Episode", "Show" and "Playlist" from `kind`. The caller gives the word of a release and of a
   publisher.
6. A credit or a feed name that is equal to the title of the row is a job of the caller only for `LiveItems`: `feed_title` is
   `None` when the feed has no title. Add no other comparison.

Make `entity_work_line` of task 001 build a `RowItem` and call `row_lines`, so that one function gives each line.

### 3. The rows that the crate makes

These rows get `lines: Vec<RowLine>`. The crate fills it with `row_lines`. The other fields stay, because the apps read them until
they draw `lines`.

| Row | List | Facts |
| --- | --- | --- |
| `SearchListRow` | From the scope of the view. The row function gets the scope. `SearchListView::publishers` uses `SearchArtists` | The count is `two_way_link_count`. A playlist row and a publisher row have the credit of `named_artist_line` |
| `RecentFeedRow` | `BrowseReleases`, `BrowsePodcasts`, and `SinglesPage` for the rows of a group page | `singles_only` is `true` for `ReleaseFilter::Singles` |
| `SinglesGroup` | `BrowseSinglesGroups` | |
| `RecentTrackRow` | `BrowseTracks` | |
| `ArtistBrowseRow` | `BrowseArtists`, `BrowseBackstage` | The count that the subtitle uses |
| `LibraryArtistRow` | `LibraryArtists` | The count is the number of `feed_guids`. Fill the lines after the row is complete. The dot has the color `RowDot::Role(KnownRole::Artist)`. A row with no link state has no dot |
| `LibraryFollowRow` | `LibraryCurators`, `LibraryPublicPlaylists` | A followed playlist and a public playlist have the credit of `named_artist_line`. The word "claim" of `note` is not in the line |
| `FeedPageRow` | `ReleasePage`, `PlaylistPage` | `credit_unread` is `true` when the row has no track. A page of a podcast has the list `ReleasePage` until the next task |
| `LiveTabRow` | `LiveItems` | `shows_live_dot` gives `RowLive::Now`. Else the section `StartingSoon` with a scheduled start gives `RowLive::Starts`. Else nothing |

`LiveTabRow` also goes from the app into the crate. If a row of the app needs `lines` there, keep the value that the app gives.

The role word of a publisher has no state word. `TypeWord::word` of `publisher/src/row_text.rs` joins the two. Add
`role_word: Option<String>` to `TypeWord`: the word before the join, `None` for a claim and for an artist name, and the same value as
`word` when no state is joined. Do not change `word`.

The apps call `row_lines` for `LibraryTrack`, `LibraryRelease`, `LibraryShowRow`, `PersonalPlaylist`, `QueueItem` and `FeedLiveRow`,
because the crate shares these records between lists. Do not add `lines` to them.

### 4. The bindings and the cases

1. `ffi/src/row_lines.rs`: the bindings of each new type, and `row_lines(list, item, language)`. Give each optional field
   of `RowItem` and `credit_unread` a UniFFI default, so that an app names only the facts that it has. Each row of item 3 gets
   `lines` in the bindings.
2. `api/cases/row-lines-cases.json`: one case file with a list of cases. Each case has `name`, `list`, `language`, `item` and
   `lines`. An `item` names only the fields that have a value. Make these cases:
   - for each list, a full item and an item with no optional value.
   - the same track in `LibraryTracks` and in `SearchLibrary`.
   - the same single in `BrowseReleases` with `singles_only` `false` and `true`, and in `EntityPageReleases` with a confirmed link and with
     a claim.
   - a track in `Queue` with no credit, and an episode in `Queue` with no credit.
   - each link state in `LibraryArtists`, `SearchArtists`, `BrowseArtists`, `SearchBackstage` and `BrowseBackstage`.
   - a `PlaylistPage` item with `credit_unread`.
   - three cases in French with a count, a type word and a state.

   Work out each expected line from this file and ADR 0180, not from the output of the code.
3. `api/tests/row_lines_cases.rs`, `ffi/tests/swift/api/main.swift` and `ffi/tests/kotlin/api/ApiCases.kt` run the case file. Use the
   line helper of task 001.
4. `api/tests/row_lines_cases.rs` also has one test for each row of item 3. The test gives a response through the public API of the list and
   compares `lines`. Use the smallest response of the present case files. Do not add `lines` to the present case files.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Row line types | extend | api/src/row_lines.rs | Task 001 made the first parts. |
| Credit fallback | reuse | publisher/src/row_text.rs | `unknown_artist` and `track_credit_line` give the text. |
| Type words | extend | publisher/src/row_text.rs | `TypeWord` gets the role word with no state. |
| Link state words | reuse | publisher/src/link_state.rs | `label` and `row_text` give the words. |
| Count words | reuse | language/texts/en.ftl | The `count-` messages give the words. |
| Row list and row facts | new | api/src/row_lines.rs | Searched api/src/search_list.rs, api/src/phone_list.rs and api/src/library/lists.rs. No type names each list of the apps. |
| Row line cases | new | api/cases/row-lines-cases.json | Searched api/cases. No file has each list as a context. |

## Acceptance criteria (mechanical)

1. Each case of item 4 passes in Rust, Swift and Kotlin.
2. Each row of item 3 has a test of its `lines`.
3. No present case file changes, except for `api/cases/feed-page-cases.json` if its works need it.
4. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass.
5. `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh` pass. If a tool is not available, say so in the report.

## Constraints

Do not commit. Each new public item has documentation. Do not name musicindex ADR 0122 in new text, because ADR 0180 replaces it.
Do not make a file of more than 100 MB in `/tmp`, and delete your temporary files.
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
In the report, name each place where this file and the code do not agree, and what you did.

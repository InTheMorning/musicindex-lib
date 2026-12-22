# API Task 085: The Library Names After `artist:` And `release:`, And The Queue Of A Feed Page

Owners: musicindex ADR 0118 R-QUERY-7 item 2 and ADR 0112 R-QUERY-19 item 3 for the Library names. musicindex ADR 0117
R-CORE-1 for the two functions. The orchestrator session sent the task on 2026-12-22 from the reports of Rainbrook and
Rainbrook for Android.

Status: the code, the tests and the bindings are complete. No app uses the two functions at this time.

## Goal

The two phone apps get the Library names of the search field panel and the queue of a feed page from the crate.

## Part 1: The Library Names

1. Add the enum `LibraryNameField` with `Artist` and `Release`, and the struct `LibraryNameRow` with `id: String` and
   `name: String`, to `api/src/library/lists.rs`. Export them from `api/src/library/mod.rs` with the other list types.
2. Add the method `LibraryModel::field_names(&self, field: LibraryNameField, prefix: &str) -> Vec<LibraryNameRow>`. It
   builds no `LibraryView`, as `show_episodes` does.
3. The names come from the same rows that the Library search reads: the function `items` of `lists.rs`. Make `items`
   generic for the stored date (`UnixDate`) with the release slice and the single track slice as input. Do not copy it.
   For `Artist`, a name is the artist of an item. For `Release`, a name is the release title of an item, and for a
   release item its title.
4. Apply `SavedFilter::keeps_library_row` to each item, as the method `lists` does.
5. A name shows when its key starts with the key of the prefix. The key is `sort_key` of the NFC form of the text, so
   an NFC name and an NFD name are one name. An empty prefix key gives no row. A name with an empty key gives no row.
6. The rows are in the sequence of `order_key`, then of the name. Two names with the same key give one row: the first
   name in this sequence. The limit is `NAME_ROW_LIMIT` of `api/src/artist_names.rs`.
7. `id` is `Library:` and then the key. A key has no capital letter, so the ID is different from the ID of each row of
   `ArtistNamesList`.
8. Export the types and the method in `ffi/src/library.rs`.

## Part 2: The Queue Of A Feed Page

1. Add the struct `PageQueue { items: Vec<FeedPageItem>, start: u32 }` and the function
   `page_queue(rows: &[FeedPageRow], row_id: Option<u64>) -> Option<PageQueue>` to `api/src/feed_page.rs`. Export them
   from `api/src/lib.rs`.
2. `items` holds the item of each row that has one, in row sequence.
3. With no `row_id`, `start` is 0. With a `row_id`, `start` is the position of the item of that row in `items`.
   Calculate the position from the rows and do not read `queue_index`. An app can thus remove the item of a row that its
   player refuses before the call, and the position stays correct.
4. The result is `None` when no row has an item, when no row has the ID, and when the row with the ID has no item.
5. Export the struct and the function in `ffi/src/api.rs` with owned inputs. Use one conversion from the binding
   `FeedPageRow` to the crate row: move the row conversion of `add_page` in `ffi/src/library.rs` to an
   `impl From<FeedPageRow> for api::FeedPageRow` in `ffi/src/api.rs`, and use it in `add_page` too.

## Tests

1. Add `api/cases/library-name-cases.json` with the form
   `{"cases": [{"name", "owner", "source", "library", "saved_filter", "queries": [QUERY]}]}`. `QUERY` is
   `{"field", "prefix", "expected": [{"id", "name"}]}`.
   `library` is the file object of the `load` event of `library-podcast-cases.json`. `field` is `artist` or `release`.
   Cover: the letter case of the prefix, two releases with one title, titles that are different only in letter case, an
   NFC and an NFD name, the release title of a single track, an artist that only a track has, a podcast show, the saved
   filter `-host:` or another field that removes a row, a prefix that is in the middle of a title, an empty prefix, the
   limit of 8 rows, the sequence of `Track 2` and `Track 10`, and an empty Library.
2. Add the function `page_queue` to `api/cases/page-header-cases.json`. A case has `rows` with `id` and `track_guid`
   (null for a row with no item), `row_id` or null, and `expected` with `track_guids` and `start`, or null. Cover each
   rule of part 2.
3. Run the two case files in Rust (`api/tests/library_cases.rs`, `api/tests/feed_page_cases.rs`), in Swift
   (`ffi/tests/swift/library/main.swift`, `ffi/tests/swift/api/main.swift`) and in Kotlin
   (`ffi/tests/kotlin/library/LibraryCases.kt`, `ffi/tests/kotlin/api/ApiCases.kt`). The library runners find a sibling
   case file next to their first argument.

## Decisions

1. A Library name and a node name with the same text are two rows, because each row states its source in words
   (ADR 0112 R-QUERY-19 item 2). The app shows the source.
2. A podcast show gives names, because the Library search reads it with `artist:` and `release:`.
3. The page title of the queue stays in `FeedPageView.header`, and the cover source stays in the app.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Library search items | extend | `api/src/library/lists.rs` | `items` gives the rows that the Library search reads. |
| Row limit of the names | reuse | `api/src/artist_names.rs` | `NAME_ROW_LIMIT` is the limit of the node names. |
| Name keys | reuse | `search/src/name_order.rs` | `sort_key` and `order_key` give the compare and the sequence. |
| Feed page rows | extend | `api/src/feed_page.rs` | The rows hold the playable items. |
| Page conversion | extend | `ffi/src/library.rs` | `add_page` has the row conversion of the binding. |

## Acceptance Criteria

Mechanical: the two case files pass in Rust, Swift and Kotlin. There is no visual criterion.

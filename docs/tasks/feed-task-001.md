# Task 001: The Parse Function For A Private Feed

Owner: musicindex ADR 0124 R-PRIVATE-1, R-PRIVATE-4 items 2 and 3, and R-PRIVATE-5 (musicindex 0cb595e and
752040b). Also: musicindex ADR 0117 R-CORE-1, R-CORE-4 and R-CORE-5, ADR 0121 R-IO-1 and R-IO-3, ADR 0101
R-FEED-1, ADR 0096 R-IMAGE-1 and ADR 0122 R-CLIENT-2. The source is
`research_notes/client-apps/private-feed-parse-brief.md` in musicindex-research at bcdd0a6.

## Goal

A client app adds a private feed by its URL. The app fetches the text. One Rust function parses the text and
gives the values. The app keeps no parse code.

Commit 1, the parse function:

- `parse_private_feed(text, url)` in the new crate `musicindex-feed` gives the medium, the title, the author, the
  image, the value blocks and the items with an audio enclosure.
- The function gives the error `NoMedium` for a feed with no `podcast:medium` tag. It gives the error
  `NoAudioEnclosure` for a feed with no audio enclosure. It gives the error `Unreadable` for a text that the parser
  cannot read.
- `musicindex-ffi` exports the function. The Rust test and the Swift and Kotlin runners run the case file
  `feed/cases/private-feed-cases.json`.

Commit 2, the medium of the row text:

- `track_credit_line`, `release_credit_line` and `release_type_word` of `publisher/src/row_text.rs` take the
  medium of the feed. The new function `item_type_word` gives "Track" or "Episode".
- A feed with the medium `music` or `musicL`, or with no known medium, keeps the music words. A feed with each other
  medium gets "Show" and "Episode", and the credit line is the `itunes:author` value or no line.

## Files

- Read: ADR 0124, `fetch/src/reader.rs`, `fetch/src/resolve.rs`, `publisher/src/row_text.rs`, `ffi/src/` and the
  types of `stophammer-parser` at `72a8238` and `f3de2e2`.
- Change in commit 1: `Cargo.toml` (the workspace members), `feed/` (new), `fetch/Cargo.toml`,
  `fetch/src/lib.rs`, `fetch/src/reader.rs`, `fetch/src/resolve.rs`, `ffi/Cargo.toml`, `ffi/src/lib.rs`,
  `ffi/src/feed.rs` (new), `ffi/tests/swift/feed/main.swift` (new), `ffi/tests/kotlin/feed/FeedCases.kt` (new),
  `ffi/tests/swift/run.sh`, `ffi/tests/kotlin/run.sh`, `AGENTS.md` and this file.
- Change in commit 2: `publisher/src/row_text.rs`, `publisher/cases/publisher-cases.json`,
  `publisher/tests/publisher_cases.rs`, `ffi/src/publisher.rs`, `ffi/tests/swift/publisher/main.swift`,
  `ffi/tests/kotlin/publisher/PublisherCases.kt` and `AGENTS.md`.
- Change in commit 3, the parser pin `f3de2e2`: `Cargo.lock`, `feed/Cargo.toml`, `fetch/Cargo.toml`,
  `feed/src/private.rs`, `feed/cases/private-feed-cases.json`, `feed/tests/private_feed_cases.rs` and this file.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Feed parser | reuse | fetch/Cargo.toml | `stophammer-parser` at `f3de2e2` with the profile `stophammer` (ADR 0101 R-FEED-1). It has no network dependency. |
| Parse call with the `stophammer` profile | extend | fetch/src/reader.rs | `FeedDocument::parse` calls it. The call moves to `musicindex_feed::read_values`, and `FeedDocument::parse` calls that function. `musicindex-fetch` uses `reqwest`, so a client crate cannot use it (ADR 0121 R-IO-1). |
| Image URL of an item | extend | fetch/src/resolve.rs | `image_url` and `MAX_IMAGE_URL_CHARS` of ADR 0096 R-IMAGE-1 move to `musicindex-feed`. `musicindex-fetch` exports them again, so HitIt keeps its paths. |
| Share text of a split | reuse | value/src/lib.rs | The app gives the `split` text of each recipient to `split_amount`, which reads it with `parse_share`. The parse function keeps the text. |
| Row text functions | extend | publisher/src/row_text.rs | ADR 0124 R-PRIVATE-4 items 2 and 3 add the medium. |
| FFI binding | extend | ffi/src/lib.rs | One module for the new subject (ADR 0117 R-CORE-4). |
| Swift case script | extend | ffi/tests/swift/run.sh | It compiles and runs the new runner. |
| Kotlin case script | extend | ffi/tests/kotlin/run.sh | It compiles and runs the new runner. |
| Private feed values and errors | new | feed/src/private.rs | Searched fetch/src, relay-client/src, stream/src, publisher/src, ffi/src and the `stophammer-parser` source at `72a8238`. No crate selects the audio items of a feed, requires the medium or groups the recipients of each value block for an app. |

## Lib Choices (ADR 0124 Open Item 2)

- The crate is the new crate `musicindex-feed` in `feed/`. Reason: the function must have no network dependency
  (ADR 0121 R-IO-1). `musicindex-fetch` has `reqwest`, and a feature that removes `reqwest` is not additive. The
  other crates have different subjects. The fetch crate uses the new crate for its parse call and for the image
  URL, so each rule has one copy.
- The function is `parse_private_feed`, in Rust and in the binding. Reason: the name tells the input and the type of feed.
  `parse` is the verb of the other parse functions of the binding.
- An audio enclosure is an `enclosure` with a MIME type that starts with `audio/`, else the first
  `podcast:alternateEnclosure` with such a type. An item with no audio enclosure of these two kinds is not in the result. An enclosure with no
  type is not an audio enclosure.
- The medium is the trimmed text of the channel `podcast:medium`. An empty tag is no medium. The function keeps the
  case of the value.
- A feed with no medium and no audio enclosure gives `NoMedium` (R-PRIVATE-5 is the first check).
- The function gives the value blocks of the channel and of each item as the feed gives them. It does not give the
  channel block to an item. Rainbrook owns that behavior (R-PRIVATE-4 item 6).
- The image of an item comes from `image_url` of ADR 0096 R-IMAGE-1. That function uses the channel image when the
  item has none. The image of the feed is the image of the parser, with the same URL check.
- The URL goes to the result with no change. The function does not read it. The app stores the URL from the result.
- A row function gets the medium as an optional text. No medium is the music words (ADR 0087 R-WORD-11 item 5).
- A show row (a release row of a feed that is not music) follows the episode row: the `itunes:author` value of the
  channel, else no credit line. ADR 0124 R-PRIVATE-4 item 3 names only the episode row. This choice applies the same
  rule, because "Unknown artist" is a music word.

## Acceptance Criteria

Mechanical:

1. The case file has the cases of R-PRIVATE-1 item 4: the medium `music`, the medium `podcast`, no medium tag, no
   `podcast:guid`, no value block, a value block and no audio enclosure. The Rust test passes each case.
2. The case with no medium tag expects the error `NoMedium` (R-PRIVATE-5).
3. The case with no audio enclosure expects the error `NoAudioEnclosure`.
4. A case with a text that is not XML expects the error `Unreadable`.
5. A case with an RSS `author` and no `itunes:author` on an item expects no author for that item (R-PRIVATE-4
   item 3).
6. `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh` pass on the case file (ADR 0117 R-CORE-5 item 2).
7. `cargo tree -p musicindex-feed` shows no `reqwest`, no `hyper` and no other HTTP client.
8. The `fetch` tests pass with no change to their expected values.
9. The section of each row function in `publisher/cases/publisher-cases.json` has a feed with the medium `music`
   and a feed with the medium `podcast`, with the words of each (R-PRIVATE-4).
10. The gate of musicindex-lib passes: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D
   warnings`, `cargo build --workspace` and `cargo test --workspace`.

Visual: none in this task. The operator checks come with the app tasks.

## Review Results

ChatGPT `gpt-6-astra` (effort `high`) reviewed the diff of commit 1 before the commit. The main session examined
each finding in the parser source at `72a8238`:

1. The duration parse of the parser multiplies with no overflow check. With overflow checks, the text
   `9223372036854775807:00` makes the parser panic. `parse_private_feed` now catches a panic of the parser and gives
   `Unreadable`. A build with no overflow checks gives a wrong duration and no panic. `stophammer-parser`
   `f3de2e2` corrects the defect: an overflow gives no duration. The guard is removed.
2. The parser gives the RSS `author` of an item when the item has no `itunes:author`. When the item has the two
   tags, the parser gives `itunes:author`. ADR 0124 R-PRIVATE-4 item 3 needs only `itunes:author`.
   `stophammer-parser` `f3de2e2` adds the field `itunes_author_name`, and `PrivateItem::author` uses it.
3. The function changed the `customKey`, `customValue` and `split` texts. It now gives them with no change.
4. The binding runners did not examine the detail of `Unreadable`. They now require a detail that is not empty.

## Open Items

None. `stophammer-parser` `f3de2e2` closes the two parser items of the Review Results.

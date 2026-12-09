# Task 008: Feed Page Follow-Up Items From The Rainbrook Move

Owner: musicindex ADR 0125 R-VIEW-4 item 2 (the feed page) and ADR 0122 R-CLIENT-3. Rainbrook ADR 0037 §The
sources of a context gives the row rules. The orchestrator session sent this task on 2026-12-09. The record is
the section "Open lib work from the move" of `research_notes/client-apps/rainbrook-port-status.md` in
`../musicindex-research` (commit 421388d). Rainbrook 43e7e2f uses the model of musicindex-lib b3e631c.

## Goal

1. A public playlist row with no title gets a fallback title from the model, so that each client shows the same
   text.
2. The model gives `audio_url` in the form of `Url::parse`.
3. The lib cases include the deleted Rainbrook Swift tests that have no lib equivalent. The deleted files are
   `Tests/RainbrookCoreTests/BrowserContextTests.swift` and `Tests/RainbrookCoreTests/PageHeaderTests.swift`.
   Read them with `git -C /home/citizen/build/xcode/rainbrook show c156439^:PATH`.

## 1. The Fallback Title

At Rainbrook 43e7e2f, rows 33 and 35 of the test playlist have no title. Their `remote_items` entries have no
title field, and the API gives no track for them.

The glossary of musicindex (`../musicindex/docs/glossary.md`) has the word "Track not indexed": a
`podcast:remoteItem` that names an item that the index does not hold. A held item shows its own title. This is the
same condition, so the model uses this word. No new word is necessary.

Rules:

1. Add `pub const TRACK_NOT_INDEXED: &str = "Track not indexed";` to `publisher/src/row_text.rs`, adjacent to
   `PLAYLIST_WORD`, with a doc comment that names the glossary row.
2. Add the field `title_is_fallback: bool` to `FeedPageRow`, after `title`.
3. A row of a public playlist gets `title` `TRACK_NOT_INDEXED` and `title_is_fallback` `true` when all these
   conditions are true:
   - The row is not pending.
   - The track is not resolved: there is no track answer, or the answer is not a track.
   - The entry title is empty or missing.
4. Each other row gets `title_is_fallback` `false` and the same title as before. A release row does not get the word,
   because each track of a release is in the index. A resolved track with an empty title keeps its empty title.
5. Add `title_is_fallback` to the binding record `FeedPageRow` and to the view JSON of the three runners.

## 2. The Audio URL

`rows()` parses `enclosure_url` with `::url::Url::parse` and keeps the raw text. Give the parsed URL text
(`String::from(parsed)` or `parsed.as_str()`) in `FeedPageItem.audio_url`. The scheme check does not change.

## 3. The Ported Cases

Add these cases to `api/cases/feed-page-cases.json`. Before you add a case, read the existing cases. If an
existing case already makes the same assertion, do not add a second case. Write in the report which existing case
covers it. Give each new case `owner` and `source` as the existing cases do. The `source` is the deleted Swift test,
for example `Rainbrook Tests/RainbrookCoreTests/BrowserContextTests.swift testReleaseWithNoStatedKindUsesTheTrackCountOfTheFeed (c156439^)`.

| Name | Swift test | The case shows |
| --- | --- | --- |
| `release-type-word-from-track-count` | `testReleaseWithNoStatedKindUsesTheTrackCountOfTheFeed` | A release with no `release_kind` and three tracks gives the type word "Album" in the header and the release record. `track_count` is 3. |
| `release-with-no-tracks-has-no-type-word` | the same test | A release with no `release_kind` and no tracks gives `type_word` `null` in the header and the record. |
| `release-type-words` | `testTypeWordsAndArtworkShape` | Three releases, opened one after the other in one case: `release_kind` "ep" with one track gives "EP". No `release_kind` with one track gives "Single". `release_kind` "unknown" with three tracks gives "Album". |
| `release-publishers-in-answer-sequence` | `testReleaseKeepsPublisherInputsInResponseOrder` | The publisher entries "second" (`music_to_publisher`), "ignored" (`publisher_to_music`) and "first" (`music_to_publisher`) give `publishers` "second", then "first". |
| `subtitle-without-publisher-guid` | `testSubtitlesWithAndWithoutPublisherRoute` | A release and a public playlist with `release_artist` "Artist", `publisher_feed_title` "Curator" and no `publisher_feed_guid`: the release subtitle is "Artist" with `link` `null`. The playlist subtitle is "Curator" with `link` `null`. |
| `subtitle-with-publisher-guid` | the same test | The same feeds with `publisher_feed_guid` "publisher": the release link is `artist_publisher` and the playlist link is `curator`, each with the subtitle text as the name. |
| `no-artist-subtitle-and-no-funding` | the same test and `testLoadKeepsHeaderValuesFromTheSameFeedRead` | A release and a public playlist with only `feed_guid` and `title`. The release subtitle is "Unknown artist" with `is_fallback` `true` and `link` `null` (ADR 0122 R-CLIENT-3, glossary row "Unknown artist"). The playlist `subtitle` is `null`. The two pages have no funding links. |
| `playlist-header-from-one-feed-read` | `testLoadKeepsHeaderValuesFromTheSameFeedRead` | A public playlist with a funding link, a subtitle and an image gives each value from the first feed answer, with one feed request. Add it only if no playlist case has funding links now. |
| `playlist-with-no-playable-track` | `testPlaylistWithNoPlayableTrackHasNoItems` | A public playlist with one entry whose track has `enclosure_url` `null`: the row has no item and `can_play` is `false`. |
| `release-record-and-playable-sequence` | `testLibraryReleaseKeepsFeedFieldsAndPlayableSequence` | A release with `release_kind` "ep", `release_date` 123456, an image and the tracks a, b and c. The track b has no enclosure. The record has the type word "EP", the date and the image. Only the rows a and c have an item, with `queue_index` 0 and 1. |
| `playlist-title-fallback` | none (item 1 of this task) | A public playlist with three entries: one with a title and no track answer, one with no title and the status 404, and one with no title and no `remote_track_guid`. The first row keeps its title. The other two rows give "Track not indexed" with `title_is_fallback` `true` after the track answers. While a row is pending, its title is `""` and `title_is_fallback` is `false`. |
| `audio-url-normalized` | none (item 2 of this task) | A track with `enclosure_url` `HTTPS://Audio.Example/a b.mp3` gives `audio_url` `https://audio.example/a%20b.mp3`. |

`testTappedRowStartsAtItsContextPosition` needs no case if `album-and-funding-links` already gives `queue_index` 1
for its second playable row. Write the result in the report.

Add a case to `api/cases/library-track-cases.json` for the Library part of
`testLibraryReleaseKeepsFeedFieldsAndPlayableSequence`: the item of row c and the record of
`release-record-and-playable-sequence` give the release artist when the item has no artist.

These parts of the deleted Swift tests have no lib equivalent. Do not port them:

- The type words "Artist", "Curator" and "Your playlist · on this iPhone", and the round artwork of an artist and a
  curator page. Rainbrook now keeps these in its view code. The lib gives no model for these pages.
- `testActionsForEveryKindAndCondition`. `api/cases/page-actions-cases.json` already has each combination.

## Files

- Change: `api/src/feed_page.rs`, `publisher/src/row_text.rs`, `ffi/src/api.rs`, `api/cases/feed-page-cases.json`,
  `api/cases/library-track-cases.json`, `api/tests/feed_page_cases.rs`, `ffi/tests/swift/api/main.swift` and
  `ffi/tests/kotlin/api/ApiCases.kt`.
- Each existing view in `feed-page-cases.json` gets the key `title_is_fallback` in each row. Use a script for this
  change, then read each case that changes in another way.
- Do not change: `api/openapi/openapi.json`, `api/src/generated.rs` and each file in another repository.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Feed page model | extend | api/src/feed_page.rs | The row gets the fallback title. The item gets the parsed URL. |
| Shown words | extend | publisher/src/row_text.rs | Adds the glossary word "Track not indexed" adjacent to `PLAYLIST_WORD`. |
| API binding | extend | ffi/src/api.rs | `FeedPageRow` gets `title_is_fallback`. |
| Case runners | extend | ffi/tests/swift/api/main.swift | The Swift and Kotlin runners read the new field. |

## Acceptance Criteria

All criteria are mechanical.

1. The case `playlist-title-fallback` passes in the Rust test, the Swift runner and the Kotlin runner.
2. The case `audio-url-normalized` passes in the three runners.
3. Each case of the table passes in the three runners, or the report names the existing case that makes the same
   assertion.
4. The new Library track case passes in the three runners.
5. The gate passes:
   - `cargo fmt --all --check`
   - `cargo clippy --workspace --all-targets -- -D warnings`
   - `cargo test --workspace`
   - `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`, each with exit 0.
   - `cargo tree -p musicindex-api -e normal` shows no HTTP client.

## Rules For The Delegate

- Write each comment and each document change in Simplified Technical English. Read
  `/home/citizen/.agents/skills/asd-ste100/SKILL.md` first.
- Do not commit. Leave the change in the working tree. The main session reads the diff and commits.
- If a step needs an architecture decision, stop and report the question.

## Operator Choices

- The main session changed the case `no-subtitle-and-no-funding` to `no-artist-subtitle-and-no-funding`. The deleted
  Swift test gave no subtitle for a release with no artist. The lib rule of ADR 0122 R-CLIENT-3 gives "Unknown
  artist", and the glossary row "Unknown artist" says that the page shows that word. The lib rule applies.
  Each other new release case with no artist also gives this subtitle. The model gives the same subtitle as at
  b3e631c.
- A release with no tracks gives `None` as the track count to `release_type_word`. Then a release with no stated
  kind and no tracks has no type word, as in the deleted Swift code.
- The existing cases `album-and-funding-links` and `playlist-remote-items` make the assertions of
  `subtitle-with-publisher-guid`. `album-and-funding-links` gives `queue_index` 1 for its second playable row, so
  `testTappedRowStartsAtItsContextPosition` needs no new case.

## Open Points

- Rainbrook `LibraryTrackSource` reads the full release page to get one track. The orchestrator decides if the lib
  gives a smaller call. This task does not change it.

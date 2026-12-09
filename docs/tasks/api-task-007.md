# Task 007: The Release Record Of The Library In The Feed Page Model

Owner: musicindex ADR 0125 R-VIEW-4 item 2 (the feed page). Rainbrook ADR 0044 items 4 and 45 give the
Library rules. Rainbrook ADR 0080 R-WORD-1 gives the type word. The orchestrator session sent this task on
2026-12-09. The brief is the section "Second Task: The Release Record For The Library" of
`research_notes/client-apps/release-page-model-lib-brief.md` in `../musicindex-research` (commit 2e64bbb).
This task closes open point 2 of `docs/tasks/api-task-006.md`.

## Goal

The feed page model of task 006 gives the rows and the header. Rainbrook also makes a saved release for the
Library from the same feed answer. The model must give the values of that saved release, so that Rainbrook for
Android saves the same values as Rainbrook.

Read these Swift files before you start:

- `../xcode/rainbrook/Rainbrook/Core/BrowserContext.swift`: the struct `BrowserContext.Release`.
- `../xcode/rainbrook/Rainbrook/Core/LibraryArtists.swift`: the struct `LibraryArtistInputs`.
- `../xcode/rainbrook/Rainbrook/Core/MusicIndexAPI.swift`: the struct `PublisherRow` and its `releaseLink`.
- `../xcode/rainbrook/Rainbrook/Core/LibraryStore.swift`: `LibraryTrack.init(item:release:)`.

## The Feed Request

For `FeedPageKind::Release` only, the feed request also asks for the publisher rows. The `include` value becomes
`tracks,remote_items,source_links,publisher`. The URL of each feed page of a release changes to
`.../v1/feeds/{guid}?include=tracks%2Cremote_items%2Csource_links%2Cpublisher`, with the `cursor` after it as before.
The URL of a public playlist does not change.

## The Release Record

Add the record `FeedPageRelease` to `api/src/feed_page.rs`, and the field `release: Option<FeedPageRelease>` to
`FeedPageView`.

| Field | Type | Value |
| --- | --- | --- |
| `feed_guid` | `String` | `feed_guid` of the first feed page. |
| `title` | `String` | `title` of the first feed page. |
| `release_date` | `Option<i64>` | `release_date` of the first feed page, in Unix seconds. |
| `image_url` | `Option<String>` | `image_url` of the first feed page. |
| `release_kind` | `Option<String>` | `release_kind` of the first feed page. |
| `track_count` | `u64` | The number of `tracks` entries of all feed pages. This is the count that the header type word uses. |
| `type_word` | `Option<String>` | The same value as `FeedPageHeader::type_word`. |
| `release_artist` | `Option<String>` | `release_artist` of the first feed page, with no change. |
| `release_artist_source` | `Option<String>` | `release_artist_source` of the first feed page. |
| `publishers` | `Vec<ReleasePublisherRow>` | One row for each `publisher` entry of the first feed page with `direction == "music_to_publisher"`, in the sequence of the answer. |

Rules:

1. The view gives `release` only when `kind` is `Release` and the first feed page is read. That is the same
   condition as `header`. A public playlist always gives `release: None`.
2. Calculate the type word one time. Move the `type_word` expression of `OpenPage::header` into one private
   function of `OpenPage`. The header and the release record both call that function. Do not call
   `release_type_word` in two places.
3. Use the existing type `musicindex_publisher::release_artist::ReleasePublisherRow` for `publishers`. Fill it from
   `PublisherResponse`: `feed_guid` from `publisher_feed_guid`, and `remote_feed_title`, `remote_release_artist`,
   `remote_release_artist_source`, `two_way_validated`, `role_agreement`, `publisher_rel` and `music_rel` from the
   fields with the same names. These are the fields that `PublisherRow.releaseLink` reads, and
   `release_artist_row` of `ffi/src/publisher.rs` takes them.
4. `append` takes `tracks` and `remote_items` out of each feed page. Do not remove `publisher` from the stored
   first page.

The other feed fields of `BrowserContext.swift` do not go to the Library. `Release(feed:)` reads only the fields in
the table. The follow of a page (`BrowserRoute.follow`) uses the route GUID and title, and no feed field. Make no
record field for the follow.

## The Library Track

`LibraryTrack.init(item:release:)` has two fallback rules (Rainbrook ADR 0044 item 45):

- The artist is the track artist, else the release artist.
- The image is the track image, else the release image.

Both clients must apply these rules the same, so the lib gives them. The other values of that initializer are only
copies of release values. The client copies them from `FeedPageRelease`.

Add the record `FeedPageLibraryTrack` and the public function
`library_track(item: &FeedPageItem, release: &FeedPageRelease) -> FeedPageLibraryTrack` to `api/src/feed_page.rs`:

| Field | Type | Value |
| --- | --- | --- |
| `feed_guid` | `String` | `item.feed_guid` |
| `track_guid` | `String` | `item.track_guid` |
| `title` | `String` | `item.title` |
| `artist` | `Option<String>` | `item.artist`, else `release.release_artist`. |
| `image_url` | `Option<String>` | `item.image_url`, else `release.image_url`. |
| `audio_url` | `String` | `item.audio_url` |
| `duration_secs` | `Option<i64>` | `item.duration_secs` |

Do not use the name `LibraryTrack`. Rainbrook has a Swift type with that name.

Export the new types and the function from `api/src/lib.rs`.

## Binding

In `ffi/src/api.rs`:

- Add the record `FeedPageRelease`. Its `publishers` field is `Vec<crate::publisher::ReleasePublisherLink>`. Use
  the existing record. Do not make a new record with the same fields. Add the conversion from
  `ReleasePublisherRow` adjacent to the record or in `ffi/src/publisher.rs`.
- Add `release: Option<FeedPageRelease>` to the binding record `FeedPageView`.
- Add the record `FeedPageLibraryTrack` and the exported function `feed_page_library_track(item: FeedPageItem,
  release: FeedPageRelease) -> FeedPageLibraryTrack`. The binding needs a conversion from the binding
  `FeedPageItem` and `FeedPageRelease` to the API types. Write it adjacent to the other conversions.

## Cases

`api/cases/feed-page-cases.json`:

1. Each view of each existing case gets the key `release`. It is `null` when `header` is `null` or the kind is
   `public_playlist`. Else it is the record of the first feed page of that case.
2. Each feed URL of a release case changes to the new `include` value.
3. Add the case `album-release-record`. The feed answer is an album with `release_artist` "Band",
   `release_artist_source` "itunes_author", `release_date` 1700000000, two tracks and two `publisher` entries.
   The first entry has `direction` "music_to_publisher". The second entry has `direction` "publisher_to_music".
   The view after the feed answer gives one row in `publishers`: the first entry. Give each field of the first
   entry a value that is not empty, so that a missing field shows. The case continues until each track is
   resolved, and the last view also gives the record.
4. The case `playlist-remote-items` already shows that a public playlist gives `release: null` in each view. Add
   `"release": null` to its views. Do not add a second playlist case.

The JSON form of the record has the field names of the table. `publishers` is an array of objects with the
fields `feed_guid`, `remote_feed_title`, `remote_release_artist`, `remote_release_artist_source`,
`two_way_validated`, `role_agreement`, `publisher_rel` and `music_rel`.

Add `api/cases/library-track-cases.json`, in the form of `api/cases/page-actions-cases.json`. Each case has
`name`, `owner` ("Rainbrook ADR 0044 item 45"), `source` ("Rainbrook/Core/LibraryStore.swift"), `item`,
`release` and `expected`. Add these cases:

- `track-values-first`: the item has an artist and an image. The result has the item values.
- `release-values-when-track-has-none`: the item has no artist and no image. The result has the release artist
  and the release image.
- `no-artist-and-no-image`: the item and the release have no artist and no image. The result has `null` for both.
- `track-artist-and-release-image`: the item has an artist and no image. The result has the item artist and the
  release image.

The Rust test, the Swift runner and the Kotlin runner read both files:

- `api/tests/feed_page_cases.rs`: add `release` to the view JSON, and add a test for
  `library-track-cases.json`.
- `ffi/tests/swift/api/main.swift`: add `release` to `feedView`, and run the library track cases through
  `feedPageLibraryTrack`.
- `ffi/tests/kotlin/api/ApiCases.kt`: the same as the Swift runner.

Use a script for the mechanical JSON change of the existing cases. Then read each changed case.

## Files

- Change: `api/src/feed_page.rs`, `api/src/lib.rs`, `ffi/src/api.rs`, `api/cases/feed-page-cases.json`,
  `api/tests/feed_page_cases.rs`, `ffi/tests/swift/api/main.swift` and `ffi/tests/kotlin/api/ApiCases.kt`.
- Change only if necessary: `ffi/src/publisher.rs` and `ffi/tests/swift/run.sh`.
- Add: `api/cases/library-track-cases.json`.
- Do not change: `api/openapi/openapi.json`, `api/src/generated.rs` and each file in another repository.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Feed page model | extend | api/src/feed_page.rs | The view gets the release record. The type word moves into one function. |
| Publisher row of a release | reuse | publisher/src/release_artist.rs | `ReleasePublisherRow` has the fields that `release_artist_row` reads. |
| Type word | reuse | publisher/src/row_text.rs | `release_type_word`, called from one place. |
| Publisher link binding | reuse | ffi/src/publisher.rs | `ReleasePublisherLink` is the binding record of a publisher row. |
| API binding | extend | ffi/src/api.rs | Adds `FeedPageRelease`, `FeedPageLibraryTrack` and `feed_page_library_track`. |
| Case runners | extend | ffi/tests/swift/api/main.swift | The Swift and Kotlin runners read the new field and the new case file. |

## Acceptance Criteria

All criteria are mechanical.

1. `FeedPageView.release` gives each field of the table for the case `album-release-record`, in the Rust test, the
   Swift runner and the Kotlin runner.
2. In that case, `publishers` has only the `music_to_publisher` entry.
3. `release.type_word` is equal to `header.type_word` in each view of each case. The Rust test examines this for
   each view.
4. Each view of `playlist-remote-items` gives `release: null`.
5. The three library track cases pass in the Rust test, the Swift runner and the Kotlin runner.
6. `release_type_word` has one call in `api/src/feed_page.rs`.
7. The gate passes:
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

- The main session added the case `track-artist-and-release-image` after the review. It shows that the two
  fallbacks are independent.
- The main session gave `music_rel` the value "author" in the case `album-release-record`. The values of
  `publisher_rel` and `music_rel` are then different, so that a mapping error shows.
- `release_artist_row` of `ffi/src/publisher.rs` now uses the new conversion from `ReleasePublisherLink`.

## Open Points

None.

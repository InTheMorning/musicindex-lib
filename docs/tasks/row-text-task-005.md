# Row Text Task 005: The Rows Of New Get Lines, And The Old Row Text Fields Go

The two phone apps draw `lines` at the pin `fba6f1e`. This packet sorts the remaining fields of the row text. It gives
the crate change, the app steps and the subsequent deletion. The owner is musicindex ADR 0180 R-ROWTEXT-1, R-ROWTEXT-4 and
R-CLIENT-2 (`../musicindex/docs/adr/0180-*.md`). ADR 0155 R-NEW-4 owns the texts of **New**.

The sort comes from a name search in Android `ffcf0a7` and Rainbrook `c4b4e01`. Compiled copies of Android `22f0a63` and
Rainbrook `07042e2` confirm group c and `NewRow.subtitle`.

## The sort

### Group a: the field stays

| Field | Reason |
| --- | --- |
| `LibraryRelease.type_word`, `LibraryTrack.type_word` | A stored fact. It is the input of `row_lines` and of the release header. |
| `FeedPageHeader.subtitle`, `FeedPageHeader.type_word`, the player `subtitle` | The text of a header and of the player, not of a row. |
| `SearchListRow.dot`, `ArtistBrowseRow.dot` | The entity color of the logo shape when the art is missing (ADR 0180 R-CLIENT-5). A line can have no dot, so it cannot replace this field. |
| `LibraryCuratorData.role` | The same color, for a curator row. |
| `LiveTabRow.feed_title`, `LiveTabRow.shows_live_dot` | Playback, media metadata, the bell and the spoken names. |
| `privateTrackRow`, `privateReleaseRow` | The private mark and the title of a feed with no title (ADR 0124 R-PRIVATE-4). |

`QueueItem` gets no feed title. The show name in Queue for an episode with no author is a recommendation in ADR 0180
R-ROWTEXT-4, open for the operator.

### Group b: the crate gives a new API first

Only `NewRow.subtitle`. The new API is `NewRow.lines`.

### Group c: no main code of the apps reads the field

| Record | Fields |
| --- | --- |
| `SearchListRow` | `type_word`, `hollow`, `subtitle`, `subtitle_is_fallback`, `feed_title`, `pub_date`, `duration_secs` |
| `ArtistBrowseRow` | `hollow`, `subtitle` |
| `RecentFeedRow` | `type_word`, `subtitle`, `subtitle_is_fallback` |
| `RecentTrackRow` | `subtitle`, `subtitle_is_fallback`, `duration_secs` |
| `LibraryArtistRow` | `type_word`, `hollow` |
| `LibraryCuratorData` | `label`, `count`, `count_text`, `newest_playlist_at` |
| `PrivateFeedRow` | `second_line` |
| `FeedPageRow` | `artist_is_fallback`, `duration_secs`. The apps write these fields and do not read them. |

## Crate work, first commit

1. `RowPart` in `api/src/row_lines.rs` and `ffi/src/row_lines.rs` gets the variant `NewItem { text: String }`. It is the
   sentence of a row of **New** that tells what is new. Add it to each `From` and to the JSON helper of each test runner.
2. The core `NewRow` gets `lines: Vec<RowLine>` with `#[serde(skip)]`. The binding gets `lines` with
   `#[uniffi(default = [])]`, as `LibraryArtistRow` has. Each row has one line with `dot: None`:

   | Row | Parts |
   | --- | --- |
   | Release | `Credit`, `Type`, `Count` (kind `Track`, the number of new tracks, the count text that `subtitle` has) |
   | Track | `Credit`, `NewItem` ("New track in Low Tide") |
   | Playlist | `Type`, `Count` |
   | Curator | `NewItem` ("New playlist from Mara") |

   `Credit.fallback` is `true` only for the localized **Unknown artist**. A release row and a track row show it
   when the release has an empty artist.
3. `NewRow::new` takes the line and not the subtitle. It makes `subtitle` from the texts of the parts with " · " between
   them. The first commit does not change the values of `subtitle` and `accessibility_label`.
4. Each expected row in `api/cases/new-items-cases.json` gets `lines`. Work out each value from the table above. The
   Rust, Kotlin and Swift runners compare it. Use the JSON helpers of a line that the runners have. Do not make a copy of the Kotlin
   helper in a second Kotlin file.
5. `api/tests/row_lines_cases.rs` gets one test for a release with an empty artist and one for a
   track of it, in English and in French.
6. Delete no field in this commit.

## App steps, at the next pin

1. Add the case `NewItem` (Swift `newItem`) to the function that writes a `RowPart`, and to the test helpers. It writes
   `text` in the color of the other parts.
   Android: `ui/RowLines.kt` and the test file `RowLineJson.kt`. Rainbrook: `Core/RowLineText.swift`.
2. Draw the rows of **New** from `row.lines`, with the component of the other rows. Android: `ui/LibraryRoot.kt`, near line
   696. Rainbrook: `LibraryNewView.swift`, near line 114. Delete each read of `NewRow.subtitle`.
3. Delete each read of a group c field in the tests, and compare `lines`.
   Android: `SearchModelTest.kt`, `ListRunnerTest.kt`, `LibraryCasesTest.kt`, `PrivateReleaseTypeWordTest.kt`,
   `PageScreenStateTest.kt`. Rainbrook: `SearchListRunnerTests.swift`, `UITestLaunchDataTests.swift` (`NewRow.subtitle`).
4. Keep the constructor arguments of the group c fields at this pin. They go at the pin of the second commit, also in
   `page/PageScreenState.kt` and `Core/LibraryPlatform.swift`.
5. Tell the orchestrator session the commit of the pin.

## Changes of the shown text

A commit after the first one corrects two defects in the credit of a row of **New**. The apps get it in the same pin. The
texts are those of ADR 0180 R-CLIENT-3.

1. A track row shows the track artist. Before, it showed the release artist. A track with no artist shows **Unknown
   artist**, with no replacement from the release (item 1).
2. A release row with no artist, or with the source `placeholder`, shows **Unknown artist** with its mark. Before, it
   showed the name of the follow or the placeholder (items 2 and 3).

A phone can have a stored release with the name of the follow. That row keeps the name until it leaves **New** or the
release gets one more new track. The stored data does not show that the name came from the follow.

Each app examines these two texts in its tests and on the screen. An app test that expects one of the two incorrect texts changes.

## Crate work, second commit

The two apps have the pin `dba9b96` and do not read the fields. Delete `NewRow.subtitle` and the group c fields in `api/`,
`ffi/`, the test runners and the case files. Change no shown text, no `lines` and no `accessibility_label`.

1. Two fields stay in `api/` because the core uses them. `SearchListRow.pub_date` sorts the rows and becomes `pub(crate)`.
   `FeedPageRow.duration_secs` gives the total time of the page and stays `pub`. Delete the two fields from `ffi/`. The
   binding gives `None` for the duration when it makes a core row.
2. `NewRow.accessibility_label` uses the text that `subtitle` has now. Make that text from `lines` in a private function.
3. `LibraryArtistRow` keeps its dot in `lines`. Take `hollow` from the type word of the kind, and do not store it in the
   row.
4. Delete each function, parameter, import and doc text that has no more use. Correct each doc comment that names a
   deleted field.
5. In the case files, delete only the keys of the deleted fields from the expected rows, in the format of each file. Keep
   the same keys on inputs, headers, releases, tracks, singles groups and live rows. Also delete the keys `pub_date` of a
   search row and `duration_secs` of a page row, because no binding has them.
6. A test of a deleted field that has the same fact in `lines` compares `lines`. Delete a test only when it has no other
   subject. Report each deleted test and each case row that has no comparison of `lines`.
7. Do not change a record that is not in the table. Examples are `LibraryRelease`, `LibraryTrack`, `RowItem`, `CuratorRow`
   of `publisher/`, `SinglesGroup` and `LiveTabRow`.
8. An expected row in a case file can have the optional key `lines`, in the JSON form of `row-lines-cases.json`. The Rust,
   Kotlin and Swift runners compare `lines` when the expected row has the key. Use the JSON helpers of a line that the
   runners have. These rows get the key:

   | Case file | Rows |
   | --- | --- |
   | `search-list-cases.json` | One release, one track, one show, one episode, and the playlist with a placeholder artist |
   | `artist-browse-cases.json` | The rows of the case for the three artist kinds |
   | `recent-feeds-cases.json` | The rows of the podcast word case and of the credit case, and one playlist |
   | `recent-tracks-cases.json` | The four rows of the credit case |
   | `feed-page-cases.json` | The track that is not indexed and has a duration, and one track with an artist fallback |
   | `library-list-cases.json` | Three artist rows with a count, and one public row with no text |

   Get each value from the deleted keys of the same row in `git show dba9b96:<case file>`. The type word, the credit, the
   fallback mark, the count, the duration and the hollow dot agree with them. When a list does not show one of these
   facts, ADR 0180 is the reason. Report each such row.
9. The Kotlin and Swift runners call `privateReleaseRow` and `privateTrackRow`. They compare `isPrivate` and the title for a
   private item and for a public item. The private track cases also compare the release title of the track.

## App steps, at the pin of the second commit

Delete these constructor arguments. The line numbers are those of Android `22f0a63` and Rainbrook `07042e2`. Each other
argument keeps its value and its order.

The list comes from compiled copies of the two apps with the new binding. The Android main code, unit tests and device tests
compile after the change. The Rainbrook app for iOS and its tests on Linux also compile. `UITests/` makes none of these
records.

| Record | Arguments to delete |
| --- | --- |
| `FeedPageRow` | `artistIsFallback`, `durationSecs` |
| `NewRow` | `subtitle`. With no names: the fifth argument |
| `SearchListRow` | `feedTitle`, `typeWord`, `hollow`, `subtitle`, `subtitleIsFallback`, `pubDate`, `durationSecs`. With no names: the arguments 6, 8, 10, 12, 13, 15 and 16 |
| `ArtistBrowseRow` | `hollow`, `subtitle`. With no names: the arguments 6 and 8 |
| `RecentFeedRow` | `subtitle`, `subtitleIsFallback`, `typeWord` |
| `RecentTrackRow` | `subtitle`, `subtitleIsFallback`, `durationSecs`. With no names: the arguments 6, 7 and 9 |
| `LibraryArtistRow` | `typeWord`, `hollow` |
| `LibraryCuratorData` | `label`, `count`, `countText`, `newestPlaylistAt` |

Android, main code: `page/PageScreenState.kt` 61 (`FeedPageRow`). Android, tests:

| File | Lines and record |
| --- | --- |
| `androidTest`: `ui/AccessibilityAuditTest.kt` | 279, 285 `NewRow`, no names |
| `cover/CoverLoaderTest.kt` | 362 `FeedPageRow` |
| `library/LibraryContentTest.kt` | 595 `FeedPageRow` |
| `library/LibraryCuratorDotTest.kt` | 30 `LibraryCuratorData` |
| `library/LibraryItemTest.kt` | 14 `SearchListRow`, no names |
| `library/LibraryRowModelTest.kt` | 490, 492 `SearchListRow`, no names |
| `page/PageQueueTest.kt` | 15 `FeedPageRow` |
| `page/PageScreenStateTest.kt` | 10, 24, 55 `FeedPageRow` |
| `search/BrowseItemsTest.kt` | 9 `ArtistBrowseRow`, no names |
| `search/SearchSectionsTest.kt` | 9 `SearchListRow` |
| `ui/BrowsePagingTest.kt` | 49 `RecentFeedRow` |
| `ui/InformationSheetTest.kt` | 128 `NewRow` |
| `ui/LibraryPodcastsUiTest.kt` | 570, 589 `FeedPageRow` |
| `ui/LibraryStatusIconTest.kt` | 90 `SearchListRow` |
| `ui/PageSelectionUiTest.kt` | 265, 268, 310, 973 `FeedPageRow` |
| `ui/ReportContentTest.kt` | 129 `NewRow` |
| `ui/RowLinesUiTest.kt` | 59 `RecentTrackRow`, no names |
| `ui/SearchPodcastUiTest.kt` | 171 `SearchListRow` |
| `ui/TypeDotTest.kt` | 98 `LibraryArtistRow` |

Rainbrook, main code: `Rainbrook/Core/LibraryPlatform.swift` 246 (`FeedPageRow`). Rainbrook, `Tests/RainbrookCoreTests/`:

| File | Lines and record |
| --- | --- |
| `ContentReportTests.swift` | 53 `NewRow` |
| `FeedPageTests.swift` | 70, 78, 97 `FeedPageRow` |
| `ItemRowTests.swift` | 271 `NewRow` |
| `LibraryAddTargetTests.swift` | 31, 53 `FeedPageRow`, 272 `SearchListRow` |
| `LibraryPresentationTests.swift` | 47 `LibraryCuratorData` |
| `SearchBrowseTests.swift` | 65 `ArtistBrowseRow` |

Each app copies the new case files of `api/cases/` at the pin. Run the unit tests of the app after the change. This
repository compiled the copies and did not run their tests.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Row lines | extend | api/src/row_lines.rs | It has the parts, and no part has the sentence of **New**. |
| Rows of New | extend | api/src/library/new_items.rs | It makes the texts now. |
| New cases | extend | api/cases/new-items-cases.json | Three runners read it. |

## Acceptance criteria (mechanical)

- Each row of `new-items-cases.json` has its `lines` in the Rust, Kotlin and Swift runners.
- The first commit changes no `subtitle` and no `accessibility_label` of the case file.
- The correction has cases for a guest artist, a track with no artist, a release with no artist and a placeholder artist.
- An empty artist gives `Credit` with `fallback: true`, in English and in French.
- The gate of `AGENTS.md` passes.

## Acceptance criteria (visual)

- In the two apps, the rows of **New** show the same text as before the pin, with the two changes of the section "Changes
  of the shown text".
- A new track by a guest artist shows the guest artist, not the artist of the release.
- A new release with no artist shows **Unknown artist**, not the name of the followed artist.
- **Unknown artist** in a row of **New** has the muted color of the other rows.

## Open for the operator

- A row of **New** has no type dot, as now. ADR 0180 gives only its texts.

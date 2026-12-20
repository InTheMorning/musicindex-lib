# API Task 069: The Artwork Of An Artist And A Playlist With A Mosaic

Owner: musicindex ADR 0021 R-ART-3 item 2 (an artist or a label), ADR 0040 R-ART-7 item 2 (a playlist) and ADR 0132
item 21 (the mosaic).

Source: the orchestrator session, 2026-12-20, from the row "artist with a name only" of "Open Findings" in
`research_notes/client-apps/rainbrook-port-status.md` of `../musicindex-research` (commit d78ba58). On the phones, an
artist with a name only shows a placeholder with a solid color. The operator wants a mosaic of release covers.

Status: done.

## Decisions

1. The function is `entity_artwork(own_image: Option<&str>, covers: &[Option<String>]) -> EntityArtwork` in the new
   module `api/src/artwork.rs`. It has no network call and no state (musicindex ADR 0121 R-IO-1).
2. `EntityArtwork` has three values:
   - `Image { url }`: one image, shown as it is, as a square with rounded corners (ADR 0132 item 21).
   - `Mosaic { cells }`: always four cell URLs in the sequence top left, top right, bottom left, bottom right. The
     logo shape frames the mosaic (ADR 0132 item 21).
   - `Placeholder`: the logo shape with the entity color (ADR 0021 R-ART-2, ADR 0132 item 21).
3. The sequence of R-ART-3 item 2 and R-ART-7 item 2:
   - A good `own_image` gives `Image` with that URL.
   - Else the function keeps the good covers in their sequence, and removes each URL that is the same as an earlier
     one. It uses the first four.
   - 0 covers give `Placeholder`. 1 cover gives `Image` with that cover. 2, 3 or 4 covers give `Mosaic`.
4. The cells of a mosaic are the cells of the website (`mosaicCells` in `search.html` of `../musicindex`): 2 covers
   A and B give A, B, B, A. 3 covers give A, B, C, A. 4 covers give A, B, C, D.
5. A good URL is a URL that `musicindex_feed::good_image_url` accepts: the scheme `http` or `https`, and a maximum of
   2,048 characters (musicindex ADR 0096 R-IMAGE-1 item 3). This task makes that function public in `feed/` and
   exports it. The compare that removes a URL uses the URL after `url::Url::parse`, and the cell holds that form.
   The website does the same with `new URL(value).href`.
6. The app gives the covers in this sequence. The crate does not collect them, because each source is a different
   type:
   - An artist page or a curator page with a publisher feed: `FeedPageView.works`, first the listed works and then the
     claims, `PageWork.image_url`. A work in conflict is in no list.
   - An artist page with a name only: the rows of its list, `RecentFeedRow.image_url`, in row sequence.
   - A public playlist page: the rows of `FeedPageView`, `FeedPageRow.image_url`, in row sequence.
   - A personal playlist: its entries, `LibraryTrack.artwork_url`, in entry sequence.
   - A Library artist row: the `LibraryRelease.artwork_url` of each release of the row, from the Library.
7. When the own image does not load, the app calls the function again with no own image for a playlist (ADR 0040).
   For an artist, the website then shows the placeholder. This task gives no rule for a failed image. The app keeps
   its current behavior.
8. An artist row in the Artists browse list or in the search results has no release covers in its answer
   (`ArtistNameRow`, `SearchResponseItem`). A mosaic on such a row needs one more request for each row. This task
   does not decide that. It is open for the operator through the orchestrator session.
9. The binding exports `entity_artwork` and `EntityArtwork` in `ffi/src/api.rs`, with `own_image: Option<String>`
   and `covers: Vec<Option<String>>`.

## Files

- `feed/src/image.rs`, `feed/src/lib.rs` (make `good_image_url` public and export it)
- `api/src/artwork.rs` (new), `api/src/lib.rs`
- `api/cases/artwork-cases.json` (new), and a Rust test that runs it: `api/tests/artwork_cases.rs` (new)
- `ffi/src/api.rs`
- `ffi/tests/swift/api/main.swift`, `ffi/tests/kotlin/api/ApiCases.kt`, and the lists of case files in
  `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Image URL check | extend | feed/src/image.rs | `good_image_url` is the URL rule of ADR 0096 R-IMAGE-1. The task makes it public. |
| Page works and rows | reuse | api/src/feed_page.rs | `PageWork.image_url` and `FeedPageRow.image_url` give the covers of a page. |
| Recent feed rows | reuse | api/src/recent_feeds.rs | `RecentFeedRow.image_url` gives the covers of an artist with a name only. |
| API case runners | extend | ffi/tests/swift/api/main.swift | The Swift runner of the API cases. The Kotlin runner `ffi/tests/kotlin/api/ApiCases.kt` also changes. |
| API binding | extend | ffi/src/api.rs | It exports the API subject. |
| Entity artwork | new | api/src/artwork.rs | Searched api/src, publisher/src, feed/src, Rainbrook BrowserPages.swift and PersonalPlaylistPage.swift, Rainbrook for Android PageHeader.kt and PersonalPlaylists.kt, and search.html of musicindex. No crate function gives a mosaic. The website has `mosaicCells` in JavaScript. |

## Case File

`api/cases/artwork-cases.json` has `{ "cases": [...] }`. Each case has `name`, `owner`, `source`, `own_image` (a text or
null), `covers` (texts or nulls) and `expected` (the serde form of `EntityArtwork`, with the tag `type`).

The cases cover:

- A good own image with covers: `Image` with the own image.
- An own image that is not good (`ftp:`, an empty text, a text with no scheme, a URL of 2,049 characters): the covers
  decide.
- 0 covers, and only covers that are null or not good: `Placeholder`.
- 1 cover: `Image` with the cover. 2, 3, 4 and 6 covers: `Mosaic` with the cells of decision 4.
- Two equal covers and one other: `Mosaic` with 2 covers. `https://Example.com/a.jpg` and `https://example.com/a.jpg`
  are equal after the parse.
- A cover with spaces before and after it.

## Acceptance Criteria

Mechanical:

1. The Rust test and the Swift and Kotlin API runners pass each case of `artwork-cases.json`.
2. `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass for the workspace.
   `api/Cargo.toml` gets no HTTP client dependency.

Visual: none in this repository. Each app shows the result: open an artist with a name only and two or more
releases. The header shows a mosaic in the logo shape.

## Notes For The Implementer

- Read `feed/src/image.rs`, `api/src/lib.rs`, `ffi/src/api.rs`, the two API runners and their `run.sh` files first.
  Follow the style of those files.
- Do not commit. Do not change `AGENTS.md` or this task file. Write comments in Simplified Technical English
  (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
- Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, then
  `ffi/tests/swift/run.sh` and then `ffi/tests/kotlin/run.sh`. Do not run the two scripts at the same time.
- Put temporary files in `$TMPDIR`, and delete them at the end.

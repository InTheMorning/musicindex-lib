# Task 032: The Works Of A Publisher Feed Page

- Owner: musicindex ADR 0117 R-CORE-1 (the crate owns the logic), ADR 0143 R-LINKSTATE-1 item 2 (the listed works and
  the claims) and ADR 0142 (the page header). ADR 0132 items 83 and 84 give the conflict rule.
- Requester: the orchestrator session, 2026-12-12.
- Cause: the Android app has no artist publisher page. The iPhone app has a Swift copy of the rule in
  `Rainbrook/BrowserPages.swift` lines 661 to 676 (routes `.artistPublisher` and `.curator`).

## Goal

`FeedPage` opens the publisher feed of an artist or of a curator. Its view gives the unique releases (or playlists)
of the feed in feed sequence, with the link state of each work. The listed works and the claims are in two lists. A
conflict is in no list. The view also gives the ADR 0142 header of the artist page and of the curator page.

## Files

Read:

- `../musicindex/docs/adr/0143-the-four-link-states-have-shared-words-and-one-marker.md`
- `../musicindex/docs/adr/0142-the-page-header-of-the-phone-apps.md`
- `publisher/src/link_state.rs` (`entity_page_works`, `ReleasePublisherRow::link_state`)
- `api/src/feed_page.rs`, `api/src/page_header.rs`, `api/src/search_list.rs` (`RowTarget`)

Change:

- `api/src/feed_page.rs`, `api/src/lib.rs`
- `api/cases/feed-page-cases.json`, `api/tests/feed_page_cases.rs`
- `ffi/src/api.rs`, `ffi/src/library.rs`
- `ffi/tests/swift/api/main.swift`, `ffi/tests/kotlin/api/ApiCases.kt`
- `AGENTS.md` (one paragraph)

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Feed page model | extend | api/src/feed_page.rs | `FeedPageKind` gets `ArtistPublisher` and `Curator`. `FeedPage` reads the feed and all its pages. |
| Listed works and claims | reuse | publisher/src/link_state.rs | `entity_page_works` divides the rows as R-LINKSTATE-1 item 2 tells. The task adds no second state rule. |
| Link state of a row | reuse | publisher/src/link_state.rs | `ReleasePublisherRow::link_state` gives the state of each work. |
| Publisher row | reuse | publisher/src/release_artist.rs | `ReleasePublisherRow` holds the two link directions of one row. |
| Row target | reuse | api/src/search_list.rs | `RowTarget::Release` and `RowTarget::Playlist` give the page that a tap opens. |
| Header actions and metadata line | reuse | api/src/page_header.rs | `page_actions` and `artist_metadata_line` give the ADR 0142 header values. |
| Binding records | extend | ffi/src/api.rs | `FeedPageKind` and `FeedPageView` get the new cases and the field `works`. |

## Design

- The open request of the two publisher kinds has `include=source_links,publisher`. The model keeps the
  `publisher` rows of each feed page.
- An artist page selects the rows with the direction `publisher_to_music`. A curator page selects the rows with the
  direction `publisher_to_playlist`. A row with no `music_feed_guid` is ignored.
- `FeedPageView.works` is `PageWorks { listed, claims }`. Each `PageWork` has the GUID, the title, the flag
  `title_is_fallback`, the image URL, `newest_item_at`, the link state and the target.
- The header of an artist page has the type word "Artist", no subtitle and no description. The metadata line is
  `artist_metadata_line` with the count of listed works. Play is available when one listed work or more exists.
- The header of a curator page has the type word "Curator", no metadata line and no description.

## Cases

`api/cases/feed-page-cases.json` gets two cases:

- `artist-publisher-works`: two feed pages with a cursor. They have a duplicate GUID, a row with no title, a row of
  each state, a conflict row, a playlist row and a music row with the other direction.
- `curator-works`: a curator feed with a duplicate playlist GUID and a music row.

## Acceptance Criteria

Mechanical:

1. `cargo test -p musicindex-api --test feed_page_cases` passes the two new cases.
2. The Swift and the Kotlin runners pass the same case file.
3. In the case `artist-publisher-works`, the view gives the conflict row in no list.
4. The commit gate of `AGENTS.md` passes.

Visual: none. The apps show the lists in their own tasks.

## Orchestrator Choices, 2026-12-12

The orchestrator session answered on commit `1f5a9ba`.

1. Orchestrator choice, open for the operator: a work with no title shows its GUID, the same as the Swift copy.
   `title_is_fallback` is `true`.
2. Orchestrator choice, open for the operator: a curator page has no metadata line and no description.
3. Orchestrator choice: the header of an artist page has Play when a listed work exists. `FeedPageView.can_play`
   stays `false`, because the page has no track rows.
4. Orchestrator choice: the view gives the works of each feed page that arrived. More works come when the subsequent
   pages arrive.
5. Orchestrator choice: when two rows have the same GUID, the work takes its values from the first row with a state
   that agrees with its list.

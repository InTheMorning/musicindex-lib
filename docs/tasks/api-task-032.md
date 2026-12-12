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

The second part of the task (2026-12-12) changes these files:

- `publisher/src/link_state.rs`, `publisher/src/row_text.rs`
- `publisher/cases/publisher-cases.json`, `publisher/tests/publisher_cases.rs`
- `api/src/search_list.rs`, `api/src/artist_browse.rs`, `api/src/library/artists.rs`
- `api/cases/search-list-cases.json`, `api/cases/artist-browse-cases.json`, `api/cases/library-list-cases.json`,
  `api/cases/library-public-cases.json` and their tests
- `ffi/src/publisher.rs`, the publisher and library runners in `ffi/tests/swift` and `ffi/tests/kotlin`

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
| Type word of a row | extend | publisher/src/row_text.rs | `TypeWord` gets `state`. The facts that set `hollow` also set the state. |
| Publisher kind | reuse | publisher/src/kind.rs | `publisher_kind` gives the kind and the roles of a publisher row. |
| State of a kind or a group | extend | publisher/src/link_state.rs | `LinkState::of_publisher` and `LinkState::of_artist_group` map the facts to a state. |
| Credit row | reuse | publisher/src/link_state.rs | `ReleasePublisherRow::link_state` gives the state of the release credit. |

## Design

- The open request of the two publisher kinds has `include=source_links,publisher`. The model keeps the
  `publisher` rows of each feed page.
- An artist page selects the rows with the direction `publisher_to_music`. A curator page selects the rows with the
  direction `publisher_to_playlist`. A row with no `music_feed_guid` is ignored.
- `FeedPageView.works` is `PageWorks { listed, claims }`. Each `PageWork` has the GUID, the title, the flag
  `title_is_fallback`, the image URL, `newest_item_at`, the link state, the row text and the target.
- The header of an artist page has the type word "Artist", no subtitle and no description. The metadata line is
  `artist_metadata_line` with the count of listed works. Play is available when one listed work or more exists.
- The header of a curator page has the type word "Curator", no metadata line and no description.

## Link States Of The Rows

The second part of the task (2026-12-12) gives the link state of ADR 0143 to each row that names a person or a page.

- A search, list or Library publisher row: a feed with no confirmed link and one one-way link or more is a claim.
  A feed with no confirmed link and no one-way link, or from a node with no `one_way_link_count`, has no state.
  A feed with two-way links
  and no agreed role is a role from the release. A feed with a role is confirmed. The type word is the row text of
  R-LINKSTATE-2 item 2.
- An artist browse row and a Library artist row: a stated artist is confirmed, an inferred artist is a role from the
  release, and an artist name has the state "name" with no dot and no ring. The artist browse subtitle starts with
  the row text.
- `PageSubtitle.state`: the crate selects the row of `release.publishers` that has the feed GUID of the credit. The
  credit gets the state of that row. A credit with no feed GUID has the state "name" and the target
  `RowTarget::Search` with the credit name.

## Cases

`api/cases/feed-page-cases.json` gets two cases:

- `artist-publisher-works`: two feed pages with a cursor. They have a duplicate GUID, a row with no title, a row of
  each state, a conflict row, a playlist row and a music row with the other direction.
- `curator-works`: a curator feed with a duplicate playlist GUID and a music row.

The second part of the task gets these cases:

- `feed-page-cases.json`: `release-credit-confirmed`, `release-credit-role-from-release`, `release-credit-claim`,
  `release-credit-conflict` and `release-credit-no-row`.
- `publisher-cases.json`, `search_row_type_words`: a state on each case, and a feed with conflict links only.
- `search-list-cases.json`, `artist-browse-cases.json` and the Library list cases: the state of each row.

## Acceptance Criteria

Mechanical:

1. `cargo test -p musicindex-api --test feed_page_cases` passes the two new cases.
2. The Swift and the Kotlin runners pass the same case file.
3. In the case `artist-publisher-works`, the view gives the conflict row in no list.
4. The commit gate of `AGENTS.md` passes.
5. `SearchListRow`, `ArtistBrowseRow` and `LibraryArtistRow` give a state for each publisher or artist row. The
   cases have a row of each state that the row facts can tell.
6. `PageSubtitle.state` is empty for a conflict row and for a credit with no row.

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

## Orchestrator Choices On The Second Part, 2026-12-12

The orchestrator session answered on commit `6fb3067`.

6. Orchestrator choice: a publisher row with no confirmed link has no state and no word "claim". The word "claim"
   is false for a feed with no link. The row keeps the word "Feed" with a ring.
7. Orchestrator choice: a feed with two-way links and no agreed role, or with playlist links only, is a role from
   the release. Its row text is "Feed · role from the release".
8. Orchestrator choice: the type word of a publisher row is the row text. musicindex `81d8231` changes ADR 0102
   R-WORD-3 item 3.
9. Orchestrator choice: a name row has the state "name", no dot and no ring (ADR 0143 R-LINKSTATE-3). `hollow` is
   `false`. The row keeps the word "Artist name" until the operator decides on "Artist · name" (publisher task 005,
   choice 4).
10. Orchestrator choice: a credit with no feed GUID has the target `RowTarget::Search` with the credit name
    (R-LINKSTATE-2 item 4). A credit with a feed GUID and no publisher row, or with a conflict row, has no state.
    The playlist subtitle has no state.
11. Orchestrator choice: a Library row of the kind `Other` or `NoArtist` has no type word and no state.

## Orchestrator Choice On The One-Way Count, 2026-12-12

- Orchestrator choice: stophammer `d44b07b` gives `one_way_link_count` on each row with `two_way_link_count`
  (stophammer ADR 0126 item 14). A publisher row with no confirmed link and a count above 0 has the state "claim",
  with the word "Claim". A count of 0, or no field from an older node, gives no state. This closes item 6.
- The copy `api/openapi/openapi.json` and `api/src/generated.rs` are at stophammer `d44b07b`.
- Defect correction from the orchestrator session, on `d89ae27`: a claim row has the word "Claim", not
  "Feed · claim" (musicindex ADR 0143 R-LINKSTATE-4 item 2, musicindex.org `search.html` line 4381).

## Row Text Of A Page Work, 2026-12-12

- Defect correction from the orchestrator session: Rainbrook `c6f2857` shows a confirmed work with only a filled
  dot and no word. ADR 0143 R-LINKSTATE-3 item 2 does not permit color and fill as the only sign. Each `PageWork`
  now has `row_text`, from `work_row_text` in `publisher/src/row_text.rs` (R-LINKSTATE-2 item 2).
- A confirmed link takes its role word from the agreed roles. A link with the role from the release takes its role
  word from `music_rel`, the `rel` of the release side. A claim has the word "Claim" (R-LINKSTATE-4 item 2).
- Orchestrator choice: a link with no known role takes the role of the page. This is "Artist" on an artist page
  and "Curator" on a curator page.
- Orchestrator choice: the role word of a page work and of a publisher search row is the `role_label` of the known
  roles, in the sequence of `KnownRole::ALL`. For example, "label, artist" gives "Artist · Label" and the artist
  dot. The source is `roleLabel` and `ROLE_COLORS` in musicindex.org `search.html` (lines 4223 and 4244). The
  search row case "the first role in the role sequence gives the word and the dot" stated the old rule. It now
  expects "Label · Publisher".

## Dot Of A Page Work, 2026-12-12

- Orchestrator correction: the apps colored the dot of a work by the page role. Thus a work "Artist · Label" on a
  label page had the label dot. A search row and musicindex.org use the first role (`search.html` line 4246).
- `work_type_word` in `publisher/src/row_text.rs` now gives the word, the dot and the ring. `PageWork` has the new
  fields `dot` and `hollow`. The dot has the color of the first role of the row text. Each state but `Confirmed`
  has a ring. A claim has the feed ring, as a claim search row.
- Lib choice: a work with no known role takes the page role for the word and for the dot. For example, "Artist ·
  role from the release" has the artist ring. The orchestrator asked for the feed dot when there is no role. But
  the word of such a work names the page role, and a search row gives the feed dot only with the word "Feed". The
  choice is open for the orchestrator.


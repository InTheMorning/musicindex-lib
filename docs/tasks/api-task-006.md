# Task 006: The Feed Page Model For A Release And A Public Playlist

Owner: musicindex ADR 0125 R-VIEW-4 item 2 (the feed page), ADR 0117 R-CORE-1 and ADR 0121 R-IO-1.
Rainbrook ADR 0037 §The sources of a context items 1 to 3 and Rainbrook ADR 0040 items 31, 32 and 36 give the
page rules. The orchestrator session sent this task on 2026-12-09, with the brief
`research_notes/client-apps/release-page-model-lib-brief.md` in `../musicindex-research`.

## Goal

The crate `musicindex-api` gives the model `FeedPage` in the step function form of the other lists (ADR 0125
R-VIEW-1). The model gives the requests, the rows, the header values and `can_play` of a release page and of a
public playlist page. The crate sends no request itself (ADR 0121 R-IO-1). Rainbrook for Android uses the model
through the binding. Rainbrook later deletes `Core/BrowserContext.swift` and `PageHeader.actions`.

The Swift source of the behavior is `../xcode/rainbrook/Rainbrook/Core/BrowserContext.swift` and
`../xcode/rainbrook/Rainbrook/Core/PageHeader.swift`. Read them. The model follows them, except where the section
"Differences from the Swift code" gives a change.

## The Model

Add `api/src/feed_page.rs`. Use the form of `api/src/artist_names.rs`: `FeedPage::new(base_url)`,
`update(event) -> Vec<ListEffect>` and `view() -> FeedPageView`. Use `Requests`, `PagedRequest` and `Response` of
`api/src/request.rs`, and `url` of `api/src/url.rs`.

### Events

`FeedPageEvent`:

- `Open { kind: FeedPageKind, feed_guid: String }`. The same kind and GUID retries a failed feed request. Another
  kind or GUID starts a new page.
- `Response { request, status, retry_after, body, now_ms }` and `NetworkFailed { request }`, as in the other lists.
- `Clock { now_ms }`, `Closed`, `AppPaused` and `AppResumed { now_ms }`, as in the other lists.

There is no `Filter` event. The saved filter of ADR 0128 applies to the catalog lists only.

### Kinds

- `FeedPageKind` has the values `Release` and `PublicPlaylist`. Only these two pages use the model now.
- `PageKind` has the values `Artist`, `Release`, `PublicPlaylist`, `Curator` and `PersonalPlaylist`. The header and
  `page_actions` use it. A later task can add the other pages to `FeedPageKind` with no change to `PageKind`.
- `PageAction` has the values `Play`, `Library`, `Follow`, `AutoBoost`, `SupportLinks` and `More`.

### Requests

1. The first request is
   `GET {base}/v1/feeds/{feed_guid}?include=tracks,remote_items,source_links`. Encode the GUID as one path segment
   with the encoding of `url.rs` (`%XX` for each byte that is not unreserved).
2. When the feed answer has `pagination.has_more` true and a cursor, the model reads the next page with the same
   URL and `cursor`, to a maximum of `PAGE_LIMIT` pages. It adds the `tracks` and `remote_items` of each page in
   sequence. The other fields come from the first page.
3. After the last feed page, the model reads each track that the page names, one request at a time, in feed order:
   - A release: each entry of `tracks`, with the feed GUID of the page and the `track_guid` of the entry.
   - A public playlist: each entry of `remote_items` that has a `remote_track_guid`, with its `remote_feed_guid`.
   - The URL is `GET {base}/v1/feeds/{feed_guid}/tracks/{track_guid}`, each GUID encoded as one path segment.
   - The model sends one request for each different pair of feed GUID and track GUID.
4. A track answer with the status 200 and a valid body resolves the track. A track answer with the status 429
   pauses all requests, as in the other lists, and the same track is sent again after the pause. The status 404
   makes the track not resolved (Rainbrook ADR 0037 item 3), and the model then sends the next track. Each other
   failure stops the page with the state `Failed` ([api task 018](api-task-018.md)).
5. A feed answer with the status 429 pauses, as in the other lists. Each other failure of a feed request gives the
   state `Failed` with `UNAVAILABLE_TEXT`. An `Open` with the same kind and GUID sends the failed request again.

### Generated types

The `200` schemas of `/v1/feeds/{guid}` and `/v1/feeds/{guid}/tracks/{track_guid}` are inline objects with `data`,
`pagination` and `meta`. Add them to `INLINE_RESPONSES` in `api-codegen/src/lib.rs` with the names
`FeedDetailPage` and `TrackDetailPage`. Generate `api/src/generated.rs` again with the command that
`api-codegen/tests/generated_is_current.rs` names. Do not change `api/openapi/openapi.json`. Its fields
`remote_track_guid`, `remote_track_title`, `remote_track_duration_secs` and `remote_track_image_url` are in the
copy, and the live node gives them.

### The rows

`FeedPageRow`, one for each entry, in feed order:

| Field | Value |
| --- | --- |
| `id` | The index of the entry, from 0. |
| `title` | The track `title` when resolved. Else the entry title: `title` of a release entry, `remote_track_title` of a playlist entry, else `""`. |
| `artist` | When resolved: the text of `track_credit_line(Some("music"), track_artist)` (musicindex ADR 0122 R-CLIENT-3 item 1). Else `None`. |
| `artist_is_fallback` | The `fallback` of that credit line, else `false`. |
| `duration_secs` | The track `duration_secs` when resolved. Else the entry value: `duration_secs` of a release entry, `remote_track_duration_secs` of a playlist entry. |
| `image_url` | When resolved: `track_image_url`, else `image_url`, else `feed_image_url` of the track. Else the entry value: `track_image_url`, else `image_url` of a release entry, `remote_track_image_url` of a playlist entry. |
| `pending` | `true` while the track request of the row is not done. A row with no track request is not pending. |
| `item` | The `QueueItem`, or `None`. |
| `queue_index` | The index of `item` among the rows that have an item, or `None`. |

A row has an item only when its track is resolved and the track `enclosure_url` parses as a URL with the scheme
`http` or `https`, with any case. `QueueItem` has `feed_guid`, `track_guid`, `title`, `artist` (the row artist when
it is not a fallback, else `None`), `image_url` (the row image URL), `audio_url` (the enclosure URL) and
`duration_secs`.

### The header and the view

`FeedPageView`:

- `kind: Option<FeedPageKind>` and `state: ListState`. The state is `Loading` while a feed request or a track request
  is open or waits, `Paused` in a 429 pause, `Failed` after a feed or track failure, else `Idle`.
- `header: Option<FeedPageHeader>`, after the first feed answer.
- `rows: Vec<FeedPageRow>`.
- `can_play: bool`: true when one row or more has an item (Rainbrook ADR 0037 §The pages item 2).

`FeedPageHeader`:

- `kind: PageKind` and `title`, the feed `title`.
- `type_word: Option<String>`. A release: `release_type_word(Some("music"), release_kind, Some(count))`, where the
  count is the number of `tracks` entries. A public playlist: "Playlist". Make the publisher constant
  `PLAYLIST_WORD` public and use it. Do not copy the text.
- `subtitle: Option<PageSubtitle>`, with `text`, `is_fallback` and `link: Option<RowTarget>`:
  - A release: `release_credit_line(Some("music"), release_artist, release_artist_source)` (ADR 0122 R-CLIENT-3
    item 2). The link is `RowTarget::ArtistPublisher { feed_guid, name }` with `publisher_feed_guid`, only when
    the line is not a fallback.
  - A public playlist: `publisher_feed_title`, else `publisher_text`. An empty text gives no subtitle. The link is
    `RowTarget::Curator { feed_guid, name }` with `publisher_feed_guid`.
- `image_url`, the feed `image_url`.
- `funding_links: Vec<SupportLink>`: the `source_links` with the `link_type` `funding`, in the sequence of
  `position`. Each link goes through `musicindex_relay_client::track_display::support_link(url, label)`. A link that
  gives `None` is skipped, and the next valid link takes its place. Keep at most three (Rainbrook ADR 0040 item 36).
- `actions: Vec<PageAction>`, from `page_actions(kind, can_play, !funding_links.is_empty())`.

### `page_actions`

`pub fn page_actions(kind: PageKind, can_play: bool, has_funding: bool) -> Vec<PageAction>` gives the rule of
`PageHeader.actions` for each of the five kinds (Rainbrook ADR 0040 item 32):

1. `Play` when `can_play` and the kind is `Release`, `PublicPlaylist` or `PersonalPlaylist`.
2. `Library` for `Release`.
3. `Follow` for `Artist`, `PublicPlaylist` and `Curator`.
4. `AutoBoost` for `Release`.
5. `SupportLinks` when `has_funding` and the kind is not `PersonalPlaylist`.
6. `More` for `Release`, `PublicPlaylist` and `PersonalPlaylist`.

## Differences From The Swift Code

Each difference follows a musicindex or Rainbrook rule. The report to the orchestrator names them.

1. The row artist is the track credit line (ADR 0122 R-CLIENT-3 item 1). The Swift code shows `release_artist`.
2. The release subtitle uses `release_credit_line` (ADR 0122 R-CLIENT-3 item 2). The Swift code shows the raw text.
3. A playlist entry uses `remote_track_title`, `remote_track_duration_secs` and `remote_track_image_url` before the
   track resolves. The Swift code reads `title`, a key that the node does not give.
4. The model follows the cursor of the feed answer. The Swift code reads one page.
5. The rows show before the tracks resolve, with `pending`. The Swift code shows the page after the last track.

## Files

- Add: `api/src/feed_page.rs`, `api/cases/feed-page-cases.json`, `api/cases/page-actions-cases.json`,
  `api/tests/feed_page_cases.rs`.
- Change: `api-codegen/src/lib.rs`, `api/src/generated.rs` (generated), `api/src/request.rs` (the `Page` impls of
  the two new types), `api/src/lib.rs`, `publisher/src/row_text.rs` (`PLAYLIST_WORD` public), `ffi/src/api.rs`,
  `ffi/tests/swift/api/main.swift`, `ffi/tests/kotlin/api/ApiCases.kt`, `ffi/tests/swift/run.sh`,
  `ffi/tests/kotlin/run.sh`.
- Do not change `AGENTS.md`. The main session changes it.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Generated response types | extend | api-codegen/src/lib.rs | Two inline `200` schemas get a name. The field types come from the OpenAPI copy. |
| Request state | extend | api/src/request.rs | The two new page types implement `Page`. `Requests` gives the 429 pause and the app pause. |
| URL builder | reuse | api/src/url.rs | Gives the URL and the encoding. |
| View model form | reuse | api/src/artist_names.rs | The same events, effects and view form (ADR 0125). |
| Credit lines and type word | reuse | publisher/src/row_text.rs | `track_credit_line`, `release_credit_line` and `release_type_word`. |
| Playlist word | extend | publisher/src/row_text.rs | `PLAYLIST_WORD` becomes public. |
| Row target | reuse | api/src/search_list.rs | `RowTarget::ArtistPublisher` and `RowTarget::Curator` give the subtitle link. |
| Funding link check | reuse | relay-client/src/track_display.rs | `support_link` checks each funding link. |
| API binding | extend | ffi/src/api.rs | Adds the object `FeedPage`, its records and `page_actions`. |
| Case runners | extend | api/tests/common/mod.rs | The new runner uses `common::document`. |

## Binding

In `ffi/src/api.rs`, add the UniFFI object `FeedPage` with `new`, `update` and `view`, the records and enums of
this task, and the function `page_actions`. Use the existing binding records for `RowTarget` and the support link
if they exist (`RelaySupportLink` in `ffi/src/relay.rs`). Do not make a second record for the same type.

## Cases

`api/cases/feed-page-cases.json` uses the format of `api/cases/artist-names-cases.json`, with the expected effects
and view of each step. It has these cases, at minimum:

1. An album with each track resolved: the rows, the queue items, `can_play` true and the release header with its
   type word, subtitle link, funding links and actions.
2. An album with one track that gives 404: that row has no item and is not pending. The next track is sent.
3. A track with an `ftp` enclosure URL: no item.
4. A playlist with remote items: one entry with no `remote_track_guid`, one entry with the `medium` `publisher` (as
   in the live answer), and two resolved entries from two feeds. Use the field names of the live answer.
5. A release with the release artist source `placeholder`: the subtitle "Unknown artist", a fallback with no link.
6. A track answer with 429: the pause, the wake and the same track again.
7. A feed failure and a retry with `Open`.
8. A feed answer with `has_more` true: the second page adds its entries.
9. Five funding links with one link that is not valid: three valid links in `position` sequence.

`api/cases/page-actions-cases.json` gives `page_actions` for each kind, with `can_play` and `has_funding` true and
false.

Each case has `owner` and `source`. A case from the live node names the route and the date.

## Acceptance Criteria

Mechanical:

1. `cargo test -p musicindex-api` runs each case of the two case files, and each case passes.
2. `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh` run the two case files through the binding, and each case
   passes.
3. `cargo tree -p musicindex-api -e normal` shows no HTTP client crate (`reqwest`, `hyper`, `ureq`, `curl`,
   `isahc`, `surf` or `attohttpc`).
4. `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and
   `cargo test --workspace` pass.
5. `api-codegen/tests/generated_is_current.rs` passes.

Visual: none in this repository. The Android page and the Rainbrook page are visual checks of each app.

## Open Points

- Operator choice (main session): the model reads the tracks one at a time, as the Swift code does. This keeps
  the node load low. A later task can send more than one request at a time.
- Orchestrator choice, 2026-12-09: a remote item with the source `podcast_publisher` gives no row and no track
  request. It names the curator of the playlist, not a track, and the subtitle already shows the curator. The case
  `playlist-skips-podcast-publisher-item` gives it. The live playlist `8a9e6834-f8cc-4b85-ac85-2cc718f6d04f` has
  this item first.
- Orchestrator choice, 2026-12-09: the tracks load one at a time, as written above.
- Open: the feed request has no `publisher` and `source_ids` include. Rainbrook reads them for the Library inputs
  and the npub. The model does not give them. The orchestrator decides their source in a later task.

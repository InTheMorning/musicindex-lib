# Task 003: The Node Options, The Recent Feeds List And The Artist Names List

Owner: musicindex ADR 0125 R-VIEW-1 to R-VIEW-4 and R-API-1 to R-API-3. Other owners: musicindex ADR 0121 R-IO-1 to
R-IO-3, ADR 0117 R-CORE-3 and R-CORE-5, ADR 0122 R-CLIENT-2 and R-CLIENT-3, ADR 0124 R-PRIVATE-3 item 4 and ADR 0087.

The source is `research_notes/client-apps/api-live-and-recent-lists-brief.md` in musicindex-research at `e13517c`.
The rules come from `Rainbrook/Core/NodeCapabilities.swift`, `Rainbrook/Core/MusicIndexAPI.swift`,
`Rainbrook/Core/SearchFields.swift` and `Rainbrook/SearchView.swift` at Rainbrook `a20ed59`.
Task 004 adds the Live tab after this task.

## Goal

Three more parts of the API client move into `musicindex-api`:

1. The node options: the URL of `GET /v1/node/capabilities` and the parse of its body to the options of the lists.
2. The recent feeds list: a step function for `GET /v1/feeds/recent`.
3. The artist names list: a step function for `GET /v1/artist-names` that gives the names of the search field panel.

The search list of `33b6b6a`, `2417710` and `c2da563` keeps its behavior. Its 17 cases stay green with no change of
an expected value.

## Files

- Read: the brief, ADR 0125, `api/src/`, `api/tests/search_list_cases.rs`, `api/cases/search-list-cases.json`,
  `api-codegen/src/lib.rs`, `ffi/src/api.rs`, `ffi/tests/swift/api/main.swift`, `ffi/tests/kotlin/api/ApiCases.kt`,
  `ffi/tests/swift/run.sh`, `ffi/tests/kotlin/run.sh`, `search/src/name_order.rs` and `publisher/src/row_text.rs`.
- Read the Swift sources with `git -C ~/build/xcode/rainbrook show a20ed59:PATH`. Do not change that repository.
- Change: `api-codegen/src/lib.rs`, `api/src/generated.rs` (generated), `api/src/lib.rs`, `api/src/search_list.rs`,
  `api/src/request.rs` (new), `api/src/node_options.rs` (new), `api/src/recent_feeds.rs` (new),
  `api/src/artist_names.rs` (new), `api/cases/node-options-cases.json` (new), `api/cases/recent-feeds-cases.json`
  (new), `api/cases/artist-names-cases.json` (new), `api/tests/` (a runner for each new case file), `ffi/src/api.rs`,
  `ffi/tests/swift/api/main.swift`, `ffi/tests/kotlin/api/ApiCases.kt`, `ffi/tests/swift/run.sh`,
  `ffi/tests/kotlin/run.sh`, and `ffi/tests/swift/api/` or `ffi/tests/kotlin/api/` for new runner files.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Request state, 429 pause, app pause and request IDs | extend | api/src/search_list.rs | Move `Load`, the pause fields, the request counter and the status rules out of `SearchList` into `api/src/request.rs`. Each list uses them. Do not copy them. |
| Paging rule | reuse | api/src/paging.rs | `PAGE_LIMIT` and `retry_after_secs`. |
| URL encoder | reuse | api/src/url.rs | `url` gives each request URL. |
| Generated types | extend | api-codegen/src/lib.rs | Add the inline `200` schemas of the three new paths to `INLINE_RESPONSES`, and run the generator. |
| Name keys | reuse | search/src/name_order.rs | `order_key` gives the `from` value, and `sort_key` gives the prefix filter, as `SearchFields.readNames` does. |
| Credit line | reuse | publisher/src/row_text.rs | `release_credit_line` gives the subtitle of a recent feed row (ADR 0122 R-CLIENT-2 and R-CLIENT-3). |
| FFI binding of the API client | extend | ffi/src/api.rs | Add the new types, the two lists and the two functions. |
| Case runners | extend | api/tests/search_list_cases.rs | The Rust, Swift and Kotlin runners read the new case files. |

## The Design

### The shared request part (`api/src/request.rs`)

Move these parts out of `search_list.rs`. Change `SearchList` to use them. Do not keep a second copy.

- `Load` with its four values `Idle`, `Sending`, `Waiting` and `Failed`.
- A struct `PagedRequest` with `load`, `pages`, `has_more` and `next_cursor`. It gives `can_load_more`, the change for
  "load more", the change that sends a failed request again, the change after a page, and `has_next_page`
  (`has_more`, a cursor and fewer pages than the limit). The default limit is `PAGE_LIMIT`.
- A struct `Requests` with the request counter, `paused_until` and `app_paused`. It gives these functions:
  - Send a waiting `PagedRequest`, when no pause applies. It gives the effect `Send` with a new request ID.
  - Apply a response to a `PagedRequest`. A `200` with a body that parses gives the page to the caller. A `429`
    sets the pause, as the search list does now. A `400` fails with a text that the caller gives. Each other status,
    and a body that does not parse, fail with `UNAVAILABLE_TEXT`.
  - The rules of the clock, of "app paused" and of "app resumed", as the search list does now.
  - The public state of a `PagedRequest`.
- A trait for a page type with the rows and the `Pagination`. Implement it for `SearchPage`, `RecentFeedsPage` and
  `ArtistNamesPage`.

Rename two public types, because each list now uses them:

- `SearchListEffect` becomes `ListEffect`. The values stay `Send { request, url }` and `WakeAt { at_ms }`.
- `ScopeState` becomes `ListState`. The values stay `Idle`, `Loading`, `Paused { until_ms }` and `Failed { text }`.

Do the same rename in `ffi/src/api.rs`: `SearchListEffect` becomes `ListEffect`, and `SearchListScopeState` becomes
`ListState`. Change each runner for the new names.

`UNAVAILABLE_TEXT` moves to `request.rs`, and `lib.rs` exports it. `CANNOT_RUN_TEXT` stays in the search list.

### The generated types

Add these pairs to `INLINE_RESPONSES`, and run `cargo run -p musicindex-api-codegen`:

- `/v1/feeds/recent` gives `RecentFeedsPage`.
- `/v1/artist-names` gives `ArtistNamesPage`.
- `/v1/live-items` gives `LiveItemsPage`. Task 004 uses it.

Do not change `api/openapi/openapi.json` or `STOPHAMMER_REVISION`.

### The node options (`api/src/node_options.rs`)

The node options keep no state, so they are two functions (R-VIEW-1 item 3).

- `node_options_url(base_url: &str) -> String` gives the URL of `GET /v1/node/capabilities`.
- `node_options(status: u16, body: &[u8]) -> NodeOptions` reads `capabilities` and `include_params.feed_list` of the body. See the Lib Choices.
- `NodeOptions` has the fields `list: SearchListOptions` and `link_facts: bool`. It has `Default`.
- The names `search_exclusion_only`, `search_medium` and `search_role_filter` in `capabilities` set the fields
  `send_exclusions_only`, `search_medium` and `search_role_filter` of `PlanOptions`. The name `playlist_links` sets
  `playlist_links`.
- `link_facts` is true when `include_params["feed_list"]` holds `link_facts`.
- A status that is not `200`, or a body that does not parse, gives `NodeOptions::default()`. With no response, the
  app gives the status `0` and an empty body.

### The recent feeds list (`api/src/recent_feeds.rs`)

The form is the form of `SearchList`: `new(base_url)`, `update(event) -> Vec<ListEffect>` and `view()`.

- `RecentFeedsQuery` has `artist_key: Option<String>`, `medium: Option<String>` and `limit: Option<u32>`.
- The events of `RecentFeedsEvent` are `Open { query }`, `LoadMore`, `Response`, `NetworkFailed`, `Clock`, `Closed`,
  `AppPaused` and `AppResumed`. The last six have the fields of the search list events.
- `Open` with the same query as the open query sends again only a failed request. `Open` with a different query
  replaces the list, and the list ignores each response of the earlier query.
- The URL is `/v1/feeds/recent` with `artist_key`, `medium`, `limit` and `cursor`, in that sequence, and only the
  parameters that have a value.
- An `artist_key` that starts with `private:` sends no request. The view is then idle and empty. Reason: ADR 0124
  R-PRIVATE-3 item 4, and `MusicIndexRoute.holdsPrivateKey` of Rainbrook.
- `LoadMore` gives the next page, until the node has no more pages. `PAGE_LIMIT` does not apply
  ([api task 019](api-task-019.md)).
- A `400` fails with `UNAVAILABLE_TEXT`.
- `RecentFeedRow` has these fields:
  - `id`: the `feed_guid`. The list keeps the first row of each `feed_guid`.
  - `feed_guid`, `title`, `image_url` and `release_date` of the feed.
  - `subtitle` and `subtitle_is_fallback` from `release_credit_line(raw_medium, release_artist,
    release_artist_source)`. With no line, `subtitle` is `None` and the flag is false.
    A `release_artist` with the source `placeholder` does not show.
- `RecentFeedsView` has `rows` in the sequence of the node, `state: ListState`, `has_more` and `can_load_more`.

Put the request and the rows of one query in a struct that task 004 can use in the Live tab with a shared
`Requests`. The public `RecentFeedsList` is that struct with its own `Requests`.

### The artist names list (`api/src/artist_names.rs`)

The form is the form of `SearchList`. The source is `SearchFields.readNames` of Rainbrook.

- The events of `ArtistNamesEvent` are `Open { prefix }`, `Response`, `NetworkFailed`, `Clock`, `Closed`,
  `AppPaused` and `AppResumed`. There is no `LoadMore`, because the panel reads one page.
- `Open` sends `GET /v1/artist-names?from=` with `order_key(prefix)`. `Open` with the same prefix sends again only a
  failed request. `Open` with a different prefix replaces the list, and the list ignores each response of the
  earlier prefix.
- The view keeps the rows whose `sort_name` starts with `sort_key(prefix)`, in the sequence of the node, to a maximum
  of `NAME_ROW_LIMIT` (8) rows.
- `ArtistNameRow` of the view has `id` (`kind:key`), `name`, `feed_guid` and `image_url`. The list keeps the first row
  of each ID. Give the view row a name that is not the name of the generated type.
- `ArtistNamesView` has `rows` and `state: ListState`.
- A `400` fails with `UNAVAILABLE_TEXT`.

### The case files

Use the form of `api/cases/search-list-cases.json`: `owner`, `source`, `base_url`, `format` and `cases`. Each case has
`name`, `owner`, `source` and `steps`. Each step gives an event, the expected effects and the expected view.

- `node-options-cases.json`: each capability name alone, `link_facts`, a body with all names, a body with no name,
  a status that is not `200`, a body that does not parse, and the status `0`. Also the URL.
- `recent-feeds-cases.json`: the URL with each parameter set, one page, a second page with the same row IDs, a
  repeated `feed_guid`, a read past 10 pages, a `429` pause, a failure and its retry, `Closed`, `AppPaused` and
  `AppResumed`, a late response after a new query, a private artist key, and the credit line with its fallback.
- `artist-names-cases.json`: a prefix with accents and capitals and its `from` value, the filter by `sort_key`, the
  limit of 8 rows, a repeated ID, a failure and its retry, a `429` pause, a late response after a new prefix, and a
  late response after `Closed`.

Each `200` body has `data`, `pagination` and `meta`, because the generated types require them.

## Acceptance Criteria

Mechanical:

1. The 17 cases of `api/cases/search-list-cases.json` pass with no change of the file.
2. `cargo test -p musicindex-api` passes each case of the three new case files.
3. `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh` pass on the four case files (ADR 0117 R-CORE-5 item 2).
4. `search_list.rs` holds no request counter, no pause field and no status rule. `request.rs` holds them.
5. `cargo tree -p musicindex-api -e normal` shows no HTTP client.
6. The gate passes: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo build --workspace` and `cargo test --workspace`.

Visual: none in this task.

## Lib Choices

- The node options are two functions and not a step function, because they keep no state (R-VIEW-1 item 3).
- `ListEffect` and `ListState` replace `SearchListEffect` and `ScopeState`, because each list uses them. Rainbrook
  uses the new names when it pins this commit.
- A private artist key sends no request and gives an empty list. Rainbrook throws `privateItem` for it. The index has
  no row for a private key (ADR 0124 R-PRIVATE-3 item 4), so the list does not fail.
- The subtitle of a recent feed row comes from `release_credit_line`. Rainbrook shows `release_artist` with no
  fallback. ADR 0122 R-CLIENT-2 and R-CLIENT-3 own the row text.
- `node_options` reads only `capabilities` and `include_params.feed_list`, as Rainbrook does. A body that does not
  have another field of `CapabilitiesResponse` still gives its options. The default applies only when `capabilities`
  is not a list of strings. Operator choice (orchestrator, 2026-12-08): a community node or an older node can lack a
  newer field, and Rainbrook keeps the medium and role filters for that node (R-VIEW-2).

## Shown Error Texts

No new text. Each new list uses `UNAVAILABLE_TEXT`, "musicindex is not available". Task 001 sent it to the glossary.

## Open Items

None.

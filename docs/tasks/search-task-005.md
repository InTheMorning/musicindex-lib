# Task 005: The Saved Filter On Each Catalog Request

Owner: musicindex ADR 0128 R-QUERY-24 to R-QUERY-27, in
`../musicindex/docs/adr/0128-one-saved-filter-applies-to-each-catalog-request.md` (musicindex commit `5e747fa`).
The orchestrator session sent this task on 2026-12-09. The server contract is Stophammer ADR 0126 items 53 to 62 at
`d41c51e`. The Stophammer code is not deployed, so each test uses a recorded capabilities answer.

## Goal

A person saves one query text, for example `-host:wavlake.com`. The crates add it to each search and list request
that they build. They give the fields for a route from the capabilities answer. They tell the app when a list is not
fully filtered. They apply the same filter to the Library rows of the app.

## Design

Each name below is binding for the implementer. A change of a name needs the main session.

### `search/src/saved_filter.rs` (new module of `musicindex-search`)

- `SavedFilter`: `Clone, Debug, Default, Eq, PartialEq`. It holds the `IndexFilters` of the text.
  - `SavedFilter::parse(text: &str) -> Result<SavedFilter, Vec<SavedFilterError>>`. An empty or blank text gives
    the empty filter. It uses `SearchQuery::parse` and `IndexFilters::from_query`. It refuses each term of
    R-QUERY-24 item 3, with one error for each term, in text order.
  - `is_empty(&self) -> bool`, `filters(&self) -> &IndexFilters`, `warnings(&self) -> Vec<SavedFilterWarning>`.
  - `keeps_library_row(&self, row: &LibraryItem) -> bool` (R-QUERY-27). An empty filter keeps each row.
  - `library_missing(&self) -> Vec<String>`: the tokens `role:` and `-role:` when the filter has them
    (R-QUERY-27 item 5).
- `SavedFilterError` with `message(&self) -> String`: `Field(FieldValueError)`, `PositiveWord { text }`,
  `LibraryField { token }`, `Playlist`, `UnsupportedExclusion { token }`, `NoCommonKind`, `NoCatalogKind`
  (`kind:` terms that `index_kind_pairs` gives no parameter for, for example `kind:ep` alone),
  `TooManyExclusions`.
- `SavedFilterWarning::NotAFullHost { value }` with `message()`. The text names the value and gives the example
  `wavlake.com`. A value with a dot, or a value in square brackets, gives no warning.
- `ListRoute`: `FeedsRecent`, `FeedsByName`, `PlaylistPublishers`, `ArtistNames`, `LiveItems`, with `key()` that
  gives `feeds/recent`, `feeds/by-name`, `feeds/playlist-publishers`, `artist-names` and `live-items`.
- `FilterFields`: `Clone, Debug, Default, Eq, PartialEq`, with `BTreeMap` and `BTreeSet` of `String`.
  - `FilterFields::from_capabilities(value: &serde_json::Value) -> FilterFields` reads `search_filters` and
    `list_filters`. A missing or malformed part gives no field for it.
  - `search_fields(&self, entity: IndexEntity) -> BTreeSet<&str>` reads `search_filters` with the keys `feed`,
    `track` and `publisher`.
  - `list_fields(&self, route: ListRoute, medium: Option<&str>) -> BTreeSet<&str>` applies R-QUERY-26 item 2.
    `artist-names` gives the names that each of its row types lists.
  - For `feeds/recent` and `feeds/by-name`, `medium=publisher` gives `publisher`. No medium gives `feed`, because
    the node then uses the default medium of the group.
  - The media `music`, `musicL`, `podcast` and `podcastL` give `feed` (Stophammer ADR 0110 §6, `MediumGroup`).
    A value with commas gives `feed` only when each value is in this set. Put the set in one constant with a
    comment that cites the Stophammer ADR. Confirm the set in `../stophammer`, and stop and report if it differs.
  - `medium=all` and each other medium give no name (Stophammer ADR 0126 item 54).
- `FilteredRequest`: `Send { filters: IndexFilters, missing: Vec<String> }`, `NoRow` and `TooManyExclusions`.
  `missing` holds one token for each field of the saved filter that did not go, in the sequence of
  `index_filter_pairs`, each token one time: `artist:`, `-artist:`, `kind:`, `duration:` and so on. A `-` word or
  phrase gives `-` and its text, for example `-remix`.
- `apply_saved_filter(request: &IndexFilters, saved: &SavedFilter, fields: &BTreeSet<&str>) -> FilteredRequest`.
  It removes each field of the saved filter when `fields` does not list each of its parameters (R-QUERY-26
  item 4). Then it merges with R-QUERY-25 items 2 to 4. It keeps `request.medium`. Use `host_matches` of
  `search/src/host.rs` for the host rule. Two different `role` values, and two `host` values that do not match where one has a letter that is
  not ASCII, keep the value of the request and put the saved token in `missing` (R-QUERY-25 items 2 and 3).
- `not_fully_filtered_note(missing: &[String]) -> String`: "This list does not apply" and the tokens of
  `token_list` in `plan.rs`, then "of the saved filter".
- Extend `LibraryItem` of `search/src/library_match.rs` with `feed_host: Option<String>`,
  `kind: Option<ReleaseKind>`, `release_date: Option<i64>` (Unix seconds) and `duration_secs: Option<u32>`. Keep
  `Default`. `library_match` does not read the new fields.
- Move the private fold and contains logic of `library_match.rs` into a `pub(crate)` form that both functions use.
  Do not copy it.

### `musicindex-api`

- `NodeOptions` gets `filter_fields: FilterFields`, from `node_options`. It loses `Copy`.
- `ListFilter { saved: SavedFilter, fields: FilterFields }` in a new file `api/src/list_filter.rs`, exported from
  `lib.rs`.
- `FilterState`: `Off`, `Full`, `Partial { missing: Vec<String>, note: String }`, `NoRow`,
  `TooManyExclusions { note: String }`. `Off` is the state with no saved filter or an empty one.
- Each of `RecentFeedsList`, `ArtistNamesList`, `LiveTabList` and `SearchList` gets the event
  `Filter { filter: Option<ListFilter> }`. The list keeps the filter. An open list removes its rows and its
  cursor and sends its requests again from the first page (R-QUERY-26 item 8). It ignores a response to a
  request that it sent with the previous filter. Use the generation counter or request identity that the list
  already has for a new `Open`, if it has one. `NoRow` and `TooManyExclusions` send no request
  and give no rows and the state `Idle` of the list.
- Each view gets `filter: FilterState`. `SearchScopeView` gets it for its scope. The search plan of the text decides
  if a scope sends (R-QUERY-25 item 5). Then `apply_saved_filter` gets `request.for_entity(entity)` and the
  search fields of that entity.
- `RecentFeedsList` uses `ListRoute::FeedsRecent` with `query.medium`. `ArtistNamesList` uses `ArtistNames`. The
  Live tab uses `LiveItems` for its live item reads and `FeedsRecent` for its new releases. Its view state is the
  worst state of its reads, in this sequence: `NoRow`, `TooManyExclusions`, `Partial`, `Full`, `Off`.
- Add `pub fn list_filter_params(filter: &ListFilter, route: ListRoute, medium: Option<&str>) -> (FilterState,
  Vec<(&'static str, String)>)` for the routes that the crate does not build: `feeds/by-name` and
  `feeds/playlist-publishers`.

### `musicindex-ffi`

- `ffi/src/search.rs`: `saved_filter_check(text) -> SavedFilterCheck { errors: Vec<String>, warnings: Vec<String> }`
  with the message texts. `library_filter(text, items) -> LibraryFilterResult` gives the ids of the rows that the saved
  filter keeps, in input sequence, and the missing tokens. Its result record is `LibraryFilterResult { ids:
  Vec<String>, missing: Vec<String> }`. A refused text keeps each row. `SearchLibraryItem` gets the four new fields with
  `#[uniffi(default = None)]`, and `release_kind` uses a new `uniffi::Enum` for `ReleaseKind`.
- `ffi/src/api.rs`: the record `FilterFields { search: HashMap<String, Vec<String>>, lists: HashMap<String,
  HashMap<String, Vec<String>>> }` in `NodeOptions`. The record `ListFilter { text: String, fields: FilterFields }`.
  The binding parses the text, and a refused text gives no filter. The enum `FilterState`. The event `Filter` on
  each of the four lists, and `filter` on each view. The function `list_filter_params(filter, route, medium) ->
  ListFilterParams { state: FilterState, params: Vec<SearchParam> }` with the enum `ListRoute`.

## Operator Choices

- Operator choice (place): the rules live in musicindex ADR 0128, not in this repository (orchestrator answer of
  2026-12-09, option A).
- Operator choice (binding filter): a list gets the saved filter as text and fields, not as an object.
- The app checks the text with `saved_filter_check` before it saves it. Thus the binding ignores a refused text.
- Operator choice (missing tokens): the note names the field tokens, so the person knows which part of the filter
  did not apply.

## Files

- Read: the ADR draft, Stophammer ADR 0126 items 51 to 62, `search/src/plan.rs`, `search/src/request.rs`,
  `search/src/kind.rs`, `search/src/host.rs`, `search/src/library_match.rs`, `api/src/*.rs`, `ffi/src/api.rs`,
  `ffi/src/search.rs`.
- Change: the files of the design, `search/src/lib.rs`, `api/src/lib.rs`, the case files and runners below.
- New case files: `search/cases/saved-filter-cases.json` and `api/cases/list-filter-cases.json`, with a recorded
  capabilities answer in the form of Stophammer ADR 0126 item 61.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Query parse | reuse | search/src/query.rs | `SearchQuery::parse` and the field errors read the saved text. |
| Index filters | extend | search/src/plan.rs | `IndexFilters::from_query` gives the fields. A merge and a field removal are new methods. |
| Filter parameters | reuse | search/src/request.rs | `index_filter_pairs` gives the parameter names that the selection compares. |
| Kind parameters | reuse | search/src/kind.rs | `index_kind_pairs` gives the parameters of `kind:`. `ReleaseKind` is the kind of a Library row. |
| Host match | reuse | search/src/host.rs | `host_matches` and `host_keeps_row` give the host rules. |
| Library match | extend | search/src/library_match.rs | `LibraryItem` gets four fields, and the fold and contains logic is shared. |
| Saved filter | new | search/src/saved_filter.rs | Searched search/src, api/src and ffi/src. No type reads a saved text or the filter fields of a route. |
| Node options | extend | api/src/node_options.rs | Adds `filter_fields`. |
| List state | extend | api/src/recent_feeds.rs | Adds the `Filter` event and the view state. The same for artist_names.rs, live_tab.rs and search_list.rs. |
| Search binding | extend | ffi/src/search.rs | Adds `saved_filter_check` and `library_filter`. |
| API binding | extend | ffi/src/api.rs | Adds the filter records, the events and `list_filter_params`. |
| Swift runner | extend | ffi/tests/swift/search/main.swift | Runs the saved filter cases. The api runner runs the list filter cases. |
| Kotlin runner | extend | ffi/tests/kotlin/search/SearchCases.kt | The same cases as Swift. |

## Acceptance Criteria

Mechanical, proved by `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`,
`cargo fmt --all --check`, `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`:

1. `SavedFilter::parse` gives each error of R-QUERY-24 item 3, gives the empty filter for an empty text, and gives
   the warning of item 5 for `-host:wavlake` and none for `-host:wavlake.com` and `-host:[::1]`.
2. `apply_saved_filter` gives each merge of R-QUERY-25 item 2: two text values, two kind sets, two dates, two
   durations, two host values in each sequence, two equal roles and two exclusion lists with a common value.
3. `apply_saved_filter` gives `NoRow` for two ASCII hosts that do not match and two kind sets with no common kind.
   It gives `Send` with `missing` `["role:"]` for two different roles, and with `["host:"]` for `host:bücher.de`
   and `host:xn--bcher-kva.de`. It gives `TooManyExclusions` for 11 merged exclusions.
4. `FilterFields::list_fields` gives the fields of each route and row type of the recorded answer. `artist-names`
   gives only the names of its two row types. `feeds/recent` with `medium=publisher` gives the `publisher` names.
5. A saved `duration:` on `feeds/recent` gives `Send` with `missing` `["duration:"]`. A node with no `list_filters`
   gives each field of the saved filter in `missing`. `feeds/recent` with `medium=all` gives each field in
   `missing`.
6. `kind:album` goes with a route only when the route lists `kind`, `min_tracks` and `max_tracks`, or the parameters
   that `index_kind_pairs` gives for it.
7. Each list sends the saved filter parameters on its URL after the `Filter` event, and its view gives the state.
   After the event, an open list has no rows of the previous filter, and a response to the previous request
   changes nothing. An empty search text with a saved filter sends no search request.
8. `keeps_library_row` keeps and removes rows for each field of R-QUERY-27, and a row with no value follows item 4.
   An empty filter and a filter with only `-host:wavlake.com` keep each row of another host. `library_missing`
   gives `role:` for `role:curator`. `SavedFilter::parse("kind:ep")` gives `NoCatalogKind`.
9. The Swift and Kotlin bindings give the same results as the crate for the two case files.

Visual: none in this repository. The notes in the apps are checks of each app.

## Rules For The Implementer

- Do not commit. Leave the change in the working tree and report the changed files and the check results.
- Write each code comment in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
- Do not change files outside this repository. Read `../stophammer` and `../musicindex` only.
- When the code shows that a rule of the ADR draft cannot be done as written, stop and report. Do not choose a
  different rule.
- Do not change `AGENTS.md`. The main session changes it.

## Review Results

- Operator choice (Library release field): an empty `release_title` marks a release row, so `release:` reads
  its title, as in search task 004. An independent review asked for no fallback. The row form cannot tell a
  release from a track with no release title, so this task keeps the fallback.
- Defect correction: a positive host that an exclusion holds gives `NoRow`.
- Defect correction: the view state of a search or of the Live tab names each missing token of each request.
- Defect correction: `keeps_library_row` calls `host_keeps_row`, and the exclusion note uses
  `EXCLUSION_LIMIT_TITLE` of `search/src/note.rs`.

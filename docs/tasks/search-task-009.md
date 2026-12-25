# Search Task 009: The Kind Row, The Singles Groups And The Group Page

This task gives the phone Browse list **Releases** its kind row and its groups of singles. It also gives the group page.
The owner is musicindex ADR 0169, R-SINGLES-1, R-SINGLES-3 items 6 to 8, R-SINGLES-4 and R-SINGLES-6
(`/home/citizen/build/musicindex/docs/adr/0169-one-rule-groups-the-singles-of-an-artist.md`).
Start after search task 008. Its changes are in the working tree with no commit. Keep them.

## Choices of the main session, 2026-12-25

- The app selects the grouped list with a new field of the query. An old query gives the same URL, rows and view as
  before this task.
- The list asks the node for `include=named_feeds`, because one release can have two or more artist pages. The node
  ignores an unknown include name.
- The crate knows no time zone. The app gives the local day and the two date texts of each end of a date range.

## Work

1. `api/src/recent_feeds.rs`: `RecentFeedsQuery` gets `releases: Option<ReleaseFilter>`, default `None`.
   `ReleaseFilter` is `All` (default), `AlbumsAndEps` or `Singles`. `Some` is the Browse list Releases. It has an effect
   only in the group music with no artist key.
2. The request of a query with `releases`:
   - It has `include=named_feeds`.
   - `AlbumsAndEps` puts the kinds album and ep in the `IndexFilters` of the request, and `Singles` puts the kind single.
     `filtered_request` then merges the saved filter, and `index_filter_pairs` gives the parameters. Do not write the
     parameter names a second time. The request thus has `kind=unknown&min_tracks=2` or `kind=unknown&tracks=1`.
   - A saved `kind:` with no common kind gives `FilterState::NoRow`, as `filtered_request` does it now.
   - The kind row is available only when the node lists `kind`, `tracks` and `min_tracks` for the route
     `FeedsRecent` with the medium of the query (`FilterFields::list_fields`). When it is not available, or the list has
     no `ListFilter`, each choice acts as `All`.
   - The explicit parameter of the list stays.
3. `RecentFeedsView` gets:
   - `release_filters: Vec<ReleaseFilterOption>` with `filter`, `label` and `selected`, in the sequence All, Albums and
     EPs, Singles. It is empty when the kind row does not show.
   - `items: Vec<RecentFeedItem>`. An item is `Release { row: u32 }` or `Singles { group: SinglesGroup }`. A row is an
     index in `rows`. It is empty for a query without `releases`. `rows` stays complete, and `needs_more` stays as it is.
4. A new file `api/src/singles_group.rs` makes the items with `musicindex_search::window_groups`:
   - The length is `WindowLength::DEFAULT`, `newest_first` is true, and `list_end` is `PagedRequest::ended`.
   - `date` and `order_date` are `newest_item_at`. `kind` is the kind of the row. A row with no kind is plain.
   - The group key uses `musicindex_publisher::release_artist::release_artist` with one `ReleasePublisherRow` for each
     `named_feeds` entry, in the sequence of the node. The `role` of an entry with the agreement `both` is the role of
     the two sides. One artist page gives the key of that feed GUID. Two or more artist pages give no key.
   - With no artist page, the key is `sort_key` of the credit. A placeholder credit, an empty credit and an empty key
     give no key. A feed key and a name key are never equal: use an enum.
   - `SinglesGroup`: `id` ("singles:" and the feed GUID of the anchor), `artist`, `rows: Vec<u32>` with the newest first,
     `newest_date`, `oldest_date`, `open`, `count_text`, `cover_image_urls` (at most 4 different URLs, in the
     sequence of the rows) and `target: RowTarget`. The target is `ArtistPublisher` for a feed key and `ArtistName` for a
     name key. The artist is the title of the feed. If the feed has no title, or the key is a name, it is the credit of
     the anchor.
5. The extra pages: after a page response, when `any_open` is true, the list reads the next page. It reads at most
   `EXTRA_PAGE_CAP` such pages after each `Open`, `Filter` or `LoadMore`. A page that is empty because each row is hidden
   continues as it does now. Use `PagedRequest::continue_if`. A failure stops this and leaves the group open.
6. The group page: `RecentFeedsList::singles_page(&self, group_id: &str, all_count: Option<u32>, language) ->
   Option<SinglesPage>`. The result is a value that the app keeps, so a new row in the list does not change an open page.
   - It has `artist`, `newest_date`, `oldest_date`, `rows: Vec<RecentFeedRow>` with the newest first, `play_label`,
     `all_label` and `all_target`.
   - `play_label` is "Play 3 Singles". `all_label` is "All 12 Singles", or "All Singles" when `all_count` is `None`.
7. Two text functions in `api/src/singles_group.rs`:
   - `singles_span_text(oldest: &SpanDay, newest: &SpanDay, language) -> String`. `SpanDay` has `year: i32`, `month: u32`,
     `day: u32`, `month_day_text` (for example "Oct 15") and `date_text` (for example "Oct 15, 2026"). The app gives the
     local day (musicindex ADR 0085 R-DATE-1 item 1). One local day gives `month_day_text` of the newest day. Two days of
     one local year give "Oct 1 to Oct 15". Two years give the two `date_text` values with "to".
   - `singles_group_label(group: &SinglesGroup, dates: &str, language) -> String`, for a screen reader:
     "Artist: 13 singles, Oct 1 to Oct 15". An open group gives "13 or more singles".
8. Texts in `language/texts/en.ftl` and `fr.ftl`, with the number rules of `language/README.md`:
   "All" / "Tout", "13 Singles" / "13 singles", "13+ Singles" / "13+ singles", "Play 3 Singles" / "Lire 3 singles",
   "All 12 Singles" / "Les 12 singles", "All Singles" / "Tous les singles", the date range ("{from} to {to}" /
   "du {from} au {to}") and the two screen reader texts. For the segments, use the texts of search task 008 again.
   English has a singular form for the count 1 of `all_label`: "All 1 Single" is not good, so give "All Singles" for 0
   and for 1.
9. `ffi/src/api.rs`: the same types, fields, method and functions. Each new record field has a default. A binding only
   changes types.
10. Cases in `api/cases/recent-feeds-cases.json`, with its runners in Rust, Swift and Kotlin.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Recent feeds list | extend | api/src/recent_feeds.rs | It gets the kind row, the items and the extra pages. |
| Group rule | reuse | search/src/window_groups.rs | It gives the groups. |
| Kind parameters | reuse | search/src/kind.rs | `index_kind_pairs` gives the parameters. |
| Saved filter merge | reuse | api/src/list_filter.rs | `filtered_request` merges the kinds with the saved filter. |
| Artist pages | reuse | publisher/src/release_artist.rs | It gives the artist pages or the name key. |
| Singles group state | new | api/src/singles_group.rs | Searched api/src, publisher/src and search/src. No code has a group state. |

## Acceptance criteria (mechanical)

1. `All`, `AlbumsAndEps` and `Singles` give the URLs of item 2. A query without `releases` gives its old URL.
2. A node that does not list the three filters gives no `release_filters`, and `Singles` then sends no kind.
3. The saved filter `kind:album` with `Singles` gives `NoRow`. `kind:single` with `Singles` sends one kind.
4. Three singles of one artist in 14 days and one older single give one group of three and one row.
5. Two singles with a different `release_date` and an equal `newest_item_at` group by `newest_item_at`.
6. A single with two artist pages is in no group. Two singles with one artist feed and different credits are one group.
   A feed key and a name key do not join.
7. A hidden explicit single is in no group and in no count.
8. An open window reads 5 more pages, then stops with the count "2+ Singles". `LoadMore` permits 5 more pages. A closed
   window and the last page read no extra page. A failed extra page stops the read.
9. `singles_page` gives the rows, the two texts and the target. An unknown ID gives `None`. A later page of the list does
   not change a page that the app has.
10. The date range: one day, two days, two years, and one local day with two different UTC days.
11. The texts agree in English and in French.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
The main session runs the Swift and Kotlin checks, but change their test sources.
Use the skill `/home/citizen/.agents/skills/rust-dev/SKILL.md` for Rust.
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit.
Do not change `docs/tasks/episode-songs-task-002.md`. Put temporary files of more than 100 MB in `target/`.

## Changes after the review, 2026-12-25

These choices of the main session replace the text above where the two differ.

- While a window is open, a page with only hidden rows also counts as one of the 5 extra pages.
- When no page of the node has all singles of a name key, the target is `RowTarget::Search` with the credit.
- The function for the date range gets local days only. Thus no case can have two UTC days.
- A stated kind "single" with no track count stays in the section "Singles", because `ReleaseKind` gives that kind.

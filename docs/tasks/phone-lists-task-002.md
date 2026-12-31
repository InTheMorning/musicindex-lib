# Phone Lists Task 002: The Node Sorts The Browse Lists

Browse **Releases**, **Podcasts**, **Artists** and **Backstage** get their sorts from the node. The owner is ADR 0122
R-CLIENT-6, R-CLIENT-7 and "The Phone Lists" items 1 to 5 in `/home/citizen/build/musicindex/docs/adr/`. Also read ADR 0169
R-SINGLES-4 items 4, 5, 8 and 10, and ADR 0054 R-LIST-13 item 6. Task 001 gave `ListSort`, `ListSelections` and `ListMenu`.
The parameters are in `api/openapi/openapi.json`.

## Work

1. `api/src/recent_feeds.rs`: a query with `releases` uses `PhoneList::BrowseReleases`. A query of the group `Podcast` with
   no artist key uses `PhoneList::BrowsePodcasts`. Each other query, and a list from `RecentFeedsList::automatic`, keeps
   its present request and has no menu here.
2. The request of each sort, on the first page and on each subsequent page:
   - Newest: `feeds/recent`, as now.
   - Oldest: `feeds/recent` with `reverse=true`.
   - A to Z: `feeds/by-name`.
   - Z to A: `feeds/by-name` with `reverse=true`.
   The base path of the group, the medium, the limit, `include`, the saved filter, the explicit parameter and the
   filters of the kind row stay. Get the filter parameters for the route that the request uses
   (`ListRoute::FeedsByName`). `feeds/by-name` has the default medium `music`. If the present request of
   `feeds/recent` with no medium gives a different set of feeds, stop and report it.
3. A to Z and Z to A are absent in Browse **Releases** when the kind row shows and the route `feeds/by-name` does not
   accept the filter fields of the kind row. The kind row itself does not change.
4. A changed sort opens the first page again, and a late response of the old request has no effect. A changed layout
   sends no request. The model does not sort the rows of the node.
5. Window groups and their extra pages occur only with the sort Newest. With each other sort, `items` has one
   `Release` for each row.
6. `RecentFeedsView` gets `layout: ListLayout` and `menu: Option<ListMenu>`. A list with more pages has a menu with one
   row also. The menu stays while a changed sort loads its first page, so that the person can go back.
7. `api/src/artist_browse.rs`: delete `ArtistBrowseSort` and `ArtistBrowseEvent::Sort`. The list uses `ListSort` and the
   event `Lists { selections }`, with `PhoneList::BrowseArtists` or `PhoneList::BrowseBackstage`. The sequence of the
   entries is A to Z, Z to A, Newest and Oldest. Newest and Oldest need `artist_newest`. `ArtistBrowseView` gets `layout`
   and `menu`, and loses `sorts`.
8. Z to A sends `reverse=true` on the route of A to Z. It has the letter headings, the groups, the rail and the letter
   jump, with the letters from Z to `#`:
   - The side Later uses `reverse=true`, and the side Earlier uses the usual direction.
   - Read the parameter `from` for each direction in the OpenAPI document. No row can be absent or occur two times at the
     jump letter.
   - `api/src/letter_rail.rs`: the functions get the direction. The first position is Z and the last is `#`.
9. Oldest sends `sort=date` and `reverse=true`. It has no heading, no group and no rail, as Newest.
10. `ffi/`: bind the changes. Run the shared cases in the Rust, Swift and Kotlin runners.
11. `api/README.md`: describe the sorts of Browse and the replaced event. Do not change `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Recent feeds list | extend | api/src/recent_feeds.rs | It gets the route and the direction of the sort. |
| Artist browse list | extend | api/src/artist_browse.rs | It uses `ListSort` and the reversed direction. |
| Letter rail | extend | api/src/letter_rail.rs | It gets the direction from Z to A. |
| Menu and saved selection | extend | api/src/library/lists.rs | Task 001 gives the selection and the menu around `ListSort`. |
| Filter fields of a route | reuse | api/src/list_filter.rs | It gives the parameters for each route. |

## Acceptance criteria (mechanical)

Put the cases in `api/cases/`, so that the three runners use them.

1. The request of each sort of Browse **Releases**, **Podcasts**, **Artists** and **Backstage**, for the first page and the
   second page.
2. Each sort with the kind row "Singles" and "Albums and EPs", and with a saved filter.
3. A node with no `artist_newest` gives A to Z and Z to A only. A saved Newest then shows A to Z and stays saved.
4. A group of singles occurs only with Newest. An open window causes no extra page with a different sort.
5. A late response after a change of the sort adds no row.
6. A layout change sends no request, and Browse **Releases** and **Podcasts** keep different layouts.
7. The letter jump in Z to A goes to the correct row, also for a letter with no row, for `#` and at the two ends.
   LoadEarlier then adds the rows before it, with no gap and no repeated row.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` in
`language/`, `api/` and `ffi/`. The main session runs the Swift and Kotlin runners. Obey the skill
`/home/citizen/.agents/skills/rust-dev/SKILL.md`. Write comments and documents in Simplified Technical English
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Put temporary files of more than 100 MB in `target/`.
If two rules disagree, stop and report.

# Phone Lists Task 003: The Corrections After The Review

A review of tasks 001 and 002 found these defects. The changes of the two tasks are in the working tree and have no
commit. The owners are ADR 0122 R-CLIENT-6 and R-CLIENT-7, ADR 0053 R-LIST-8 item 4 and ADR 0054 R-LIST-13 items 3 and
7, in `/home/citizen/build/musicindex/docs/adr/`.

## Work

1. **Reverse order** (`api/src/feed_page.rs`, `api/src/page_header.rs`): a release page and a public playlist page show
   the entry only when the app has the full track list. Use `OpenPage::complete_feed`. A row whose track read is open
   does not prevent the entry, because its position is known. A feed at the page limit with more pages is not
   complete. The other entries and their counts do not change. If a page of a different model gives a count of loaded
   rows to `page_actions`, correct it also.
2. The node capability `sort`:
   - `NodeOptions` gets the field `sort`, from the capability `sort`.
   - Without it, each Browse list keeps its default sort and its menu has no other sort. The layout group stays, as
     for a list with one sort. The saved sort stays saved.
   - `ArtistBrowseList::new` and `ArtistBrowseList::backstage` get `&NodeOptions` in place of the separate flags.
   - `RecentFeedsList` gets the event `NodeOptions { options }`. Before this event, the list has only its default sort.
     The event opens the first page again only when it changes the sort of the open list. A list with no menu does not
     change.
   - Bind the changes in `ffi/`. Add the field to the node options cases in the three runners.
3. The episodes of a show (`api/src/feed_page.rs`): there is no sort while a track request is open or waits, also for a
   row that the explicit setting hides.
4. The menu during a read (`api/src/recent_feeds.rs`, `api/src/artist_browse.rs`): the menu that stays after a changed
   sort stays until a visible row arrives or the list ends. A page with only hidden rows that continues does not remove
   it. A failed read does not remove it, so that the person can go back.
5. A saved filter that blocks the request (`NoRow`) gives no menu, because the list is empty and no read is open.

## Tests

6. `api/cases/recent-feeds-cases.json`, the artist name page that opens again: use Z to A, expect the reversed sequence,
   and complete the second page after the page opens again. The case must fail when `Closed` loses the sort.
7. The A to Z and Z to A cases of Browse Releases: use two singles with the same `release_artist`, `episode_count` 1 and
   `newest_item_at` 100 and 99, with a cursor. Check that `items` has two separate releases and that no automatic request
   goes out.
8. The playlist runners check a save count for `display_order` with an effect list that they make. The function gives no
   effect, so delete that check in the three runners. Keep the checks of the sequence and of `can_move_rows`.
9. The Library runners call the arrangement of the saved episodes. Three episodes with the dates 200, 100 and none give
   `[1, 0, 2]` for Oldest.

The review also found that an unknown entry with a number such as `1e400` clears the saved selections. Do not correct
it. Only this crate writes that text, and it writes no number.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Completion of the track list | reuse | api/src/feed_page.rs | `complete_feed` gives the state. |
| Node options | extend | api/src/node_options.rs | It gets the capability `sort`. |
| Recent feeds list | extend | api/src/recent_feeds.rs | It gets the options and the menu correction. |
| Artist browse list | extend | api/src/artist_browse.rs | It gets the options and the menu correction. |
| Shared cases | extend | api/cases/recent-feeds-cases.json | The three runners use them. |

## Acceptance criteria (mechanical)

1. A release with two loaded tracks and `has_more` true has no **Reverse order**. The complete release has it.
2. A node without `sort` gives only the default request of Browse **Releases**, **Podcasts**, **Artists** and
   **Backstage**, also with a saved Z to A. The event with the capability then opens Z to A.
3. A show with an open track request for a hidden row has no sort.
4. A page with only hidden rows keeps the menu in the two Browse models while the subsequent page loads. An empty list
   that ended has no menu.
5. A filter change to `NoRow` after a changed sort gives no menu.
6. Items 6 to 9 are in the shared cases or in the runners.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` in
`language/`, `api/` and `ffi/`. Also run `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`. Correct
`api/README.md` where it names a changed function or event. Do not change `AGENTS.md`. Obey the skill
`/home/citizen/.agents/skills/rust-dev/SKILL.md`. Write comments and documents in Simplified Technical English
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Put temporary files of more than 100 MB in `target/`.
If two rules disagree, stop and report.

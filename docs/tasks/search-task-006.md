# Search Task 006: The Saved Filter On The Public Playlists

This task gives the public playlists their own read with the saved filter, and a toggle that controls it.

The owner is musicindex ADR 0128 at commit `15e055a`, R-QUERY-25 items 1, 7 and 8 and R-QUERY-26 items 8 and 9
(`/home/citizen/build/musicindex/docs/adr/0128-one-saved-filter-applies-to-each-catalog-request.md`). Read these items first.
Start after the commit of search task 005.

- **Saved rows**: a followed curator and a followed playlist. They always show with their cover, role and count.
- **Public playlists**: the rows of `public_playlist_rows` in `api/src/library/public.rs`, which the person does not
  follow.

## Work

1. A new event `LibraryEvent::PublicPlaylistsFilter { on: bool }` in `api` and `ffi` sets the toggle. The app stores
   the value (R-QUERY-25 item 8). The model starts with the toggle on.
2. `api/src/library/remote.rs`:
   - The curator read and the read of all `musicL` feeds get no saved filter. They give the facts of the saved rows.
   - With the toggle on and a saved filter that is not empty, a second read of `feeds/recent` with the same query gets
     the saved filter. It gives the public playlists. It starts after the first read ends without an error. It uses
     `RecentFeedsList`, as the first read does, and a route number that no other source uses. `new_items::ADD_SOURCE`
     is one of the numbers in use.
   - With the toggle off, or with no saved filter, the first read also gives the public playlists. No second request
     goes.
   - A change of the filter, of its node fields or of the toggle opens only the public playlists again, from the first
     page. It ignores a response to the previous read. It does not remove the facts of the saved rows, and it does not
     stop the first read. The event with the same value does nothing.
   - The event sends no request when no public data exists and no read of it is active.
   - An error of the second read removes only the public playlists. The facts of the saved rows stay.
   - `NodeOptions` with no `playlist_links`, `Closed`, `AppPaused`, `AppResumed` and `Clock` apply to the two reads.
3. `api/src/library/public.rs`: `rows` reads the facts of the saved rows from the first read and the public playlists
   from their own rows. A playlist of a followed curator stays hidden from the public playlists.
4. The view: `curator_filter` goes in `api` and `ffi`. `public_filter` stays, and it is the state of the public
   playlists only. It is `Off` with the toggle off. `has_public_data` is true when the facts and the public playlists
   for the current filter are complete.
5. `api/src/library/playlists.rs` and `ffi/src/playlists.rs`: the section "Curators" shows only when it has rows. The
   section "Public list" keeps its rule with `public_filter`.
6. The event `Filter` stays for the followed feeds of the Live tab, with no change in `followed.rs`.
7. Correct the cases and the runners in Rust, Swift and Kotlin. The runners get the new event.

If a rule of the record does not permit an item, stop and report it.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Paged feed read | reuse | api/src/recent_feeds.rs | The second read is the same list with a filter. |
| Public data read | extend | api/src/library/remote.rs | It gets the second read and the toggle. |

## Acceptance criteria (mechanical)

Each criterion is a case in `api/cases/library-public-cases.json`, so Swift and Kotlin also run it.

1. With a filter that removes a followed playlist, the view gives the same saved rows, with the same cover, role and
   count, as with no filter (R-QUERY-25 item 7).
2. With the toggle on, the request of the public playlists has the filter parameters. The curator request and the first
   read do not have them. A field that does not go gives the note in `public_filter`.
3. With the toggle off, no request has the filter parameters, and `public_filter` is `Off`.
4. With no toggle event, the toggle is on.
5. A change of the toggle opens the public playlists from the first page and keeps the saved rows. A response to the
   previous read has no effect.
6. A blocking filter (`NoRow`) sends no second request, gives no public playlist, and keeps the saved rows.
7. The followed feed cases in `api/cases/library-read-add-cases.json` pass with no change of their requests.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
The main session runs the Swift and Kotlin checks, but change their test sources.
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit.
Put temporary files of more than 100 MB in `target/`.

# Push Feeds At A Follow, And The Release Entry Of A Private Feed

## Goal

- Part 1: while the switch for the followed artists is on, a new follow of an artist gives its push feeds immediately
  (musicindex ADR 0172). At this time the next full read gives them, and on the iPhone that can occur much later.
- Part 2: the Info menu gives no `OpenRelease` for a song of a private feed. The page model opens no page for such a GUID
  (`api/src/feed_page.rs`, `open_page`).

## Files to read

- `~/.agents/skills/asd-ste100/SKILL.md`, for each comment that you write
- `api/src/library/followed.rs`, `api/src/library/mod.rs`, `api/src/library/stored.rs`, `api/src/request.rs`
- `api/cases/library-public-cases.json`, `api/tests/library_cases.rs`
- `api/src/info_menu.rs`, `api/cases/info-menu-cases.json`

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Push-only read | extend | api/src/library/followed.rs | It reads an artist with a publisher feed also. |
| Follow event | extend | api/src/library/mod.rs | It starts the read. |
| Requests and the pause | reuse | api/src/request.rs | `drive_follows` uses the clock and sends the request. |
| Info menu | extend | api/src/info_menu.rs | The release entry gets one condition. |

## Part 1: rules

1. `LibraryEvent::Follow` starts a push-only read when all these conditions are true:
   - the follow is new
   - `push_artists` is on
   - `gives_push_feeds` is true for the follow
   - no read is active, or a push-only read is active
2. While a full read is active, the event adds no push-only read, because that full read reaches the new follow.
3. The read asks only for the push feeds of that follow. It sends no track request and no request for a different follow.
4. An artist by name uses the present request of `Read::PushArtist`. An artist with a publisher feed uses the present
   request of `Read::Publisher`. It records the same push feeds as a full read: its own key and each link that
   `read_links` gives to `add_push_feed`. Use one function for the links of the two reads.
5. The read changes no live feed, no known GUID, no new item and no `read_at`. The next full read stays due as now.
6. When the feeds are known, the present effect `SaveFollows` stores them, and `artist_push_feeds_known` becomes true.
7. A full read that starts later replaces an open push-only read, as it does now. An `Unfollow` stops the read of that follow. The
   switch to off stops each push-only read.
8. A failed read behaves as a failed push-only read behaves now.
9. An active pause (429) and a paused app also hold this read. `LibraryEvent::Follow` gets no new field.
10. When the field `filtered` gets a wider meaning, give it a name that states the meaning.

## Part 2: rules

1. `info_menu_state` gives no `OpenRelease` entry when the feed GUID of the song is a private key. With no other entry in
   that group, the group is absent. `track_song_select` does not change.

## Cases

In `library-public-cases.json`, with the present step format:

- the switch is on, a new artist by name: one request, `SaveFollows` with the push feeds, and `artist_push_feeds_known` true
- two pages for that artist
- the switch is on, a new artist with a publisher feed: one request, no track request, the feed of the publisher and of its links
- the switch is off: no request
- a new release, curator or playlist: no request
- a private key: no request
- a follow during a full read: the full read reaches it, with no second request for its push feeds
- a full read with `refresh` directly after the follow: the full read replaces the open read, and a late answer changes nothing
- an `Unfollow` before the answer: the answer changes nothing
- two new artists in sequence: each gets one request

In `info-menu-cases.json`: a song with a `private:` GUID gives no release entry.

The Swift and Kotlin runners read the same files. Change them only when a case needs it.

Do the full task. Do not stop for a gap. At the end of the report, give a list of the gaps with the selected behavior.
A different run can change other files in the same checkout. When a build error comes from a file that you did not
change, wait one minute and try again.

## Checks

All criteria are mechanical. Run `cargo fmt -p musicindex-api -p musicindex-ffi`,
`cargo clippy -p musicindex-api -p musicindex-ffi --all-targets -- -D warnings` and
`cargo test -p musicindex-api -p musicindex-ffi`, with `CARGO_BUILD_JOBS=4`. Do not run the Swift and Kotlin scripts. The
main session runs them.

- Do not commit. Do not change `docs/tasks/`, `.claude/`, `AGENTS.md` or a different repository.
- Put temporary files of more than 100 MB in `target/`.

# API Task 072: The Known GUIDs Of Each Follow And The Read Of New Items

Owner: musicindex ADR 0155 R-NEW-2 item 4, R-NEW-3, R-NEW-8 item 4 and R-NEW-9, at musicindex commit `3d5cdb6`. The
orchestrator session sent the task and its answers on 2026-12-20.

Source: [api task 013](api-task-013.md) and [api task 014](api-task-014.md) give the followed read. This task gives
the first part of ADR 0155. [api task 073](api-task-073.md) gives the rows, the play time, **Mark as Heard**, the
Library add and the binding.

Status: done.

## Decisions

1. Orchestrator choice, 2026-12-20: each value of ADR 0155 is in `follows.json`. Each stored follow gets the
   optional key `knownGuids`, and the file gets the optional top-level key `newItems` next to `follows`. A follow
   with no `knownGuids` key is a new follow, and its next read marks nothing as new (R-NEW-3 item 3). This is the
   migration.

   An older app version cannot read a follow of the kind `release`, and it then reads an empty list. The
   orchestrator accepted this loss, because only a person who installs an older build gets it.
2. `FollowKind` gets the variant `Release` (JSON `"release"`). Its key is the feed GUID of the release.
3. The Rust type `Follow` does not change. The stored form keeps the known GUIDs in a separate field of
   `FollowList`, so the event `LibraryEvent::Follow` and the binding record `Follow` do not change. The file keeps
   the key `knownGuids` inside each follow object. Write a custom serde form, or a private stored struct with
   `#[serde(flatten)]`.
4. The value of `knownGuids` is this object. Each key is optional on read:
   ```json
   {
     "feeds": ["feed-guid", "..."],
     "tracks": ["track-guid", "..."],
     "updatedAt": {"feed-guid": 1765000000},
     "fullReadAt": 1765000000
   }
   ```
   - `feeds`: the feed GUIDs that the follow found: the releases of an artist, the playlists of a curator.
   - `tracks`: the track GUIDs that the follow found.
   - `updatedAt`: the `updated_at` of each feed at its last track read.
   - `fullReadAt`: the Unix seconds of the last read of all feeds of the follow.
   A GUID stays in `feeds` and `tracks` when it leaves a feed (R-NEW-3 item 4).
5. The GUIDs of each follow kind (R-NEW-3 item 5) and its reads. Each read uses `/v1` (the group music).
   - `ArtistName`: `GET /v1/feeds/by-name?artist_key=` with all pages (as today). Each row gives a release feed GUID
     and its `updated_at`. Then the read of the tracks of a release (`GET /v1/feeds/{guid}?include=tracks`, all
     pages) runs only when one of these is true:
     - the feed GUID is not in `updatedAt`;
     - its `updated_at` is different from the stored value;
     - the follow has no `fullReadAt`, or `fullReadAt` is 24 h or more before the start of this read. This is the
       safety read of the orchestrator choice.
   - `ArtistPublisher`: `GET /v1/feeds/{key}?include=publisher` (as today) gives the release feed GUIDs of the links
     `publisher_to_music`. A link has no `updated_at`, so the track read of each release runs at each read.
     This is an open point for the operator (§Open Points).
   - `Release`: `GET /v1/feeds/{key}?include=tracks`, all pages.
   - `Playlist`: `GET /v1/feeds/{key}?include=remote_items`, all pages. The GUIDs are the `remote_track_guid` of each
     remote item that is not `podcast_publisher`, with its `remote_feed_guid`.
   - `Curator`: `GET /v1/feeds/{key}?include=publisher` (as today) gives the playlist feed GUIDs of the links
     `publisher_to_playlist`. For each playlist feed GUID that is new, read its remote items as for `Playlist`. Keep
     those track GUIDs with the curator item (decision 7). They are not new tracks.
   A feed whose medium group is podcast gives no new item (R-NEW-4 item 9). Use the group rule that
   `api/src/recent_feeds.rs` uses on `raw_medium`. Do not write a second copy: move it to one function and use it in
   the two places.
6. The compare (R-NEW-3 items 1 to 4). After a follow read completes with no failure:
   - With no `knownGuids` (a new follow or a follow from an older file): store each GUID and `updatedAt`, set
     `fullReadAt`, and mark nothing.
   - Else, a feed GUID that is not in `feeds` is a new release (artist) or a new playlist (curator). Each track GUID
     that is not in `tracks` is a new track. Then add each GUID of the answer to `feeds` and `tracks`.
   - A failed read changes nothing for that follow.
   - The crate does not use a date to find a new item (R-NEW-3 item 2).
7. The value of `newItems`:
   ```json
   {
     "tracks": [{"trackGuid": "", "feedGuid": "", "foundAt": 0, "playedMs": 0, "durationSecs": 180,
                 "title": "", "sources": [{"kind": "artistName", "key": ""}], "releaseIsNew": true,
                 "added": false}],
     "releases": [{"feedGuid": "", "title": "", "artist": "", "releaseKind": "album", "trackCount": 8,
                   "imageUrl": null}],
     "curators": [{"playlistGuid": "", "title": "", "curatorKey": "", "curatorName": "", "foundAt": 0,
                   "trackGuids": []}]
   }
   ```
   - One entry for each new track GUID (R-NEW-3 item 6). A second follow that finds the same track adds its source
     to `sources`. It does not add a second entry.
   - `releaseIsNew` is `true` when the feed GUID of the track was a new release of an artist follow.
   - `releases` keeps the row text facts of each feed that has a new track from an artist or release follow:
     the feed title, `release_artist` or else the follow name, `release_kind`, the track count of the feed and
     `image_url`.
   - A track of a playlist follow keeps the playlist in `sources`. Its `feedGuid` is the `remote_feed_guid`.
   - `foundAt` is `unix_secs` of the read start. `added` is set by [api task 073](api-task-073.md).
8. The read plan (R-NEW-8 item 4). `FOLLOWED_READ_INTERVAL_SECS` becomes 900. The app sends `ReadFollowedFeeds`
   at app start and when the Library opens. A read with `refresh: false` less than 15 minutes after the last full
   read gives no `Send` effect. The interval is the same for the whole followed read.
9. After each read that changes `knownGuids` or `newItems`, the model gives `SaveFollows`.
10. `LibraryEvent::Unfollow` removes the source from each new track, removes each track with no source left, and
    removes each curator item of that curator (R-NEW-5 item 5). The Library does not change.
11. The followed feed GUIDs of the Live tab (`LibraryView.followed_feeds`) stay. A `Release` follow gives its key,
    as a `Playlist` follow does.
12. R-NEW-9: remove `LiveTabView.new_releases`, the field `artist_keys` of `LiveTabEvent::Open` and
    `LiveTabEvent::Follows`, and the artist reads of the Live tab. Change `ffi/src/station.rs` or the file that
    exports the Live tab, and `api/cases/live-tab-cases.json`. The Swift and Kotlin runners of the Live tab change
    with it. The break of the binding of each app is intended.

## Files

- Change: `api/src/library/stored.rs`, `api/src/library/followed.rs`, `api/src/library/mod.rs`,
  `api/src/recent_feeds.rs`, `api/src/live_tab.rs`, `api/cases/live-tab-cases.json`, the Rust, Swift and Kotlin
  runners of the Live tab cases, the binding file of the Live tab in `ffi/src/`, and the tests that use
  `FOLLOWED_READ_INTERVAL_SECS`.
- Add: `api/src/library/new_items.rs` (the known GUIDs, the compare and `newItems`), `api/cases/new-items-cases.json`
  and `api/tests/new_items_cases.rs`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Follow kinds | extend | api/src/library/stored.rs | The kind `Release`. |
| Stored follow list | extend | api/src/library/stored.rs | The keys `knownGuids` and `newItems`. |
| Followed read | extend | api/src/library/followed.rs | The track reads of each follow kind, the 24 h safety read and the 15 min interval. |
| Request paging and 429 pause | reuse | api/src/request.rs | Each new read uses `PagedRequest` and `Requests`. |
| Medium group of a feed row | extend | api/src/recent_feeds.rs | One function for the group rule of `raw_medium`. |
| Live tab | extend | api/src/live_tab.rs | The artist reads and `new_releases` go away. |
| Compare of known GUIDs | new | api/src/library/new_items.rs | Searched api/src/library, api/src/station.rs and api/src/live_tab.rs. No code compares a stored GUID set with a read. |

## Case File

`api/cases/new-items-cases.json`. Each case gives `follows` (with or without `knownGuids`), a list of `steps` and the
expected result. A step is a `LibraryEvent` or a response for a URL. Write the format at the top of the file in the
key `"format"`. The runner `api/tests/new_items_cases.rs` sends each request answer by its URL. Cases:

- "first read marks nothing": an artist follow with no `knownGuids`, one release with 3 tracks. `newItems` is empty,
  and `knownGuids` has the feed and the 3 tracks.
- "new release of an artist": a second read gives a new feed with 2 tracks. 2 new tracks with `releaseIsNew` true.
- "new track in a known release": a second read gives one new track GUID in a known feed with a new `updated_at`.
- "same updated_at reads no tracks": a second read 20 min later with the same `updated_at`. No track read is sent.
- "safety read after 24 h": the same `updated_at`, 25 h later. The track read is sent.
- "track with no pubDate is new": the new track has no `pub_date`.
- "a GUID that comes back is not new": read 2 has no track B, read 3 has it again. No new track.
- "one track from two follows": an artist follow and a playlist follow find the same track GUID. One entry with two
  sources.
- "playlist with three new items": a playlist follow, three new remote items.
- "new playlist of a curator": one new `publisher_to_playlist` link. One curator item with the track GUIDs of the
  playlist.
- "release follow": a release follow, one new track.
- "podcast feed gives nothing": a new feed of an artist with `raw_medium` "podcast".
- "second read within 15 minutes": no `Send`.
- "migration keeps the follows": a `follows.json` from before this task loads and writes with the same follows.
- "unfollow removes its items": decision 10.

## Checks

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `api/Cargo.toml` has no HTTP client.
- Do not commit. Write prose in ASD-STE100 (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).

## Open Points

1. An `ArtistPublisher` follow reads each linked release at each read, because a publisher link has no
   `updated_at`. This is 1 + N requests for each such follow in each 15 minutes.

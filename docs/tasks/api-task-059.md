# API Task 059: The Crate Gives The Groups Of The Player Info Menu

Owner: Rainbrook ADR 0048 items 49 to 51 for the menu
(`~/build/xcode/rainbrook/docs/adr/0048-the-tabs-settings-pages-player-and-boost-sheet.md`). musicindex ADR 0117
R-CORE-1 owns the rule that the app only draws the menu.

Source: a message from the orchestrator session on 2026-12-20. The rules come from the Rainbrook checkout at
79f17a6: `Rainbrook/Core/InfoMenu.swift`, `Rainbrook/Core/TrackActions.swift` lines 48-77 (`TrackActions.Song`)
and `Rainbrook/PlayerView.swift` lines 247-260 and 480-525.

Status: done.

## Decisions

1. Two calls. `track_song_select(queue, title, payload)` gives the song that plays. `info_menu_state(input)` gives
   the groups. The song selection has its own call because the Library state icon and the track actions use
   the same song (ADR 0048 item 51), not only the menu.
2. Orchestrator choice, 2026-12-20, by the rule Delete Dead Things: the menu has no
   **Open Live Page** row and no **Website** row in the group Station. At 79f17a6, no caller sets `livePageURL` or
   a station `websiteURL`. The change that adds a live page or a station website adds its row.
3. The site URL and the njump URL have builders in `api/src/url.rs` (`site_feed_url`, `njump_url`). Each encodes
   the GUID or the npub with `encode_into`, as the site encodes the feed GUID with `encodeURIComponent`.
4. The host text of the website row and of a support link comes from the support link rule of the relay crate
   (`track_display::support_link`, Rainbrook ADR 0031 rules 2 and 15). It keeps the letter case of the written
   host.

## Rules

1. The groups show in the sequence Song, Now playing, Support links and Station. A group with no entries does not
   show. `active` is `true` when one or more groups show.
2. Song: the title is "Song: TITLE" and the one entry is "Open Release". Its action opens the feed page with the
   feed GUID, the title and the group of the song.

   The song comes from the queue item, with its title and its
   group. Without a queue item, it comes from the value payload when that is not a dead block, with the given
   title and the group music. An empty or missing feed GUID or item GUID gives no song.
   When the queue item gives no song, the payload does not apply.
3. Now playing: the title is "Now playing: TRACK TITLE", with the track title and not the feed title. The entries
   are in this sequence:
   - "Listing on musicindex.org" opens `https://musicindex.org/#feed=GUID`. An empty feed GUID or a local key
     (`is_private_key`) gives no row.
   - "Website: HOST" opens `PlayFeed.website_url`. A URL that is not `http` or `https` with a host gives no row.
   - "Nostr" opens `https://njump.me/NPUB` when the npub is not empty.
   - "RSS feed" opens and "Copy RSS URL" copies `PlayFeed.feed_url`, when it is an absolute URL.
4. Support links: one entry for each link, in the sequence of the input. The label is the link label when it is
   not empty, else the host. A link that is not `http` or `https` with a host is dropped. The crate uses `url`
   and `label` of `RelaySupportLink` and does not use `shown_text`.
5. Station: only for a typed station whose first stream source is an absolute URL. The title is
   "Station: NAME". The entries are "Copy Stream URL", which copies the stream URL text, and "Edit Station".

Differences from the Swift code at 79f17a6. A case shows each of the first four differences:

- The Swift website row takes a URL of each scheme with a host. The crate takes only `http` and `https`, as for a
  support link.
- Swift `URL(string:)` accepts a relative text, for example a text with a space. The crate gives an RSS row and a
  station group only for an absolute URL.
- The local key rule of the listing row was in `TrackInfoModel.nowPlayingInfo`. It is now in the crate.
- The listing URL and the njump URL encode each byte that is not an unreserved character of RFC 3986. Swift kept
  some reserved characters, for example `#` and `/`.
- A copy gives the URL text of the input. Swift copied `absoluteString`, which encodes a space as `%20`.
- `Url::parse` ignores spaces at the start and at the end of the text. Swift gives no URL for such a text.
- A support link must be `http` or `https`. The relay decode of `funding` already drops each other link, so the
  input from the app does not change.

## Files

- Read: the three Rainbrook files above, `api/src/url.rs`, `api/src/play_feed.rs`, `api/src/player/queue.rs`,
  `relay-client/src/track_display.rs`, `relay-client/src/live_value.rs`, `ffi/src/relay.rs` and
  `ffi/src/station.rs`.
- Change: `api/src/info_menu.rs` (new), `api/src/url.rs`, `api/src/lib.rs`, `ffi/src/api.rs`,
  `api/tests/info_menu_cases.rs` (new), `api/cases/info-menu-cases.json` (new),
  `ffi/tests/swift/api/main.swift`, `ffi/tests/kotlin/api/ApiCases.kt` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Support link and host text | reuse | relay-client/src/track_display.rs | `support_link` gives the label or the host text of a link. |
| Feed fields of the play | reuse | api/src/play_feed.rs | `PlayFeed` from api task 058. |
| Local key test | reuse | api/src/url.rs | `is_private_key`. |
| Site and njump URLs | extend | api/src/url.rs | `site_feed_url` and `njump_url` join the URL builders. |
| Queue item and value payload | reuse | api/src/player/queue.rs | `QueueItem`, and `LiveValuePayload` of `relay-client/src/live_value.rs`. |
| Info menu groups and song selection | new | api/src/info_menu.rs | Searched api/src, relay-client/src and ffi/src for a menu, a song identity and a station info model. None exists. |
| Info menu cases | new | api/cases/info-menu-cases.json | Searched api/cases. No case file covers the player menu. |

## Case File

`api/cases/info-menu-cases.json` has 13 cases with two ops. The op `song` runs `track_song_select`. The op `menu`
runs `info_menu_state`. Each rule has one or more cases. The runners of the api cases read the file from the
folder of the search cases, as for `play-feed-cases.json`.

## Acceptance Criteria

Mechanical:

1. The Rust test `info_menu_cases` passes each case.
2. The Swift and Kotlin api runners pass each case of `info-menu-cases.json`.
3. `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass for `musicindex-api`
   and `musicindex-ffi`. `api/Cargo.toml` gets no HTTP client dependency.

Visual: none in this repository. The apps check the menu on a device.

## Changes For The Apps At The Pin

- `trackSongSelect(queue, title, payload)` replaces `TrackActions.Song.select`. The result `TrackSong` has
  `feedGuid`, `itemGuid`, `title` and `group`.
- `infoMenuState(input)` replaces `InfoMenu.groups` and `InfoMenu.isActive`. The input is
  `InfoMenuInput(song, trackTitle, feedGuid, feed, supportLinks, station)`. The station is
  `InfoMenuStation(name, kind, streamUrl)` with the first stream source of the row.
- The app does the action of an entry: `OpenUrl`, `CopyText`, `OpenRelease` (the feed page in its group) and
  `EditStation`. The app shows the copy result.
- The app gives the feed GUID of the play also for a local key. The crate gives no listing row for it.
- Rainbrook ADR 0048 item 49 still names **Open Live Page** and the station **Website** row. The Rainbrook change
  that uses `info_menu_state` also removes them from item 49 (decision 2).

# Player Line Task 003: The Title And Each Text Line Open A Page

Owner: musicindex ADR 0173. The orchestrator session gave the decisions of this task on 2026-12-29.

## Goal

The player model gives a page for the top bar title, the title line, the artist line and the release line.
The queue keeps the page of its context.

## Rules For The Delegate

- Read `AGENTS.md` and `/home/citizen/.agents/skills/asd-ste100/SKILL.md`. Write all comments in Simplified Technical English.
- Do not commit. Do not change a file that this task does not name. Do not write a JSON case file again with a different format.
- Put a temporary file of more than 100 MB in `target/`. Delete your temporary files.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Row target | extend | `api/src/search_list.rs` | It has a value for each page of the index. |
| Player lines | extend | `api/src/player/lines.rs` | It gives the routes of the lines. |
| Queue | extend | `api/src/player/queue.rs` | It keeps the context title. |
| Source name | extend | `api/src/player/screen.rs` | It gives the top bar title. |
| Song source | reuse | `api/src/info_menu.rs` | It gives the item GUID of the queue item or the payload. |
| Line cases | extend | `api/cases/player-line-cases.json` | The three runners read it. |
| Screen cases | extend | `api/cases/player/screen-cases.json` | The three runners read it. |
| Queue cases | extend | `api/cases/player/queue-cases.json` | The three runners read it. |

## Change 1: the page of a context

1. Add serde to `RowTarget`: `Serialize`, `Deserialize`, `tag = "type"`, `rename_all = "snake_case"`.
2. Add this type to `api/src/player/queue.rs`, with the same serde form, and export it from `player`:

   ```rust
   pub enum QueuePage {
       /// A page that a `RowTarget` opens.
       Target { target: RowTarget },
       /// A page that only the app knows, for example a personal playlist, a private release or a Library list.
       /// The app writes and reads `value`. The crate only keeps it.
       App { value: String },
   }
   ```

3. Add `page: Option<QueuePage>` to `QueueEvent::StartContext`, after `clear_up_next` (serde default, no key for `None`).
4. Add `context_page: Option<QueuePage>` to `PlaybackQueue` (stored key `contextPage`) and `QueueView` (`context_page`), with no key for `None`.
   Each `StartContext` replaces it, also with `None`. No other event changes it.
5. An old file has no key and gives `None`. A stored page that this version cannot read also gives `None`, and the remaining queue stays
   correct. Examples are an unknown `type`, a missing field and a value that is not an object.
6. The binding gets `QueuePage` with `SearchListRowTarget`. `page` in the event and `context_page` in the view have the default `None`.

## Change 2: the page of the top bar title

1. Add `page: Option<QueuePage>` and `page_accent: bool` to `SourceName` (no key for `None` and `false`). The accent is true only for a live item or a
   station with a page (R-PLAYERLINK-2).
2. `source_name` gets two more parameters at the end: `queue_context_page: Option<&QueuePage>` and `station: Option<&StationKind>`.
   In the binding, the two have owned types and the default `None`, so that a call without them compiles in Swift and Kotlin.
3. The page always belongs to the title that the function selects:
   - Live item: `Show` for the group podcast and `Release` for the group music, with the feed GUID and the shown title.
   - Context title: `queue_context_page`.
   - Station name: `StationKind::Feed` gives `Show` or `Release` as above. `Typed` and `None` give no page.
   - App name: no page, also when the caller gives a page.
4. An empty feed GUID and a feed GUID for which `is_private_key` is true give no page. This is also true for a `Target` in the context page.
   A `QueuePage::App` always stays.

## Change 3: the player lines

1. Add `player_song_track(queue, payload) -> Option<String>` with the parameters of `player_song_feed`. It gives the track GUID of the same
   song that `player_song_feed` selects, and `None` when that function gives `None` or when the GUID is empty.
   Do not add a field to `PlayerSongFeed`: iOS uses it as the key of its feed reads. Share the selection of the song between the two functions.
2. Add `track_guid: Option<String>` at the end of `PlayerLinesInput` (default `None` in the binding).
3. Change `PlayerLines`:
   - `title: Option<RowTarget>` and `title_accent: bool`. `Episode` in the group podcast and `Track` in the group music, with the title of the
     song. It needs a track GUID that is not empty and the same conditions as `release`.
   - `artist: Option<RowTarget>` replaces `Option<LibraryArtistRoute>`. Music keeps its conditions: `Name` becomes `ArtistName` and `Publisher`
     becomes `ArtistPublisher`. In the group podcast, a nonblank artist text gives `Show` when `release` has a value.
   - `show_title: Option<String>`: the nonblank `PlayFeed.title` in the group podcast, when `release` has a value and the feed is the feed of the song.
     It is the text of the third line for an episode. It is `None` in the group music.
   - `release.title` is `show_title` when that has a value. Else it stays the title of the song. The `Show` target uses the same title.
   - Each accent flag is true only during a live stream and when the line has a route.
4. A private feed gives no route and no show title. A private track GUID gives no title route, and a private publisher feed gives no
   artist route.
5. Correct the doc comments, also for the title of `PlayerReleaseRoute`.
6. Keep `LibraryArtistRoute` for its other users.

## Change 4: cases and runners

1. In `player-line-cases.json`, add the new keys to each `expected_lines`. The track GUID is the result of `player_song_track`, and each case
   gets `expected_track`. Add cases for an episode before the feed answer, with the feed answer, with a blank feed title, with a feed answer of
   a different feed, with a blank artist text and with a private feed. Add a live stream with a podcast song before and after its feed answer, a
   live song with no item GUID and a queue item with an empty track GUID.
2. In `screen-cases.json`, add cases for each line of Change 2 items 3 and 4, for each group.
3. In `queue-cases.json`, add cases for a start with a page of each of the two kinds, a second start with no page, a page that stays when an
   item of Up Next plays, a stored round trip, an old file and each unreadable page. Use a Rust test in `api/src` or `api/tests` for a case that the
   file format cannot give.
4. Change `api/tests/player_line_cases.rs`, `api/tests/player_cases.rs`, `ffi/tests/swift/api/main.swift`, `ffi/tests/swift/player/main.swift`,
   `ffi/tests/kotlin/api/ApiCases.kt` and `ffi/tests/kotlin/player/PlayerCases.kt` to send and compare the new values.
   A runner compares the page value, and does not ignore an unexpected page.

Permitted files: the files above, `ffi/src/player.rs`, `ffi/src/api.rs`, `api/src/lib.rs`, `api/src/player/mod.rs` and a file in which a
changed struct or function has a call that must compile.

## Checks

In `api/` and `ffi/`: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`.
Then `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`. If a sandbox stops a check, report it. Each criterion is mechanical. There is no visual criterion.

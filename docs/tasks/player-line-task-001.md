# Player Line Task 001: The Routes Of The Artist Line And The Album Line

Owner: musicindex ADR 0173 R-PLAYERLINK-1, R-PLAYERLINK-2 and R-PLAYERLINK-4.

## Goal

The crate gives the feed that the app reads for the current song and the route of each of the two lines. It also gives
one flag for the accent color of each line. The two phone apps repeat no logic.

## Files to read

- `/home/citizen/.agents/skills/asd-ste100/SKILL.md` for each comment and text
- `/home/citizen/build/musicindex/docs/adr/0173-the-artist-and-album-lines-of-the-phone-player-open-their-pages.md`
- `api/src/info_menu.rs`, `api/src/play_feed.rs`, `api/src/library/artists.rs`, `api/src/feed_page.rs`
  (`release_publishers`), `publisher/src/release_artist.rs`, `relay-client/src/live_value.rs`
- `ffi/src/api.rs` (the Info menu and `PlayFeed`), `ffi/src/library.rs` (`LibraryArtistRoute`), and the Swift and Kotlin
  runners of `play-feed-cases.json` and `info-menu-cases.json`

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Feed read of the current song | extend | api/src/play_feed.rs | It gets the feed GUID and the artist of the release. |
| Song selection | reuse | api/src/info_menu.rs | The Info menu and the lines use one source. |
| Artist of a release | reuse | publisher/src/release_artist.rs | `release_artist` owns the rule. |
| Artist route | reuse | api/src/library/artists.rs | `LibraryArtistRoute`. |
| Publisher rows of a feed | reuse | api/src/feed_page.rs | `release_publishers` maps the answer. |
| Name comparison | reuse | search/src/name_order.rs | `sort_key` gives the key of an artist name. |
| Player lines | new | api/src/player/lines.rs | Searched `api/src/player/` and `api/src/info_menu.rs`. No code gives a route for a line. |

## API

```rust
/// In `PlayFeed`, two more fields:
pub feed_guid: Option<String>,          // `data.feed_guid`
pub artist: Option<PlayFeedArtist>,

/// The one artist of the release.
pub struct PlayFeedArtist {
    pub route: LibraryArtistRoute,
    /// The texts that are the name of this artist.
    pub names: Vec<String>,
}

/// The feed of the current song.
pub struct PlayerSongFeed { pub feed_guid: String, pub group: MediumGroup }
pub fn player_song_feed(queue: Option<&QueueItem>, payload: Option<&LiveValuePayload>) -> Option<PlayerSongFeed>;

pub struct PlayerLinesInput {
    /// The result of `player_song_feed`.
    pub song: Option<PlayerSongFeed>,
    /// The title of the song.
    pub title: String,
    /// The text of the artist line.
    pub artist_text: String,
    /// The source is a station or a live item.
    pub is_live_stream: bool,
    /// The result of `read_play_feed` for a response with the status 200. Otherwise, `None`.
    pub feed: Option<PlayFeed>,
}
pub struct PlayerReleaseRoute { pub feed_guid: String, pub title: String, pub group: MediumGroup }
#[derive(Default)]
pub struct PlayerLines {
    pub artist: Option<LibraryArtistRoute>,
    pub artist_accent: bool,
    pub release: Option<PlayerReleaseRoute>,
    pub release_accent: bool,
}
pub fn player_lines(input: &PlayerLinesInput) -> PlayerLines;
```

## Rules

1. `player_song_feed`: the queue item applies first, with its feed GUID and its group. Without a queue item, the payload applies when it is not a
   dead block and its `kind()` is `Song`. The group is `payload_group`. An item GUID is not necessary. An empty feed GUID gives `None`.
2. The feed answer applies only when its `feed_guid` is equal to the feed GUID of the song. A different or absent GUID is the
   same as no answer. Thus a late answer of the last song gives no route.
3. Release route: the values of the song with `title`. For a track that is not a live stream, it needs no answer. During a live stream, it needs the
   feed answer.
4. Artist route: it always needs the feed answer. The group must be `Music`. The feed must have one artist, and `artist_text` must be a
   name of that artist. Two names are equal when the `sort_key` of each is equal and is not empty.
5. `PlayFeed.artist` comes from `release_artist` with the `music_to_publisher` rows of the answer:
   - `Publishers` with one GUID gives the route `Publisher`. The names are the title of the publisher (`remote_feed_title`)
     and the artist text of the release, when it is a credit (not empty and not the source `placeholder`). The name in the route is the first name of
     that list. With no name, `artist` is `None`.
   - `Publishers` with two or more GUIDs gives `None`.
   - `Name` gives the route `Name`, with its text as the one name.
   - `NoArtist` gives `None`.
   A row that the crate cannot read, or an answer with a wrong type in these fields, gives `None` for `artist` only. The other
   fields of `PlayFeed` stay as they are now.
6. An accent flag is `is_live_stream` and a route in that line.
7. The Info menu does not change. Each present case text stays equal, but an expected `PlayFeed` value can get the two new fields.

## Binding

`ffi/src/api.rs` or `ffi/src/player.rs` gives the same types and the two functions. A binding changes only types. It uses the present
`LibraryArtistRoute` of `ffi/src/library.rs`, and adds the opposite `From` conversion.

## Cases

A new file `api/cases/player-line-cases.json`. The Rust test and the Swift and Kotlin runners run each case. A case gives the queue item
or the payload, the title, the artist text, `is_live_stream` and the feed body or no body. It gives the expected song feed and
the expected lines. Cover these conditions:

- an indexed track: before the answer, with a publisher artist, with a name artist, with a podcast group, and with a
  private feed GUID
- a live stream: two routes, only a release route, no answer, an answer of a different feed, and an error body
- a song with no feed GUID, a payload with a feed GUID and no item GUID, a dead block, and a payload of a show
- a release with two artists, a guest name, a name with different capitals, an empty artist text, and a `placeholder` artist

Do the full task. Where a rule of this file is clear, obey it. For a gap or a possible conflict, use the behavior that gives
no route. At the end of the report, give a list of each gap and each possible conflict, with the selected behavior.
The library size is near its limit, so prefer small code and the present types.

## Checks

All criteria are mechanical. Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and
`cargo test -p musicindex-api -p musicindex-ffi`, with `CARGO_BUILD_JOBS=4`. Do not run the Swift and Kotlin scripts. The
main session runs them.

- Do not commit. Do not change `docs/tasks/`, `.claude/`, `AGENTS.md` or a different repository.
- Put temporary files of more than 100 MB in `target/`.

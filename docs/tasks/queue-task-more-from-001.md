# Queue Task: More From The Album Or The Artist

Owner: Rainbrook ADR 0034 §Add more from the album or the artist. musicindex ADR 0117 R-CORE-1 owns the move of the logic to this repository.
Source: Rainbrook commit `be90926`, `Rainbrook/Core/QueueMore.swift` and `Tests/RainbrookCoreTests/QueueMoreTests.swift`. Read them with
`git -C /home/citizen/build/xcode/rainbrook show be90926:Rainbrook/Core/QueueMore.swift`. Do not change that repository.

## Goal

The two phone apps get the menu items of the tool **More from…** from the Library model. The app shows the texts, reads an album that the
Library does not have, and sends `AddToQueue`.

## Rules For The Delegate

- Read `AGENTS.md` and `/home/citizen/.agents/skills/asd-ste100/SKILL.md`. Write all comments in Simplified Technical English.
- Do not commit. Do not change `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Library model | extend | `api/src/library/mod.rs` | It has `random_album` and the rule for playable media in `is_queue_album`. |
| Queue model | extend | `api/src/player/queue.rs` | It has the current item, the context and `feed_guids`. |
| Private key check | reuse | `api/src/url.rs` | It has `is_private_key`. |
| Artist name key | reuse | `api/src/library/lists.rs` | The Artists list groups names by `sort_key` of the NFC text. |
| Library binding | extend | `ffi/src/library.rs` | It binds `random_album`. |
| Library cases | extend | `api/cases/library-list-cases.json` | The three runners read its key `random_album`. |

## Change

1. Add these types in a new file `api/src/library/queue_more.rs`, and bind them in `ffi/src/library.rs`:
   - `QueueMore { album: Option<QueueMoreAlbum>, artist_release: Option<LibraryRelease> }`, with the method `is_empty()` in `api/`.
   - `QueueMoreAlbum { feed_guid: String, track_guid: String, title: Option<String>, release: Option<LibraryRelease> }`. `track_guid` is
     the current track. `release` is the complete Library release, or `None` when the app must read the album.
2. Add `LibraryModel::queue_more(&self, queue: &PlaybackQueue, album_title: Option<&str>) -> QueueMore`. In `ffi/`, the method takes the
   `PlaybackQueue` object, not a `QueueView`, so that no context crosses the binding. Lock the Library model, then the queue. Make sure that
   no code locks them in the opposite sequence. Read the queue fields with crate-private methods, and do not copy the context.
3. The result is empty in these conditions:
   - The queue has no current item, or the group of the current item is not Music.
   - The Library release of the current item has a group that is not Music, or the type word "Show". The Library keeps private shows in the
     Music group with this word.
4. The Library release of the current item is the first release with its feed GUID. The album item is `None` in these conditions:
   - The context has more than one item, and each item has the feed GUID of the current item.
   - The Library has the release, and no track other than the current track has media that the app can play.
   - The Library does not have the release, and the feed GUID or the track GUID of the current item is a private key.
5. The title of the album is the title of the Library release. Without a release, it is `album_title`. An empty title gives `None`.
6. The artist is the artist of the Library release. Without a release, it is the artist of the current item. With an empty artist,
   `artist_release` is `None`. Else it is the first release in the stored sequence that obeys all these conditions:
   - The group is Music, and the type word is not "Show".
   - Its artist has the same name key as the artist. Use one function for this key here and in `lists.rs`.
   - Its feed GUID is not in `PlaybackQueue::feed_guids()`.
   - One track or more has media that the app can play. Move the media rule of `is_queue_album` to one function and use it for the three
     locations.
7. Add `queue_more_tracks(tracks, track_guid) -> Vec<LibraryTrack>`. It gives the tracks in their sequence without the given track. The app
   uses it for `QueueMoreAlbum.release` and for a release that it read.
   An empty result means that the release has no other tracks. In `api/` take the vector by value and use `retain`.
8. The doc comments tell the app: for each tap, call `queue_more` again, make queue items with new identities and send `AddToQueue`.
   `artist_release` adds all its tracks. The Library and queue doc comments name the owner.
9. Add one line to the player section of `api/README.md`, after the line on the random album.

## Cases

Add the key `queue_more` to `api/cases/library-list-cases.json`, with one list of releases as `random_album` has. A case has the saved feed
GUIDs, the context items, the Up Next items, the album title and the expected result: the album (feed GUID, title, `in_library`), the GUIDs of
the other tracks, and the feed GUID of the artist release. Run the cases in `api/tests/library_cases.rs`,
`ffi/tests/swift/library/main.swift` and `ffi/tests/kotlin/library/LibraryCases.kt`. Each runner makes a real `PlaybackQueue` with
`StartContext` and `AddToQueue`.

Use each Swift test of the source as a case. Add these cases:
- The artist release is in Up Next, and the next release is the result. The artist release is in the context.
- All releases of the artist are in the queue.
- The current item comes from Up Next, and the context is a different album. The context then has the complete current album.
- A private feed track with the release in the Library, and one without it.
- A private show in the Library. The artist has a show in the Library, and it is not the result.
- The artist name is different only in letter case and in spaces.
- An album whose other tracks have no media. An artist release with no media.
- An empty artist, and an unknown album title.

## Checks

In `api/` and `ffi/`: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`.
Then `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`. If a sandbox stops a check, report it. There is no visual criterion.

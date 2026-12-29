# Queue Task: More From The Album Adds No Track Again

Owner: Rainbrook ADR 0034 §Add more from the album or the artist items 2 and 3.
Orchestrator choice, 2026-12-29, open for the operator: the album item adds only the tracks that the queue does not have.
Defect: a second tap on **More from "ALBUM"** added the same 6 tracks again.

## Goal

The album item adds the tracks of the album that are not the current track, not in **Queue** and not in the context. When the saved release
has no such track, the item is not available, and the tool has a reason.

## Rules For The Delegate

- Read `AGENTS.md` and `/home/citizen/.agents/skills/asd-ste100/SKILL.md`. Write all comments in Simplified Technical English.
- Do not commit. Do not change `AGENTS.md`, `feed/` or a different repository. A second delegate works in `feed/` at the same time.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Album and artist items | extend | `api/src/library/queue_more.rs` | `queue_more` and `queue_more_tracks` have the rules. |
| Tracks of the queue | extend | `api/src/player/queue.rs` | It has the current item, Up Next and the context. |
| Binding | extend | `ffi/src/library.rs` | It binds the two functions. |
| Library cases | extend | `api/cases/library-list-cases.json` | The three runners read the key `queue_more`. |

## Change

1. `queue_more_tracks(tracks, queue: &PlaybackQueue)` replaces the track GUID with the queue. It keeps the sequence. It removes each track
   whose feed GUID and track GUID are those of the current item, of an item of Up Next or of an item of the context. The history does not
   count. The binding takes `queue: Arc<PlaybackQueue>`.
2. Delete `track_guid` from `QueueMoreAlbum` in `api/` and `ffi/`, because no caller needs it.
3. `queue_more`: the album item of a saved release is available when one track or more has media and stays after the rule of item 1.
   Use one function for the two places. `context_is_album` stays: it hides the item also when the saved release has more tracks.
   An album that the Library does not have keeps its rule, because its tracks are not known before the app reads it.
4. The reason `AlbumInQueue` also applies when the saved release has a different track with media and the queue has each such track.
   The other conditions of this reason (the artist is known, and the Library has no different release of the artist) and the
   sequence of the reasons do not change. A release with only the current track continues to give `NothingToAdd`.
5. Correct the doc comments in `api/src/player/queue.rs` and `ffi/src/player.rs`. `AlbumInQueue`: the queue has each track of the album.
   `ArtistReleasesInQueue`: the queue has one track or more of each other playable release of the artist. Say this also in the comment of
   `queue_more`: the app calls `queue_more_tracks` at the tap. When the app read the album and the result is empty, the album has no track
   that the queue does not have.

## Cases

Change the expected values of the present cases only where the new rule changes them, and name these cases in your report. Delete `track_guid`
from the expected albums. Add cases for:

- Up Next has some of the other tracks: the item adds only the remaining tracks, in album sequence.
- Up Next has all the other tracks, with no other release of the artist: `album_in_queue`.
- Up Next has all the other tracks, and the Library has a different release that is not in the queue: only the artist item.
- A playlist context has some tracks of the album, before and after the current track.
- The remaining track has no media, and Up Next has the other tracks: `album_in_queue`.
- A track in the queue has the same track GUID and a different feed GUID: the item adds the track.
- The Library does not have the album, the app reads it, and Up Next has some of its tracks.
- A release of the artist is partly in Up Next: the artist item skips it. This is the present rule.

Add one Rust test for two taps: after the tracks of the first tap are in Up Next, the second call gives no album item.

## Checks

In `api/` and `ffi/`: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`.
Then `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`. If a sandbox stops a check, report it. There is no visual criterion.

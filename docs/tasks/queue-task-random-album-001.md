# Queue Task: A Random Album Of The Library

Change item 3 is replaced by [task 002](queue-task-random-album-002.md).

Owner: Rainbrook ADR 0034 §Start, add and remove. Musicindex ADR 0164 R-EXPLICIT-3 item 3 owns the explicit items of the Library.
Operator decision, 2026-12-29: an action adds one random album of the Library to the end of **Queue**, in its track sequence. The operator taps
it some times in sequence, one album for each tap. The orchestrator session relayed it.

## Goal

The Library model selects the album. The app sends `AddToQueue` with its tracks.

## Rules For The Delegate

- Read `AGENTS.md` and `/home/citizen/.agents/skills/asd-ste100/SKILL.md`. Write all comments in Simplified Technical English.
- Do not commit. The working tree has the changes of the shuffle tasks. Keep them.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Library model | extend | `api/src/library/mod.rs` | It holds the saved releases and `show_episodes`. |
| Release kind | reuse | `search/src/kind.rs` | `ReleaseKind::resolve_with_count` gives Album, EP or Single. |
| Random numbers | reuse | `api/src/shuffle.rs` | It has `shuffle_index`. |
| Queue model | extend | `api/src/player/queue.rs` | It holds the context and Up Next. |
| Library cases | extend | `api/cases/library-list-cases.json` | The three runners read it. Use a different Library case file if its form fits better. |

## Change

1. `PlaybackQueue::feed_guids(&self) -> Vec<String>` gives each feed GUID of the current item, Up Next and the context one time, in that sequence.
2. `LibraryModel::random_album(&self, queue_feed_guids: &[String], seed: u64) -> Option<LibraryRelease>` gives a saved release with its tracks
   in the stored sequence. The model selects from the releases that obey all these conditions:
   - The group is Music.
   - The kind is Album or EP, not Single. Use the rule that gives the type word of the release, with the stored tracks when no count is known.
     A release with an unknown kind and two or more stored tracks is an Album.
   - One stored track or more has media that the app can play. Use the rule of the present code for this, if there is one.
3. A release in `queue_feed_guids` is a candidate only when each release that obeys item 2 is in `queue_feed_guids`.
4. Each candidate has the same probability. The same Library, GUIDs and seed give the same release. With no candidate, the result is `None`.
5. The explicit setting does not change the result, because the Library always shows each saved item. A private feed is a candidate.
6. Bind the two methods. The doc comment of `random_album` tells the app: give `feed_guids()` and a new random seed for each tap, make the queue
   items with new identities, and send `AddToQueue`.

Cases: one of three albums is in the queue. All albums are in the queue. The Library has only a single and a show. An explicit album. An empty
Library. An album with no media. In a Rust test, 200 seeds select each of three candidates.

## Checks

In `api/` and `ffi/`: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`.
Then `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`. If a sandbox stops a check, report it. There is no visual criterion.

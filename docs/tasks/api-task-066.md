# API Task 066: The End Of The Queue Shows The First Item At 0:00

Owner: Rainbrook ADR 0034 §The end of the queue. The orchestrator session made the choice on 2026-12-20, because the
operator gave it this decision. Rainbrook changes ADR 0034 §The end of the queue item 1 after this commit.

Source: the operator request of 2026-12-20 through the orchestrator session. A track can play to the end of the last
item of a playlist. Then its position must not stay at the end, where the track cannot play.

Status: done.

## Decisions

1. With the end action `Stop`, or `PlayStation` with no station, `Next` at the end of the queue goes to the first item
   of the context. The item is at 0:00, the position in the context is 0, and the origin is the context. The last
   item goes to the history. Up Next stays empty. Spotify and Apple Music do the same with repeat off.
2. The result is the new variant `QueueResult::Cue { item }`. The app shows the item paused and does not start it.
   A changed `EndOfQueue` would make an earlier app stop and keep its last position, but the queue holds the first
   item. A new variant makes each app handle the case before it compiles.
3. A context with no item keeps `EndOfQueue`, and the queue does not change.
4. `RepeatContext` does not change: it gives `Play` with the first item.
5. `PlaybackQueue::read` sets `resume_seconds` to 0 when the current item has `duration_seconds` and the position is
   at or after that duration. A stored item with no duration keeps its position, so the app examines the position
   when it loads the audio.
6. A second `Next` on a context of one item gives `Cue` again and adds the item to the history again.

## Files

- Change: `api/src/player/queue.rs`, `api/src/player/end_action.rs`, `ffi/src/player.rs`,
  `api/cases/player/queue-cases.json`, `ffi/tests/swift/player/main.swift`, `ffi/tests/kotlin/player/PlayerCases.kt`,
  `docs/tasks/api-task-025.md`, `AGENTS.md` and this file.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Playback queue | extend | api/src/player/queue.rs | `next` gives the new result, and `read` corrects an end position. |
| Binding queue result | extend | ffi/src/player.rs | The enum gets the variant `Cue`. |
| Queue runners | extend | ffi/tests/swift/player/main.swift | Each runner writes the result `cue` with its item. |

## Case File

In `api/cases/player/queue-cases.json`:

- "end-cues-first-item" (before: "end-keeps-current") gives `Cue` with `Stop` on a context of one item.
- "earlier-context" gives `Cue` with the first item of the new context.
- "station-end" gives `Cue` with `PlayStation` and no station, and with `Stop` and a station. The position 12.5 goes
  to 0.
- "repeat-context" has no `Stop` step now. It shows that `RepeatContext` gives `Play` with no change.
- "empty-context-repeat" gives `EndOfQueue` with `RepeatContext`, `Stop` and `PlayStation`.
- "end-cues-podcast-item" gives `Cue` with an item of the group podcast. The result keeps `"group" : "podcast"`.
- "read-end-position-starts-at-zero" reads the positions 180, 200.5 and 179.5 of an item of 180 seconds, and 180 of an
  item with no duration.

## Acceptance Criteria

Mechanical:

1. The Rust test `queue_cases` and the Swift and Kotlin player runners pass each case of `queue-cases.json`.
2. `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass for the workspace.
   `api/Cargo.toml` gets no HTTP client dependency.

Visual, in each app: play the last track of a playlist to the end. The player shows the first track at 0:00, paused.

## Changes For The Apps At The Pin

- The binding enum `QueueResult` has the new case `Cue { item }`. The app loads the item at 0:00, does not start it,
  and saves no end position. The Swift `switch` and the Kotlin `when` must handle the case.
- Rainbrook: `RadioPlayer.swift` `nextTrack`. Rainbrook for Android: `PlaybackService.kt` near line 511.
- An item with no duration can still load with its position at the end from an earlier file. The app sets that
  position to 0 when it loads the audio.

## Review

The review by a different model (gpt-6.3-astra, high) found no defect in the queue or in the binding conversions. It found one
older defect in the Swift and Kotlin player runners: the item helper did not write `group`, so a correct result with a
podcast item failed. The helpers now write `"group" : "podcast"` for a podcast item, and the case
"end-cues-podcast-item" tests it.

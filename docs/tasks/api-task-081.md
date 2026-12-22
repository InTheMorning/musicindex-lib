# API Task 081: The Transport Sources Of An Episode

Owner: Rainbrook ADR 0035 §The sources and §The lock screen. The orchestrator session sent the task on 2026-12-22.

Status: the code, the tests and the bindings are complete. No app uses the new sources at this time.

## Decisions

1. `TransportSource` has the new values `EpisodeWithSongs` and `Episode`. `Track` stays the value of a track.
2. `EpisodeWithSongs` has the lock screen commands of a track. Its Previous and Next have the value `EpisodeSongs`.
3. `Episode` has the skips of 15 s back and 30 s forward. Its Previous and Next have the value `SkipBackForward`.
4. Main session choice: an unknown `has_songs` gives `Episode`, because the app has no song to go to.
5. `TransportSource::on_demand` holds the test for a track. `on_demand_permitted` of
   [api task 080](api-task-080.md) uses the same function.

## Not in this task

No code gives the song list of an episode (Rainbrook ADR 0035 §The songs of an episode).

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Transport rules | extend | `api/src/player/transport.rs` | It has the commands and the seek range of each source. |
| Player screen | extend | `api/src/player/screen.rs` | It reads the source. |
| Boost permission | extend | `api/src/boost/overrides.rs` | It has the same test for a track. |

## Acceptance Criteria

Mechanical: the cases of `api/cases/player/transport-cases.json` and `api/cases/player/screen-cases.json` pass in Rust,
Swift and Kotlin. There is no visual criterion.

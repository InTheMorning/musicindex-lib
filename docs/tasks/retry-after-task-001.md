# Retry-After Task 001: A Minimum Pause And A Limit On The Repeats

- Owner: musicindex ADR 0125 R-API-1 item 2 (the 429 pause with `Retry-After`)
- Request: orchestrator, 2026-12-25

## Goal

A node that answers 429 with `Retry-After: 0` gets the same request again immediately and without a limit. Each repeat
must wait a minimum of 1 second, and the count of the repeats must have a limit.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Retry-After reader | extend | api/src/paging.rs | `retry_after_secs` gives the pause for each request and each download. |
| Request state | extend | api/src/request.rs | `rate_limited` and `PagedRequest` are the one location of the repeat. |

## Rules

1. `retry_after_secs` gives a minimum of 1. This applies to 0 and to a negative integer. A longer value and the default
   of 30 stay equal. The function also gives the pause of a download, which already has a limit of three tries.
2. A `PagedRequest` counts the 429 answers in sequence for the same page. After 5 repeats, the next 429 answer makes the
   request fail with `ListFailure::Unavailable`, as a 503 answer does.
3. A correct page sets the count to 0. A retry by the person sets the count to 0. A failure of a different type does not
   matter, because only a retry follows it.
4. The pause stays after the failure. Thus a retry by the person in the pause waits for its end, and the other requests
   of the model wait also. The `WakeAt` effect stays.
5. After the failure, each model does what it does after a 503 answer to the same request. No model can stay in a load
   state with no open request and no wake effect. Examine each location that tests `status == 429` or that returns early
   after a 429: `api/src/information.rs`, `api/src/feed_page.rs`, `api/src/station.rs`, `api/src/live_tab.rs`,
   `api/src/library/`, and `api/src/boost/episode_songs.rs`. Test the state of the request, not only the status.
6. In `EpisodeSongs`, the songs of the request become `Failed`, and the queue continues after the pause.
7. The stored formats, the public types and the binding do not change.

## Session Choices, Open For The Operator

1. The limit is 5 repeats. No record gives a number.
2. The minimum of 1 second also applies to a download.

## Acceptance criteria (mechanical)

1. `Retry-After: 0` and `-1` give a wake time 1,000 ms after the answer, in the shared case files.
2. A case in `api/cases/recent-feeds-cases.json` gives six 429 answers in sequence: five repeats and then the failed
   state. A retry by the person then sends the request again after the pause.
3. A case shows that a correct page sets the count to 0.
4. A case in `api/cases/boost/episode-songs-cases.json` gives six 429 answers for one song. The song is `failed`, and the
   next song is read after the pause.
5. A case in `api/cases/information-cases.json` gives six 429 answers for the track read. The sheet continues with the
   next read, as after a 503 answer.
6. Each other case gives an equal result.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`. The
main session runs Swift, Kotlin, Rust 1.93.1 and the library size. Edit JSON case files as text and keep their format.

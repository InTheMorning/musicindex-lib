# Task 001: The Progress And The Stop Of A Download

Owner: musicindex ADR 0126 R-LIBRARY-2 (operator choice of 2026-12-08: a tap stops "Downloading", and the ring fills
with the progress), and musicindex ADR 0092 R-STATION-1 item 5 (HitIt does not copy the crate code).
The orchestrator session sent this task on 2026-12-08 for HitIt.

## Goal

`musicindex-fetch` gives the progress of an enclosure download, and stops the download when the app asks.

- `download_enclosure_observed(client, url, path, observe)` calls `observe` with a `Progress` one time with
  `received` 0 before the first read, and again after each write to the temporary file. `length` is the
  `Content-Length`, or `None` when the server sends none.
- When `observe` gives `ControlFlow::Break`, the function stops the read, removes the temporary file and gives
  `DownloadError::Stopped`. A file that was at the path before the call stays.
- `download_enclosure` and `download_enclosure_with` call the observed function with an observer that always
  continues. The download loop has one copy.

## Operator Choices

- Operator choice (client): `enclosure_client(user_agent)` gives the client of `download_enclosure`, so HitIt can
  give the same client to `download_enclosure_observed`.
- Operator choice (stop time): the function reads the stop between two reads. A read that waits for the server can
  delay the stop until the read timeout of 30 seconds.

## Files

- Change: `fetch/src/download.rs`, `fetch/src/lib.rs`, `fetch/tests/station.rs`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Enclosure download | extend | fetch/src/download.rs | Adds the observer to the one download loop. |
| Local test server | extend | fetch/tests/station.rs | Adds an answer with no `Content-Length`. |

## Acceptance Criteria

Mechanical, proved by `cargo test -p musicindex-fetch`:

1. A stop after a write and a stop before the first read give `Stopped`, remove the temporary file and keep the
   file that was at the path.
2. The progress starts at 0, grows after each write, ends at the body length, and has the `Content-Length` or
   `None`.
3. The tests of `download_enclosure` pass with no change.

Visual: none.

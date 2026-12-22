# API Task 082: The Names Lists For `release:` And `host:`

Owner: musicindex ADR 0112 R-QUERY-19 and R-QUERY-20. The orchestrator session sent the task on 2026-12-22.

Status: the code, the tests and the bindings are complete. No app uses the two lists at this time.

## Decisions

1. `ArtistNamesList::releases` reads `GET /v1/feeds/by-name`, and `ArtistNamesList::hosts` reads `GET /v1/hosts`.
   The events, the view and the row limit are the same as for the artist names.
2. The app opens the host list only when `NodeOptions.host_list` is `true`. The node states the capability `host_list`.
3. Two titles with the same sort key give one row (R-QUERY-19 item 2).
4. The saved filter applies to the release read. A host read gets no filter, because it is not a catalog request
   (musicindex ADR 0128, open point 3).

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Names list | extend | `api/src/artist_names.rs` | It has the prefix test, the row limit and the paging. |
| Node options | extend | `api/src/node_options.rs` | It reads each capability of the node. |
| Page read | extend | `api/src/request.rs` | It reads each page type. |

## Acceptance Criteria

Mechanical: the cases of `api/cases/artist-names-cases.json` and `api/cases/node-options-cases.json` pass in Rust. The
Swift and Kotlin runners also pass. There is no visual criterion.

# Feed Task 006: A Feed With Very Deep Elements

Owner: no ADR. The orchestrator session sent the defect report of HitIt on 2026-12-22.

Status: the code and the tests are complete.

## Result Of The Test

The test feed has 200,000 levels of elements. Each parse ran in a debug build with the usual stack of a test thread.

| Parse | `roxmltree` 0.21.1 | `roxmltree` 0.21.2 |
| --- | --- | --- |
| `musicindex_feed::read_values` | The process aborts | A usual result |
| `musicindex_feed::parse_private_feed` | The process aborts | A usual result |
| `musicindex_fetch::FeedDocument::parse`, the parse of `FeedReader` | The process aborts | A usual result |

The lock file of this repository has 0.21.2. That version reads the elements in a loop and does not call itself for
each level. The lock file of HitIt has 0.21.1, because its `Cargo.toml` has the line `roxmltree = "=0.21.1"`.

## Decisions

1. `feed/Cargo.toml` needs `roxmltree` 0.21.2 or later. A Git dependency uses the lock file of the app, so this line
   is the protection in each app. `musicindex-fetch` gets it through `musicindex-feed`.
2. The crate has no depth limit and no function for one. With 0.21.2, the depth causes no defect, and a limit adds one
   more read of each feed.
3. `canonical_musicindex_key` of `musicindex-tags` is public. HitIt had two copies of it.

An app with the exact version 0.21.1 must change that line in the commit of its new pin. If it does not, `cargo` finds
no version and stops.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Feed parse | reuse | `feed/src/lib.rs` | Each shared parse calls `read_values`. |
| Tag key names | extend | `tags/src/track.rs` | The function is now public. |

## Acceptance Criteria

Mechanical:

- `feed/tests/deep_elements.rs` proves that `read_values` and `parse_private_feed` give a result for 200,000 levels.
- The doctest of `canonical_musicindex_key` proves a known key and an unknown key.

There is no visual criterion.

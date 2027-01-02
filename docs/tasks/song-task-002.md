# Song Task 002: The Node Name "Unknown Artist" Is Not An Artist

Status: complete.
Owner: Studio ADR 0389 items 30 and 32. stophammer ADR 0049 §5 gives the source word.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Source word | reuse | `publisher/src/names.rs` | `PLACEHOLDER_SOURCE`, as `api/src/play_feed.rs` uses it. |
| Song | extend | `api/src/song.rs` | The two functions select the artist. |

## Design

stophammer gives the `release_artist` "Unknown Artist" with the `release_artist_source` "placeholder" when a feed has no
artist. `Song::from_search_row` and `Song::from_feed_track` ignore `release_artist` when its source is
`PLACEHOLDER_SOURCE`. One private function has this rule for the two types. The signatures do not change. Do not compare
the text "Unknown Artist", because a feed can give that text.

## Cases

Add to `api/cases/song-cases.json`, for a row and for a feed track:

- The source `placeholder` and no track artist: no artist.
- The source `itunes_author` with the text "Unknown Artist": the artist is "Unknown Artist".
- For a row, a track artist and the source `placeholder`: the track artist.

## Files

Change only `api/src/song.rs`, `api/cases/song-cases.json`, `api/tests/song_cases.rs` when it is necessary, and
`api/README.md` (one sentence).

## Checks

Run `cargo fmt --all --check`, `cargo clippy -p musicindex-api --all-targets -- -D warnings` and
`cargo test -p musicindex-api`. Write all prose in ASD-STE100 (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not
commit. Delete your temporary files.

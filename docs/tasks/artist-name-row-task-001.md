# Task: Give an artist row to an item with no stored artist inputs

- Owners: Rainbrook ADR 0044 items 5 and 9, and musicindex ADR 0057 R-ARTIST-2.
- Source: a defect from Rainbrook, relayed by the orchestrator session on 2026-12-31.
- Session choice, 2026-12-31: the row uses the stored artist name of the item. A single track uses its own artist
  name, because it stores no artist name of its release.

## The defect

`rows()` in `api/src/library/artists.rs` skips a feed that has no stored `artist_inputs`. A Library from an old app
version has such items until the node answers. The Artists list is then empty, and the screen shows "Add a release
or a track with More or Select." ADR 0044 item 5 shows the artists of the Library items. Item 9 shows this text
only when no item exists.

## Goal

A public Music item with no stored inputs gives a row immediately. The row joins the correct artist after the event
that stores the inputs.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Artist rows | extend | `api/src/library/artists.rs` | `rows()` makes and joins each row. |
| Artist of a release | reuse | `publisher/src/release_artist.rs` | It gives the name level and the sort key of a name. |
| Artist inputs | reuse | `api/src/library/stored.rs` | `LibraryArtistInputs` has the artist text and the links. |
| Shared cases | extend | `api/cases` | Rust, Swift and Kotlin run the same cases. |

## Rules

1. For a feed with no inputs, call `release_artist(Some(name), None, &[])` with the stored artist name. Do not write
   a second form of the name key.
2. The name of the release is first. Use the name of a single track only when no release of this feed is in the
   Library.
3. An empty stored name gives the "Unknown artist" row.
4. Stored inputs always replace the stored name. The name gives no row when inputs exist for the feed.
5. `missing_feed_guids` does not change. The app continues to read these feeds.
6. A private item and a Podcasts item give no artist row, as before.
7. The view does not store the name in `artist_inputs`.

## Acceptance criteria

All of these criteria are mechanical. A Rust test or a shared case proves each one.

1. A Library with one saved release and no inputs gives one artist row. The row has the stored name, the release
   ID and the route of the name. `missing_feed_guids` names the feed.
2. After the event that stores the inputs with a confirmed publisher link, the name row is gone. One publisher row has
   the release, and `missing_feed_guids` is empty.
3. A release with no inputs and a release with name inputs of the same key give one row with the two releases.
4. A followed artist name with the same key joins the row.
5. An empty stored name gives the "Unknown artist" row, and it is last.
6. A single track with no inputs gives a row with its artist name.
7. A private release gives no artist row.
8. The Artists list has a row for each public Music release, and no release is in none of the rows.

## Checks

- In `api/`: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and
  `cargo test --workspace`.
- If you change a shared case, run `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`.

## Limits

- Read `/home/citizen/.agents/skills/asd-ste100/SKILL.md` before you write comments or documents.
- Do not commit or stage. Do not change `AGENTS.md`, the tests of a different subject or a different repository.
- Put large temporary files in `target/`, and delete your temporary files at the end.
- If a rule is not clear, stop and report.

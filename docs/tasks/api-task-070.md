# API Task 070: A Private Track With No Item Author Gets The Channel Author

Owner: Rainbrook ADR 0045. The orchestrator session made this defect correction on 2026-12-20.

Source: Rainbrook found the defect, and the orchestrator session confirmed it in the code. A private track with no
item author shows "Unknown artist" on the phones.

Status: done.

## Cause

`api/src/library/private_feed.rs` sets `LibraryTrack.artist` only from `item.author`. The release uses
`feed.author`. `private_track_row` then calls `track_credit_line` with an empty artist, and `CreditLine::of` in
`publisher/src/row_text.rs` gives "Unknown artist" for the medium `music` or no medium.

## Decisions

1. The track artist is `item.author`, else `feed.author`, else the empty text.
2. When the item and the channel have no author, the result does not change.
3. The other item fields stay. `PrivateItem.image_url` already reads the channel image (musicindex ADR 0096
   R-IMAGE-1). `LibraryTrack.channel_value_blocks` holds the channel value. A title or a duration has no channel
   value.

## Files

- Change: `api/src/library/private_feed.rs`, `api/cases/private-feed-cases.json`,
  `api/tests/playlists_private_cases.rs`, `ffi/tests/swift/api/main.swift`, `ffi/tests/kotlin/api/ApiCases.kt` and
  this file.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Private release build | extend | api/src/library/private_feed.rs | The track artist uses the channel author when the item has none. |
| Private feed cases | extend | api/cases/private-feed-cases.json | Two cases show the artist of a track. |
| Case runners | extend | api/tests/playlists_private_cases.rs | Each runner checks the artist and the row of each track. |

## Case File

Add two cases to `api/cases/private-feed-cases.json`. Each case gives a feed text with `podcast:medium` `music`. Each
case gives the expected `artist` of each track and the `second_line` of `private_track_row` for each track. Use the
kind that the runners can run in Rust, Swift and Kotlin. A new kind is permitted when each of the three runners
handles it.

- "item with no author gets the channel author": the channel has `itunes:author` "Channel Artist". One item has
  `itunes:author` "Item Artist", and one item has none. The artists are "Item Artist" and "Channel Artist".
- "no author stays empty": the channel and the items have no author. The artist is the empty text, and the row
  keeps the current second line with "Unknown artist".

Keep the hand format of the case file. Change no other case.

## Acceptance Criteria

Mechanical:

1. The Rust test of the private feed cases and the Swift and Kotlin API runners pass each case of
   `private-feed-cases.json`, with the two new cases.
2. `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`
   pass. `api/Cargo.toml` gets no HTTP client dependency.
3. Run `ffi/tests/swift/run.sh`, and then `ffi/tests/kotlin/run.sh`. Do not run the two at the same time.

## Rules For The Delegate

- Write prose in ASD-STE100 Simplified Technical English. The skill is `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Do not commit. Leave the change in the working tree.
- Put temporary files in `$TMPDIR`, and delete them at the end.

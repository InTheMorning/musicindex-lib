# The Payload Of The Player Lines In A Live Stream

## Goal

The player lines of a live stream open the page of the song that plays, and never the page of a different song.

- At this time the two apps give the result of `manual_payload` to `player_song_feed`. That function can select a payload
  by the title alone, so the page can be the page of an earlier song with the same title.
- That function also gives only a payload with recipients. musicindex ADR 0173 R-PLAYERLINK-4 item 1 includes each song
  with a feed GUID, also a song with no recipients.

## Files to read

- `~/.agents/skills/asd-ste100/SKILL.md`, for each comment that you write
- `api/src/boost/pairing.rs`, `api/cases/boost/pairing-cases.json`, `api/tests/boost_cases.rs`
- `relay-client/src/live_value.rs`, `api/src/player/lines.rs`, `api/src/info_menu.rs` (`song_source`)
- `ffi/src/boost.rs`, `ffi/tests/swift/boost/main.swift`, `ffi/tests/kotlin/boost/BoostCases.kt`

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Pairing | extend | api/src/boost/pairing.rs | It gets one function for the song of the player lines. |
| Feed of the song | reuse | api/src/player/lines.rs | `player_song_feed` takes the payload. |
| Pairing binding | extend | ffi/src/boost.rs | It gets the same function. |

## Rules

1. Add `BoostPairing::song_payload(&self, track: &TrackDisplay, value_ended: bool) -> Option<LiveValuePayload>`.
2. With `track.value`, it gives the payload with that block GUID, also when the payload is not payable.
3. With no `track.value`, it gives the newest payload whose normalized title is equal to `key(track)`, also when the
   payload is not payable. It never compares the title of the track alone.
4. It gives no value when `value_ended` is true.
5. It gives no value while a heard dead block is the newest heard payload, with one exception. A payload that is itself the
   newest heard payload and has the kind `PayloadKind::Song` with a feed GUID is a song, and the function gives it. The
   reason: `is_dead_block` is also true for a song with an empty list of recipients, and a true dead block has no feed
   GUID (Rainbrook ADR 0028).
6. `payload` and `manual_payload` do not change. They select the payment (Rainbrook ADR 0047 §The pairing).
7. Add the same method to the binding of `BoostPairing` in `ffi/src/boost.rs`. Change the comment of `player_song_feed` in
   the crate and in the binding: its `payload` comes from `song_payload`.

## Cases

Add these cases to `pairing-cases.json`, with a step `song_payload`. No present case changes.

- a track with a block GUID: a payable payload, and a payload with no recipients
- a track with a block GUID that the pairing does not hold
- a track with no block GUID: a payload with the title "artist - title", and a payload with only the same title
- the same title-only pairing gives a value from `payload` and no value from `song_payload`
- a song payload with an empty list of recipients, a feed GUID and an item GUID, while it is heard
- a true dead block that is heard after a song, and the next song after it
- `value_ended` is true
- a payload of a show (`type` `podcast`)

The Rust test, the Swift runner and the Kotlin runner run each case. `player_song_feed` keeps the kind filter, so
`song_payload` can give the payload of a show.

Do the full task. Do not stop for a gap.
At the end of the report, give a list of the gaps with the selected behavior.

Prefer small code, because the library has a size limit. A different run changes `api/src/pill.rs`,
`api/src/start_time.rs`, `ffi/src/api.rs`, `language/` and their cases in the same checkout at the same time. The changes in
`api/src/library/` and `api/src/info_menu.rs` are complete. Do not change these files. When a build error comes from
them, wait one minute and try again.

## Checks

All criteria are mechanical. Run `cargo fmt -p musicindex-api -p musicindex-ffi`,
`cargo clippy --workspace --all-targets -- -D warnings` and `cargo test -p musicindex-api -p musicindex-ffi`, with
`CARGO_BUILD_JOBS=4`. Do not run the Swift and Kotlin scripts. The main session runs them.

- Do not commit. Do not change `docs/tasks/`, `.claude/`, `AGENTS.md` or a different repository.
- Put temporary files of more than 100 MB in `target/`.

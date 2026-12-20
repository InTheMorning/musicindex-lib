# API Task 062: The Group Of A Relay Song And The Group Frame Of A File

Owner: musicindex ADR 0149 R-PODSEARCH-5 item 5 and musicindex ADR 0101 R-TAG-2 (musicindex commits 4adc616 and
2936e4b). musicindex ADR 0117 R-CORE-1 owns the rule that the app only draws.

Source: two messages from the orchestrator session on 2026-12-20. The Android walk of 2026-12-20 found a station
item from a podcast feed. Its Open Release and its Library add read the group music and got 404.

Status: done.

## Decisions

1. The relay client crate does not know `MediumGroup`, because the crate `musicindex-api` depends on it. Thus
   `LiveValuePayload` keeps the raw text of the key `group`, as it keeps the raw text of the key `type`. The api
   crate converts the text to a group in `track_song_select`.
2. Operator choice, 2026-12-20, by this session under the orchestrator task: `SongTags` and `EpisodeTags` get the
   field `is_podcast_group: bool`, not a text. The writer then writes only the value `podcast`. The read gives
   the raw text in `PodcastTags::group`, for a crate reader such as an import test.
3. Operator choice, open for the operator, 2026-12-20: with `is_podcast_group: false`, the write keeps a
   `TXXX:Podcast Group` frame of the file and a group edit of the app, the same as `TXXX:Podcast Image`.
   station-import downloads each file again, so only an upstream file that already holds the frame keeps it. The
   other option was a write that removes the frame for the group music. That needs a list of labels to remove in
   `audio::write_tags`.

## Rules

- Rule A: the payload key `group` with the value `podcast` gives a relay song in the group podcast. No key, or each
  other value, gives the group music. The value `Podcast` is not `podcast`.
- Rule B: the crate does not try the other group after a 404 answer.
- Rule C: a queue item applies before the payload, with its own group.
- Rule D: `write_song_tags` and `write_episode_tags` write `TXXX:Podcast Group` with the value `podcast` only for
  `is_podcast_group`. With `false`, the write adds no such frame (decision 3). `read_podcast_tags` gives the frame
  value.
- Rule E: `FeedDocument.values.raw_medium` gives the raw channel `podcast:medium` text for
  `stophammer_parser::medium_group::classify`. The parser removes the spaces at the two ends and keeps the letter
  case. No element or an empty element gives `None`. The field comes from the parser `FeedValues` at the pin
  `af314fb`, so the crate adds no field.

## Files

- Read: musicindex ADR 0149 and ADR 0101, `api/src/station.rs` and `api/src/info_menu.rs`.
- Change: `relay-client/src/live_value.rs`, `relay-client/tests/relay_cases.rs`,
  `relay-client/cases/live-value-cases.json`, `ffi/src/relay.rs`, `ffi/tests/swift/relay/main.swift`,
  `ffi/tests/kotlin/relay/RelayCases.kt`, `api/src/info_menu.rs`, `api/tests/info_menu_cases.rs`,
  `api/cases/info-menu-cases.json`, `ffi/tests/swift/api/main.swift`, `ffi/tests/kotlin/api/ApiCases.kt`,
  `tags/src/frames.rs`, `tags/src/podcast.rs`, `tags/tests/podcast.rs`, `tags/tests/track.rs`,
  `tags/tests/id3v2.rs`, `tags/tests/words.rs`, `fetch/tests/station.rs` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Value payload decode | extend | relay-client/src/live_value.rs | `LiveValuePayload` gets the field `group`. |
| Binding value payload | extend | ffi/src/relay.rs | `RelayValuePayload` gets the field `group` with the default `None`. |
| Song select | extend | api/src/info_menu.rs | `track_song_select` takes the group from the payload. |
| Medium group | reuse | api/src/station.rs | `MediumGroup` is the result type. |
| Frame names | extend | tags/src/frames.rs | `GROUP` joins `PODCAST_FRAMES`. |
| Song and episode tags | extend | tags/src/podcast.rs | The two writers and the read get the group. |

## Case File

`api/cases/info-menu-cases.json` gets one case with four steps: `podcast`, no key, `music` and `Podcast`.
`relay-client/cases/live-value-cases.json` gets one decode case with the key `group`. The relay runners write the
key `group` only when the payload has it, so the earlier cases stay the same.

## Acceptance Criteria

Mechanical:

1. The Rust test `info_menu_cases` and the Swift and Kotlin api runners pass each case of
   `info-menu-cases.json` (rules A and C).
2. The Rust test `relay_cases` and the Swift and Kotlin relay runners pass each case of `live-value-cases.json`.
3. The test `group_frame_is_written_only_for_the_group_podcast` in `tags/tests/podcast.rs` passes for MP3 and FLAC
   (rule D).
5. The test `feed_document_gives_the_raw_channel_medium` in `fetch/tests/station.rs` passes (rule E).
4. `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass for the workspace.
   `api/Cargo.toml` gets no HTTP client dependency.

Rule B needs no own test. The crate makes no network read (musicindex ADR 0121), and criterion 4 checks that
`api/Cargo.toml` has no HTTP client.

Visual: none in this repository.

## Changes For The Apps At The Pin

- Rainbrook and Rainbrook for Android: no code change. The song of `track_song_select` gives the group. Open
  Release takes `song.group` from `info_menu_state`. The iPhone Library add takes the group of `trackInfo.song`,
  and the Android Library add takes the group of `PlayInfo.song`. The apps need only the new pin.
- station-import (musicindex-live-publisher): each `SongTags` and `EpisodeTags` literal gets the field
  `is_podcast_group`. The import gives `true` for an item of the group podcast.
- The producer path is ADR 0149 R-PODSEARCH-5 item 5: Liquidsoap gives the frame as the key `podcast group`, the
  state file and the drop file carry `group`, and the publisher copies it into the payload key `group`.

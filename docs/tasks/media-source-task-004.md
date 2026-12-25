# Media Source Task 004: The Group Quality Of The Player

Owners: musicindex ADR 0165 R-SELECT-7 items 1 to 10, R-SELECT-1 items 1 and 5, R-SELECT-2 item 1, R-SELECT-3 item 3
and R-SELECT-5 items 2, 4 and 5. Also ADR 0140 R-STATION-3 item 5 and ADR 0150 R-SOURCEORDER-2 item 6. All are in
musicindex `76eb599`. Read them in `/home/citizen/build/musicindex/docs/adr/`. When this packet and an ADR disagree, the
ADR applies.

## Goal

The crate gives the group Quality, the stored bandwidth of a typed station and the URL that the player gets. The app
reads the playlists, plays the URL and draws the menu.

## Facts

- The app reads the master playlist and gives its text to the crate. The app keeps the maximum bandwidth of its usual
  quality. The iPhone app has the setting High (no maximum), Medium (120,000) and Low (64,000). Android always uses
  120,000.
- `EXT-X-MEDIA` can come after the `EXT-X-STREAM-INF` tag that names its group.
- RFC 8216 section 4.3.4.2.1: when an audio rendition has no `URI`, its sound is in the media playlist of the variant.
- `SourceTrial` ignores a `Failed` input after the first audio. A second try of the same source thus needs its own input.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Master playlist parser | extend | stream/src/hls_master_playlist.rs | It gives only the bandwidth and the URL. |
| Source menu | extend | api/src/player/source_selection.rs | It gives the entries, the labels and the control. |
| Source trial | extend | feed/src/sources.rs | A second try of the same source is missing. |
| Station record | extend | api/src/station.rs | It has the optional value `selectedStream`. |
| Quality state of one play | new | api/src/player/quality.rs | Searched `api/src/player/`, `feed/src/sources.rs` and `stream/src/`. None keeps a selected variant. |

## Work

1. `HlsVariant` also gets `average_bandwidth: Option<i64>`, `height: Option<i64>`, `codecs: Option<String>` and
   `separate_audio: bool`. Use one attribute parser for all attributes. `RESOLUTION=1280x720` gives the height 720.
   - `separate_audio` is `true` when the `AUDIO` group of the variant has an audio rendition with a `URI` and no audio
     rendition without a `URI`.
   - An invalid optional attribute gives `None`. It does not remove the variant.
2. One function in `stream/` gives the playback of a variant: `HlsPlayback` with `url`, `variant` and
   `maximum_bitrate: Option<i64>`. The usual quality and a selection use this function (R-SELECT-7 item 10).
   - With no separate audio, `url` is the URL of the variant, and there is no maximum bitrate. This is the result of
     today.
   - With separate audio, `url` is the URL of the master playlist, and the maximum bitrate is the `BANDWIDTH` of the
     variant.
3. `api/src/player/quality.rs` has the state of one play, with no I/O. Its inputs are the item kind, the stored bandwidth
   and the maximum bandwidth of the usual quality.
   - `playback(master_url, variants)` gives the `HlsPlayback`, or `None` with no variants. The app then plays its URL as
     it does today.
   - `select(variant)` selects a variant. `None` is **Usual quality**.
   - `failed()` tells if the app must try the same source again with the usual quality. It is `true` only when a selected
     or stored variant played and the usual quality is a different variant. After a failure of a selected or stored
     variant, the usual quality applies until the end of the play or a new selection.
   - `source_changed()` ends the selection of a live item or a station from a feed when the listener selects a different
     format. A typed station keeps its value.
   - In the same play, a selection finds the variant with the same bandwidth, height and codecs. When it is not there,
     the bandwidth is the maximum. A stored value is always a maximum (R-SELECT-7 item 7).
   - A track has no quality state.
4. `SourceInput::TrySameSource` starts the current source again and waits for audio. The app sends it after `failed()`
   gives `true` and after a selection in the group Quality. In a trial with no current source, it changes nothing.
5. `source_selection` gets the quality state and the variants as an optional parameter. `SourceSelection` gets
   `quality_title` and `quality_entries`. An entry has the label, the check mark and the variant. The variant is `None`
   for **Usual quality**.
   - The control shows with two or more entries in Formats and Versions, or with quality entries. The current label never
     has the quality.
   - Fewer than two different variants give no quality entries.
6. Labels: R-SELECT-7 item 5. Use the messages `PlayerSourceHeight` and `PlayerSourceBitrate`. Share the functions for
   equal labels, and do not copy them.
   - The bitrate is a whole number of kbps, rounded.
   - The codec has a known name: AAC (`mp4a.40.2`), HE-AAC (`mp4a.40.5`, `mp4a.40.29`), MP3 (`mp4a.40.34`), AC-3, E-AC-3,
     FLAC, Opus, H.264 (`avc1`, `avc3`), HEVC (`hvc1`, `hev1`), AV1 (`av01`) and VP9 (`vp09`). Another codec shows its
     text before the first dot. A variant with a height shows its video codec, and each other variant its audio codec.
7. `StationSource::Typed` gets `selected_bandwidth: Option<i64>` with the stored key `selectedBandwidth`. `StationPlay`
   gives it. The new event `StationEvent::SelectQuality { id, bandwidth: Option<i64> }` stores or removes it.
   - `UpdateTyped` removes the value when one of the two URLs changes, the same as `selectedStream`. A change of the
     selected stream keeps it.
   - An invalid stored value reads as `None` and keeps the list. Use the reader of `selectedStream`.
8. Texts: "Quality" and "Usual quality", in French "Qualité" and "Qualité habituelle". Then run
   `deno run -A search/scripts/write-module-texts.mjs`.
9. Bind all of it in `ffi/`. Correct the Swift and Kotlin runners and add the new cases. Update `stream/README.md`,
   `api/README.md` and `AGENTS.md` where they describe this subject.

## For The Two Apps

- Each app uses the function of work item 2 for each station and live item, with and without a selection.
- **Open check:** each app tests a real video stream with a separate audio playlist before its release. It must have sound
  and a picture with **Usual quality** and with a selected variant.
- Android sets only a maximum audio bitrate today (`PlaybackService.kt`). A video stream also needs the maximum video
  bitrate. The android session confirms this in the Media3 documentation.
- The target duration comes from the media playlist of `HlsPlayback.variant`, also when the player gets the master URL.

## Session Choices, Open For The Operator

1. The bitrate in a label is a whole number, so 140,800 gives "141 kbps".
2. The codec shows as a known name, for example "HE-AAC", and not as the text of the playlist.
3. For a live item or a station from a feed, the selection of a different format ends the selected quality.

## Acceptance criteria (mechanical)

New file `api/cases/player/quality-cases.json`, and more cases in `stream/cases/hls-cases.json`, the source menu file, the
station file and the trial cases of `feed/`. Rust, Swift and Kotlin run them.

1. The mechanical checks for R-SELECT-7 in ADR 0165 and for R-STATION-3 item 5 in ADR 0140.
2. For each existing master playlist case, `HlsPlayback` gives the URL that `select` gives today, and no maximum bitrate.
3. A separate audio playlist gives the master URL and the maximum bitrate, for the usual quality and for a selection. The
   `EXT-X-MEDIA` tag is before the variants in one case and after them in a second case.
4. An audio group with a rendition that has no `URI` gives the media playlist of the variant.
5. A failure before the first audio and a failure after it each give the usual quality of the same source, then the next
   source. The stored value does not change.
6. When the usual quality is the same variant, the next source follows immediately.
7. A failure of a source with no selected variant keeps the stored value for the second stream of the station.
8. One HLS source with two variants shows the control and the label of the source. A track shows no group.
9. A stored `1e400`, a text and a negative number read as no value.
10. A French case gives "Qualité" and "Qualité habituelle".

## Acceptance criteria (visual)

ADR 0165 check 10 belongs to each app.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` and
`deno test -A search/tests/`. The main session runs Swift, Kotlin and Rust 1.93.1. Write comments in Simplified Technical
English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit.

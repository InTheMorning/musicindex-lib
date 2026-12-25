# Stream

`musicindex-stream` gives player metadata, relay display and HLS state.
musicindex ADR 0117 owns the shared client boundary.
The modules name the applicable Rainbrook ADRs.
Research: `research_notes/client-apps/icy-hls-text-move-brief.md` in `../musicindex-research`.

## App boundary

The app supplies the station name as the fallback title and supplies live item lines.
The app owns network calls, timers, stream quality and its maximum bandwidth.
The app runs display waits on its audio clock and returns the wait identifier.

musicindex ADR 0165 R-SELECT-7 owns HLS playback for stations and live items.
`hls_master_playlist::playback` gives the player URL for a variant.
If the audio rendition has its own playlist, the function gives the master URL and the maximum bitrate.
Read `EXT-X-TARGETDURATION` from the media playlist of `HlsPlayback.variant`.

Before release, test a stream with an audio rendition that has its own playlist.
In each app, make sure that the stream has sound and video at the usual quality and at a selected quality.
`musicindex-ffi` exports the subject. `musicindex-wasm` does not export it.

## Known differences from the earlier Swift code

- The crate reads a URL with the WHATWG rules.
- The JSON parser stops at a depth of 128.

## Check

Run `cargo test -p musicindex-stream` from the repository root.

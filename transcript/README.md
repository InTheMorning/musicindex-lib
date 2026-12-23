# Transcripts

`musicindex-transcript` parses transcript formats and writes namespace JSON.
musicindex ADR 0103 and ADR 0104 own the rules.
Research: `research_notes/music-feeds/timed-lyrics.md` in `../musicindex-research`.

## App boundary

The caller supplies the transcript text and uses the resulting cues or namespace JSON.
The tags crate uses the parser for its transcript frames.
No app pins this crate directly at this time.
The crate has no dependency on `id3` or `lofty`.

## Check

Run `cargo test -p musicindex-transcript` from the repository root.

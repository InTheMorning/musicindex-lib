# Feed

`musicindex-feed` parses feeds and selects media sources without network calls.
musicindex ADR 0121, ADR 0124, ADR 0150 and ADR 0161 own the rules.
Research: `research_notes/client-apps/private-feed-parse-brief.md` in `../musicindex-research`.

## App boundary

The app fetches the feed and supplies its text and URL.
`parse_private_feed` gives `is_explicit` for the channel and each item.
An item has the mark if its own explicit flag or its channel flag is set (musicindex ADR 0164 R-EXPLICIT-1).

The app filters candidates for its playable types and tries sources in sequence.
Stored records keep `audioURL` for older app versions.
A stored record without `candidates` reads as one candidate from `audioURL`.
The cover address has a JavaScript module and an FFI export, but no WebAssembly export.

## Checks

Run `cargo test -p musicindex-feed` from the repository root.
Run `node --test feed/tests/cover_address_module.test.mjs`.

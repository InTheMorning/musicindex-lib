# Feed

`musicindex-feed` parses feeds and selects media sources without network calls.
musicindex ADR 0121, ADR 0124, ADR 0150 and ADR 0161 own the rules.
Research: `research_notes/client-apps/private-feed-parse-brief.md` in `../musicindex-research`.

## App boundary

The app fetches the feed and supplies its text and URL.
The app filters candidates for its playable types and tries sources in sequence.
Stored records keep `audioURL` for older app versions.
A stored record without `candidates` reads as one candidate from `audioURL`.
The cover address has a JavaScript module and an FFI export, but no WebAssembly export.

## Checks

Run `cargo test -p musicindex-feed` from the repository root.
Run `node --test feed/tests/cover_address_module.test.mjs`.

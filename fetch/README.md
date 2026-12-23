# Feed fetch

`musicindex-fetch` reads feeds, resolves remote items and downloads enclosures.
musicindex ADR 0092, ADR 0136 and ADR 0150 own the rules.
Research: `research_notes/music-feeds/station-import-request.md` in `../musicindex-research`.

## App boundary

The app supplies reader and download settings and uses the resolved data.
The reader applies host limits to each redirect hop.
Internal address settings are for tests and local tools.
The feed parser and image selection come from `musicindex-feed`.

## Check

Run `cargo test -p musicindex-fetch` from the repository root.

# Fetch guard

`musicindex-fetch-guard` checks addresses and fetches URLs with guarded redirects.
musicindex ADR 0104, ADR 0161 and Stophammer ADR 0054 own the rules.
Research: `research_notes/music-feeds/timed-lyrics.md` in `../musicindex-research`.

## App boundary

The `fetch` feature is on by default. The app can turn it off for address checks only.
The cover runner follows redirects when it uses the single-hop request.
The `test-support` feature permits a test to accept an address.
Only a development dependency enables that feature.

## Check

Run `cargo test -p musicindex-fetch-guard` from the repository root.

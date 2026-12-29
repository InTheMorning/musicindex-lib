# Feed Task 008: A Common Incorrect MP3 Type Is MP3

Owner: musicindex ADR 0150 R-SOURCEORDER-1 item 3.
Orchestrator recommendation, 2026-12-29: accept common incorrect type values at the one place that compares the type.
Defect: a feed gives `type="mp3"` for three tracks. The apps give a list of types that they play, and the crate removed these candidates.

## Goal

A candidate with a common different name for the MP3 type obeys the same rule as `audio/mpeg`.

## Rules For The Delegate

- Read `AGENTS.md` and `/home/citizen/.agents/skills/asd-ste100/SKILL.md`. Write all comments in Simplified Technical English.
- Change only `feed/`. Do not commit. A second delegate works in `api/` and `ffi/` at the same time.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Type comparison | extend | `feed/src/sources.rs` | `can_play` is the only comparison, and all callers use it. |
| Cases | extend | `feed/cases/media-source-cases.json` | The Rust, Swift and Kotlin runners read it. |

## Change

1. In `can_play`, compare a canonical type on the two sides. These names, with no letter case and no parameters, are `audio/mpeg`:
   `mp3`, `audio/mp3`, `audio/x-mp3`, `audio/mpeg3`, `audio/x-mpeg-3`, `audio/x-mpeg` and `audio/mpg`. Each other type stays as it is.
2. An allowed group such as `audio/*` uses the canonical type of the candidate, so it accepts `mp3`.
3. The candidate keeps the type text of the feed. An empty or absent type continues to stay in its position.
4. `media_kind` does not change.
5. The doc comments of `can_play` and `filter_candidates` give the rule in one line.

## Cases

Add to the keys for candidates and for filters: the type `mp3` with the list `audio/mpeg`; `MP3; x=1` with the list `audio/mpeg`;
`audio/x-mp3` with the list `audio/mpeg`; `audio/mpeg` with the list `audio/mp3`; `mp3` with the list `audio/*`; `mp3` with the list
`audio/flac` (removed); and an unknown type with no slash, for example `pdf`, with the list `audio/mpeg` (removed).
Add an empty type if no present case has it. Do not change the present cases.

## Checks

In `feed/`: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`. There is no visual criterion.

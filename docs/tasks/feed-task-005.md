# Feed Task 005: The Default Alternate Enclosure Of A Parsed Feed

Owner: musicindex ADR 0150 R-SOURCEORDER-1 item 1 and R-SOURCEORDER-3 item 3. The orchestrator session sent the
request on 2026-12-22.

Status: done.

## Goal

An alternate enclosure with `default="true"` in a parsed feed comes before the enclosure of the item.

## Decisions

1. The three crates `feed`, `fetch` and `api` pin stophammer-parser `7c4898d`. The main session changed the pins and
   `Cargo.lock`. Do not change them again.
2. `ItemMedia::from_enclosures` in `feed/src/sources.rs` sets `AlternateInput.default` from `is_default` of the parser.
3. The parser now gives each source as `IngestAlternateSource`. `AlternateInput.sources` stays a list of texts and takes
   the `uri` of each source. With no source, it takes `url`, as before.
4. Remove the sentence about the revision `af314fb` from the doc comment of `from_enclosures`. Write no text about an
   older parser there.
5. `classify` of the parser now gives `MediumClass::Person`. `FeedRowKind::of` in `api/src/recent_feeds.rs` gives
   `Self::Other` for it. This is the result before the change.
6. `track_mp3_url` and `ResolvedItem::mp3_url` do not change.

## Cases

- In `feed/cases/private-feed-cases.json`, add one case at the end. Keep each other line of the file. The case has the
  fields of the other cases:
  - `name`: "a default alternate enclosure comes before the enclosure"
  - `owner`: "musicindex ADR 0150 R-SOURCEORDER-1 item 1", and `source`: "feed task 005"
  - One item with an `audio/mpeg` enclosure with a `length`, then an `audio/ogg` alternate with no `default`, then an
    `audio/flac` alternate with `default="true"` and two `podcast:source` elements.
  - The expected candidates are `default_alternate`-kind FLAC with its two sources, then the enclosure, then the Ogg
    alternate. Read the text form of the kind in the runners. The expected `url` is the first FLAC source, and `bytes`
    is null.
- In `parsed_track_media` of `feed/tests/media_sources.rs`, the first alternate now has `default` true, and the second
  one has false. Also compare the sequence of the kinds that `media_candidates` gives with `PlayableTypes::Any`.
- In `a_resolved_item_gives_its_alternate_enclosures` of `fetch/tests/station.rs`, compare the `uri` of each source with
  the same two expected texts.

## Files

- Change: `feed/src/sources.rs`, `api/src/recent_feeds.rs`, `feed/cases/private-feed-cases.json`,
  `feed/tests/media_sources.rs` and `fetch/tests/station.rs`.
- Do not change `AGENTS.md`, the task files, the `Cargo` files, `ffi/` or `.claude/`. If a runner must change, stop and
  report it.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Candidate sequence | reuse | feed/src/sources.rs | `media_candidates` already puts a default alternate first. |
| Parser read | extend | feed/src/sources.rs | `from_enclosures` takes one more field of the parser. |
| Private feed cases | extend | feed/cases/private-feed-cases.json | The Rust, Swift and Kotlin runners read feed text from it. |

## Checks

- `cargo fmt --all -- --check`
- `cargo clippy -p musicindex-feed -p musicindex-fetch -p musicindex-api --all-targets -- -D warnings`
- `cargo test -p musicindex-feed -p musicindex-fetch`
- The main session writes the notices file and runs the full gate with the Swift and Kotlin runners.
- Put large temporary files in `target/`, not in `/tmp`. Delete your temporary files at the end.
- Do not commit. Write prose in ASD-STE100 (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).

## Open

1. A `podcast:source` can have its own `contentType`, and the parser now gives it. `MediaCandidate` has one MIME type for
   all its sources, and musicindex ADR 0150 has no rule for a different type of one source. The crate ignores the value.
2. Closed on 2026-12-22. `index_item_media` in `api/src/station.rs` reads `is_default` and each source of the index
   (musicindex ADR 0150 R-SOURCEORDER-3 item 3). An index answer with no `sources` gives one source from `url`. The case
   is in `api/cases/feed-page-cases.json`.

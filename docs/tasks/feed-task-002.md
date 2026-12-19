# Feed Task 002: The Order Of The Media Sources Of An Item

Owner: musicindex ADR 0150 R-SOURCEORDER-1 to R-SOURCEORDER-3
(`~/build/musicindex/docs/adr/0150-a-client-tries-each-media-source-and-each-live-value-in-order.md`). The form of
the code is musicindex ADR 0121: no network call, no clock and a step function.

Source: a message from the orchestrator session on 2026-12-18. The evidence is
`research_notes/alternate-sources/README.md` in `~/build/musicindex-research`.

Status: done.

## Goal

The crate gives one ordered list of the media candidates of an item, and a step function that gives the next source
after a failure. HitIt, the publisher station import, Rainbrook and Rainbrook for Android then use this one rule.

## Rules For The Delegate

- Read `/home/citizen/.agents/skills/asd-ste100/SKILL.md` and write each doc comment and each case text in STE.
- Do not commit. Leave the change in the working tree.
- Change only the files in "Files". Do not change `AGENTS.md`, `relay-client/`, `ffi/src/relay.rs` or the relay
  runners. A different run changes them at the same time.
- Put temporary files in `$TMPDIR` and delete them at the end. Use `target/` for build output.
- Keep each public function that exists now, with the same signature and the same result. The callers in HitIt and
  the publisher move later.

## Files

- Read: the ADR above, `fetch/src/resolve.rs`, `feed/src/lib.rs`, `feed/src/private.rs`, `ffi/src/feed.rs`,
  `api/src/station.rs` (function `feed_station_state`), `ffi/tests/swift/feed/main.swift`,
  `ffi/tests/kotlin/feed/FeedCases.kt`, `ffi/tests/swift/run.sh`, `ffi/tests/kotlin/run.sh`, and the type
  `IngestAlternateEnclosure` of stophammer-parser at rev `af314fb` (in `~/.cargo/git/checkouts/`).
- Change: `feed/src/sources.rs` (new), `feed/src/lib.rs`, `feed/tests/media_sources.rs` (new),
  `feed/cases/media-source-cases.json` (new), `fetch/src/resolve.rs`, `fetch/src/lib.rs`, `api/src/station.rs`,
  `ffi/src/feed.rs`, `ffi/tests/swift/feed/main.swift`, `ffi/tests/kotlin/feed/FeedCases.kt`, and the two
  `run.sh` files only if a new case file needs a new path there.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| MP3 choice | extend | fetch/src/resolve.rs | `ResolvedItem::candidates` and `track_candidates` give the new order. `track_mp3_url` stays for the current callers. |
| Feed crate | extend | feed/src/lib.rs | The order has no network call, so it goes in `musicindex-feed`, which the binding already uses. |
| Station streams | extend | api/src/station.rs | `feed_station_state` gives its streams in the same order. |
| Feed binding | extend | ffi/src/feed.rs | The binding exports the order and the step function. |
| Feed runners | extend | ffi/tests/swift/feed/main.swift | The Swift and Kotlin runners read the new case file. |

## Design

### Placement

The order and the step function go in the new module `feed/src/sources.rs` of `musicindex-feed`. That crate has no
network call, and `musicindex-ffi` already depends on it. `musicindex-fetch` has `reqwest`, so the binding cannot use
it. `fetch/src/resolve.rs` gives the parsed feed form of the input and calls the module (R-SOURCEORDER-3 item 1).

### Input

```rust
pub struct EnclosureInput { pub url: String, pub mime_type: Option<String> }
pub struct AlternateInput {
    pub mime_type: Option<String>,
    pub sources: Vec<String>,   // each `podcast:source` uri, in feed order
    pub rel: Option<String>,
    pub default: bool,          // `default="true"`
}
pub struct ItemMedia { pub enclosure: Option<EnclosureInput>, pub alternates: Vec<AlternateInput> } // feed order
pub enum PlayableTypes { Any, Only(Vec<String>) }
```

- `ItemMedia::from_track(&IngestTrackData<R>)` in `feed/src/sources.rs`: the alternates in the order of `position`.
  The sources are `sources` of the parser, or `[url]` when `sources` is empty. `default` is `false`, because the
  parser at rev `af314fb` does not read the attribute (R-SOURCEORDER-3 item 3).
- The index form (Stophammer ADR 0120) has one `url` for each alternate and no `default` field. `api/src/station.rs`
  makes an `ItemMedia` from a `LiveItemResponse` with `sources: vec![url]` and `default: false`.

### `media_candidates(item, playable) -> Vec<MediaCandidate>` (R-SOURCEORDER-1)

```rust
pub enum CandidateKind { DefaultAlternate, Enclosure, Alternate }
pub struct MediaCandidate { pub kind: CandidateKind, pub mime_type: Option<String>, pub sources: Vec<String> }
```

1. The order is each alternate with `default` in feed order, then the enclosure, then each other alternate whose
   `rel` is absent, empty or `default` (no letter case, trimmed), in feed order. An alternate with another `rel` is
   not a candidate, also when it has `default`.
2. A type compares with no letter case, with no white space at its ends, and with no parameters after `;`.
   `PlayableTypes::Only` removes each candidate whose type is not in the list. It also removes a candidate with no
   type or an empty type. `PlayableTypes::Any` keeps each type and no type.
3. A source is trimmed. Only a source whose scheme is `http` or `https` (no letter case) and that has a text after
   `://` stays. Each URL stays one time for the item: a later copy is removed from each later candidate.
4. A candidate with no source left is removed.
5. `MediaCandidate.mime_type` keeps the text of the feed.

### `SourceTrial` (R-SOURCEORDER-2)

```rust
pub const NO_AUDIO_SECONDS: u32 = 15;
pub enum SourceFailure { Http { status: u16 }, Transport, Refused, Undecodable, NoAudio }
pub enum SourceInput { Start, Failed(SourceFailure), AudioStarted }
pub enum SourceAction {
    Try { candidate: u32, source: u32, url: String, mime_type: Option<String>, no_audio_seconds: u32 },
    LoadError { last: Option<SourceFailure> },
    Keep,
}
pub struct SourceTrial { /* candidates, position, phase */ }
impl SourceTrial { pub fn new(candidates: Vec<MediaCandidate>) -> Self; pub fn step(&mut self, input: SourceInput) -> SourceAction }
```

1. `Start` in the first phase gives `Try` for the first source of the first candidate. With no candidate it gives
   `LoadError { last: None }`.
2. `Failed` while the trial waits for audio gives `Try` for the next source of the candidate, else the first source
   of the next candidate. After the last source it gives `LoadError { last: Some(failure) }`.
3. `AudioStarted` while the trial waits for audio gives `Keep`, and the trial is then playing.
4. `Failed` while the trial plays gives `Keep`. The player keeps its own recovery (R-SOURCEORDER-2 item 4).
5. Each other input gives `Keep`. Each input after a `LoadError` gives `Keep`.
6. The app starts a timer of `no_audio_seconds` for each `Try`, and sends `Failed(NoAudio)` when the timer ends
   before the first audio. The crate has no clock.
7. A download uses the same type: the app sends `AudioStarted` when the first bytes come.

### `fetch/src/resolve.rs`

- `ResolvedItem::candidates(&self, playable: &PlayableTypes) -> Vec<MediaCandidate>`.
- `track_candidates(track: &IngestTrackData<R>, playable: &PlayableTypes) -> Vec<MediaCandidate>`.
- `track_mp3_url` and `ResolvedItem::mp3_url` stay with the same result. Add one doc line to each: "HitIt and the
  publisher move to `track_candidates` (musicindex ADR 0150 R-SOURCEORDER-3)". `fetch/src/lib.rs` exports the new
  names and the types of `musicindex_feed` that they use.

### `api/src/station.rs`

`feed_station_state` gives its `streams` from `media_candidates(…, &PlayableTypes::Any)`: each source of each
candidate, in order. Run `cargo test -p musicindex-api` and keep each station case. If a case gives a different
result, stop and report the case. Do not change the expected value.

### Binding `ffi/src/feed.rs`

- Records `MediaEnclosureInput`, `MediaAlternateInput`, `ItemMedia`, `MediaCandidate`, enum
  `MediaCandidateKind`.
- `media_candidates(item: ItemMedia, playable_types: Option<Vec<String>>) -> Vec<MediaCandidate>`. `None` is
  `PlayableTypes::Any`.
- Enum `SourceFailure` (variant `Http { status: u16 }`), enum `SourceInput`, enum `SourceAction`, constant function
  `no_audio_seconds() -> u32`.
- Object `SourceTrial` with the constructor `new(candidates: Vec<MediaCandidate>)` and the method
  `step(input: SourceInput) -> SourceAction`. Keep the state in a `Mutex`, and use the value of a poisoned mutex, as
  `ffi/src/relay.rs` does (musicindex ADR 0121 R-IO-3).
- Each binding function only changes the types.

### Case file `feed/cases/media-source-cases.json`

Top-level fields `owner`, `source`, `format`, and the sections `candidates` and `trials`. Each case has `name`,
`owner` (for example "musicindex ADR 0150 R-SOURCEORDER-1 item 1") and `source` ("feed task 002"). A candidates case
gives `item`, `playable_types` (an array, or null for any type) and `expected` (the candidates). A trials case gives
`candidates` and `steps`, each with `input` and `expected` (the action).

The candidates section has at least these cases (ADR 0150 §How This Decision Is Checked):

1. An item with a `default` alternate: the default alternate first, then the enclosure, then the other alternate.
2. An item with no `default` alternate: the enclosure first.
3. An alternate with `rel="instrumental"` is not a candidate. `rel="default"` is a candidate.
4. An alternate with an `ipfs://` source and an `https` source keeps only the `https` source. An alternate with only
   an `ipfs://` source is not a candidate.
5. A type that the caller cannot play is removed. A type with other letter case and a parameter, for example
   `Audio/MPEG; codecs=mp3`, stays.
6. The same URL in the enclosure and in an alternate stays only in the first candidate.
7. `playable_types` null keeps a candidate with no type.

The trials section has at least these cases:

1. One case for each failure kind (`http` with status 404, `transport`, `refused`, `undecodable`, `no_audio`): the
   next source of the candidate, then the first source of the next candidate.
2. The last source fails: `load_error` with that failure.
3. No candidate: `start` gives `load_error` with `last` null.
4. A failure after `audio_started` gives `keep`.

`feed/tests/media_sources.rs` runs the file and checks that each case has `name`, `owner` and `source`. The Swift and
Kotlin runners also run it through the binding.

## Acceptance criteria

Mechanical:

1. The case file has the cases above, and the Rust, Swift and Kotlin runners pass on it.
2. `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and
   `cargo test --workspace` pass.
3. `bash ffi/tests/swift/run.sh` and `bash ffi/tests/kotlin/run.sh` pass. The Kotlin script downloads tools from
   `repo1.maven.org` on the first run.
4. `scripts/check-rust-version.sh` passes.
5. `track_mp3_url` and `ResolvedItem::mp3_url` give the same result as before: `cargo test -p musicindex-fetch`
   passes with no change to `fetch/tests/station.rs`.

Visual: none. Rainbrook and Rainbrook for Android own the test with a first source that gives 404.

## Open

1. stophammer-parser does not read `default`. When the parser reads it, `ItemMedia::from_track` sets it.
2. `track_mp3_url` and `ResolvedItem::mp3_url` stay until HitIt and the publisher use `track_candidates`. Then the
   crate deletes them.

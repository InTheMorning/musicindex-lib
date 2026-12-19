# Feed Task 003: Each Playable Record Carries Its Media Candidates

Owner: musicindex ADR 0150 R-SOURCEORDER-1 item 3, R-SOURCEORDER-2 item 5 and R-SOURCEORDER-3 items 4 and 5
(`~/build/musicindex/docs/adr/0150-a-client-tries-each-media-source-and-each-live-value-in-order.md`, the revision
of 2026-12-19 in the working tree of that repository). The form of the code is musicindex ADR 0121: no network
call, no clock and no panic.

Source: a message from the orchestrator session on 2026-12-19. Rainbrook and Rainbrook for Android found that
`SourceTrial` gets only one source, because each record has one audio URL.

Status: done.

## Goal

Each crate record that gives an app a playable item carries the media candidates of that item. An app gives these
candidates to `SourceTrial`. The crate has one choice rule for an enclosure: `media_candidates`.

## Rules For The Delegate

- Read `/home/citizen/.agents/skills/asd-ste100/SKILL.md` and write each doc comment and each case text in STE.
- Do not commit. Leave the change in the working tree.
- Change only the files in "Files". Do not change `AGENTS.md`, `relay-client/`, `ffi/src/relay.rs` or the relay
  runners.
- Use `CARGO_BUILD_JOBS=4` for each cargo, Swift and Kotlin build. Do not set `CARGO_TARGET_DIR`. Build one
  thing at a time.
- Put temporary files in `$TMPDIR` and delete them at the end. `/tmp` is a RAM disk. Use `target/` for build
  output.
- Extend `media_candidates`, `ItemMedia` and `MediaCandidate` in `feed/src/sources.rs`. Do not write a second
  choice rule or a changed copy of them.
- Do not change the pin of `stophammer-parser`. It stays at `af314fb`.
- If a step below is not possible as written, stop that step and report it. Do not select a different design.

## Files

- Read: the ADR above, `feed/src/sources.rs`, `feed/src/private.rs`, `api/src/feed_page.rs`,
  `api/src/player/queue.rs`, `api/src/download/queue.rs`, `api/src/download/model.rs`,
  `api/src/download/playback.rs`, `api/src/library/stored.rs`, `api/src/library/add.rs`,
  `api/src/library/private_feed.rs`, `api/src/live_tab.rs`, `api/src/station.rs`, `api/src/generated.rs`
  (`TrackResponse`, `SourceItemEnclosureResponse`, `LiveItemAlternateEnclosureResponse`), `ffi/src/feed.rs`,
  `ffi/src/api.rs`, `ffi/src/player.rs`, `ffi/src/library.rs`, `ffi/src/download.rs`, `ffi/src/station.rs`, and
  the include branch of `source_enclosures` in `~/build/stophammer/src/query.rs` (read only).
- Change: the Rust files above in `feed/`, `api/` and `ffi/`, `feed/Cargo.toml` (serde), a new file
  `api/src/media.rs` if the shared index builder needs one, the case files and runners that read or write a
  changed field (`feed/cases/`, `api/cases/`, `api/tests/`, `feed/tests/`, `ffi/tests/swift/*/main.swift`,
  `ffi/tests/kotlin/*/*.kt`), and the two `run.sh` files only if a new case file needs a new path there.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Candidate order | extend | feed/src/sources.rs | `media_candidates` keeps a candidate with no type and reads a `type/*` entry. `MediaCandidate` gets a stored form. |
| Index item media | extend | api/src/station.rs | The `ItemMedia` builder of `feed_station_state` moves to one function that the station, the live tab and the feed page use. |
| Private feed item | extend | feed/src/private.rs | `audio_enclosure` uses `media_candidates` and deletes its own choice rule. |
| Feed page item | extend | api/src/feed_page.rs | `FeedPageItem` carries the candidates. |
| Queue item | extend | api/src/player/queue.rs | `QueueItem` carries the candidates. |
| Library track | extend | api/src/library/stored.rs | `LibraryTrack` carries the candidates in the library file. |
| Download job | extend | api/src/download/queue.rs | `DownloadJob` carries the candidates, and the queue tries each source. |
| Playback source | extend | api/src/download/playback.rs | `PlaybackSource::Stream` carries the candidates. |
| Live tab row | extend | api/src/live_tab.rs | `LiveTabRow` carries the candidates. |
| Station state | extend | api/src/station.rs | `FeedStationState`, `StationRow` and `StationPlay` carry candidates in place of `streams`. |
| Bindings | extend | ffi/src/feed.rs | The binding records mirror each new field with the binding type `MediaCandidate`. |

## Design

### 1. `feed/src/sources.rs`

1. **A candidate with no media type stays** (R-SOURCEORDER-1 item 3). `PlayableTypes::Only` keeps a candidate with
   no type or an empty type in its position. It removes only a candidate with a type that is not in the list. This
   changes rule 2 of feed task 002. Change the expected value of each case of `media-source-cases.json` that the
   rule changes, and give the case the owner "musicindex ADR 0150 R-SOURCEORDER-1 item 3".
2. **A type range.** An entry of `PlayableTypes::Only` that ends with `/*`, for example `audio/*`, accepts each
   type with that first part, with no letter case. The private feed uses it (step 3).
3. **A stored form.** `MediaCandidate` and `CandidateKind` get `Serialize` and `Deserialize`. The JSON form is
   `{"kind": "defaultAlternate" | "enclosure" | "alternate", "mimeType": text or null, "sources": [text]}`. A
   missing `mimeType` reads as null.
4. **One candidate from one URL.** `MediaCandidate::from_url(url: &str) -> Option<MediaCandidate>` gives one
   `Enclosure` candidate with no type and that one source. It uses the same source check as `media_candidates`
   (trim, `http` or `https`). The old stored records use it (step 5).

### 2. One builder for the index item

Move the `ItemMedia` builder of `feed_station_state` to one function, for example
`index_item_media(enclosure_url, enclosure_type, alternates)` in `api/src/media.rs`. It sorts the alternates by
`position`, and gives each alternate one source (`url`) and `default: false` (R-SOURCEORDER-3 item 3). The station,
the live tab and the feed page use this function. Write a second small function only for a different input type,
and let it call the first.

### 3. Private feed (`feed/src/private.rs`)

1. `audio_enclosure` deletes its own choice rule. It calls
   `media_candidates(&ItemMedia::from_track(track), &PlayableTypes::Only(vec!["audio/*".into()]))`.
2. `AudioEnclosure` gets `candidates: Vec<MediaCandidate>`. `url` is the first source of the first candidate, and
   `mime_type` is the type of the first candidate. `bytes` is `track.enclosure_bytes` when the first candidate is
   the enclosure, else `None`.
3. With no candidate, the result is the error `NoAudioEnclosure`, as now (musicindex ADR 0124 R-PRIVATE-5).
4. A private item with an enclosure with no type now has a candidate. Record each private feed case whose expected
   value changes, and give it the owner "musicindex ADR 0150 R-SOURCEORDER-1 item 3".

### 4. The records

Each record below gets `candidates: Vec<MediaCandidate>`. Each record keeps its current audio URL field, with the
value of the first source of the first candidate. The apps read the candidates. The URL field stays only for the
files that older app versions read and write.

| Record | Crate location | Candidates from |
| --- | --- | --- |
| `FeedPageItem` | api/src/feed_page.rs | The track: `enclosure_url`, `enclosure_type`, and each entry of `source_enclosures` with `is_primary` false and a `url` (step 2). |
| `FeedPageLibraryTrack` | api/src/feed_page.rs, ffi/src/api.rs | The `FeedPageItem`. |
| `QueueItem` | api/src/player/queue.rs | The `FeedPageItem`. |
| `LibraryTrack` | api/src/library/stored.rs | The feed page track, or the private item (`api/src/library/private_feed.rs`). |
| `DownloadJob` | api/src/download/queue.rs | The `LibraryTrack`. |
| `PlaybackSource::Stream` | api/src/download/playback.rs | The `QueueItem`. |
| `LiveTabRow` | api/src/live_tab.rs | The live item: `enclosure_url`, `enclosure_type` and `alternate_enclosures` (step 2). |
| `PrivateItem` | feed/src/private.rs | Step 3. |

1. **Feed page.** The feed page reads each track with `/v1/feeds/{feed}/tracks/{track}` or `/v1/track-batch`. In
   stophammer, both routes call `read_feed_track`, and that function gives the query to `build_track_response`. That
   function reads `TRACK_INCLUDES`, which contains `source_enclosures` (`~/build/stophammer/src/query.rs` lines 671,
   3325 and 4560). Add `include=source_enclosures` to the track request and to the batch request of the feed page.
   Do not add a request.

   Change each case of the feed page whose expected request URL changes.
2. **The item is playable** when it has one candidate or more. Each place that tests the audio URL now (for example
   the `http` or `https` test of the feed page) tests the candidates.
3. **Stored records** (`LibraryTrack`, `QueueItem`, `DownloadJob`, and each other record in a stored file). The field
   is `candidates` with `#[serde(default)]`. A record that has no `candidates` field, or an empty list, reads as
   `MediaCandidate::from_url(audio URL)`. If that gives no candidate, the record reads as now. A write always
   writes the candidates. Give a case that reads a stored file of the current form with no `candidates` field.
4. **`PlaybackSource::Stream`** carries `candidates` in place of `audio_url`.
5. **Station.** `FeedStationState`, `StationRow` and `StationPlay` carry `candidates: Vec<MediaCandidate>` in place of
   `streams: Vec<String>`. The typed station literals near `api/src/station.rs` lines 859 and 917 use
   `MediaCandidate::from_url` for each stream. The state is `OffAir` when the list has no candidate, as now.

### 5. Download order (R-SOURCEORDER-2 item 5)

1. `DownloadJob` gets `source: u32` with `#[serde(default)]`. It is the index of the current source in the flat list
   of the sources of all candidates, in order.
2. The effect `StartDownload` gives the job with its audio URL field set to the current source. The host limit uses
   that URL.
3. `Completed` with `Failed`:
   - With status 429, the current rule applies, with the same source.
   - With each other failure, the job moves to the next source if it has one. The job then starts again at the
     front of the queue. The failure count of the job does not change.
   - After the last source, the current failure rule applies, and `source` goes back to 0.
4. A download cases file gives a job with two sources: the first source fails with 404, then the next
   `StartDownload` gives the second source.

### 6. Bindings

1. Each binding record above gets the field `candidates: Vec<MediaCandidate>` with the binding type of
   `ffi/src/feed.rs`. Do not make a second binding type.
2. `ResolvedItem::candidates` and `track_candidates` are in `musicindex-fetch`, which has `reqwest`, so the binding
   cannot export them. Do not export them. The binding function `media_candidates` already gives the same result
   from an `ItemMedia`.

### 7. Tests

1. For each record of section 4, and for the station state, row and play item: a test with an item with one
   alternate gives two sources in the candidates (R-SOURCEORDER-3 item 4, "How This Decision Is Checked").
2. A test keeps a candidate with no media type with `PlayableTypes::Only` (R-SOURCEORDER-1 item 3).
3. Each existing case keeps its expected value, except where this task changes the field. Add `candidates` to an
   expected value only where the record now has it. Do not change any other expected value. If a case gives a
   different result for another reason, stop and report the case.
4. The Swift and Kotlin runners compare the new fields.

## Acceptance criteria

Mechanical:

1. The tests of section 7 exist, and the Rust, Swift and Kotlin runners pass.
2. `feed/src/private.rs` has no choice rule of its own: `audio_enclosure` calls `media_candidates`, and
   `alternate_audio_enclosure` is deleted.
3. `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and
   `cargo test --workspace` pass.
4. `bash ffi/tests/swift/run.sh` and `bash ffi/tests/kotlin/run.sh` pass.
5. `scripts/check-rust-version.sh` passes.
6. A case reads a library file of the current form with no `candidates` field and gives one candidate from the audio
   URL.

Visual: none. Rainbrook and Rainbrook for Android own the test with a first source that gives 404.

## Main Session Choices

1. Each record keeps its audio URL field, with the first source, and adds the candidates. An older app version reads
   the same library, queue and download files. The orchestrator can remove the field later.
2. The binding does not export `track_candidates` and `ResolvedItem::candidates`, because `musicindex-fetch` has
   `reqwest`. The binding `media_candidates` gives the same order.
3. The private feed keeps its audio rule through the type range `audio/*` of `media_candidates`.
4. Review correction: the feed page parses each source with `Url::parse`, as before this task (musicindex ADR 0125
   R-VIEW-4). Thus `HTTPS://Audio.Example/a b.mp3` gives `https://audio.example/a%20b.mp3`. The case
   `audio-url-normalized` keeps its old expected value. The station keeps the source text, as its cases require.
5. The binding `PrivateFeedEnclosure.mime_type` is now optional, because a candidate with no MIME type stays.

## Open

1. stophammer-parser `7c4898d` reads `default`. When the operator pushes it, the pin moves and
   `ItemMedia::from_track` sets `default`.

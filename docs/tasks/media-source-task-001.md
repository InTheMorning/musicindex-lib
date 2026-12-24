# Media Source Task 001: The Source Selection Of The Player

This task gives the phone apps the data and the functions for video and for the source selection of the player.

The owner is musicindex ADR 0165
(`/home/citizen/build/musicindex/docs/adr/0165-the-phone-apps-show-video-and-let-the-listener-select-a-source.md`),
R-SELECT-1 to R-SELECT-5, at musicindex `00cc38b` or later. Read it first. Musicindex ADR 0150 R-SOURCEORDER-1 to
R-SOURCEORDER-3 owns the order and the failure rule. Musicindex ADR 0162 owns the texts. The code of explicit
task 003 is complete and can be in the working tree with no commit. Build on it, and do not change its result.

## Terms

- A **format** is a candidate of R-SOURCEORDER-1: the same content as audio, as video or in a different quality.
- A **version** is an alternate with another `rel` value, for example `instrumental`. It is different content.

## Operator choices

The record owns the label rules and the source line. These choices are from this session, and the operator can change
them:

- A version is in its own list, `versions`, and never in `candidates`. Thus a source trial, a download, HitIt and the
  publisher get no version by accident.
- A downloaded file gives no current entry (open point 7 of the record).

## Work

1. `feed/src/sources.rs`:
   - `AlternateInput` and `MediaCandidate` get `title`, `bitrate`, `height`, `lang`, `codecs` and `rel`. Each is
     optional. In JSON, a missing key gives `None`, and `None` writes no key. The JSON of an old record does not change.
   - `media_versions(item, playable)` gives the alternates with another `rel` value, in feed order. It uses the same
     type test and the same URL test as `media_candidates`. A URL that a candidate has does not occur in a version.
     `CandidateKind` of a version is `Alternate`. Do not add an enum value, because an old app could not read it.
   - `MediaKind` is `Audio` or `Video`. `MediaCandidate::media_kind()` gives it with the four facts of R-SELECT-2 item
     2, in their sequence. The video codecs are `avc1`, `avc3`, `hvc1`, `hev1`, `dvh1`, `dvhe`, `vp8`, `vp08`, `vp9`,
     `vp09`, `av01` and `mp4v`. The video extensions are `.mp4`, `.m4v`, `.mov`, `.webm` and `.mkv`, before a query or a
     fragment.
   - `SourceAction::Try` gets `media_kind`.
   - `selected_candidates(candidates, selected)` gives the selected candidate first and then each other candidate in
     its order. The selected candidate occurs one time.
2. Each record with `candidates` that a player reads gets `versions`: `FeedPageItem`, `FeedPageLibraryTrack`,
   `LibraryTrack`, `QueueItem`, `LiveTabRow`, `FeedStationState`, `StationRow`, `StationPlay` and `AudioEnclosure`.
   A stored record uses an empty list for a missing key and writes no key for an empty list. `DownloadJob` and
   `PlaybackSource` do not get it. The index reads in `api/src/feed_page.rs` and `api/src/station.rs` give all the new
   fields, and `ItemMedia::from_enclosures` also gives them. A private feed keeps its test for audio types.
3. `track_value_url` in `api/src/boost/track_value.rs` also asks for `source_enclosures` in the two groups. A new
   function `read_track_media(bytes) -> Option<TrackMedia>` gives the `candidates` and the `versions` of the same
   answer. Use the function of `feed_page.rs` that makes the candidates of a track, and do not copy it. Thus the read of
   a play also gives the selection list of an item from a list row (R-SELECT-2 item 5). A fault in one part of the
   answer does not remove the other part.
4. New module `api/src/player/source_selection.rs`:
   - `SelectionItem` is `Track`, `LiveItem` or `TypedStation`.
   - `source_selection(item, candidates, versions, playable, current_url, language) -> SourceSelection`.
   - `SourceSelection` has `entries: Vec<SourceEntry>`, `shows_control: bool`, `current_label: Option<String>`,
     `formats_title: String` and `versions_title: String`. `shows_control` is `false` for fewer than two entries, and
     `current_label` is then `None`.
   - `SourceEntry` has `group` (`Format` or `Version`), `kind`, `label`, `is_current` and `candidate`.
   - The formats are first, then the versions, each in the order of R-SELECT-1. An entry that the app cannot play does
     not show. A `TypedStation` has no entry.
   - `is_current` is `true` for the entry that has `current_url` in its sources. With no `current_url`, for example for
     a downloaded file, no entry has the mark and `current_label` is `None`.
   - `selection_start(item, group, position) -> Option<f64>` gives the start of R-SELECT-3 item 2: `position` for a
     format, `0` for a version, and `None` for a live item, which starts at its live position.
5. The label follows R-SELECT-2 item 3, with " · " between its parts. An equal label gets the next part of the record,
   only for the entries that are equal, until the labels are different. For example, two MP3 files get
   "Audio · MP3 · 320 kbps" and "Audio · MP3 · 128 kbps". The number is the last step: the second equal entry gets
   " (2)", and the third gets " (3)". An entry with no value for a part keeps its label for that step.
6. The format names are MP3, M4A, AAC, Opus, Ogg, FLAC, WAV, WebM, MP4, M4V, MOV and HLS. The type gives the name. With
   no usable type, the extension of the path of the first source gives it. `bitrate` is in bits each second. Do not show
   a height or a bitrate of 0 or less.
7. Add the messages to `language/texts/en.ftl`. The French file gets no text.
8. `ffi`: the fields, the functions `media_versions`, `source_selection`, `selected_candidates`,
   `selection_start`, `read_track_media` and `candidate_media_kind`, and the types. No field or parameter has a default.
   Correct the Swift and Kotlin runners.
   Correct `fetch/` and `wasm/` when a type of this task changes them.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Media candidates | extend | feed/src/sources.rs | It gets the attributes, the versions and the kind. |
| Queue item | extend | api/src/player/queue.rs | It gets the versions. |
| Stored Library track | extend | api/src/library/stored.rs | It gets the versions. |
| Track read of a play | extend | api/src/boost/track_value.rs | It also gives the alternates. |
| Client texts | extend | language/texts/en.ftl | It gets the messages. |
| Source selection | new | api/src/player/source_selection.rs | Searched `api/src/player/`, `api/src/info_menu.rs` and `feed/src/`. No code gives a source label. |

## Acceptance criteria (mechanical)

Each criterion is a case in a case file of `feed/cases/` or `api/cases/player/`, so Swift and Kotlin also run it.

1. The current candidate cases give the same candidates in the same order.
2. An item with `rel` values `instrumental` and `commentary` gives two versions and no change to its candidates.
3. The kind and the label have the cases of the mechanical list of ADR 0165. They also have a case for each fact of the
   kind, for an entry with only a title, only a type or only a URL, and for the invalid type `mp4`. Each step for equal
   labels has a case in the two groups.
4. An item with one entry gives a list of one entry, no control and no current label. A typed station with two addresses
   gives no entry.
5. A selected entry is the first source of the trial. After its failure, the trial tries each other candidate one
   time, then it gives the load error.
6. A stored track and a stored queue item from before this task read with no version. Their JSON has no new key.
7. The current entry has the mark for a URL that is the second source of its candidate.
8. A track answer with `source_enclosures` gives its candidates and versions, and its value result does not change.
9. The start position has a case for a format, a version and a live item.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
The main session runs the Swift and Kotlin checks, but change their test sources.
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit.
Put temporary files of more than 100 MB in `target/`.

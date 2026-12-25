# Media Source Task 003: The Selected Stream Of A Typed Station

Owners: musicindex ADR 0165 R-SELECT-1 item 6 and R-SELECT-6, and ADR 0140 R-STATION-3 item 4. The rules are operator
choices of 2026-12-24, in musicindex `25063dd`. Read them in `/home/citizen/build/musicindex/docs/adr/`.

## Goal

A typed station with two streams has a source line and a source menu. The crate stores the stream that the listener
selects, and the next Play starts with it.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Source menu | extend | api/src/player/source_selection.rs | It gives no entry for a typed station now. |
| Station record and events | extend | api/src/station.rs | It stores the two streams. |
| Order with the selected source first | reuse | feed/src/sources.rs | `selected_candidates` gives this order. |
| Candidate kind | reuse | feed/src/sources.rs | `CandidateKind::Alternate` marks the second stream. |
| Station binding | extend | ffi/src/station.rs | It binds each record and event. |
| Shown words | extend | language/texts/en.ftl | The crate owns the words of the menu. |

## Work

1. `api/src/station.rs`:
   - Add `TypedStream` with `Stream` and `Alternate`. `StationSource::Typed` gets `selected_stream: Option<TypedStream>`.
   - The stored key is `selectedStream` with `stream` or `alternate`. It is optional. An absent key, an unknown value or
     a wrong JSON type reads as `None`, and the list stays readable. `to_json` writes no key for `None`.
   - Add `StationEvent::SelectStream { id: String, candidate: MediaCandidate }`. `candidate` is the candidate of the
     selected `SourceEntry`. A source of the candidate that is equal to `stream` or `alternate_stream` sets the value.
     `changed` is `true` only when the stored value changes. The event gives no `play` and no effect.
   - The event changes nothing for a station from a feed, an unknown ID, an unknown source or a station with one stream.
   - `UpdateTyped` keeps the value only when the two stream URLs do not change. A change of the name or the live value
     address keeps it. `Delete` and `Restore` keep it.
   - The candidate of the alternate stream has the kind `Alternate`.
   - `StationRow.candidates` and `StationPlay.candidates` give the selected stream first, then the other stream.
   - `StationRow` gets `stream: Option<String>` and `alternate_stream: Option<String>`. They give the fields of the
     station editor in their fixed meaning. They are `None` for a station from a feed.
2. `api/src/player/source_selection.rs`: a `TypedStation` with two candidates gives two entries in the group `Format`.
   - The entry of the first stream comes first, also when the candidates have the selected stream first.
   - The labels are "Stream" and "Alternate stream". The kind `Alternate` gives the second label. When no candidate has
     this kind, the second candidate gets it, because an earlier app version stored such candidates.
   - The label uses the full candidate list. The playable filter runs after it.
   - `is_current`, `shows_control` and `current_label` follow the rules of the other items. No version entry shows.
   - `selection_start` does not change. It gives no position for a typed station.
3. `language/texts/`: add the two words to `en.ftl` and `fr.ftl` ("Flux audio", "Autre flux audio"). Then run
   `deno run -A search/scripts/write-module-texts.mjs`.
4. `ffi/src/station.rs`: add the enum, the event and the fields. No field has a default. The conversion of
   `StationDeletion` keeps the selected stream.
5. Correct the runners in `ffi/tests/swift/` and `ffi/tests/kotlin/`.

## A Risk For The Two Apps

The station editor of each app reads the first candidate as the stream and the second candidate as the alternate stream:

- `../xcode/rainbrook/Rainbrook/StationEditorView.swift:31`
- `../rainbrook-android/app/src/main/java/org/rainbrook/rainbrook/ui/StationEditorScreen.kt:31`

After this task, the selected stream comes first. An editor with no change then shows the two fields in the wrong
sequence, and Save stores them in that sequence. Each app must read `stream` and `alternateStream` of the row in the same
commit as the new pin. A test with the alternate stream selected must open the editor and find the two fields correct.

Rainbrook also refuses a selection of a typed station in `Rainbrook/Core/TrackSources.swift:141`. The app removes this
condition.

## Session Choices, Open For The Operator

- "Copy Stream URL" of the info menu gives the selected stream, because the app gives the first candidate.
- A selection of the first stream stores `stream`. The result is the same as no value.

## Acceptance criteria (mechanical)

Add cases to `api/cases/station-cases.json` and `api/cases/player/source-selection-cases.json`. Rust, Swift and Kotlin run
them.

1. Two streams with no stored value give the entries "Stream" and "Alternate stream", and Play gives the first stream
   first.
2. After `SelectStream` with the alternate stream, the JSON has the value, and the row and the next Play give the
   alternate stream first. The entries keep their sequence.
3. A new `StationList` from that JSON gives the same Play. A second identical event gives `changed` as `false`.
4. The current URL decides the check mark. After a failure of the stored stream, the mark goes to the other stream, and
   the next Play starts with the stored stream again.
5. An old record, an unknown value and a value with a wrong type stay readable and start with the first stream.
6. A change of the stream, a change of the alternate stream and its removal each remove the value. A change of the name
   keeps it. Delete and Restore keep it.
7. The event does not change a station from a feed, a station with one stream or the list for an unknown source.
8. One stream gives one entry and no control.
9. With an alternate stream first, `stream` and `alternate_stream` of the row keep their meaning.
10. Candidates with no kind `Alternate` give the two labels in their sequence.
11. A French case gives "Flux audio" and "Autre flux audio".

## Acceptance criteria (visual)

ADR 0165 check 9 belongs to each app.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
`cargo test -p musicindex-api -p musicindex-ffi -p musicindex-language` and `deno test -A search/tests/`. The main session
runs the Swift and Kotlin checks and Rust 1.93.1. Write comments in Simplified Technical English
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit.

# Chapter Title Task 001: A Split Row Shows The Chapter Title When The Index Gives No Track Title

Stophammer `239c943` adds `chapter_title`, text or null, to each row of `value_time_splits`. The owner of the row is
musicindex ADR 0019 item 4. Stophammer ADR 0136 §6 owns the field. The operator accepted the design on 2026-12-25.

Read `~/.agents/skills/asd-ste100/SKILL.md` before you write prose. Do not commit. Do not edit a different repository.
Change only the files that this task names. Do not change `docs/tasks/episode-songs-task-002.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Split row of the Information sheet | extend | `api/src/information.rs` | `RemoteSplit` holds the title, the state and the target |
| Text keys | extend | `language/src/lib.rs` | It is the one list of the message keys |
| Client types | reuse | `api-codegen/src/lib.rs` | The generator writes `api/src/generated.rs` |

## Work

1. Client types: put the output of `git -C ../stophammer show 239c943:docs/openapi.json` in `api/openapi/openapi.json`. Set
   `STOPHAMMER_REVISION` in `api-codegen/src/lib.rs` to the full hash of `239c943`. Run
   `cargo run -p musicindex-api-codegen`. Do not edit `api/src/generated.rs` by hand.
2. Texts: add the key `information-from-chapters` after `information-feed-not-indexed` in `language/src/lib.rs`,
   `language/texts/en.ftl` and `language/texts/fr.ftl`. It gives the source and the state in one sentence pair:
   - English: `From the episode chapters. { $state }`
   - French: `D’après les chapitres de l’épisode. { $state }`
3. `api/src/information.rs`: `RemoteSplit` keeps the chapter title of the split. An empty text is the same as null. The row
   shows the chapter title when each of these conditions is true:
   - The split gives a chapter title.
   - The status of the row is `RowTrackNotIndexed`. This is the state after the index answers that it has no such track.

   Then `title` is the chapter title, and `status_text` is the text of the new key with the present status as `state`.
   The artist, the cover, the percentage and the target do not change. The `title` in the target keeps the title of the
   named feed. The target is a release, a show or `None`, and it is never a track.
4. In each other state the row does not change: before the reads end, after a failed read, above the read limit, and for a
   split that names no item. A row with a track title from the index does not change.
   `chapter_title` never fills `remote_track_title` and never goes into a `RowTarget`.

## Tests

Add cases to `api/cases/information-cases.json`. Each new case has `owner` musicindex ADR 0019 item 4. Do not change the
expected value of a present case.

- Music group: the index has the feed and not the track. Include one row with a chapter title, one with null and one with
  an empty text.
- Music group: the index has no feed. The row has the chapter title and no target.
- Podcast group: the index has the show and not the episode. The row has the chapter title and opens the show.
- Music group: a row with `remote_track_title` and a different chapter title keeps the track title.
- Podcast group: the row shows "Track" before the reads end. After the index answers with no track, it shows the chapter
  title. Include one row whose track the index has, one row that names no item, and one failed read. Each of these three
  rows has a chapter title that the view does not show.
- One case with the language `fr`.

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.

## Orchestrator Choices

The orchestrator session made these choices on 2026-12-25. Item 4 of musicindex ADR 0019 agrees (commit `9511eec`):

1. The row keeps the artist, the cover and the link to the named feed.
2. The row shows "Track" until the index answers that it does not have the track.
3. A split that names no item keeps its row.
4. The song list of an episode does not change. The orchestrator asks the operator about a separate task.

## Acceptance criteria

Mechanical: the tests above pass, and no present case changes its expected value.

Visual, for the operator, after the node has stophammer `239c943`: the Information sheet of an episode shows a chapter
title and the line "From the episode chapters. Track not indexed".

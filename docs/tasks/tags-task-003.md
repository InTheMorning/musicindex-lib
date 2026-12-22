# Tags Task 003: A Write That Removes A Named Frame

Owner: musicindex ADR 0101 R-TAG-1 item 4. HitIt keeps no copy of the frame code, so the removal is in the crate. The
orchestrator session sent the request of HitIt on 2026-12-22 (HitIt ADR 0076 Decisions 8 and 9).

Status: the code and the tests are complete.

## Goal

HitIt removes `frames::VALUE_ROUTES` from a file when the stored route is empty. `write_id3v24_edits` replaces a frame,
but it cannot remove one.

## Decisions

1. `write_id3v24_changes(path, edits, removals, source)` is public in `tags/src/audio.rs` and at the crate root.
   `removals` has the type `&[&str]`. Each item is a frame label, for example `TXXX:Podcast Value Routes`.
   `write_id3v24_edits` calls the same code with no removals, and its behavior does not change.
2. The function writes the file one time for all edits and removals. It removes the frames first, and then it applies
   the edits. Thus a label that is in the two lists keeps only the value of the edit.
3. `TagWriteResult` gets the field `removed_labels: Vec<String>`. It has each label of `removals` that the file had, one
   time each, with the text and the sequence of the input.
4. A label that the file does not have is not an error. A call with no edits then writes the file only when the crate
   has a repair to do, as `write_id3v24_edits` does.
5. A label that `id3v24_edit_label_is_writable` refuses gives an error before the read of the file. The file does not
   change. An example is `TXXX` with no descriptor.
6. A `TLEN` removal does nothing, because a write keeps `TLEN` (musicindex ADR 0101 R-TAG-11). The result has a line for
   it in `skipped`, as for a `TLEN` edit.
7. The removal of `TYER` has the same effect as the removal of `TDRC` in each format. A file holds one date, and a
   `TYER` edit also writes it.
8. MP3: the function removes each frame with the label that `id3_field` gives for the frame. It removes the frame in each
   language. `APIC` removes each picture.
9. FLAC, Ogg and MP4: the function removes each item with the stored key of `lofty_generic_key`. It also removes each
   item for which `lofty_item_label` gives the label, for example an MP4 title atom. `APIC` removes each picture.
10. A raw WAV file with a removal and no edit gives the default result, because it has no tag.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Tag writer | extend | `tags/src/audio.rs` | `write_tags` has the one file write and the repairs. |
| Label check | reuse | `tags/src/audio.rs` | `id3v24_edit_label_is_writable` accepts the labels of an edit. |
| Key removal | reuse | `tags/src/audio.rs` | `remove_lofty_item_by_key` finds the stored key. |

## Files

`tags/src/audio.rs`, `tags/src/lib.rs`, `tags/src/podcast.rs` (only the calls of `write_tags`) and a new test file
`tags/tests/removals.rs`. Use the fixtures of `tags/tests/fixtures/`.

## Acceptance Criteria

Mechanical, in `tags/tests/removals.rs`:

- For MP3, FLAC, Ogg Vorbis and MP4: a file with the value routes, a title and a feed GUID loses only the value routes.
  `removed_labels` has the label.
- For the same four formats: a second call with the same removal and no edits gives an empty `removed_labels`. The bytes
  of the file and its modification time do not change.
- For the same four formats: one call applies an edit and a removal. A label in the two lists keeps the value of the
  edit.
- For the same four formats: the removal of the only item of a tag gives a file that the crate reads.
- `TXXX` with no descriptor gives an error, and the file bytes do not change.
- `TLEN` stays in an MP3 file, and `skipped` has one line.
- `TIT2`, `TYER` and `APIC` go from each format that holds them.
- `cargo fmt --all -- --check`, `cargo clippy -p musicindex-tags --all-targets -- -D warnings` and
  `cargo test -p musicindex-tags` pass.

There is no visual criterion.

## Rules For The Delegate

Do not commit. Do not edit a different repository, `AGENTS.md` or this file. Write each comment in the style of
`/home/citizen/.agents/skills/asd-ste100/SKILL.md`. Put a build file only in `target/`. If a small fixture for Ogg or MP4
is missing, make it with `ffmpeg` from 0.2 s of silence and keep it below 10 kB.

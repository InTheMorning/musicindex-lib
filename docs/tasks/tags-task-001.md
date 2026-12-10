# Task 001: Tag Read And Tag Write With No Copy Of The Audio

Owner: musicindex ADR 0136 R-SIZE-2 (musicindex b10ebe1). Also: ADR 0101 R-TAG-7 and R-TAG-8 (the frame loop
and the ID3v2.4 write). The source is finding 5 of
the security audit of 2026-12-09, in
`../musicindex-live-publisher/docs/reviews/security-audit-2026-12-09-musicindex-lib-handoff.md` (publisher
`d6752c3`).

Operator choice of 2026-12-09: a tag larger than 64 MiB is a bad tag. The read shows no ID3v2 frames, and the
audio stays readable.

## Goal

A read or a write of the tags of a large audio file must not keep the audio body in memory.

1. `read_tagged_file` in `tags/src/track.rs` reads the full file with `std::fs::read` and then copies the audio body
   into a second buffer, when the tag needs a repair. Replace the copy with a reader that implements `Read` and
   `Seek`. The reader gives the new ID3v2.4 tag bytes from memory, and then the bytes `start..end` of the open file.
   `lofty::Probe` reads that reader. The memory use is the size of the new tag, not the size of the file.
2. `write_id3_tag_safely` in `tags/src/audio.rs` reads the full file with `fs::read` and copies the audio body into
   the tag buffer. Write the staged file as a stream: the encoded tag, then the bytes `start..end` of the original
   file through `std::io::copy` of a `Read::take` of the file. Keep each other step: the staged path, the file
   mode, the rename and the removal of the staged file after a failure.
3. `TagHeader::parse` in `tags/src/id3v2.rs` gives a bad tag cause for a tag size larger than 64 MiB, before the
   allocation of the tag body. Put the limit in one named constant.

## Files

- Read: `tags/src/track.rs`, `tags/src/audio.rs` near line 830, `tags/src/id3v2.rs` near lines 160 to 260, and the
  tests in `tags/tests/`.
- Change: `tags/src/track.rs`, `tags/src/audio.rs`, `tags/src/id3v2.rs`, a test file in `tags/tests/` or the test
  modules of those files, and this file (the section "Result").

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| ID3v2 frame loop | extend | tags/src/id3v2.rs | `TagHeader::parse` gets the size limit. The loop stays. |
| Tag read for the display | extend | tags/src/track.rs | `read_tagged_file` gets the reader with no copy. |
| Safe tag write | extend | tags/src/audio.rs | `write_id3_tag_safely` writes the audio body as a stream. |
| Reader of a tag and a file region | new | tags/src/track.rs | Searched tags/src, fetch/src, feed/src and the dependencies `lofty` 0.22 and `id3`. No type chains a buffer and a file region with `Seek`. |

## Acceptance Criteria

Mechanical:

1. The existing tests of `tags` pass with no change to an expected value.
2. A new test reads a file with a tag that needs a repair (an ID3v2.3 tag, or an ID3v1 tag after an ID3v2.4 tag) through
   the new reader. The tags and the duration are equal to the values of the old code for the same file.
3. A new unit test of the reader: each `SeekFrom` form across the boundary between the tag bytes and the file
   region gives the same bytes as a `Cursor` of the concatenated bytes.
4. A new test: a file with a tag header size larger than 64 MiB gives `TagProblems::bad_tag`, and the read shows no
   ID3v2 frames.
5. A new test of the write: the written file is equal byte for byte to the result of the old code for one fixture
   with an ID3v1 tag and for one with no ID3v1 tag.
6. The test `tags/tests/no_audio_copy.rs` finds no `fs::read(` in `tags/src/track.rs` and `tags/src/audio.rs`
   outside the test modules.
7. The gate of `project-baseline` passes in `tags/`: `cargo build && cargo test`,
   `cargo clippy --all-targets -- -D warnings` and `cargo fmt -- --check`.

Visual: none.

## Rules For The Implementer

- Write each comment in ASD-STE100 Simplified Technical English. The skill is
  `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Do not commit. Leave the change in the working tree. The main session reads the diff and commits.
- Do not change a public function signature of the crate. Stop and report if a change seems necessary.

## Result

Complete on 2026-12-10. The tag read and the tag write stream the audio bytes. `read_id3v2` gives a tag body larger
than 64 MiB as a bad tag, with the length of the tag, so the display read skips the tag and reads the audio. The
main session moved that check from `TagHeader::parse` into `read_id3v2`, so `track.rs` does not read the header
again. The failure messages of the tests of criteria 4 and 6 name ADR 0136 R-SIZE-2. The tests cover the seeks of the reader, a repaired read, a tag that is too large and the staged write.

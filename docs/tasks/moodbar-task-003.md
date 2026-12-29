# Moodbar Task 003: The Corrections After The Review

Owner: musicindex ADR 0176 R-MOODBAR-1 item 4, R-MOODBAR-3 and R-MOODCRATE-1 (`../musicindex/docs/adr/`). A review of tasks 001
and 002 proved each defect below with a run.

## Goal

The work of the crate stays in proportion to the file length after a seek, and more valid files give their colors.

## Rules For The Delegate

- The rules of `docs/tasks/moodbar-task-002.md` apply, with the same files. Do not change the public API or the binding.
- Keep the comments short, and give the reason in a comment only where the code does not show it.
- `target/moodspike/real/` has real files for a test. Do not commit a file from it. Put large test files in `target/`, and delete them.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| MP3 reader | extend | `moodbar/src/mp3.rs` | It has the front run and the run after a gap. |
| MP4 reader | extend | `moodbar/src/mp4.rs` | It has the sample table and the runs. |
| Fragment reader | extend | `moodbar/src/mp4/fragments.rs` | It appends to the sample table. |
| Case file | extend | `moodbar/cases/moodbar-cases.json` | The three runners read it. |

## MP3

1. `ranges_changed` sets `attempted` back to the front, and `plan` drops the run that waits for bytes. Each `add_loaded` after a seek then
   decodes all the bytes after the gap again. Keep the run and continue it when its next byte is loaded. Examine again only a
   range that the new bytes changed.
2. A loaded range that touches the start of a range after the gap must also give its colors. Example with a constant bitrate file of
   81,083 bytes: `add_loaded(0, 30000)`, drain, `add_loaded(55000, 75000)`, `add_loaded(40000, 55000)`, drain. The bytes from
   40,000 stay gray now.
3. Start a new decoder when the channel count of the frames changes. Symphonia refuses such a frame, and the steps are black now. The
   final colors and the record must then not depend on the load sequence or on a restore of the record.
4. LAME does not move its `Info`, `Xing` or `LAME` tag for the 2 CRC bytes of a protected frame. Examine the offset without these 2 bytes
   also.
5. When the `Info` tag has the byte count, the calculated times are valid only if this count agrees with the frame count and the average
   frame length, with a tolerance of one frame. With no byte count, there is no calculated time, and only the front gives colors.
6. Skip more than one ID3v2 tag at the start. Read only the header of each tag.

## MP4

1. Start the decoder at fixed positions: each packet index that is a multiple of 32 starts a group. The sound of a group always comes from a
   decoder that started 2 packets before the group. Thus one decoder works at a time, and the sound does not depend
   on the load sequence. A group boundary inside a run needs both decoders for 2 packets only.
2. A packet is available only when all packets from 2 before its group to the packet itself are loaded. Do not start a run for a
   different packet. `needed_ranges` includes the start of the group.
3. End a run when the next packets give no unknown step. After a new range, examine only the packets that the range can change.
   One `add_loaded` for each 16 KiB of a file must not examine all known packets again.
4. One `next_read` covers as many consecutive packets as are loaded, to 65,536 bytes. A short `give` still operates correctly.
5. Accept each packet duration that is not 0, in `stts` and in `trun`. Use at most 1,024 decoded samples for a packet, and fill a
   longer time with silence. Keep the current limits against a file with an incorrect large time. The memory and the time of one call must stay
   small.
6. A `tfdt` that is less than one packet before the current time is not an error. Continue at the current time.
7. An edit list can have empty edits first and then one edit with a media time. The empty edits move the sound to a later time, on the
   time scale of `mvhd`. A list with more than one edit that is not empty gives `Unsupported`.

## Tests

Add a test for each item. These tests are necessary:

- **Work after a seek.** Load the first 20 % of the file, then from 50 % to the end in parts of 4 KiB, then the gap in parts of 4 KiB. Drain
  after each part. The sum of the read bytes is at most 2 times the file length for a constant bitrate MP3 and for an M4A file.
  Make the test file at least 60 s long in the test, for example with repeated frames of a case file.
- **Method and version.** A test has the checksum of the levels of one case file. Its failure message says: ADR 0176 R-MOODCRATE-1 item 4: the levels
  changed. Increase `VERSION` in `moodbar/src/record.rs`, then change this checksum.
- **Stereo, mono, stereo** in one MP3, with random load sequences and record restores.
- The random test also uses the new files.

## Checks

The checks of task 002. Also give the time for one complete calculation of `target/moodspike/real/r1.m4a` in the release profile, before and
after the change.

There is no visual criterion.

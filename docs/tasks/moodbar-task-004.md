# Moodbar Task 004: The Corrections After The Second Review

Owner: musicindex ADR 0176 R-MOODBAR-1, R-MOODBAR-3 and R-MOODCRATE-1 (`../musicindex/docs/adr/`). A review of task 003 proved each
defect below with a run.

## Goal

Each load sequence completes, and a damaged file uses little memory.

## Rules For The Delegate

- The rules of `docs/tasks/moodbar-task-003.md` apply. Change only files in `moodbar/`. Do not change the public API or the binding.
- For each item, first write the test and see it fail. Then correct the code.
- Do not increase `VERSION` in `record.rs`, because no app has a record at this time.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| MP3 reader | extend | `moodbar/src/mp3.rs` | It has the runs after a gap. |
| MP4 reader | extend | `moodbar/src/mp4.rs` | It has the packet groups. |
| Record | extend | `moodbar/src/record.rs` | It checks the step count. |
| Byte ranges | extend | `moodbar/src/ranges.rs` | It has the pending ranges. |

## Corrections

1. **Time limit.** `Samples::update_end` accepts `u32::MAX` steps. `tones-moov-first.m4a` with an `mdhd` scale of 1 and an `stts` delta of
   200,000 then uses 3.2 GB in `colors` and in `record`. Give `Damaged` for a total time of more than 48 hours. Use one constant for
   MP4, MP3 and the record.
2. **Record of long packets.** `record.rs` refuses a complete record with more than 4 steps for each file byte. Use the
   48-hour limit for a complete record. The memory for a damaged record must stay in proportion to its length.
3. **Repeated MP4 groups.** In `Mp4::plan`, the open run stays in `self.run`, and the group of this run is also in `pending`. A new run
   then replaces it. A load from start to end in parts of 512 bytes reads 20 times the file length. Do not start a run for the
   group that the open run has. The sum of the read bytes must be at most 2 times the file length for parts of 512 bytes, and at most 1.1
   times for parts of 8,192 bytes, with a drain after each part.
4. **MP4 stall at the last step.** A run at the last packet waits for the end of the box scan, and a run for a different group replaces it.
   Input: a fragmented file with 43 packets in each fragment and `mfra` at the end. Load all bytes but `mdat` 1 and
   `mfra`, then `mdat` 1, then `mfra`. Drain after each step. All bytes are loaded, and `is_complete` is false.
5. **MP4 stall before a time gap.** Input: a fragmented file with 32 packets in each fragment and a `tfdt` gap before packet 128.
   Load the header and `moof` 0, then from the end of `mdat` 0 through `moof` 4, then `mdat` 0, then the other bytes. Drain after each
   step. One correction is sufficient for items 4 and 5: mark the groups of the last step before a packet index. Do this with
   `chunk.first` for each new chunk in `index_chunks`, and one time with `table.count` when `boxes_complete` becomes true.
6. **Gray steps between loaded MP3 ranges.** In `Mp3::plan`, the first branch extends `sparse_limit` without `join_bytes`, and a read in the
   joined part removes a pending range that the limit does not include. Input: a constant bitrate file of 128 kbps with approximately 161,000 bytes.
   Load 0..30000 and drain, 80000..110000 and drain, 60000..70000 with no drain, 70000..80000 and drain. Use one limit function in the
   two branches, and call it at each plan. It continues through each pending range that touches the limit.
7. **Memory of the waiting MP3 runs.** Each waiting run keeps a decoder, and the number has no limit. Keep at most 32 waiting runs. When no
   run waits at the start of a pending range and the bytes before it are loaded, start the new run `join_bytes` earlier, but not before
   the start of the loaded range. Thus a removed run leaves no gray step at the join.
8. **MP4 with no error and no end.** An M4A file with an edit list (media time 2112), 22,050 Hz and an `mdhd` scale of 973,100,578 is fully
   loaded, has no error, is not complete and has no needed range. Find the cause and correct it. When all bytes are loaded and
   drained, the state is complete or has an error, for each file.

## Tests

Add a test for each item. The random test must also use these forms of a load: parts of 2,000 to 4,096 bytes for some seeds, a drain that stops
before its end, and fragmented files with 32 and 43 packets in each fragment. Make the special files in the test from the case files when this is
possible. A test of damaged files must state the invariant of item 8 for changed bytes in the `moov` box, with a fixed seed.

## Checks

In `moodbar/` and `ffi/`: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`. Give the read ratios of item 3.

There is no visual criterion.

# Moodbar Task 002: The Needed Ranges, Fragmented MP4 And The Binding

Owner: musicindex ADR 0176 R-MOODCRATE-1, R-MOODBAR-1 and R-MOODBAR-3 (`../musicindex/docs/adr/`), and ADR 0117
R-CORE-5. Task 001 made the crate.

## Goal

The crate tells the app which byte ranges it still needs. It also reads fragmented MP4 files. Swift and Kotlin can call the crate,
and their runners run its case file.

## Rules For The Delegate

- The rules of `docs/tasks/moodbar-task-001.md` apply, with these changes to the files that you can change: `moodbar/`,
  `ffi/Cargo.toml`, `ffi/src/`, `ffi/tests/`, `ffi/notices/` and `Cargo.lock`.
- Do not run the Swift and Kotlin runners in full more than needed. The main session runs them again.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Moodbar crate | extend | `moodbar/src/lib.rs` | Task 001 made it. |
| MP4 sample table | extend | `moodbar/src/mp4.rs` | A fragment adds samples to the table. |
| Object binding | reuse | `ffi/src/nwc.rs` | `NwcSession` has the form of an object with a lock. |
| Lock function | reuse | `ffi/src/lib.rs` | It continues after a poisoned lock. |
| Notices test | extend | `ffi/tests/third_party_notices.rs` | `UPDATE_NOTICES=1` writes the file with the new crates. |
| Swift runner | extend | `ffi/tests/swift/run.sh` | It has one folder for each subject. |
| Kotlin runner | extend | `ffi/tests/kotlin/run.sh` | It has one folder for each subject. |

## The needed ranges

`pub fn needed_ranges(&self) -> Vec<(u64, u64)>` in the crate. It gives half-open byte ranges that are not loaded and
that the crate needs for more colors. The first range is the most important one:

- When the format is not known: the start of the file, 65,536 bytes at most.
- MP4 with no `moov` yet: the header of the next box, or the full `moov` box when its position is known.
- MP3 with the front method: the ranges that are not loaded from the front cursor to the end, in file sequence. The first range is the
  gap that stops the front. A loaded part after the gap gets no time before the gap is loaded.
- MP3 with a constant bitrate, and MP4: the ranges that are not loaded and that have audio of unknown steps, in file sequence.
- It is empty when the crate is complete or has an error. It never has a loaded byte.

## Fragmented MP4

- A file with `mvex` is not `Unsupported` now. Read `trex`, and go through the top-level boxes for each `moof` with small reads.
  Read `tfhd`, `tfdt` and `trun` of the audio track. `tfdt` gives the time. With no `tfdt`, the time continues from the preceding fragment.
- The size of each box gives the position of the next box. When the header of the next box is not loaded, the crate
  needs that range. Fragments that it already knows can be decoded.
- The `needed_ranges` before the last `moof` is known: the header of the next box first, and then the audio of the known fragments.
- The file is complete only when the box sequence reached its end.
- A fragmented file with incorrect tables gives `Damaged`.

## Corrections of task 001

- In `moodbar/src/colors.rs`: `LOW_PERCENTILE` is 20, `MIN_SPAN_DB` is 12, and a new constant `EXPONENT` is 1.2. The value from 0 to 1 gets this
  exponent before the multiplication by 255. The main session compared these values on 14 real tracks. With the values of task 001,
  a loud track is almost white.
- In `moodbar/src/mp4.rs`: an `mdhd` duration that does not agree with `stts` is not an error. Use the time of `stts`.
  Add a test with a changed duration.

## The binding (`ffi/src/moodbar.rs`)

- `Moodbar`: a `uniffi::Object` with a lock. The constructor is `new(file_length: u64, record: Option<Vec<u8>>)`. Its methods are `add_loaded`,
  `remove_loaded`, `next_read`, `give`, `needed_ranges`, `parts`, `is_complete`, `error` and `record`. `parts` calls `colors` of the crate.
- `MoodbarRange { start: u64, end: u64 }` for `next_read` and `needed_ranges`.
- `MoodbarPart { first_step: u32, rgb: Vec<u8> }`, and `MoodbarError` with `UnknownFormat`, `Unsupported` and
  `Damaged`.
- `moodbar_steps_per_second() -> u32`.
- The doc comment of the object gives the sequence of the calls for an app.

## Cases

Extend `moodbar/cases/moodbar-cases.json`. The Rust, Swift and Kotlin runners run each case. New cases:

1. VBR with a gap: `needed_ranges` starts with the gap. After the load of the gap, the later part gets its colors.
2. M4A with `moov` at the end: `needed_ranges` leads to `moov` with only the header reads and the `moov` box.
3. A loop that loads only the first needed range each time makes each audio file complete.
4. The fragmented MP4: each sound gives its color, and the case with parts in a different sequence gives equal colors.

The random test of task 001 also calls `needed_ranges`.

## Checks

Mechanical, in `moodbar/` and `ffi/`: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings`,
`cargo fmt -- --check` and `cargo +1.93.1 check --all-targets`. Then `ffi/tests/swift/run.sh` and
`ffi/tests/kotlin/run.sh`.

There is no visual criterion.

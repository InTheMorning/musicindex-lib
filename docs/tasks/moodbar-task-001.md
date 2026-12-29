# Moodbar Task 001: The Crate That Calculates The Colors

Owner: musicindex ADR 0176 R-MOODCRATE-1, R-MOODBAR-1 and R-MOODBAR-3 (`../musicindex/docs/adr/`).

## Goal

The new crate `moodbar/` (`musicindex-moodbar`) calculates one RGB color for each 0.05 s of a track file. It reads MP3
and MP4 with AAC-LC. The app gives the loaded ranges in any sequence, and the crate asks for one small read at a time.

## Rules For The Delegate

- Read `/home/citizen/.agents/skills/asd-ste100/SKILL.md` and `/home/citizen/.agents/skills/rust-dev/SKILL.md` first.
  Write each comment in Simplified Technical English.
- Do not commit, push or change a file outside this repository.
- Change only `moodbar/`, the `members` list of the root `Cargo.toml` and `Cargo.lock`. The main session writes the
  other documents.
- Write no code from Clementine or from another moodbar project. Use only the method of this file.
- No `unsafe`, no network, no file access and no thread in the crate. No panic for any input: use checked arithmetic
  and `get`, and limit each allocation by the bytes that the crate has.
- Put large files in `target/`. Delete your temporary files at the end.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Crate form | reuse | `nwc/Cargo.toml` | The new crate copies the package fields, the lint table and the folder form. |
| MP3 and AAC decoder | new | `moodbar/Cargo.toml` | Searched the repository: no decoder. Symphonia 0.6.1 passed step 1. |
| FFT | new | `moodbar/src/levels.rs` | Searched the repository: none. `symphonia_core::dsp::fft` has one. Do not add rustfft. |
| MP4 sample table | new | `moodbar/src/mp4.rs` | Searched `tags/` and `feed/`: none. The Symphonia reader gives no byte positions. |
| Range list | new | `moodbar/src/ranges.rs` | Searched the repository for a byte range set: none. |

## Dependencies

`symphonia-core`, `symphonia-bundle-mp3` (feature `mp3` only) and `symphonia-codec-aac`, all 0.6.1, with no default
features where possible. `serde_json` only for tests. Do not use the `symphonia` crate, its probe or its readers. The
Rust version is 1.93. The phone library is near its size limit, so add no other dependency.

## Public API

```rust
pub const STEPS_PER_SECOND: u32 = 20;

pub struct Moodbar { .. }
pub struct ReadRange { pub offset: u64, pub length: u32 }
pub struct ColorPart { pub first_step: u32, pub rgb: Vec<u8> } // three bytes for each step
pub enum MoodbarError { UnknownFormat, Unsupported, Damaged }

impl Moodbar {
    pub fn new(file_length: u64, record: Option<&[u8]>) -> Self;
    pub fn add_loaded(&mut self, start: u64, end: u64);    // half-open range
    pub fn remove_loaded(&mut self, start: u64, end: u64); // the app removed it, or cannot read it
    pub fn next_read(&self) -> Option<ReadRange>;          // always inside the loaded ranges, 65,536 bytes at most
    pub fn give(&mut self, offset: u64, bytes: &[u8]) -> Result<(), MoodbarError>;
    pub fn colors(&self) -> Vec<ColorPart>;                // in sequence, joined when they touch
    pub fn is_complete(&self) -> bool;
    pub fn error(&self) -> Option<MoodbarError>;           // stays after the first error
    pub fn record(&self) -> Vec<u8>;
}
```

- `next_read` gives the same range until `give` or a change of the loaded ranges. `give` with an offset that is not the
  offset of `next_read` changes nothing. `give` accepts fewer bytes than the length, if there is at least one byte.
  It must make progress or then ask for a different range. It must never ask for the same range without end.
- When `next_read` gives nothing, the crate waits for more loaded ranges, or it is complete, or it has an error.
- One `give` decodes at most the audio of its bytes. The crate keeps only the bytes that it needs for the next step:
  the start of a frame, or the `moov` box.
- After an error, `colors` is empty, and `next_read` gives nothing.

## The levels of a step (`levels.rs`)

- Step `k` has the samples from `k * rate / 20` to `(k + 1) * rate / 20` (integer division), after the removal of the
  encoder delay. The samples have absolute positions, so the result does not depend on the parts.
- `N` is the largest power of two that is not more than the shortest step. Two Hann windows of `N` samples: one at the
  start of the step and one at its end. Add their energies.
- Put the left channel in the real part and the right channel in the imaginary part of one FFT. The energy of bin `i`
  is `|Z[i]|^2 + |Z[N-i]|^2`. For mono, the imaginary part is zero, and you multiply the energy by two, so mono and equal
  stereo give the same level.
- Red has the bins below 920 Hz without bin 0, green has 920 Hz to 3,150 Hz, and blue has the bins above 3,150 Hz.
- The level of a color is its energy in dB, relative to a full-scale sine. One byte: 0 is -96 dB or less, 255 is
  0 dB or more, linear between them.
- At the end of the file, zeros fill the last step.

## The colors (`colors.rs`)

Calculate them from the levels of all known steps, with a histogram of 256 values for each color:

- `high[c]` is the 98th percentile of the levels of the color that are not 0. Then `high[c]` becomes at least the
  largest `high` of the three colors minus 40 dB.
- `low[c]` is the 5th percentile, but not more than `high[c]` minus 24 dB.
- The color byte is `(level - low) / (high - low) * 255`, with the limits 0 and 255. A level 0 gives 0.
- Name each number as a constant, because the operator can change the look later.

## MP3 (`mp3.rs`)

- Skip an ID3v2 tag at the start with its size field, and do not read its content. Find the first frame. A frame start is valid only
  when the next header is also valid with the same version, layer and sample rate, or when the file ends there.
- The first frame can have a `Xing`, `Info` or `VBRI` tag. That frame has no audio. A LAME extension gives the encoder
  delay. The removed delay is this value plus 529 samples, or 0 with no LAME extension.
- **Front:** a cursor with a byte position and a frame number goes from the first frame through the contiguous loaded
  range. This is the only method for a VBR file, because a byte position in a VBR file gives no time.
- **Constant bitrate:** a file with the tag `Info`, a frame count and a constant bitrate permits a calculated time. The frame
  count and the bitrate must agree with the length of the audio data (difference of one frame plus 4,096 bytes at most, for tags at the
  end). Then the crate also decodes a loaded range that the front did not reach. The frame number is
  `(position - first) / average length`, and it must be within 0.3 of an integer. If a frame has a different bitrate,
  the crate goes back to the front method, and it removes each step that did not come from the front.
- The Symphonia decoder gives no error when the bit reservoir is empty. It gives incorrect samples. After each decoder
  start that is not at the first frame, discard frames until the preceding frames have 511 bytes or more of main
  data (frame length minus header, checksum and side information), and then discard two more frames.
- When the front loses the frame sequence, find the next valid frame start and continue with the next frame number.
  A frame that the decoder refuses is silence. No valid frame in the first 256 KiB after the tag is `Damaged`.
- Use `MpaDecoder` with one packet for each frame. MPEG 1, 2 and 2.5, layer III. A free-format frame is not valid.

## MP4 (`mp4.rs`)

- Go through the top-level boxes with small reads until `moov`. It can be at the end of the file, and then the crate
  waits for that range. Limit `moov` to 64 MiB. Support 64-bit box sizes and the size 0 (to the end).
- Use the first track with the handler `soun`. Read `mdhd` (version 0 and 1), `elst` (the media time of the first edit that is not empty
  gives the delay), `stsd` with `mp4a` and `esds` (also in a QuickTime `wave` box), `stts`, `stsc`, `stsz`,
  `stco` and `co64`.
- `Unsupported`: a different codec, an object type that is not AAC-LC, more than two channels, and a file with `mvex`.
- The time of a sample comes from the sample table. Steps use the sample rate of the decoder.
- The crate decodes each loaded range in which steps are not known. After a decoder start that is not at the first
  sample of the track, discard two packets.
- A table that points out of the file, or tables that do not agree, give `Damaged`.

## The record (`record.rs`)

- The bytes: a magic value, the version of the method (`1`), the file length, a complete flag, the sample rate, the
  known ranges of steps, three bytes for each known step, and for MP3 a restart point of the front.
- The restart point is a byte position and a frame number, early enough that all discarded frames are before the first
  unknown step. Thus a continued VBR file does not need the bytes before it.
- A record with a different magic value, version or file length, or with incorrect bytes, is not used. The crate then
  starts from zero. It is not an error.
- A complete record gives the colors with no read.

## Tests

`moodbar/cases/make-audio.sh` makes the audio files of `moodbar/cases/audio/` with `ffmpeg`. Each file is 3 to 6 s and all files
together are at most 600 KB: a file with 1 s for each of 200 Hz, 1,800 Hz and 7,000 Hz, as MP3 CBR, MP3 VBR, MP3 with no
tag, M4A with `moov` at the start and M4A with `moov` at the end. Also a VBR file with noise and a changing level, an
Opus file in Ogg, a fragmented MP4 and an MP3 with an ID3v2 tag that has a picture.

`moodbar/cases/moodbar-cases.json` has the cases, and `moodbar/tests/moodbar_cases.rs` runs them. Swift and Kotlin
runners will run the same file, so each case is data: the audio file, the sequence of the operations with ranges, and the
expected result. Each case has a name and an owner item of ADR 0176.

1. Each sound gives its color: the byte of its color is 200 or more, and the two others are 40 or less. Do not compare
   the two steps on each side of a change of sound.
2. One part, many parts of 7,000 bytes, and three different sequences of parts give equal final colors and records.
3. A missing part in the middle gives no color for its time. Each step that has a level is equal to the level
   of the full file at the same step (compare the records' levels in a Rust test). VBR: no color after the gap. CBR
   and MP4: colors after the gap.
4. Damaged data and an unknown format give an error and no panic.
5. A part record that continues gives the colors and the record of one calculation. The VBR case gives only the
   bytes from the restart point.
6. `remove_loaded` keeps the colors.

A Rust test also changes random bytes, cuts the files and gives random operations with a fixed seed, for each audio file. It finds
panics and endless loops (a limit for the number of reads). The full test run needs less than 60 s in the debug
profile. Use `[profile.dev.package]` in no file.

## Checks

Mechanical, in `moodbar/`: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings`,
`cargo fmt -- --check` and `cargo +1.93.1 check --all-targets`.

There is a visual check of the colors of a real track. The main session does it.

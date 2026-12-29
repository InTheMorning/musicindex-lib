# Moodbar

`musicindex-moodbar` calculates the colors of the seek bar of a track. Each 0.05 s has one RGB color: red is bass,
green is the middle and blue is treble. musicindex ADR 0176 owns the rules.

## App boundary

The app owns the network, the audio cache, the store of the records and the view.
The crate has no file access and no thread. The app calls it outside the main thread.

1. Make a `Moodbar` with the file length and the stored record.
2. Call `add_loaded` for each range that the cache has.
3. Read the range of `next_read` from the cache and give its bytes to `give`. Do this again until `next_read` gives no
   range.
4. Show `colors`, which the binding calls `parts`. A step with no color is gray.
5. Store `record`. When the app removes audio from the cache, call `remove_loaded`. The colors stay.

`needed_ranges` gives the byte ranges that the app must load for more colors. The first range is the most important
one. For an MP3 file with a variable bitrate, it is the first part after the known colors that is not loaded. A part
after it gets no color before that range is loaded, because its time is not known.

An error means a plain bar. The crate then asks for no more bytes.

## Formats

- MP3 and MP4 with AAC-LC, with the `moov` box at the start or at the end, and with fragments.
- The crate discards the first frames of an MP3 part, because the decoder gives incorrect sound for them.
- An MP3 file with a constant bitrate needs correct frame and byte counts in its `Info` tag to give colors after missing bytes.
- Opus, FLAC, HE-AAC that the file header names and more than two channels give an error.
- A file with a total time of more than 48 hours gives an error. This limit keeps the memory small for a damaged file.
- The crate starts a new AAC decoder for each group of 32 packets. The decoder starts two packets before its group.
  For the first group, the decoder starts at the first packet.

## Decoder

The decoder is Symphonia 0.6.1 with the license MPL-2.0. `ffi/notices/THIRD-PARTY-NOTICES.txt` gives the address of its
source. No code comes from Clementine.

## Open choices

Session choices, 2026-12-29, open for the operator:

- The scale constants in `src/colors.rs`. A comparison of 14 real tracks gave the values.
- The limit of 48 hours in `src/lib.rs`.

## Check

Run `cargo test -p musicindex-moodbar` from the repository root. `cases/make-audio.sh` makes the sounds of the cases with
ffmpeg.

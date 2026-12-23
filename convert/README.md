# Audio conversion

`musicindex-convert` converts WAV audio to FLAC and audio to MP3.
musicindex ADR 0094 and ADR 0095 own the rules.

## App boundary

The app decides what to do when no converter or MP3 encoder is available.
The app can set the MP3 bit rate.
The crate compiles on Unix and Windows. Its tests run only on Unix.

## Check

Run `cargo test -p musicindex-convert` from the repository root on Unix.

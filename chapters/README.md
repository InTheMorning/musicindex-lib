# JSON chapters

`musicindex-chapters` reads and writes Podcast Namespace JSON chapter files.
Studio ADR 0389 items 30 and 32 own the entry type and the shared code.
[Studio ADR 0389](../../musicindex-studio/docs/adr/0389-podcast-episodes-and-new-podcasts.md)

## App boundary

The app supplies JSON bytes or timed entries and receives a chapter file.
The crate can then write the chapter file as JSON bytes.
The app does all file and network operations.
The chapter file keeps fields that the crate does not model.
The root and each chapter require unique field names.

An unknown field has these limits.

- An integer below `i64::MIN` or above `u64::MAX` becomes an `f64` number if it fits.
- If the first field name in an object is `$serde_json::private::RawValue`, `serde_json` treats it as a marker.
  This can change the value or cause a read error.

## Song times

`song_times` gives song start times and durations from the timed entries and an optional episode length.
It rounds times to the nearest millisecond and returns the song times with all input errors.
If an entry has an error, its start time can set the stop time of an earlier song.
A typed end stays in effect when it is after the start time.
If a typed end is after the next song start or episode end, the result gives the difference in seconds.

Studio ADR 0389 item 30 owns the entry type. The task records the end rule for Studio step A5.
[Chapters task 002](../docs/tasks/chapters-task-002.md)

## Checks

Use these commands from the repository root.

```sh
cargo fmt --all --check
cargo build -p musicindex-chapters
cargo clippy -p musicindex-chapters --all-targets -- -D warnings
cargo test -p musicindex-chapters
```

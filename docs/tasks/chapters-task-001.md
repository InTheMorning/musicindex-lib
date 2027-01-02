# Chapters Task 001: The JSON Chapter File

Status: complete. Studio confirmed the entry type on 2027-01-02.
Owner: Studio ADR 0389 items 30 and 32 (`../musicindex-studio/docs/adr/`). The format is version 1.2 in
`../musicindex-research/sources/podcast-namespace/docs/examples/chapters/jsonChapters.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| JSON | reuse | `transcript/Cargo.toml` | The same `serde_json` dependency. |
| Crate form | reuse | `transcript/Cargo.toml` | The same package fields, license, Rust version and lints. |
| Chapter file | new | `chapters/src/lib.rs` | Searched `tags/src/chapters.rs`, which writes ID3 chapters, `transcript/` and `fetch/`. None reads the JSON chapter format. |

## Files

Add the crate `musicindex-chapters` in `chapters/`: `Cargo.toml`, `README.md`, `src/lib.rs`, `cases/chapters.json` and
`tests/chapters.rs`. Change the root `Cargo.toml` (members) and `Cargo.lock`. Change no other file.

## Design

```rust
pub struct ChapterFile { pub version: Option<String>, pub chapters: Vec<Chapter>, pub other: Map<String, Value> }
pub struct Chapter {
    pub start_time: f64, pub title: Option<String>, pub img: Option<String>, pub url: Option<String>,
    pub toc: Option<bool>, pub end_time: Option<f64>, pub other: Map<String, Value>,
}
/// A `podcast:remoteItem` can have only a `feedGuid`.
pub struct SongIds { pub feed_guid: String, pub item_guid: Option<String> }
pub struct TimedEntry { pub start_time: f64, pub title: String, pub song: Option<TimedSong> }
/// `feed_url`, `length` and `typed_end` are for `docs/tasks/chapters-task-002.md`. `from_entries` does not read them.
pub struct TimedSong {
    pub ids: SongIds, pub feed_url: Option<String>, pub length: Option<f64>, pub typed_end: Option<f64>,
}

impl ChapterFile {
    pub fn read(bytes: &[u8]) -> Result<Self, ChapterError>;
    pub fn write(&self) -> Result<Vec<u8>, ChapterError>;
    pub fn from_entries(entries: &[TimedEntry]) -> Result<Self, ChapterError>;
}
```

- `TimedEntry`, `TimedSong` and `SongIds` have `serde::Serialize` and `serde::Deserialize`. The field names stay as in
  Rust. A missing optional field reads as `None`.
1. `other` keeps each field that the module does not know, such as `location`, with its value.
2. A known optional field with a value of a different type, also `null`, stays in `other`. The write puts it back. When
   the typed field has a value, the write gives the typed value. `version` follows this rule.
3. The read accepts one UTF-8 byte order mark at the start. A start time is a finite number of 0 or more, or a text that
   contains only such a number with no space. The write gives a number. A number with no fraction has no ".0".
4. The read refuses text that is not JSON, a root that is not an object, a file with no `chapters` list, a chapter that
   is not an object and a chapter with no usable start time. The error of a chapter names its position, from 0. The
   read never removes a bad chapter, because a subsequent write would delete it from the file of the user.
5. A missing `version` is not an error. The write gives `1.2.0` when `version` has no value and `other` has none.
6. `write` keeps the sequence of `chapters` and gives readable, indented JSON. It refuses a start time or an end time that
   is not finite or is below 0, with the position. It must not write `null` for such a number.
7. `from_entries` sorts by start time. Entries with the same start time keep their sequence. A start time that is not
   finite or is below 0 gives an error with the position in the input. The file gets no GUID, because the format has no
   field for it. An empty title gives a chapter with no title.
8. `ChapterError` is an enum with `Display` and `Error`. The crate has no network call and no file operation.
9. Do not use the features `arbitrary_precision` or `preserve_order` of `serde_json`, because Cargo then sets them for
   each crate of an app.

## Acceptance criteria (mechanical)

- Unknown fields at the two levels keep their values through a read and a write.
- Each item above has a case, and each refused file has a case with its error and its position.
- The files `example.json` and `exampleComplex.json` of the format are in the case file as short copies of their fields.
  A read, a write and a second read give the same value.

## Checks

Run `cargo fmt --all --check`, `cargo clippy -p musicindex-chapters --all-targets -- -D warnings` and
`cargo test -p musicindex-chapters`. The README gives the boundary, the command and the owner. Write all prose in
ASD-STE100 (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Delete your temporary files. Report each
choice that this packet does not give.

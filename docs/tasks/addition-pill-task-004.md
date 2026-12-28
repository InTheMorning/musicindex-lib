# Addition Pill Task 004: A Batch Refreshes A Release That Is In The Library

Owner: musicindex ADR 0174 R-NOTICE-6 items 4, 7, 8 and 9.

## Goal

`AddBatch` skips a release that is in the Library. The normal `Add` and `AddRelease` replace the saved release with its
new content. An app thus sends `AddRelease` after the batch to get the new tracks, and **Undo** does not take these
tracks back. R-NOTICE-6 item 7 says that an earlier item stays with its earlier state.

After this task, `AddBatch` replaces the saved release, and **Undo** puts the earlier release back.

## Rules For The Delegate

- Read `/home/citizen/.agents/skills/asd-ste100/SKILL.md` first. Write each comment and case name in Simplified
  Technical English.
- Do not commit, push or change a file outside this repository.
- Do not change `docs/`, `AGENTS.md`, `README.md` files, `.claude/` or `.mcp.json`. The main session changes them.
- Edit the case file as text. Put large files in `target/`. Delete your temporary files at the end.
- Do not change the names or the types of the events and the methods.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Library batch | extend | `api/src/library/batch.rs` | It has the items of a batch and the replaced single tracks. |
| Release replacement | reuse | `api/src/library/mod.rs` | `LibraryContents::add_release` replaces a saved release at its position. |
| Library batch cases | extend | `api/cases/library-batch-cases.json` | The Rust, Swift and Kotlin runners use this file. |

## Change

- When a batch gets a release that is in the Library, the model calls `add_release` for it. The batch records a new item
  kind with the earlier release, the track GUIDs of the new content and the replaced single tracks.
- If the new content has no tracks, or is equal to the saved release, the model skips the release, as before.
- This item does not count in `batch_count`.
- Undo puts the earlier release back at the current position of the release. Then it restores the replaced single
  tracks that the Library does not contain, as for an added release. It does not call `cancel_new_add`.
- Undo does not change the release in these conditions:
  - The release is no longer in the Library.
  - The track GUIDs of the release are different from those that the batch recorded. A later action changed it.
  - `later_downloads` has a track of the release that the earlier release does not have.
- In the last condition, `batch_kept` gives all the track GUIDs of the release, as for an added release. In each other
  condition, this item gives nothing to `batch_kept`.
- A single track of the same batch can also be in the new content. When Undo puts the earlier release back, only the
  tracks of the earlier release can keep that single track. The present test in `Item::kept_tracks` uses
  `added_feeds` and the current release. Make it use the earlier release for a release that Undo puts back.
- `AddTrack` for a track that only the new content has: Undo must keep that track as a single track. Extend
  `add_single_track`, which does this for a release that a batch added. If the earlier release has the track, the event
  changes nothing.

## Cases

Give each case the owner item, and `"source": "Addition pill task 004"`.

- Extend the case "Undo keeps the release that was in the Library": before Undo, the title is "Replacement title" and
  the tracks are those of the replacement. The count stays 2. After Undo, the title and the track are the original ones.
- A release with track A is in the Library, and B is a single track. The batch has the release with A, B and C. The
  count is 0. After Undo, the release has A, and B is a single track again.
- The same batch, then a later download of C. `batch_kept` gives A, B and C, and the release stays with the three tracks.
- The same batch, then a later download of A. `batch_kept` gives nothing, and Undo puts the earlier release back.
- The same batch, then `AddRelease` with the same content. Undo puts the earlier release back.
- The same batch, then `AddRelease` with one more track. Undo keeps this release.
- The same batch, then `AddTrack` for C. After Undo, C is a single track.
- One batch with the single track C and then the release with A and C. After Undo, C is not in the Library.
- A release with no tracks in the batch does not change the saved release.

## Known limit: the records of a batch

The Library and the download models keep the record of a batch until its undo. No event tells a model that the undo of an
addition ended. `Commit` is for a removal.

The models do not remove a record by number or by time. An action that shows no pill leaves the undo of the earlier
pill valid. A record holds the identifiers of the added items and the items that the batch replaced. The pill
model gives only a valid undo number, so an old record has no effect. The records end with the process.

## Checks

Mechanical, in `api/` and `ffi/`: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and
`cargo fmt -- --check`. The main session runs the Swift and Kotlin programs.

There is no visual criterion.

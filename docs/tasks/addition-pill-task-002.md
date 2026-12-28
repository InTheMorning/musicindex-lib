# Addition Pill Task 002: The Corrections Of The Review

Owner: musicindex ADR 0174 R-NOTICE-6 items 4, 7, 8, 9 and 11. This task corrects the uncommitted work of
[task 001](addition-pill-task-001.md). Where the two files disagree, this file is correct.

## Rules For The Delegate

- Read `/home/citizen/.agents/skills/asd-ste100/SKILL.md` first. Write each comment and case name in Simplified
  Technical English.
- Do not commit, push or change a file outside this repository.
- Do not change `docs/`, `AGENTS.md`, `README.md` files, `.claude/` or `.mcp.json`. The main session changes them.
- Edit the case files as text. Put large files in `target/`. Delete your temporary files at the end.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Library batch | extend | `api/src/library/batch.rs` | Task 001 made it. |
| Download model | extend | `api/src/download/model.rs` | It has the download batch. |
| Download queue | extend | `api/src/download/queue.rs` | It has the failed jobs. |

## Change 1: A New Batch Does Not End An Earlier Batch

- The Library model and the download model keep each batch under its `undo` number, for example in a `BTreeMap`. Only
  the undo of a batch removes it. A second batch, also an empty one, does not change the first batch.
- The Library event `Load` keeps the batches. The download event `Launch` continues to make a new model.
- Reason: an action that shows no pill leaves the earlier pill and its **Undo** on the screen. The pill model decides
  which undo number is valid.

## Change 2: The Library Decides Which Items Stay

- Change `LibraryEvent::UndoAddBatch { undo, keep }` to `UndoAddBatch { undo, later_downloads: Vec<String> }`. One
  private function decides for each item of the batch if it stays. `batch_kept` and `UndoAddBatch` use it.
- For a release of the batch, use the tracks that the release has in the Library now, not its tracks at the addition.
  The release stays when one of these tracks is in `later_downloads`.
- A release does not stay because a different release that stays has the same track. Example: the batch adds R(A, X)
  and S(B, X), and A is in `later_downloads`. R stays with A and X. S leaves. `batch_kept` gives A and X.

## Change 3: The Replaced Single Tracks

- A replaced single track comes back after the last of the tracks that were before it and that are in the list now. If
  there is none, it comes back at the start. Do not use the saved index.
  - Example: singles A, B, C. The batch adds R(B) and then S(A, D). S stays. The undo gives B, C.
- Two saved single records with the same track GUID both come back.
- A single track that comes back to the Library while a release of a batch has it must stay after the undo of that
  batch.
  - The events are `AddTrack` and `Add` with tracks. They do nothing when a release contains the track.
  - If only releases of batches contain the track, record it as a replaced single track of that release. Its position is
    the end of the list. Record it one time.

## Change 4: The Failed Download

- When `EnqueueBatch` starts a job that was in the failed state, the batch keeps the earlier queue entry. The undo of
  the batch puts this entry back in the failed state, with its earlier data and position, and deletes no other data.
  The entry comes back only for a job that the undo removes. The entry is in the `SaveQueue` effect of the undo.
- `batch_count` continues to count this job.

## Change 5: Bindings And Cases

- Change `ffi/src`, and the Swift and Kotlin programs in `ffi/tests`, for the changed event.
- Correct the case that says that a second batch replaces the first batch, and the case with `Load`.
- Add one Library case for each example or bullet of changes 1 to 3. Also add a case in which a changed release has a
  later download of a new track.
- In the runners of the three languages, compare the titles and the audio addresses of the single tracks. In one case,
  give the single track and the track of the release different data.
- Add download cases for change 1 (two batches, one empty batch between an addition and its undo) and for change 4.

## Checks

Mechanical, in `api/` and `ffi/`: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and
`cargo fmt -- --check`. The main session runs the Swift and Kotlin programs.

There is no visual criterion.

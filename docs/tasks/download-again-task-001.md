# Download Again Task 001: A New Download Of A Track With A Pending Deletion

Owner: musicindex ADR 0174 R-NOTICE-2 item 7 and R-NOTICE-6 items 7, 9 and 11. Do this task after
[addition pill task 003](addition-pill-task-003.md).

## Goal

A removed download stays as a **pending deletion** until its undo ends: `MarkForDeletion`, and then `Keep` or `Commit`.
It does not show. Two faults occur when the person downloads the track again in that time:

1. The file is there, or a job is queued or running. The new `Enqueue` starts nothing, and `Commit` then deletes the
   file.
2. The removed job was in the failed state. The new `Enqueue` starts a job, and `Commit` then deletes its new file.

## Rules For The Delegate

- Read `/home/citizen/.agents/skills/asd-ste100/SKILL.md` first. Write each comment and case name in Simplified
  Technical English.
- Do not commit, push or change a file outside this repository.
- Do not change `docs/`, `AGENTS.md`, `README.md` files, `.claude/` or `.mcp.json`. The main session changes them.
- Edit the case files as text. Put large files in `target/`. Delete your temporary files at the end.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Download model | extend | `api/src/download/model.rs` | It has the batches, the job sequence numbers and the pending deletions. |
| Download cases | extend | `api/cases/download/model-cases.json` | The Rust, Swift and Kotlin runners use this file. |

## Change 1: The Cases First

Before you change the model, write one case for each fault. Run `cargo test` and make sure that the two cases fail. Give
the failure text of each case in your report.

## Change 2: The Model

- `can_download` is `true` for a track with a pending deletion, because its download does not show.
- When `Enqueue` or `EnqueueBatch` gets a track with a pending deletion, the pending deletion ends. The model gives one
  `SavePendingDeletions` effect for the event, only if a pending deletion ended.
  - With a file, or a queued or running job, the model keeps it and starts no new job. The download shows again.
  - With no file and no such job, a new job starts, as for each other track.
- Each of these tracks counts in `batch_count` and has the sequence number of the action, as a new job has.
- A subsequent `Commit` for the track does nothing to it, because no pending deletion is there.

## Change 3: The Undo Of The Batch

R-NOTICE-6 item 7 gives the earlier state back. The earlier state of such a track is the pending deletion.

- `UndoEnqueueBatch` makes the pending deletion again for each track of the batch that had one. It gives the
  `SavePendingDeletions` effect.
  - With a file or a job from before the action, it deletes and cancels nothing.
  - With a new job, it removes the job and its file, as for each other track. A failed job comes back in the failed
    state, as task 002 gives.
- A track that stays because of `keep` or a later request gets no pending deletion again.
- `Keep` for the track before the undo of the batch: the removal is undone, so the earlier state is a visible download.
  The undo of the batch then makes no pending deletion again. It does not delete a file or a job from before the action.
- The removal undo cannot end with `Commit` while the undo of the batch is possible. The pill model gives this
  sequence.

## Cases

- The two faults.
- The undo of a batch that contains a track with a pending deletion and a file, then `Commit`: the file goes only at
  `Commit`.
- The same batch, with `Keep` before the undo of the batch: the file stays and shows.
- A batch that starts a removed failed job again, then its undo, then `Keep`: the failed job shows.
- `can_download` in the queries of the cases above.
- If an existing case expects the earlier result, name it in your report.

## Checks

Mechanical, in `api/` and `ffi/`: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and
`cargo fmt -- --check`. The main session runs the Swift and Kotlin programs.

There is no visual criterion.

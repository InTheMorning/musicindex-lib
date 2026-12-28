# Addition Pill Task 003: Undo Keeps A File That A Later Action Also Asks For

Owner: musicindex ADR 0174 R-NOTICE-6 item 9. The orchestrator session gave this reading of item 9 on 2026-12-28. It is
not an operator choice.

## Goal

The undo of a batch must not delete the result of a later action. Example: track A is in the Library. **Download** adds
A and B to the downloads. The two files are complete.

Then the person adds a release with A and C, and the automatic
download is on. The app sends `Enqueue` with A and C. A starts no job, because its file is there. **Undo** of the batch
must keep the file of A and delete the file of B.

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

## Change

- `Enqueue` or `EnqueueBatch` can get a job for a track that has a file, or a queued or running job. The model then
  records the sequence number of this request for the track. The job starts nothing, as before. It does not count in
  `batch_count`, and the undo of the new batch does not delete the track.
- `later_downloads(undo)` also gives each track with a visible download and a later request.
- `UndoEnqueueBatch` keeps each track with a later request, also when the track is not in `keep`. The Library model gives
  only the tracks that the batch added to the Library, so `keep` does not contain track A of the example.
- A removed download loses its recorded request.
- A track with a pending deletion is not part of this task. Keep its behavior.
- Do not change the names or the types of the events and the methods.

## Cases

- The example of the goal, with the files complete.
- The same example with a running job for A.
- A second batch contains A, which is in the first batch, and D. The count of the second batch is 1. The undo of the
  second batch deletes only D.
- With no later request, the undo deletes A and B.

## Checks

Mechanical, in `api/` and `ffi/`: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and
`cargo fmt -- --check`. The main session runs the Swift and Kotlin programs.

There is no visual criterion.

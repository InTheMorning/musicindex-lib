# Page Button Task 001: The Button Of A Page Adds And Removes

The right button of a page is a button again. On a release page it adds the release, and in each other state it removes the
release with an undo. The text that named the ⋯ menu goes away.

The owners are musicindex ADR 0126 R-LIBRARY-7, ADR 0166 R-PAGEHEADER-3 item 9 and R-PAGEHEADER-5 item 1, and ADR 0174
R-NOTICE-2. The records are in `/home/citizen/build/musicindex/docs/adr/`. Read these rules first. Do not change that
repository.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Page actions | extend | api/src/page_header.rs | It has `PageRightIcon` and the page menu. |
| Release state | reuse | api/src/download/item_state.rs | `LibraryItemState` has the seven states. `tap()` is the tap of a row and does not change. |
| Download step function | extend | api/src/download/model.rs | It has the pending deletions that make the undo of a removal possible. |
| Download queue | extend | api/src/download/queue.rs | `start` selects the next job. |
| Undo pill | reuse | api/src/pill.rs | `RemovedItem::Release` has the text and the undo. |
| Text catalog | extend | language/texts/en.ftl | It has "Add to Library" and "Remove from Library". It loses the old texts. |
| Binding | extend | ffi/src/api.rs | It has the page types. `ffi/src/download.rs` has the download events. |

## Work

### 1. The action of the button

In `api/src/page_header.rs`, next to `page_actions`:

```rust
/// The state of the right button of a page
pub enum PageButtonState {
    /// A release page or a show page, public or private.
    Release { state: LibraryItemState },
    /// A public playlist page, an artist page or a curator page.
    Follow { following: bool },
}
/// The action of a tap on the right button of a page
pub enum PageButtonAction { AddToLibrary, RemoveFromLibrary, Follow, Unfollow }
/// The right button of a page
pub struct PageButton {
    pub action: PageButtonAction,
    /// The hint for the screen reader. Only a release page has it.
    pub hint: Option<String>,
}
pub fn page_button(state: &PageButtonState, language: Language) -> PageButton
```

- `NotInLibrary` gives `AddToLibrary`. Each of the other six states gives `RemoveFromLibrary`. Write each state in the
  `match`, with no `_` arm.
- The hint is the existing text `ActionAddToLibrary` or `ActionRemoveFromLibrary`. `Follow` and `Unfollow` have no hint.
- Correct the documentation of `PageRightIcon::Library`: the button adds and removes.
- `LibraryItemState::tap()` does not change.

### 2. Delete the text of the state icon

Delete `release_state_text`, `ReleaseStateText`, `MoreSign`, their binding, their cases (`release_state_text_cases`), the
code of the three runners for these cases, and each message of `language/` that only this function uses (the `release-…`
messages from `release-not-in-library` to `release-retry-hint`, and `page-more` if no other code uses it). Delete them in
English and French. Do not change old task files.

### 3. A removal stops the downloads, and Undo puts them back

Today `DownloadEvent::MarkForDeletion` only hides a download. A running task continues, and a queued job can start. Change
this:

- `MarkForDeletion` and `Keep` get the field `now_ms: u64`, as `Commit` has.
- A job whose track is in `pending` never starts. `DownloadQueue::start` must skip it. It keeps its position, its source
  and its number of tries in the queue.
- `MarkForDeletion` for a track with a running job gives `CancelTask` for its task. The job goes back to
  `DownloadJobState::Queued`. The number of tries does not change. A late `Completed` or `Progress` of the canceled task
  changes nothing, and `may_store` gives `false` for that task. The slot is free, so a different queued job can start.
  A running job whose platform task is not registered at this time gets `CancelTask` when `TaskStarted` arrives.
- `Keep` for a track with a queued job makes the job available again, and the model starts it if a slot is free.
- The effect sequence of `MarkForDeletion` is `SavePendingDeletions`, then `CancelTask` for each task, then the effects of
  `advance`. When no running job stops, it gives only `SavePendingDeletions`, as now. The sequence of `Keep` is
  `SavePendingDeletions`, then the effects of `advance`. When no queued job comes back, it gives only
  `SavePendingDeletions`, as now.
- `UndoEnqueueBatch` can put a track in `pending` again. It must stop a running job of that track in the same way.
- An `Enqueue` of a track in `pending` removes the track from `pending`, as now. A held job then starts again.
- A failed job stays failed in `pending`, and `Keep` shows it as failed again.
- After a restart, `Launch` with the stored pending deletions deletes the held jobs, as now. `Recovered` before or after
  `MarkForDeletion` must not resume a task of a pending track.
- Do not write a second list of held jobs. `pending` is that list.

`ffi/src/download.rs` binds the new fields. A binding only changes types.

### 4. Cases

Add shared cases. The Rust, Swift and Kotlin runners read each field.

1. `api/cases/page-actions-cases.json`, `page_button_cases`: the seven states and the two follow values, in English and
   French, with the action and the hint.
2. `api/cases/download/model-cases.json`: a release with a complete file, a running job with 1 earlier try, and a queued
   job. `mark_for_deletion` for the three tracks gives the cancel effect, and no job of the release starts. A job of a
   different feed that waits for a slot starts. A late `completed` of the canceled task changes nothing. `keep` starts
   the first held job again. The file state, the queue sequence and the number of tries are the same as before.
3. The same removal and then `commit`: the jobs and the files go, and nothing starts.
4. A running job with no registered task, then `mark_for_deletion`, then `task_started`: `cancel_task`.
5. `mark_for_deletion` and then `wake`: no held job starts.
6. Undo of a batch that took a running job out of `pending`: the task stops, and the job is hidden again.
7. `api/cases/pill-cases.json`: an addition of one release gives no pill, and a removal of one release gives its text and
   one undo. Add a case only if none has this result now.

Existing cases of `mark_for_deletion` and `keep` get `now_ms`. Correct their expected effects only where this task changes
the behavior. List each changed expected effect in the report.

### 5. Documentation

Change the lines on `release_state_text` in `api/README.md`: `page_button` gives the action of the right button. Do not
change `AGENTS.md`.

## Acceptance criteria (mechanical)

1. `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass in `language`, `api` and
   `ffi`.
2. `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh` pass, if the sandbox can run them. Report each check that did
   not run.
3. `grep -rn 'release_state_text\|MoreSign\|ReleaseStateText' api ffi language --exclude-dir=target` gives no result.

Visual: none in this repository. The phone app sessions do the check on a phone.

## Constraints

Do not commit. Change only `language/`, `api/` and `ffi/`. Write comments in Simplified Technical English
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Put temporary files of more than 100 MB in `target/`.

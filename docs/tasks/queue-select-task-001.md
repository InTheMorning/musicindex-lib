# Queue Select Task 001: Row Identities, The Selection And The Batch Event Of The Queue

The owner is musicindex ADR 0171 (`a714d38`): R-QUEUESELECT-1 item 6, R-QUEUESELECT-2 items 2 to 8, R-QUEUESELECT-3 and
R-QUEUELOOK-2 item 4. This task gives its mechanical checks 1 to 5. Rainbrook ADR 0034 owns the queue model.

Read `~/.agents/skills/asd-ste100/SKILL.md` before you write prose. Do not commit. Do not edit a different repository.
Change only the files that this task names. Do not change `docs/tasks/episode-songs-task-002.md` or `.claude/`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Queue model and events | extend | `api/src/player/queue.rs` | It holds the three sections, `RemoveUpNext`, `RestoreUpNext`, `PlayNext` and `AddToQueue` |
| Library and download rule of a track | extend | `api/src/download/track_actions.rs` | It selects the Library toggle and the Download toggle from the state |
| Action labels | reuse | `api/src/download/track_actions.rs` | `TrackRowAction::item` gives each label of the menu |
| Pill of Play Next and Add to Queue | extend | `api/src/pill.rs` | It gives the count text and the type `UpNextPlace` |
| Text keys | extend | `language/src/lib.rs` | It is the one list of the message keys |
| Player binding | extend | `ffi/src/player.rs` | It binds the queue |
| Player case runners | extend | `api/tests/player_cases.rs` | The runner of the queue cases already does events and views |

## Work

1. Row identity. Add the submodule `api/src/player/queue/select.rs`, so that `queue.rs` does not grow with this subject.
   - Add `QueueRow { id: String, section: QueueSection, index: u32, item: QueueItem }` and
     `PlaybackQueue::rows(&self) -> Vec<QueueRow>`. It gives the rows in the sequence of the screen: `up_next`, then the
     context items after `context_position` (all items when there is no position), then the history. `index` is the index
     that `PlayRow` uses. The current item is not a row.
   - The `id` is a text that the app does not read. It stays the same while the row stays in its section:
     - Up Next: `up_next:` and the item ID. The first of two equal IDs has priority.
     - Context: `context:`, the context ID, `:` and the index in the full context.
     - History: `history:` and a serial number of the history entry. One item ID can be in the history two times.
   - Each new `HistoryEntry` gets the next serial number from a counter of `PlaybackQueue`. A number is not used again
     while the queue object exists. The number and the counter are not in the stored file (`serde(skip)`), so the bytes
     of `queue.json` do not change. `read` gives new numbers, from the oldest entry (0) to the newest entry.
2. Selection. Add `QueueSelectedRow { id: String, state: LibraryItemState }`. The app supplies the state of the track.
   Add `PlaybackQueue::selection(&self, rows: &[QueueSelectedRow], language: Language) -> QueueSelection`:
   - `rows: Vec<String>`: the IDs that still name a row, in the sequence of the screen, each one time. The app keeps this
     list as its new selection after each queue change.
   - `count_text`: a new text key `queue-selected-count` with the number of these rows. English: `1 selected` and
     `3 selected`. French: `1 sélectionnée` and `3 sélectionnées`. Use `PLURAL` as the adjacent texts do.
   - `remove: QueueBatchItem`, with `active` true when one of the rows is in Up Next.
   - `actions: Vec<QueueBatchItem>` in the sequence Play Next, Add to Queue, Add to Playlist, Add to Library, Download.
   - `actions_active`: true when there is one row or more.
   - `QueueBatchItem { action: QueueBatchAction, label: String, active: bool }`. The first three actions are active with
     one row or more. Add to Library and Download are active when one selected track can use them.
3. The Library and download rule. A track can use Add to Library when its state is `NotInLibrary`. It can use Download
   when `track_row_actions` gives Download for its state, and not Remove Download. Take the two rules out of
   `track_row_actions` into two functions that the two callers use. Do not write a second copy of the rule.
4. Batch event. Add `QueueBatchAction { Remove, PlayNext, AddToQueue, AddToPlaylist, AddToLibrary, Download }` (JSON
   snake case) and `QueueEvent::Batch { action, rows: Vec<QueueSelectedRow>, copy_id: String }` (JSON type `batch`):
   - The queue ignores an ID that names no row, and a second equal ID. When no row stays, or no track can use the action,
     nothing changes and the result is `None`.
   - `Remove`: removes only the rows of Up Next with the present `remove` function. The result is
     `QueueResult::Removed`, and `RestoreUpNext` puts the rows back. With no row of Up Next the result is `None`.
   - `PlayNext` and `AddToQueue`: put one copy of each row at the start or at the end of Up Next, in the sequence of the
     screen. The selected rows stay. Copy number n (from 1) gets the ID `{copy_id}-{n}`. The app supplies a new `copy_id`
     for each event. The result is the new `QueueResult::Copied { place: UpNextPlace, tracks: u32 }`, with the type of
     `pill.rs`, so that the app can send `PillEvent::AddedToUpNext`.
   - `AddToPlaylist`, `AddToLibrary` and `Download`: the queue does not change. The result is the new
     `QueueResult::RunBatch { action: QueueBatchAction, items: Vec<QueueItem> }`, with the items in the sequence of the
     screen. Add to Library and Download give only the tracks that can use the action, and each track (feed GUID and
     track GUID) one time. Add to Playlist gives each row.
5. Pill texts of Add to Queue (`pill-up-next-add`):
   - English: `Added to Queue` and `Added { NUMBER($count) } tracks to Queue`.
   - French: `Ajouté à la file d’attente` and `{ NUMBER($count) } pistes ajoutées à la file d’attente`.
   Change the text in each present case and test that has the old words. Do not rename a key, a type or an event.
6. Export the new types in `api/src/player.rs`. Bind each one in `ffi/src/player.rs`, in the form of the adjacent code.
   Reuse the present bindings of `LibraryItemState`, `UpNextPlace` and `QueueSection`. The new methods of the bound
   `PlaybackQueue` are `rows()` and `selection(rows, language)`. A language is a text tag, as in the adjacent functions.

## Tests

Add `api/cases/player/queue-select-cases.json`, with the `owner` musicindex ADR 0171 and its rule. A step has an `event`
and its `result`, and it can have `view`, `rows` (the ID, section, index and item ID of each row) and `selection` (the
input, the language and the complete expected value). Run it in `api/tests/player_cases.rs`,
`ffi/tests/swift/player/main.swift` and `ffi/tests/kotlin/player/PlayerCases.kt`, in the present step loop. Compare each
value that a step has. Update the two `queueResult` functions and the two `queueEvent` functions.

1. Each of the six actions, with rows of the three sections. The input sequence is different from the screen sequence.
   Each step gives the view, the result and the rows.
2. A selection with no row of Up Next: `remove` is not active, and `Remove` gives `none`.
3. An empty selection: no action is active, the count is 0, and each action gives `none`.
4. An ID that no longer names a row, and an ID two times in the input.
5. One item ID in the context and in the history. Each row has its own ID, and an action uses only the selected one.
6. One item ID two times in the history. Select one of them, then add an entry to a full history of 50 rows. The ID names
   the same row. A selected row that the limit removes leaves the selection.
7. `Remove` and then `restore_up_next` give the first queue again, with rows that are not adjacent.
8. Select rows of Up Next and of the context, end the current track with `next`, then `Remove`. Only the selected rows
   leave. The row that is now the current item is not in `selection.rows`.
9. The states: Add to Library and Download skip a track that has the state. Use each `LibraryItemState`. With no track
   that can use an action, its menu item is not active. One track in two rows is one time in the items.
10. The selection in English and in French, with the count 1 and the count 3.
11. `roundtrip` with history rows: the stored bytes have no serial number, and the new IDs are from the oldest entry.
12. Pill cases with the two new texts in English and in French, in `api/cases/pill-cases.json`. If its runners use only
    English, add the optional key `language` to the three runners.

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`. Do
not run the Swift and Kotlin checks. The main session runs them.

## Review findings

Astra examined the change on 2026-12-26. The main session examined each finding and changed no code.

- Two Up Next rows with the same ID can move a selection to the second row, and Undo then skips the removed row.
  The app must supply a new ID for each Up Next copy. The two apps use a UUID, so this state does not occur.
- A direct call of `PlaybackQueue::deserialize` gives each history row the serial 0. No code calls it.
  `PlaybackQueue::read` gives the correct serials.
- The Swift and Kotlin runners do not compare `isExplicit`, `versions` and the optional fields of a candidate.
  No selection case uses these fields.
- The byte check of `roundtrip` does not permit a case in which the reader changes the resume position.
  No present case does this.

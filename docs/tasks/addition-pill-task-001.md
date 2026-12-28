# Addition Pill Task 001: The Addition Pill With Undo, And No Pill For A Bell

Owner: musicindex ADR 0174 R-NOTICE-2 to R-NOTICE-6, and musicindex ADR 0172 R-PUSH-11 item 4. Read
`../musicindex/docs/adr/0174-*.md` first. It is read-only for you.

## Goal

An action that adds more than one selected item shows one pill with **Undo**. The crate gives the items that the action
added, and the step that takes them back. A bell shows no pill.

Choices of the `lib` session:

- One event, `PillEvent::Added`, gives each addition. The crate selects no pill, the short pill or the addition pill.
- The Library model and the download model keep the added items under the `undo` number of the pill. The app keeps no
  list of them. [Task 002](addition-pill-task-002.md) replaces the parts of changes 4 and 5 about one batch, `Load` and
  `keep`.
- An added release that contains a track with a later download stays complete, with the downloads of the action.
- A row of **Queue** or an entry of a playlist that the person moved also leaves with **Undo** (R-NOTICE-6 item 8).

## Rules For The Delegate

- Read `/home/citizen/.agents/skills/asd-ste100/SKILL.md` and `/home/citizen/.agents/skills/rust-dev/SKILL.md` first.
- Write each comment and case name in Simplified Technical English.
- Do not commit, push or change a file outside this repository.
- Do not change `docs/`, `AGENTS.md`, `README.md` files, `.claude/` or `.mcp.json`. The main session changes them.
- `/tmp` uses memory. Put large files in `target/`. Delete your temporary files at the end.
- Change only the lines that the task needs. Edit the case files as text. Do not write a case file again with a JSON
  serializer, because that changes the text of the other cases.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Pill model | extend | `api/src/pill.rs` | The overlay state of the bell pill becomes the addition pill. |
| Push model | extend | `api/src/push.rs` | It loses the undo of a bell. |
| Library model | extend | `api/src/library/mod.rs` | It has `add`, `add_release` and `cancel_new_add`. |
| Download model | extend | `api/src/download/model.rs` | It has `can_download` and `cancel_and_delete`. |
| Queue | extend | `api/src/player/queue.rs` | It has unique row identities and `Copied`. |
| Playlists | reuse | `api/src/library/playlists.rs` | `Remove` with the added entry identities is the undo. |
| Texts | extend | `language/texts/en.ftl` | It has the other pill texts. |
| Pill cases | extend | `api/cases/pill-cases.json` | The Rust, Swift and Kotlin runners use this file. |

## Change 1: The Bell

- Remove `PillEvent::BellOn`, `PillEvent::BellOff`, `PillContent::BellOn`, `Message::PillBellOn` and the text
  `pill-bell-on` in each language.
- Remove `PushEvent::UndoBell`, `BellUndo` and `bell_undo`. Only `RemoveBell` clears a stored choice.
- Remove the bell cases of `pill-cases.json` and the undo cases of `push-cases.json`. Before you delete a push case,
  make sure that a different case proves each of its rules that is not about the undo. If not, keep the case without its
  `undo_bell` steps.

## Change 2: The Pill

In `pill.rs`:

- Remove `PillEvent::AddedToUpNext`. Add these types, with the same derives and serde attributes as `Removal` and
  `UndoPillTime`:

```rust
/// The destination of added items
pub enum AddedTo { LibraryTracks, LibraryReleases, Playlist { title: String }, Downloads, UpNext { place: UpNextPlace } }

/// The items that one action of the person added
pub struct Addition {
    pub to: AddedTo,
    /// The number of items that the person selected. It decides if the pill shows.
    pub selected: u32,
    /// The number of items that the action added. The text shows it.
    pub added: u32,
}
```

- `Addition::text(&self, language)` gives the text. `UpNext` uses `UpNextPlace::text`.
- Add `PillEvent::Added { undo: u64, addition: Addition, time: UndoPillTime, now_ms: u64 }`:
  - `added` is 0: no change and no result.
  - `selected` is more than 1: the addition pill, with `undo`, the word `PillUndo` and the end time from `time`.
  - `selected` is 1 or 0, and `to` is `UpNext`: the short pill for `SHORT_PILL_MS`, with no undo.
  - `selected` is 1 or 0, and `to` is not `UpNext`: no change and no result. An earlier pill stays.
- `UndoEnd` gets `KeepAddition { undo: u64 }`: "The undo of an addition ends. The added items stay, and the app deletes
  no file."
- `PillModel::update` gives `Vec<UndoEnd>`:
  - `PutBack` for the **Undo** of a removal or of the addition pill on the screen.
  - `KeepAddition` when the addition pill leaves in a different way: `Clock`, `Action`, a new pill (a removal, an addition
    or a short pill) and `Background`.
  - `Discard` only for a removal, as at this time. When one event ends the two undos, `KeepAddition` is first.
- The addition pill covers a removal pill, as the bell pill did. After the addition pill ends or its **Undo**, the
  removal pill comes back for the rest of its time. `Undo` with the number of the covered removal still operates, and the
  addition pill then stays.
- `PillView.undo` is the undo that the system undo does: the undo of the addition while its pill shows, and if not, the
  pending removal undo. Write this in its doc comment.
- Change the citations of ADR 0139 in `api/` and `ffi/` to ADR 0174, also the `owner` texts in `pill-cases.json`.

## Change 3: The Texts

Four new messages after `pill-up-next-add`, with `count`, and `title` for the playlist:

| Message | English, one / other | French, one / other |
| --- | --- | --- |
| `pill-add-tracks` | `Added 1 track to Library` / `Added 12 tracks to Library` | `1 piste ajoutée à la bibliothèque` / `12 pistes ajoutées à la bibliothèque` |
| `pill-add-releases` | `Added 1 release to Library` / `Added 3 releases to Library` | `1 sortie ajoutée à la bibliothèque` / `3 sorties ajoutées à la bibliothèque` |
| `pill-add-playlist` | `Added 1 track to "Night Drive"` / `Added 12 tracks to "Night Drive"` | `1 piste ajoutée à « Night Drive »` / `12 pistes ajoutées à « Night Drive »` |
| `pill-add-downloads` | `Added 1 track to downloads` / `Added 12 tracks to downloads` | `1 piste ajoutée aux téléchargements` / `12 pistes ajoutées aux téléchargements` |

Use `{ NUMBER($count) }`. Use the same quotation marks, spaces and isolation as the other pill texts. `fr-CA.ftl` has only
the texts that are different from `fr.ftl`, so it gets a text only if its words are different.

## Change 4: The Library

In `api/src/library/mod.rs` (a new private module `batch.rs` is permitted for the record):

- `LibraryEvent::AddBatch { undo: u64, items: Vec<LibraryAddItems> }`. "Adds the items of one action on more than one item,
  and keeps the added items for its undo. It replaces the earlier batch."
  - A release that is in the Library stays without a change and is not an added item. A release that is not there goes in
    with `add_release`. The record keeps each single track that `add_release` replaced, with its index.
  - A track goes in with `add_track`. It is an added item only if its GUID was not in the Library.
- `LibraryModel::batch_count(undo: u64) -> u32`: the added items. One release is one item, and one track of a `Tracks` item is
  one item. It gives 0 for an unknown number.
- `LibraryModel::batch_kept(undo: u64, later_downloads: &[String]) -> Vec<String>`: the GUIDs of the tracks in the added items
  that `UndoAddBatch` leaves in the Library. An added item stays in these conditions:
  - It is a release, and one of its tracks is in `later_downloads`. Each of its tracks stays.
  - It is a track that is in `later_downloads`.
  - It is a track that is now in a release that the batch did not add.
- `LibraryEvent::UndoAddBatch { undo: u64, keep: Vec<String> }`. `keep` is the result of `batch_kept`. It goes through the added
  items from last to first. It removes each release and each single track that does not stay, and calls `cancel_new_add` for
  the feed, as `RemoveRelease` does.
  - For a removed release, it puts back the replaced single tracks at their index.
  - The batch then ends. An unknown number changes nothing.
- `Load` ends the batch.

## Change 5: The Downloads

In `api/src/download/model.rs`:

- Each accepted job of `Enqueue` and `EnqueueBatch` gets the sequence number of its event. A job that `can_download` refuses gets
  no new number. `cancel_and_delete` removes the number.
- `DownloadEvent::EnqueueBatch { undo: u64, jobs: Vec<DownloadJob>, now_ms: u64 }`. It does the same as `Enqueue` and keeps the
  batch for the undo. `jobs` can be empty: the app sends it also for an addition to the Library with no automatic
  download, because the model must know which downloads came later. Give the two events one shared function.
- `DownloadModel::batch_count(undo: u64) -> u32`: the tracks that the batch started, each GUID one time. It gives 0 for an
  unknown number.
- `DownloadModel::later_downloads(undo: u64) -> Vec<String>`: the GUIDs with a visible download or job that started after the
  batch. It also gives a job of the batch that the person started again. It gives an empty list for an unknown number.
- `DownloadEvent::UndoEnqueueBatch { undo: u64, keep: Vec<String>, now_ms: u64 }`. `keep` is the result of
  `LibraryModel::batch_kept`. It uses `cancel_and_delete` for the jobs and files that still have the number of the batch and
  are not in `keep`. A file from before the action stays. The batch then ends. An unknown number gives no effect.

## Change 6: Queue

- `QueueResult::Copied` gets `ids: Vec<String>`: the identities of the copies, in the sequence of the copies.
- `QueueEvent::RemoveAdded { ids: Vec<String> }`: "Takes back the added rows that are still in Up Next." It removes each Up Next
  item with one of these identities. The current item, the history and the context do not change. The result is `None`.

## Change 7: The Bindings

Make the same changes in `ffi/src/` (pill, push, Library, download and player), with no rule of their own. Update the Swift
and Kotlin programs in `ffi/tests/` for each new, changed and removed type and method. `wasm/` changes only if it uses one
of these types.

## Cases

Use the shared case files, so that the Rust, Swift and Kotlin runners run them. Give the owner "musicindex ADR 0174
R-NOTICE-6" with the item, and the source "Addition pill task 001".

Pill cases:

- Each destination with `added` 1 and 12 and `selected` 12, in English, `fr` and `fr-CA`.
- `selected` 12 and `added` 1 gives the pill `Added 1 track to Library` with an undo. `added` 0 gives no pill.
- `selected` 1 for the Library, a playlist and the downloads gives no pill, no undo and no result. An earlier addition pill and an
  earlier removal pill stay.
- Play Next and Add to Queue for one track: the short pill, 3 s, no undo. For three tracks: the addition pill, 10 s, with an
  undo. Change the existing `added_to_up_next` steps to the new event.
- `time` as `at_least` and as `until_next_action`. `action` ends the second one with `keep_addition`.
- The addition pill ends by the clock: `keep_addition`. A later `undo` with its number gives no result.
- A removal pill comes back after an addition pill, for the rest of its time, after the clock and after the undo of the
  addition. The removal undo then still operates.
- An addition pill over a removal pill with no end time: the first `action` ends the addition, and the removal pill comes back.
- `background` with an addition pill over a pending removal: `keep_addition`, then `discard`.
- A new addition, a short pill and a removal each replace the addition pill. A removal also discards the earlier removal.
- `undo` with the number of a covered removal while the addition pill shows.

Library cases:

- 12 tracks with 11 in the Library: the count is 1, and the undo removes only that track.
- Three releases, of which one is in the Library: the count is 2, and the undo keeps the earlier release without a change.
- A release that replaces two single tracks: the undo puts them back at their position.
- A track in `later_downloads` stays, and the other tracks leave. A release with such a track stays, and `batch_kept` gives all
  its tracks.
- A track of the batch that a later `add_release` put in a release stays.
- A second batch replaces the first one, so the undo of the first number changes nothing.

Download cases:

- The undo of a batch stops a queued job and a running job, deletes a file that the batch stored, and keeps a file from before.
- `later_downloads` after an empty batch, and after a new `enqueue` of a failed job of the batch. The undo keeps the two.
- `keep` keeps a job of the batch. A second undo with the same number gives no effect.

Queue cases:

- `remove_added` after Play Next and after Add to Queue, with one row that plays, one row that moved and one earlier copy of the same
  track. The row that plays continues, the moved row leaves, and the earlier copy stays.

Playlist case: `remove` with the added entry identities keeps an earlier entry of the same track.

## Checks

Mechanical:

1. In `api/`, `ffi/`, `language/` and each other crate that you change: `cargo build`, `cargo test`,
   `cargo clippy --all-targets -- -D warnings` and `cargo fmt -- --check`.
2. `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`, if your sandbox has the tools.
3. `git diff` shows no change in an existing case, except where a rule of this file changes it.

Visual: none. The phone apps do the visual checks of ADR 0174.

## Report

Give the list of the changed files, the result of each check, each existing case that you changed or removed with its
reason, and each rule that you could not obey.

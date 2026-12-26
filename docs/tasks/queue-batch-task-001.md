# Queue Batch Task 001: A Track That Fails Does Not Stop The Batch

Owner: musicindex ADR 0171 R-QUEUESELECT-2 and R-QUEUESELECT-3 item 1. The rule is an orchestrator choice of
2026-12-26, and it is open for the operator.

## Goal

The queue gives the items for **Add to Playlist**, **Add to Library** and **Download**. The app then reads the pages and
calls `library_add_tracks`. That function gives an error when one item has no page or no audio. The full batch then does
nothing.

A new pair of functions gives the pages and the tracks of a batch. An item that the batch cannot use does not stop the
other items, and the result names it.

## Files to read

- `/home/citizen/.agents/skills/asd-ste100/SKILL.md` for each comment and text
- `api/src/library/add.rs`, `api/src/library/mod.rs` (the re-exports) and `api/src/url.rs` (`is_private_key`)
- `ffi/src/library.rs`, from `LibraryAddError` to `library_add_tracks`
- `library_add_cases` in `api/tests/library_cases.rs`, and the code for `add_cases` in
  `ffi/tests/swift/library/main.swift` and in the Kotlin library runner
- `api/cases/library-read-add-cases.json`, key `add_cases`

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Library track from a page | extend | api/src/library/add.rs | Move the body of the closure of `library_add_tracks` into one private function. The two callers use it. |
| Page opens of a batch | extend | api/src/library/add.rs | `library_add_track_page_opens` makes the opens. The new function filters its input. |
| Private key test | reuse | api/src/url.rs | `is_private_key`. |
| Add cases | extend | api/cases/library-read-add-cases.json | A new target type `batch`. |

## Rust API

In `api/src/library/add.rs`, with the usual re-exports:

```rust
/// One item of a batch
pub struct LibraryBatchItem {
    /// The item of the queue.
    pub item: FeedPageItem,
    /// The track that the phone keeps, or `None`.
    pub kept: Option<LibraryTrack>,
}

/// The tracks of a batch
pub struct LibraryBatchTracks {
    /// The tracks in input sequence.
    pub tracks: Vec<LibraryTrack>,
    /// The items that the batch cannot use, in input sequence.
    pub unused: Vec<FeedPageItem>,
}

pub fn library_batch_page_opens(items: &[LibraryBatchItem]) -> Vec<FeedPageEvent>;
pub fn library_batch_tracks(items: Vec<LibraryBatchItem>, pages: &[FeedPageView]) -> LibraryBatchTracks;
```

Rules:

1. An item with a kept track gives that track, also when its key is private. It needs no page.
2. An item with no kept track and with a private feed key or a private track key needs no page. It goes to `unused`, and
   the function does not examine the pages for it.
3. `library_batch_page_opens` gives the opens of `library_add_track_page_opens` for each other item.
4. Each other item uses the same rule as `library_add_tracks`. When that rule gives an error, the item goes to `unused`.
   Thus a failed page and a page that the app did not give have the same result.
5. A repeated item stays repeated, in `tracks` and in `unused`.
6. `library_add_tracks` and `library_add_track_page_opens` do not change their results. Their present cases stay.

## Binding

`ffi/src/library.rs` gets the records `LibraryBatchItem` and `LibraryBatchTracks` and the two functions with the same
names. The binding changes only types. `library_batch_tracks` and `library_batch_page_opens` can return
`LibraryBindingError`, because the conversion of a kept track reads JSON fields. Do not add a value to
`LibraryAddError`.

## Cases

Add these cases to `add_cases`. The target type is `batch`. An item of `queue` can have the key `kept` with a stored
track. The key `expected` has the type `batch`, `tracks` and `unused` (the track GUIDs). Compare the opens with
`pages_from_target`, as the present cases do. The file has mixed formatting, so insert text and do not write the full
file again.

1. All items resolve. The tracks are equal to the result of `library_add_tracks` for the same input, and `unused` is
   empty. The Rust test also compares the two functions.
2. The page of the second feed failed. The items of the first and the third feed give tracks.
3. The second feed has no page in the input (the app could not read it). The result is the same form as case 2.
4. An item without audio and without a page row is between two good items.
5. The sequence is: a failed item, a kept item, a good item. The tracks are the kept track and then the good track.
6. A private track with no kept track goes to `unused` and gives no page open. Use a private feed key and, for a second
   item, a private track key.
7. A private track with a kept track gives the kept track and no page open.
8. No item resolves. `tracks` is empty, and `unused` has each item.
9. A good item and a failed item are each two times in the input. Each stays two times.
10. An empty input gives no open, no track and no unused item.

The Rust test and the Swift and Kotlin runners run each case. For a page of an item that must have no page, the
opens in the case show it.

## Checks

All criteria are mechanical. Run `cargo fmt --all`, `cargo clippy -p musicindex-api -p musicindex-ffi --all-targets --
-D warnings` and `cargo test -p musicindex-api -p musicindex-ffi`, with `CARGO_BUILD_JOBS=4`. Do not run the Swift and
Kotlin scripts. The main session runs them.

- Do not commit. Do not change `docs/tasks/`, `.claude/` or a different repository.
- Put temporary files of more than 100 MB in `target/`.
- Do not change the text of a present case.

## Review

Astra examined the diff on 2026-12-26 and found no defect in the code. It found two gaps in the cases, and the main
session added one case for each:

- A queue item with no candidate takes the page row of its track.
- A private track key goes to `unused`, also when a different item gives the page of the same feed.

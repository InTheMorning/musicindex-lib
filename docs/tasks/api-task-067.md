# API Task 067: The Menu And Slide Actions Of A Track Row

Owner: musicindex ADR 0152 R-SLIDE-5 (musicindex commit ed42383). The rules of the actions are R-SLIDE-1 to R-SLIDE-4.

Source: the orchestrator session, 2026-12-20. Before this task, each phone app made the items and the labels of the ⋯
menu of a track row in its own code. R-SLIDE-5 item 2 tells musicindex-lib to move that logic into the crate and to
name the function.

Status: done.

## Decisions

1. The function is `track_row_actions(input: &TrackRowInput) -> TrackRowActions` in
   `api/src/download/track_actions.rs`. It gives the ⋯ menu and the two slides from the same list. Thus a slide action
   is always also a menu item with the same label (R-SLIDE-4 item 1).
2. `TrackRowInput` has these fields:
   - `place`: `TrackRowPlace::List`, `TrackRowPlace::UpNext` or `TrackRowPlace::Playlist` (a personal playlist).
   - `state`: the `LibraryItemState` of the track (ADR 0126 R-LIBRARY-2).
   - `selecting`: `true` while **Select** is active.
   - `playable`: `true` when the row has a playable item. Without it, the row has no **Play Next**, **Add to Queue**
     and **Add to Playlist…**. Both apps hide or disable these items today when the row has no track.
   - `private_feed`: `true` for a track of a private feed. It adds **Copy RSS URL**, as Rainbrook has today.
3. `TrackRowAction` has the values `PlayNext`, `AddToQueue`, `AddToPlaylist`, `CopyRssUrl`, `AddToLibrary`,
   `RemoveFromLibrary`, `Download`, `RemoveDownload`, `RemoveFromPlaylist` and `RemoveFromUpNext`. Each item of the
   result is a `TrackRowItem` with `action`, `label` and `destructive`.
4. The labels are the glossary words: "Play Next", "Add to Queue", "Add to Playlist…" (with the character U+2026),
   "Copy RSS URL", "Add to Library", "Remove from Library", "Download", "Remove Download", "Remove from Playlist" and
   "Remove".
5. Only `RemoveFromPlaylist` and `RemoveFromUpNext` have `destructive: true` (R-SLIDE-3 item 5).
6. The Library toggle gives `AddToLibrary` for `NotInLibrary`, and else `RemoveFromLibrary` (R-SLIDE-2 item 3).
7. The Download toggle gives `Download` for `NotInLibrary`, `InLibrary`, `Failed` and `Partly`, and
   `RemoveDownload` for `Queued`, `Downloading` and `Downloaded` (R-SLIDE-2 item 4). A track has no state `Partly`.
   This task gives it `Download`, because some files are missing.
8. The ⋯ menu of each place, in this sequence (an item in brackets shows only under its condition):
   - `List`: [Play Next, Add to Queue, Add to Playlist…, if playable], [Copy RSS URL, if private], Download toggle,
     Library toggle.
   - `UpNext`: Download toggle, Remove.
   - `Playlist`: [Play Next, Add to Queue, Add to Playlist…, if playable], [Copy RSS URL, if private], Download
     toggle, Remove from Playlist.
   - Choice of this session: the menu of **Up Next** has no **Play Next** and no **Add to Queue**, so its slide to
     the right is empty (ADR 0152 open point 5). The menu of **Up Next** and of a playlist has no Library toggle,
     because no slide in those places has it.
   - Choice of this session: the result has no **Play**, **Move up** and **Move down**. Rainbrook for Android has
     them in the playlist menu. **Move up** and **Move down** are the path without the drag of ADR 0080 R-LIST-2,
     and the app keeps them. Open for the operator.
9. `TrackRowActions` has these fields:
   - `menu`: the ⋯ menu items in sequence.
   - `leading`: the slide to the right. The first item is nearest to the leading edge. It is **Play Next** and then
     **Add to Queue**, when the menu has them (R-SLIDE-1).
   - `leading_full`: `PlayNext` when `leading` has it, and else none (R-SLIDE-1 item 2).
   - `trailing`: the slide to the left. The first item is nearest to the trailing edge. In `List` it is the Library
     toggle and then the Download toggle (R-SLIDE-2 item 1). In `UpNext` and `Playlist` it is the remove action and
     then the Download toggle (R-SLIDE-3 item 1).
   - `trailing_full`: none in `List` (R-SLIDE-2 item 2). The remove action in `UpNext` and `Playlist` (R-SLIDE-3
     item 4).
10. With `selecting`, the result has no menu item and no slide action (R-SLIDE-4 item 4). Both apps hide the ⋯
    button while **Select** is active today.
11. The binding exports `track_row_actions` and the types in `ffi/src/download.rs`. The binding uses the
    `LibraryItemState` binding type that `ffi/src/download.rs` has.

## Files

- `api/src/download/track_actions.rs` (new), `api/src/download/mod.rs`
- `api/cases/download/track-actions-cases.json` (new)
- `api/tests/download_cases.rs`
- `ffi/src/download.rs`
- `ffi/tests/swift/download/main.swift`, `ffi/tests/kotlin/download/DownloadCases.kt`

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Library item state | reuse | api/src/download/item_state.rs | `LibraryItemState` is the state of ADR 0126 R-LIBRARY-2 that selects each toggle. |
| Download case runner | extend | api/tests/download_cases.rs | The test loops over the download subjects. The task adds the subject `track-actions`. |
| Swift download runner | extend | ffi/tests/swift/download/main.swift | The same subject loop in Swift. |
| Kotlin download runner | extend | ffi/tests/kotlin/download/DownloadCases.kt | The same subject loop in Kotlin. |
| Download binding | extend | ffi/src/download.rs | It has the binding type of `LibraryItemState`. |
| Track row actions | new | api/src/download/track_actions.rs | Searched api/src (info_menu.rs, page_header.rs, pill.rs, download/), publisher/src, Rainbrook MoreSheet.swift and BrowserPages.swift, Rainbrook for Android FeedPageScreen.kt, SearchRow.kt and PersonalPlaylists.kt. No crate function gives the items of a track row menu. `page_actions` is for a page header. |

## Case File

`api/cases/download/track-actions-cases.json` is a JSON array, as the other download case files. Each case has
`name`, `owner`, `source`, `input` and `expected`. `expected` is the serde form of `TrackRowActions`.

The cases cover:

- `List` with each of the seven states of `LibraryItemState`, with `playable: true`.
- `UpNext` and `Playlist` with each of the seven states. The review added the states `Queued`, `Downloading`,
  `Partly` and `Failed` in these two places, as ADR 0152 §How This Decision Is Checked asks.
- `List` with `playable: false`, and `List` and `Playlist` with `private_feed: true`.
- `List`, `UpNext` and `Playlist` with `selecting: true`.

Each runner also checks for each case that each item of `leading` and `trailing` is in `menu` with the same label, and
that `leading_full` and `trailing_full` are the first item of their slide (R-SLIDE-4 item 1).

## Acceptance Criteria

Mechanical:

1. The Rust test `download_cases` and the Swift and Kotlin download runners pass each case of
   `track-actions-cases.json`, with the check of R-SLIDE-4 item 1.
2. `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass for the workspace.
   `api/Cargo.toml` gets no HTTP client dependency.

Visual: none in this repository. The apps have the visual checks of ADR 0152.

## Notes For The Implementer

- Read `api/src/download/item_state.rs`, `api/tests/download_cases.rs`, `ffi/src/download.rs` and the two download
  runners first. Follow the style of those files.
- Do not commit. Do not change `AGENTS.md` or this task file. Write comments in Simplified Technical English
  (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
- Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test -p musicindex-api --test download_cases`, then `ffi/tests/swift/run.sh` and then
  `ffi/tests/kotlin/run.sh`. Do not run the two scripts at the same time.
- Put temporary files in `$TMPDIR`, and delete them at the end.

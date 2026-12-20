# API Task 068: The Download Entries Of A Release Menu And A Playlist Menu

Owner: musicindex ADR 0153 R-GROUPDL-1 to R-GROUPDL-4 (musicindex commit a1ee175). The words of R-GROUPDL-3 are open
for the operator.

Source: the orchestrator session, 2026-12-20. R-GROUPDL-4 item 1 tells musicindex-lib to extend `page_actions`.

Status: done.

## Decisions

1. `page_actions` gets a fifth parameter `downloads: Option<&PageDownloads>`. Before this task, the menu had the one
   item `PageMenuItem::Download`.
   - `PageDownloads` has `complete: bool` (the app has read each track of the page) and
     `states: Vec<Option<LibraryItemState>>` (the state of each track, `None` when the app does not know it).
   - `None` for `downloads`, `complete: false`, or a `None` state makes the state not sure (R-GROUPDL-2 item 3,
     R-GROUPDL-4 item 2).
2. `PageMenuItem::Download` stays and is the download entry. The new item `PageMenuItem::RemoveDownloads` is the
   remove entry. The two items take the place of the old `Download` in the menu sequence: `Download`, then
   `RemoveDownloads` (R-GROUPDL-1 item 5). The other items and their conditions do not change. The two entries show
   only where `Download` showed before.
3. In a sure state, the menu hides `Download` when each state is `Queued`, `Downloading` or `Downloaded`
   (R-GROUPDL-2 item 1).
4. In a sure state, the menu hides `RemoveDownloads` when each state is `NotInLibrary`, `InLibrary` or `Failed`
   (R-GROUPDL-2 item 2).
   - Choice of this session, open for the operator: a `Queued` track counts as a running download for the remove
     entry. The remove entry then stops it. If the rule applies word for word, a page with
     only `Queued` tracks has no entry.
     ADR 0152 R-SLIDE-2 item 4 also gives **Remove Download** to a `Queued` track.
   - A track has no state `Partly`. This task gives it both entries, because it has a file and a missing file.
5. `PageActions` gets two fields with the words of R-GROUPDL-3:
   - `download_word: Option<String>`: "Download All" when `track_count` is more than 1, and "Download" for 1. It is
     `None` when the menu has no `Download`.
   - `remove_downloads_word: Option<String>`: "Remove All Downloads" when `track_count` is more than 1, and
     "Remove Download" for 1. It is `None` when the menu has no `RemoveDownloads`.
   - `track_count` is the count of all tracks of the page, as before.
6. `FeedPage` gives `None` for `downloads`, because the download states are in the app. Its view thus has both
   entries. The app calls `page_actions` with the states to get the menu that it shows.
7. The binding `page_actions` in `ffi/src/api.rs` gets the parameter `downloads: Option<PageDownloads>` with the
   default `None`, with `#[uniffi::export(default(downloads = None))]`. An app that does not give it still compiles.
   The binding enum `PageMenuItem` gets `RemoveDownloads`, so the Swift `switch` and the Kotlin `when` must handle it.
   The binding record `PageActions` gets the two word fields. `PageDownloads` uses the `LibraryItemState` binding
   type of `ffi/src/download.rs`.

## Files

- `api/src/page_header.rs`, `api/src/feed_page.rs`, `api/src/lib.rs` (the export of `PageDownloads`)
- `api/cases/page-actions-cases.json`
- `api/tests/feed_page_cases.rs` (the runner of `page-actions-cases.json`)
- `ffi/src/api.rs`
- The Swift and Kotlin runners that read `api/cases/page-actions-cases.json` (`ffi/tests/swift/run.sh` line 54 and
  `ffi/tests/kotlin/run.sh` line 103 name them)

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Page menu | extend | api/src/page_header.rs | `page_actions` gives the menu of a page (ADR 0142). R-GROUPDL-4 item 1 asks to extend it. |
| Library item state | reuse | api/src/download/item_state.rs | `LibraryItemState` is the state of each track (ADR 0126 R-LIBRARY-2). |
| Page actions cases | extend | api/cases/page-actions-cases.json | The existing case file of `page_actions`. |
| Page actions runner | extend | api/tests/feed_page_cases.rs | It runs `page-actions-cases.json`. |
| Page actions binding | extend | ffi/src/api.rs | It exports `page_actions`, `PageActions` and `PageMenuItem`. |

## Case File

Each existing case of `api/cases/page-actions-cases.json` stays. A case with no key `downloads` gives `None`. Each
existing expected value that has `download` also gets `remove_downloads` after it. Each case gets the expected keys
`download_word` and `remove_downloads_word` (a text or null). A new case has the key `downloads` with `complete` and
`states` (each state in the serde form of `LibraryItemState`, or null).

The new cases are release pages with `can_play: true`, unless a line names a playlist:

- Three tracks: two `Downloaded` and one `InLibrary`. Both entries, "Download All" and "Remove All Downloads".
- Three tracks, each `Downloaded`. Only "Remove All Downloads".
- Three tracks, each `InLibrary` or `NotInLibrary`. Only "Download All".
- One track `InLibrary`. Only "Download". One track `Downloaded`. Only "Remove Download".
- One track `Queued` and two `Downloaded`. Only "Remove All Downloads".
- One track `Downloading` and two `NotInLibrary`. Both entries.
- One track `Failed` and two `Downloaded`. Both entries.
- `complete: false` with three `Downloaded` states. Both entries.
- Three tracks with one null state, the others `Downloaded`. Both entries.
- A personal playlist and a public playlist with three `Downloaded` tracks. Only "Remove All Downloads".
- `can_play: false` with states: no download entry and no words.

## Acceptance Criteria

Mechanical:

1. The Rust test and the Swift and Kotlin runners pass each case of `page-actions-cases.json`, with the new keys.
2. `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass for the workspace.
   `api/Cargo.toml` gets no HTTP client dependency.

Visual: none in this repository. The apps have the visual checks of ADR 0153.

## Notes For The Implementer

- Read `api/src/page_header.rs`, `api/tests/feed_page_cases.rs`, `ffi/src/api.rs` near `page_actions` and the two
  runners first. Follow the style of those files. Update the doc examples of `page_actions`.
- Do not commit. Do not change `AGENTS.md` or this task file. Write comments in Simplified Technical English
  (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
- Keep the JSON format of the case file: change only the cases that change, and add the new cases at the end.
- Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, then
  `ffi/tests/swift/run.sh` and then `ffi/tests/kotlin/run.sh`. Do not run the two scripts at the same time.
- Put temporary files in `$TMPDIR`, and delete them at the end.

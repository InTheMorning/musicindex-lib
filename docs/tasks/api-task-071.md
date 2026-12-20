# API Task 071: The Artist Page Menu And The Undo Pill Of Remove All Downloads

Owner: musicindex ADR 0153 R-GROUPDL-1 item 7 and R-GROUPDL-3 item 3, at musicindex commit `5cae4bb`. The operator
gave the answers on 2026-12-20, and the orchestrator session sent the task.

Source: [api task 068](api-task-068.md) gives the two download entries on a release page and a playlist page.

Status: done.

## Decisions

1. `page_actions` gives the two download entries also for `PageKind::Artist`, with the rules of R-GROUPDL-2 and the
   words of R-GROUPDL-3. The entries come after **Add to Queue**, the same position as on a release page. An artist
   page gets no **Add to Playlist** and no **Select**, as before.
2. On an artist page, `track_count` and `PageDownloads.states` give the tracks of each release that the page lists.
   `PageDownloads.complete` is `false` when the app does not have each listed release with its full track list.
   The app counts the tracks. The crate does not change its arguments.
3. The crate owns the pill texts (`api/src/pill.rs`). `RemovedItem` gets the variant `AllDownloads` for **Remove All
   Downloads**. Its pill has no result text: `Removal::text` gives the empty text for it.
4. `Pill` gets the field `undo_word: Option<String>`. It is "Undo" for an undo pill, "Undo remove all" for a pill of
   `AllDownloads`, and `None` for a short pill (a pill with no undo). The app shows this text on the button. A covered
   pill that comes back keeps its `undo_word`.
5. **Remove Download** of one track keeps `RemovedItem::Download` and its text of today.
6. The binding (`ffi/src/api.rs`) gets the variant `RemovedItem::AllDownloads` and the field `Pill.undo_word`.
7. The words for one track show only when `track_count` is 1. A count of 0 means that the count is not known, and
   the words are **Download All** and **Remove All Downloads**.
8. The `FeedPage` header of an artist gives the track count 0. The rows of the publisher feed are not the tracks of
   the listed releases. The app calls `page_actions` with the track count and the states of the listed releases.

## Files

- Change: `api/src/page_header.rs`, `api/src/pill.rs`, `api/cases/page-actions-cases.json`, `api/cases/feed-page-cases.json`,
  `api/cases/pill-cases.json`, `api/tests/feed_page_cases.rs`, the Rust test of `pill-cases.json`, `ffi/src/api.rs`,
  `ffi/tests/swift/api/main.swift`, `ffi/tests/kotlin/api/ApiCases.kt` and this file.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Page menu | extend | api/src/page_header.rs | The artist page gets the two download entries. |
| Pill model | extend | api/src/pill.rs | A new removal kind and the button text of each undo pill. |
| Binding of the page and the pill | extend | ffi/src/api.rs | The new variant and the new field. |
| Case runners | extend | ffi/tests/swift/api/main.swift | Each runner checks the artist cases and `undo_word`. |

## Case Files

In `api/cases/page-actions-cases.json`, add artist cases with `can_play` true and 6 tracks from two releases:

- "artist-partly-downloaded": three tracks "downloaded" and three "in_library". The two entries, **Download All** and
  **Remove All Downloads**.
- "artist-all-downloaded": each track "downloaded". Only **Remove All Downloads**.
- "artist-none-downloaded": each track "in_library" or "not_in_library". Only **Download All**.
- "artist-releases-not-complete": `complete` false and each track "downloaded". The two entries.

The artist cases with no `downloads` now also give the two entries. Change their expected `menu` and words.

In `api/cases/pill-cases.json`:

- Add `undo_word` to each expected pill: "Undo" for an undo pill and null for a short pill.
- Add "remove all downloads": a removal with `"item": "all_downloads"` and count 6 gives the text "" and
  `undo_word` "Undo remove all".
- Add a case in which an Up Next pill covers the pill of `all_downloads`. The pill then comes back with its
  `undo_word`.

Keep the hand format of each case file. Change only the lines that this task needs.

## Acceptance Criteria

Mechanical:

1. The Rust tests and the Swift and Kotlin API runners pass each case of `page-actions-cases.json` and
   `pill-cases.json`.
2. `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`
   pass. `api/Cargo.toml` gets no HTTP client dependency.
3. Run `ffi/tests/swift/run.sh`, and then `ffi/tests/kotlin/run.sh`. Do not run the two at the same time.

## Rules For The Delegate

- Write prose in ASD-STE100 Simplified Technical English. The skill is `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.
- Do not commit. Leave the change in the working tree.
- Put temporary files in `$TMPDIR`, and delete them at the end.

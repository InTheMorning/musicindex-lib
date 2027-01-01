# Page Menu Task 001: The Page Of A Personal Playlist Gives Delete Playlist

Owner of the action: Rainbrook ADR 0044 items 45 to 49. Owner of the menu: musicindex ADR 0166 R-PAGEHEADER-1 item 3.

The menu of `page_actions` has no item that deletes a personal playlist, so the two phone apps cannot show it.

## Work

1. Add `DeletePlaylist` to `PageMenuItem` in `api/src/page_header.rs`, as the last variant. Its doc comment is
   "Deletes the personal playlist (Rainbrook ADR 0044 item 45)."
2. `page_actions` adds the item only for `PageKind::PersonalPlaylist`, as the last item of the menu. It also adds the item when the
   page cannot play, because a playlist with no tracks can also be deleted.
3. Add the variant to `PageMenuItem` in `ffi/src/api.rs` and to its two conversions.
4. Use the name `delete_playlist` in `api/tests/feed_page_cases.rs`, in `ffi/tests/swift/api/main.swift` and, if it has such a
   list, in `ffi/tests/kotlin/api/ApiCases.kt`.
5. In `api/cases/page-actions-cases.json`, add `"delete_playlist"` at the end of `menu` in each `personal_playlist` case of
   `page_actions`. Change no other case. Keep the format of each line.
6. Add one case `personal-playlist-with-no-tracks` with `track_count` 0 and `can_play` false. Its menu has only `delete_playlist`.
   Its `owner` is "Rainbrook ADR 0044 item 45" and its `source` is "Page menu task 001".

The library gives no text for the item. Each app has the text "Delete Playlist".

## Files

Change only the files that the list above names. Do not commit. Do not change `.claude/`.
Write each comment in the style of `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Page menu | extend | api/src/page_header.rs | The menu gets one more item. |
| Menu binding | extend | ffi/src/api.rs | The binding has the same items. |
| Case file | extend | api/cases/page-actions-cases.json | The Rust, Swift and Kotlin tests read it. |

## Acceptance criteria (mechanical)

1. `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings` pass.
2. `cargo test --workspace` passes.
3. `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh` pass.
4. Each `personal_playlist` menu ends with `delete_playlist`, and no menu of a different page has it.

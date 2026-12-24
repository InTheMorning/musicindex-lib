# Player State Menu Task 001: The Menu Of The State Icon On The Player Screen

This task gives the two phone apps one rule for a tap on the state icon of the player screen.

The owner is musicindex ADR 0126 R-LIBRARY-6
(`/home/citizen/build/musicindex/docs/adr/0126-one-icon-gives-the-library-and-download-state.md`). Read it first.
A row keeps the taps of R-LIBRARY-2 and the actions of musicindex ADR 0152.

## Work

1. `TrackRowPlace` in `api/src/download/track_actions.rs` gets the value `Player`, after `Playlist`.
   `track_row_actions` gives this menu for it, in this sequence:

   | State | Items |
   | --- | --- |
   | `NotInLibrary` | `AddToLibrary`, `AddToPlaylist`, `Download` |
   | `InLibrary`, `Partly`, `Failed` | `RemoveFromLibrary`, `AddToPlaylist`, `Download` |
   | `Queued`, `Downloading`, `Downloaded` | `RemoveFromLibrary`, `AddToPlaylist`, `RemoveDownload` |

   The menu does not change with `playable` or `private_feed`. There is no slide action and no full slide action.
   Use the existing selection of the two toggles, and do not write it a second time. With `selecting`, the result
   stays empty.
2. `LibraryItemState::player_tap()` in `api/src/download/item_state.rs` gives `DownloadTap::More` in each state. Its
   documentation cites R-LIBRARY-6 item 1. `tap()` does not change.
3. `ffi/src/download.rs`: the enum value, and the function `player_item_tap(state) -> DownloadTap` adjacent to
   `library_item_tap`.
4. Correct the Rust, Swift and Kotlin runners. Examine `wasm/` for a use of these types.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Track row actions | extend | api/src/download/track_actions.rs | It gets one place. |
| Item state | extend | api/src/download/item_state.rs | It gets the tap of the player. |
| Binding | extend | ffi/src/download.rs | It gets one value and one function. |

## Acceptance criteria (mechanical)

Each criterion is a case in a file of `api/cases/download/`, so Swift and Kotlin also run it.

1. `track-actions-cases.json` has a case of the place `player` for each of the seven states, with the sequence of the
   table, the labels and no slide action.
2. A case of the place `player` with `playable` false and `private_feed` true gives the same menu.
3. Each `words` case of `item-state-cases.json` has the key `player_tap` with the value `more`.
4. The other cases do not change.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
The main session runs the Swift and Kotlin checks, but change their test sources.
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit.
Do not change the files `docs/tasks/explicit-task-002.md` and `docs/tasks/explicit-task-003.md`.
Put temporary files of more than 100 MB in `target/`.

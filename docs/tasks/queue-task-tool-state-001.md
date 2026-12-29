# Queue Task: Each Queue Tool Gives Its Result Or A Reason

Owner: Rainbrook ADR 0034 §The tool bar of the queue screen, §Add a random album and §Add more from the album or the artist.
Defect, 2026-12-29: **Random Album** and **More from…** were gray on the phone of the operator, and the app could not tell the reason.
The functions gave only `None` or an empty result.

## Goal

The state of each tool is a typed value: available with its result, or not available with a reason. A state with no result and no reason
cannot be constructed.

## Rules For The Delegate

- Read `AGENTS.md` and `/home/citizen/.agents/skills/asd-ste100/SKILL.md`. Write all comments in Simplified Technical English.
- Do not commit. Do not change `AGENTS.md` or a different repository.
- Change the present functions. Do not keep the old result forms, and do not add a second function for the same rule.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Random album | extend | `api/src/library/mod.rs` | `random_album` gives an `Option`. |
| More from… | extend | `api/src/library/queue_more.rs` | `queue_more` gives a record that can be empty. |
| Queue rows | extend | `api/src/player/queue/select.rs` | `screen_rows` has the history rows. |
| Bindings | extend | `ffi/src/library.rs` | It binds the two Library functions. |
| Library cases | extend | `api/cases/library-list-cases.json` | It has the keys `random_album` and `queue_more`. |
| Queue cases | extend | `api/cases/player/queue-select-cases.json` | The three runners read its steps. |

## Types

Put `QueueToolReason` in `api/src/player/queue.rs` and in `ffi/src/player.rs`. One enum serves the three tools, so that an app has one function
from a reason to a text. In `api/`, it derives `Serialize` and `Deserialize` with `snake_case` names.

| Reason | Condition |
| --- | --- |
| `LibraryNotRead` | The Library model had no `Load` event. |
| `NoAlbumInLibrary` | No release of the Library obeys `is_queue_album`. |
| `AllAlbumsInQueue` | One release or more obeys it, and each of them is in the queue. |
| `NoCurrentItem` | The queue has no current item. |
| `Episode` | The current item is not Music, or its Library release does not obey `is_queue_music_release`. |
| `ArtistReleasesInQueue` | The Library has a different playable release of the artist, and each of them is in the queue. |
| `AlbumInQueue` | The context is the album, the artist is known, and the Library has no different release of the artist. |
| `NothingToAdd` | Each other cause of an empty menu. |
| `HistoryEmpty` | The history has no row. |

The doc comment of each variant gives its condition and one example.

```rust
pub enum RandomAlbum { Available { release: LibraryRelease }, NotAvailable { reason: QueueToolReason } }

pub enum QueueMore {
    /// The menu has the album item, and the artist item when `artist_release` has a value.
    Album { album: QueueMoreAlbum, artist_release: Option<LibraryRelease> },
    /// The menu has only the artist item.
    Artist { release: LibraryRelease },
    NotAvailable { reason: QueueToolReason },
}

pub enum QueueHistory { Available { rows: Vec<QueueRow> }, NotAvailable { reason: QueueToolReason } }
```

Box a large variant in `api/` if clippy asks for it. The binding has the same variants with no box.

## Change

1. `LibraryModel` keeps a private flag that `load` sets. No other event sets it. An empty or absent file also counts as read.
2. `random_album` gives `RandomAlbum`. The sequence of the checks is `LibraryNotRead`, `NoAlbumInLibrary`, `AllAlbumsInQueue`.
3. `queue_more` gives `QueueMore`. The sequence of the checks is `NoCurrentItem`, `Episode` for an item that is not Music, `LibraryNotRead`,
   `Episode` for the Library release, then the two items. The rules for the two items do not change.
   When the two items are absent, the sequence of the reasons is `ArtistReleasesInQueue`, `AlbumInQueue`, `NothingToAdd`.
   A different release of the artist is a release that has the same name key and a different feed GUID, and that obeys
   `is_queue_music_release`. It is playable when one track has media. A different release with no media thus prevents `AlbumInQueue`, and
   it does not give `ArtistReleasesInQueue`.
4. `QueueMore::is_empty` goes away.
5. `PlaybackQueue::history() -> QueueHistory` gives the history rows with the same values as `rows()`, newest first. Use `screen_rows` for the
   rows, with one filter for the section. `rows()` and `QueueView` do not change.
6. Doc comments: the app calls `random_album` with any seed for the state of the tool, and with a new seed for each tap. The app gets
   the state again after each change of the queue or the Library, and also after `Load`.
7. Correct the lines of `api/README.md` on the random album and **More from…**, and add the history tool.

## Cases

The runners compare the reason in each case with no result. Compare the reason exhaustively, with a `when` or `switch` with no default, so
that a new reason stops the build of a runner.

- `random_album`: add `reason` to each case with `expected` null. Add a case with no `Load` event (`"load": false`). Add the condition that
  one seed or more gives a reason only when `eligible` is empty.
- `queue_more`: add `reason` to each case with no item. Keep the case names and inputs. Add cases for: no `Load` event with a music item, no
  `Load` event with no current item, no `Load` event with an episode, the album in the context with no other release of the artist, the
  album in the context with each other release in the queue, the album in the context with only a silent other release, the album in the
  context with an empty artist, the album in the context with one more release that is not in the queue (the artist item only), and a
  one-track release with no other release.
- `queue-select-cases.json`: add `history_tool` to the first case that has history rows, to a case with no history, and to the case with
  50 rows. It gives the row identities or the reason.

Each of the nine reasons has one case or more in the shared files.

## Checks

In `api/` and `ffi/`: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`.
Then `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`. If a sandbox stops a check, report it. There is no visual criterion.

# API Task 050: A Queue Item And A Library Record Keep Their Medium Group

Owner: musicindex ADR 0149 open point 4 and R-PODSEARCH-1 item 5
(`~/build/musicindex/docs/adr/0149-the-phone-search-finds-podcasts.md`). The medium group has the meaning of
musicindex ADR 0106 and Stophammer ADR 0110. The form of the code is musicindex ADR 0121: no network call, no clock
and no panic.

Source: a message from the orchestrator session on 2026-12-19. A queued podcast episode and a Library show lose
their group. Thus an app adds a queued episode from a page in the group `music`. It also reads the artists of a
Library show in the group `music`. A podcast feed is only on `/podcast/v1`.

Status: done.

## Decisions

Operator choice, 2026-12-19, through the orchestrator session: the stored form is A of the message of this
session.

- The stored JSON key is `"group"`, with the serde values of `MediumGroup`: `"music"` and `"podcast"`.
- A write gives the key only for `podcast`. A record of the group `music` gives no key.
- A read of a record with no key gives `music`. Thus an old `queue.json` and an old `library.json` read with no
  loss, and a file with only music records keeps the same bytes.
- `playlists.json` keeps a `LibraryTrack` in each entry, so it gets the same key for a podcast track.
- The binding field is not optional in either direction. The app gives the group of each record that it gives to
  the crate. The default `music` applies only when the crate reads a stored file.

The file format crosses this repository and the two phone apps, and it is difficult to change later. This
repository has no decision records, so this section records the choice. A musicindex ADR that closes open point 4
owns it from then on.

Findings of 2026-12-19 that need no code here:

- `LiveTabRow` already has `group` (`api/src/live_tab.rs`), and the binding exports it.
- The player song is `TrackActions.Song` in Rainbrook. The app makes it from the `QueueItem`, so it gets the group
  from the queue item. That is app work.

## Rules For The Delegate

- Read `/home/citizen/.agents/skills/asd-ste100/SKILL.md` and write each doc comment and each case text in STE.
- Do not commit. Leave the change in the working tree.
- Change only the files in "Files". Do not change `AGENTS.md`.
- Use `CARGO_BUILD_JOBS=4` for each cargo, Swift and Kotlin build. Do not set `CARGO_TARGET_DIR`. Build one
  thing at a time. Do not run the Swift runner and the Kotlin runner at the same time, because they share
  `target/release`.
- Put temporary files in `$TMPDIR` and delete them at the end. `/tmp` is a RAM disk. Use `target/` for build
  output.
- Use the enum `MediumGroup` of `api/src/station.rs` and its binding in `ffi/src/station.rs`. Do not write a second
  group type.
- If a step below is not possible as written, stop that step and report it. Do not select a different design.

## Files

- Read: the ADR above, `api/src/station.rs`, `api/src/feed_page.rs`, `api/src/player/queue.rs`,
  `api/src/library/stored.rs`, `api/src/library/add.rs`, `api/src/library/private_feed.rs`, `ffi/src/station.rs`,
  `ffi/src/api.rs`, `ffi/src/player.rs`, `ffi/src/library.rs`.
- Change: the Rust files above in `api/` and `ffi/`, the case files and runners that read or write a changed field
  (`api/cases/`, `api/tests/`, `ffi/tests/swift/*/main.swift`, `ffi/tests/kotlin/*/*.kt`), and a new case file
  `api/cases/stored-group-cases.json`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Medium group | reuse | api/src/station.rs | `MediumGroup` has the serde values `music` and `podcast` and the default `Music`. |
| Medium group binding | reuse | ffi/src/station.rs | The binding enum converts in both directions. |
| Feed page item and view | extend | api/src/feed_page.rs | `FeedPageItem`, `FeedPageView` and `FeedPageLibraryTrack` get the route group of the page. |
| Queue item | extend | api/src/player/queue.rs | `QueueItem` keeps the group in `queue.json`. |
| Library records | extend | api/src/library/stored.rs | `LibraryRelease` and `LibraryTrack` keep the group in `library.json`. |
| Library add | extend | api/src/library/add.rs | `from_page` copies the group of the page. |
| Bindings | extend | ffi/src/api.rs | The binding records mirror each new field. |

## Design

1. **The page gives its group.** `FeedPageItem`, `FeedPageView` and `FeedPageLibraryTrack` get
   `pub group: MediumGroup`. The page sets it from `route_group`. `library_track` copies it from the item.
2. **The queue item keeps it.** `QueueItem` gets `pub group: MediumGroup` with
   `#[serde(default, skip_serializing_if = "MediumGroup::is_music")]`. Add `MediumGroup::is_music` as a `const fn`
   if no such function exists. `queue_item` copies the group of the `FeedPageItem`.
3. **The Library keeps it.** `LibraryRelease` and `LibraryTrack` get the same field with the same serde attributes.
   Each conversion in `stored.rs` copies it. `LibraryRelease::from_page` uses the group of the view.
   `LibraryTrack::from_page` uses the group of the item. A private feed release and its tracks
   (`private_feed.rs`) get `MediumGroup::Music`, because a private feed is not on a node.
4. **The binding.** Each binding record of step 1 to 3 gets `group: MediumGroup` (the binding enum of
   `ffi/src/station.rs`). It is not `Option`. Each `From` copies it in both directions. The binding function that
   makes a `FeedPageItem` in `ffi/src/player.rs` takes the group of its input.
5. **Each existing test and fixture.** A music record writes no key, so each existing fixture keeps its bytes. Add
   `group` with the value `music` only where a Rust literal, a Swift record or a Kotlin record must name each
   field.

## Case File

`api/cases/stored-group-cases.json` has two sections, `queue` and `library`. Each case has a name, an owner
"musicindex ADR 0149 open point 4 (api task 050)", the stored JSON of one record, the expected group, and the
expected presence of the key `"group"` after a write. Give these cases in each section:

1. A record with no `group` key reads as `music`.
2. A record with `"group": "podcast"` reads as `podcast`, and a write gives the key with the same value.
3. A record with `"group": "music"` reads as `music`, and a write gives no key.

A queue case reads the record through `PlaybackQueue::read` and writes it with `to_json`. A Library case reads the
record through `LibraryContents::read` (or the `LibraryModel` load of the binding) and writes it with `write`. A
Library section has one case for a release and one case for a single track for each of the three cases above.

## Acceptance Criteria

Mechanical:

1. The Rust test of `api/cases/stored-group-cases.json` passes each case.
2. The Swift runner and the Kotlin runner run each case of `api/cases/stored-group-cases.json` and pass.
3. A Rust test shows that `queue_item` and `LibraryRelease::from_page` copy `podcast` from a page in the group
   `podcast`, and `LibraryTrack::from_page` copies the group of the item.
4. Each existing fixture in `api/cases/player/queue/` and `api/cases/library/` keeps its bytes after a read and a
   write. The existing byte tests pass with no change of a fixture.
5. The binding types `QueueItem`, `LibraryRelease`, `LibraryTrack`, `FeedPageItem`, `FeedPageView` and
   `FeedPageLibraryTrack` have a field `group` that is not optional. The Swift and Kotlin runners compile with it.
6. `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass for `musicindex-api`
   and `musicindex-ffi`. `api/Cargo.toml` gets no HTTP client dependency.

The Swift and Kotlin runners of the subjects `library`, `player` and `download` also make these records. A record
from stored JSON reads its `group` key. Each other record gives `music`.

Visual: none in this repository. The apps check the add of a queued podcast episode on a device.

## Changes For The Apps At The Pin

- Each binding record above has the new field `group`. An app that makes a `QueueItem`, a `LibraryRelease`, a
  `LibraryTrack` or a `FeedPageItem` gives the group.
- The add of a queued item opens its page with `FeedPageEvent::Open { group: item.group }`.
- The artist read of a Library release uses `release.group`.
- The player song gets the group of its queue item.

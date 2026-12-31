# Keep Show Task 002: Corrections From The Review

The code of [keep show task 001](keep-show-task-001.md) is in the working tree. An independent review found seven
defects that this task corrects. Extend that code. Do not start again. The owners are
`/home/citizen/build/musicindex/docs/adr/0177-music-and-podcast-downloads-have-separate-settings.md` (R-AUTODL-2 to
R-AUTODL-4, R-KEEPSHOW-1) and `0174-*.md` of the same folder (R-NOTICE-6 items 7 and 9).

## Work

1. **A second `AddPrivateFeed` for a saved show.** Input: a show with the episodes A, B and C, A removed, then
   `AddPrivateFeed` with the same release ID.
   At this time A comes back and the known values of the state are replaced.

   When the release is in the Library, use its tracks and its list of removed episodes for the new record. Compare with
   the stored state, as a fetch does. A stays removed. No known value is lost.
2. **A private episode that leaves the feed before the undo of a batch.** Input: A removed, A added with `AddBatch`, a
   fetch with only B, `UndoAddBatch`, a fetch with A and B. A must not come back. Store the identity of the episode in the
   batch item.

   The undo finds the episode by its identity and writes the identity into the list. It also writes it when the show has no
   such episode at that time. The local GUID can be different.
3. **An episode that the person adds after a batch that added its show.** Input: `AddBatch` with the show S and a different
   release, then `AddTrack` of the episode B of S, then the undo. S leaves the Library, and B stays as a single track. An
   episode that a read added to S leaves with S. This also applies when a different, later batch added B.
4. **One batch with a refresh of a show and a track for that show.** Input: S has A. One `AddBatch` has the release S with A
   and B, and then the track C of S. After the undo, S has only A. A later change of S that is not from this batch must
   continue to stop the undo of the refresh.
5. **The removal of a public episode before the first read of its show is complete.** Input: Auto-download of Podcasts on, no
   state for the show, the removal of A, a first read with only B, a second read with A and B. A must not come back.

   Use the
   stored list `removed_episodes` for a public show also, with the track GUID as the identity. Thus the list has one rule for
   the two types of show. A read of a public show adds no episode of the list. An add and `RestoreEpisodes` remove the
   identity from the list. Correct the documentation of the field and of `api/README.md`.
6. **The position in `RestoreEpisodes`.** Input: a private show with A, B and C, and A removed. A fetch has only C. A second
   fetch has B and C and gives B a new local GUID. Then comes `RestoreEpisodes` of A. The sequence must be A, B, C. Find each earlier episode in
   the present show by its identity before you calculate a position.
7. **A later add with the same private identity and a different local GUID.** Input: a batch adds the private episode A, then
   `AddTrack` has the same `match` value and a different `track_guid`, then the undo. A stays. The protection of a later add
   must compare the identity.

Give the identity of an episode one function, for a public and for a private record. Do not write a second comparison.

These review points need no change:

- A stored job of a private show with the group Music. No released version wrote it.
- Two items of one feed with the same GUID.
- The fraction of a stored date.
- The undo of an addition after a different removal.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Batch with undo | extend | api/src/library/batch.rs | It gets the identity and the later additions. |
| Stored records | extend | api/src/library/stored.rs | The list and the identity apply to each show. |
| State of a saved show | extend | api/src/library/show_reads.rs | A read obeys the list of the removed episodes. |
| Private feed records | extend | api/src/library/private_feed.rs | A second add uses the saved record. |
| Library changes | extend | api/src/library/mod.rs | It has the undo of a removal. |
| Shared cases | extend | api/cases/saved-show-cases.json | Rust, Swift and Kotlin run the same cases. |

## Acceptance criteria (mechanical)

Put each case in `api/cases/`, so that the three runners use it.

1. Each of the seven inputs gives the result that its item states.
2. Remove all episodes of a private show, load the two stored files again and fetch the same episodes. The show is empty. The list and the state stay.
3. After a reload, a private fetch with different local GUIDs gives no download for a known episode. One of the episodes has no
   date and no item GUID.
4. A private episode with a downloaded file that leaves the feed stays in the show and gives no new download.
5. An add of an episode has the correct position in three shows: the newest episode first, one dated episode, and equal dates. `AddTrack`, `Add` and `AddBatch` give the same position.
6. A private release with a list that is not empty goes through the Swift and the Kotlin binding with no change. The release
   has `match`, `item_guid`, `source`, `medium` and dates.
7. A stored file of a public show with no removed episode has no new key.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` in
`api/` and `ffi/`, then `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`.

Obey
`/home/citizen/.agents/skills/rust-dev/SKILL.md`. Write comments and documents in Simplified Technical English
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit or stage. Do not change `AGENTS.md`. The change in that file
is from the main session. Put large temporary files in `target/`. If two rules disagree, stop and report.

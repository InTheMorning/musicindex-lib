# Keep Show Task 001: A Private Show And The Removal Of One Episode

Two behaviors of the download settings change. A private show uses the Podcasts settings. The removal of one episode keeps
its saved show. The owner is
`/home/citizen/build/musicindex/docs/adr/0177-music-and-podcast-downloads-have-separate-settings.md` at commit `a95ae9c`.
Read R-AUTODL-2, R-AUTODL-3 item 1, R-AUTODL-4, R-KEEPSHOW-1 and the mechanical checks 12 to 16 first. This task replaces
item 10 of `docs/tasks/download-settings-task-002.md`.

A **show** in this task is one of these releases of the Library:

- a public release with the group `Podcast`.
- a private release whose type is Podcasts (item 1).

## Work

### The type

1. Write one function that gives the type of a Library release or track. A public record has the type of its group. A private
   record has the type Music when its `medium` is `music` or `musicL`, with no difference between capital and small letters.
   Each other private record has the type Podcasts, also with no `medium`. The stored group does not change.
   Do not use `uses_music_words` for this: it gives music for a record with no `medium` (ADR 0087 R-WORD-11).
2. Use this type in `DownloadJob::from`, `auto_download_jobs` and `podcast_track_guids`. An add of a private show gives no
   job. An add of a private feed with the type Music gives jobs when Auto-download of Music is on.

### The new episodes of a private show

3. The new episodes come from `ApplyPrivateFeed`. The model gives no fetch. The fetch adds each new episode to the Library
   for each value of the setting.
4. Keep the state `KnownEpisodes` of a private show in the follow file, in the same key as a public show. The known values
   are the item identities: the item GUID, or the enclosure URL (the `match` value of the track). While Auto-download of
   Podcasts is on:
   - `AddPrivateFeed`, or the first successful fetch of a show with no state, stores the identities and the time. It gives
     no download. An answer 304 is also a successful fetch.
   - A subsequent fetch compares the identities, as a read of a public show does. An episode of the Library record from
     before the fetch is known. Each identity of the feed becomes known.
   - The time is the `last_fetch` of the source, as a Unix time.
   - A failed or skipped fetch changes no state.
   The state goes away when the show leaves the Library or the setting goes off. `ShowReads` must not read a private show
   from the node, and `sync` must not add the local track GUIDs of a private show to the known values.
5. The effect `Download` has the same selection as for a public show: a maximum of three, the newest first, and no explicit
   episode while explicit content is off. Write the selection one time for the two sources. The effect comes after
   `SaveLibrary` and `SaveFollows`.

### The removal

6. `RemoveTrack` of an episode of a show removes only that episode. The show and its other episodes stay, also after the
   last episode. A public show keeps its state, so the episode stays known. `RemoveTrack` of a track of a music release does
   not change: the release ends, and its other tracks become single tracks.
7. `LibraryRelease` gets an optional stored list of the removed episodes of a private show, with their identities. An old
   record loads with an empty list, and an empty list writes no key. `private_feed_release` adds no item whose identity is in
   the list. Compare with `same_key`. A fetch keeps the list. The list goes away with the record of the show.
8. An add of an episode whose show is in the Library puts the episode into its show, not into the single tracks. For a
   private show, the add also removes its identity from the list. The position follows the dates of the show: find from the
   first and the last dated episode if the show has the newest or the oldest episode first. An episode with no date goes to
   the end. This applies to `AddTrack`, `Add` and `AddBatch`. `UndoAddBatch` removes such an episode from the show again, and
   a private identity goes back into the list. An episode that the show already had stays.

### The undo

9. The two apps give back a removal with the earlier Library view. They keep the current record of a release that is still
   in the Library, so they cannot put an episode back. Add the event
   `LibraryEvent::RestoreEpisodes { release: LibraryRelease, track_guids: Vec<String> }`. `release` is the record of the show
   before the removal. The model puts each named episode that is missing at its earlier position, relative to the episodes
   that are present now. An episode that a read added after the removal stays. For a private show, the identity goes out of
   the list. The event changes nothing when the show is not in the Library.

### The binding and the documents

10. `ffi/`: bind the event and the new field. Give the field a default value, so that an app can make the record without it.
    Run the shared cases in the Rust, Swift and Kotlin runners.
11. `api/README.md`: change the text about the saved shows. Correct each case and comment that states the old behavior. Do
    not change `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| State of a saved show | extend | api/src/library/show_reads.rs | A private show uses the same state and the same selection. |
| Private feed records | extend | api/src/library/private_feed.rs | It makes the record from each fetch and gets the list of the removed episodes. |
| Stored records | extend | api/src/library/stored.rs | `LibraryRelease` gets the list, and the records get their type. |
| Library changes | extend | api/src/library/mod.rs | It has the removal and the additions. |
| Batch with undo | extend | api/src/library/batch.rs | An episode of a batch can go into its show. |
| Download model | extend | api/src/download/model.rs | It selects the settings from the type. |
| Compare of two keys | reuse | api/src/library/stored.rs | `same_key` compares the identities. |

## Acceptance criteria (mechanical)

Put the cases in `api/cases/`, so that the three runners use them.

1. A public read with five new episodes gives five Library episodes and three downloads, the newest first.
2. With Music on and Podcasts off, an add of a private show gives no job, and an add of a private feed with the medium
   `music` gives its jobs. With Podcasts on, an add of a private show gives no job. The cases have the medium `podcast`,
   `audiobook`, `Music` and no value.
3. With Podcasts on, a private fetch with five new episodes gives five Library episodes and three downloads. With Podcasts
   off, it gives five Library episodes and no download. The first fetch after the setting goes on gives no download.
4. **Wi-Fi only** of Podcasts keeps a job of a private show in the queue. **Wi-Fi only** of Music does not change it.
5. A new private episode with an old `pub_date` goes into the Library and does not download. A private episode that leaves
   the feed and comes back does not download again.
6. `RemoveTrack` of one episode keeps the show and its other episodes, and the show gets its next read. The removed episode
   does not come back. The same case passes for a private show, with an item GUID and with only an enclosure URL.
7. `RestoreEpisodes` after the removal gives the same Library file as before the removal. It passes for one episode, for two
   episodes, for a public show and for a private show. An episode that a read added after the removal stays.
8. The removal of the last episode keeps the show, and the stored file loads with the empty show. The removal of one track
   of a music release ends the release, for a public and for a private release.
9. An add of a removed episode puts it into its show and not into the single tracks. The undo of a batch add removes it
   again. For a private show, a fetch after the undo does not add it.
10. `RemoveRelease` of a private show removes its state and its list. An old library file loads.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` in
`language/`, `api/` and `ffi/`. The main session runs the Swift and Kotlin runners. Obey the skill
`/home/citizen/.agents/skills/rust-dev/SKILL.md`. Write comments and documents in Simplified Technical English
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Put temporary files of more than 100 MB in `target/`.
If two rules disagree, stop and report.

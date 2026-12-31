# Download Settings Task 002: New Episodes Of The Saved Shows

With **Auto-download** of Podcasts on, the Library model reads each saved show. A new episode goes into the Library, and
the app downloads it. The owner is
`/home/citizen/build/musicindex/docs/adr/0177-music-and-podcast-downloads-have-separate-settings.md`, R-AUTODL-2 and
R-AUTODL-3 item 3. Read these rules and the mechanical checks 7 to 11 first. Task 001 must be complete in the tree.

The orchestrator decided the limit of open point 2: a maximum of three automatic downloads for each show at one read, the
newest first.

## Work

1. `LibraryEvent::AutoDownloadPodcasts { on, now_ms, unix_secs }` gives the setting. The app sends it at the start and
   after each change. The default is off.
2. A saved show is a release with the group `Podcast` in the Library that is not private. A single episode makes no saved
   show.
3. Write a component `ShowReads` in `api/src/library/show_reads.rs`. Use the structure of `NewAdd` in
   `api/src/library/new_items.rs`: it has a `FeedPage` without information, and the Library model routes its requests
   with a new source number. It reads one show at a time. It starts when the followed feed read and `NewAdd` have no open
   work.
4. The times of a read (ADR 0155 R-NEW-8 item 4):
   - A `ReadFollowedFeeds` event that starts a full read also starts a read of each saved show.
   - A `ReadFollowedFeeds` event with no due read continues the shows that the last round did not read.
   - A show with no known GUIDs gets its first read immediately, when the setting goes on or when the person adds it.
   - With the setting off, the model reads no show.
   The times also apply when the person has no follow. `Closed`, `AppPaused` and `AppResumed` do the same as for `NewAdd`.
   A show that fails does not stop the other shows. Its next read is in the next round.
5. A read must not request each track of the show. The feed answer with `include=tracks` gives the GUID and the `pub_date`
   of each track (`TrackSummary`). Extend `FeedPage` with a filter inside the crate, so that it requests only the new
   tracks. A first read requests no track. Do not make a second feed reader.
6. The follow file keeps the state of each saved show in a new key: the feed GUID, the known track GUIDs and the Unix time
   of the first read. Follow the tolerant read of `FollowList`: an unreadable value gives an empty state, and an old file
   loads. Remove the state of a show when the show leaves the Library. Remove each state when the setting goes off. The
   first read after that thus stores the GUIDs again.
7. After a complete read, compare the GUIDs:
   - The first read stores the GUIDs and the time, and it adds nothing.
   - An episode is new when its GUID is not known and its `pub_date` is not before the first read. An episode with no
     `pub_date` needs only the first condition.
   - Each GUID of the answer becomes known, also the GUID of an episode that is too old. Known GUIDs stay known when an
     episode leaves the feed.
   - An answer that is not complete, or a new track that failed to load because of the request, stores nothing. The next
     read examines it again. A track that the node answers with no audio becomes known.
8. Each new episode goes into the tracks of its saved show, with the sequence of the page, and `track_count` follows the
   page. An episode that is in the Library already does not go in again. It gives no row in "New".
9. A new effect `LibraryEffect::Download { tracks: Vec<LibraryTrack> }` comes after `SaveLibrary` and `SaveFollows`. It has
   the three newest new episodes by `pub_date`. An episode with no date comes last. An explicit episode is not in the
   effect while explicit content is off, and it does not use one of the three positions. The app makes jobs from the
   tracks and sends `Enqueue`. The model gives no effect when the list is empty.
10. The person removes a download: the GUID stays known, so the episode does not download again. The person removes an
    episode of a saved show: `RemoveTrack` does not change. The show leaves the Library, and its other episodes stay as
    single episodes. The show is then not a saved show, so its state goes away and the model does not read it. This
    obeys R-AUTODL-2 item 7. When the person adds the show again, its first read adds nothing. The person removes the show
    during its read: the read stops.
11. `ffi/`: bind the event and the effect. Run the shared cases in the Rust, Swift and Kotlin runners.
12. `api/README.md`: describe the read in a small number of sentences. Do not change `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Automatic add with a page read | extend | api/src/library/new_items.rs | `ShowReads` uses its structure. Move a shared part, do not copy it. |
| Read plan of the follows | reuse | api/src/library/followed.rs | It gives the time of a due read. |
| Feed page reader | extend | api/src/feed_page.rs | It gets a filter for the track requests. |
| Follow file | extend | api/src/library/stored.rs | It keeps the known GUIDs of each saved show. |
| Track of a page | reuse | api/src/library/add.rs | `LibraryTrack::from_page` makes the episode. |
| Show reads | new | api/src/library/show_reads.rs | Searched `api/src/library/followed.rs` and `api/src/library/new_items.rs`. No component reads a saved release again. |

## Acceptance criteria (mechanical)

Put the cases in `api/cases/`, so that the three runners use them.

1. With the setting off, no event gives a read of a saved show.
2. The first read stores the known GUIDs. It gives no track request, no Library change and no download.
3. A second read with one new GUID gives one Library episode and one download. The model requests only the new track.
4. A new GUID with an old `pub_date` gives nothing, and it becomes known. A new GUID with no `pub_date` gives a download.
5. Five new episodes give five Library episodes and the three newest downloads.
6. After the person removes a download, the next read gives no download of that episode. After `RemoveTrack` of an episode
   of a saved show, the state of the show is gone and no read starts. After a new add of the show, the first read gives no
   download.
7. An explicit new episode goes into the Library and gives no download while explicit content is off.
8. A failed read of one show stores nothing, and the subsequent show gets its read.
9. A show that the person adds while the setting is on gets its first read immediately. A show that leaves the Library
   loses its state. The setting off and on gives a new first read.
10. A saved episode without its show, a music release and a private release give no read.
11. An old follow file loads, and an unreadable show state gives an empty state.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` in
`language/`, `api/` and `ffi/`. The main session runs the Swift and Kotlin runners. Obey the skill
`/home/citizen/.agents/skills/rust-dev/SKILL.md`. Write comments and documents in Simplified Technical English
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Put temporary files of more than 100 MB in `target/`.
If two rules disagree, stop and report.

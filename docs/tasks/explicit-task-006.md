# Explicit Task 006: An Explicit Track Does Not Play Or Download With The Setting Off

With the setting **Show explicit content** off, an explicit track does not play and does not download from any source.
A saved explicit track shows as a gray row with a reason. **Add to Library** saves each track of a release.

The owner is musicindex ADR 0164 R-EXPLICIT-3 items 5 and 7 to 14
(`/home/citizen/build/musicindex/docs/adr/0164-the-phone-apps-hide-explicit-items-by-default.md`). Read it first.
Rainbrook ADR 0034 owns the queue tools.

## Choices

The orchestrator made these choices on 2026-12-29. They are open for the operator:

- The same gray row shows in a personal playlist, the queue, the Library segments, the Library rows of Search and
  History (item 9).
- A change of the setting to off during an explicit track gives the next playable item. A file on the phone stays
  (item 11).
- An explicit track of a private feed has the same rule (item 12). Live items and stations do not change (item 13).
- Random Album does not select an album with no playable track. The tools give `NothingToAdd` when nothing is playable
  (item 14).

This session made these choices. They are open for the operator:

- A new context, **Play Next** and **Add to Queue** do not put a blocked track in the queue. A gray row is in the queue
  only when the track came in before the setting changed to off.
- A blocked row in Up Next stays at its position. Next goes to the first playable item after it.
- When the setting changes to off, the download model stops the explicit jobs. A setting of on does not start them again.
- The default of each model is off, until the app sends the setting.
- A saved record or a download job from before this task has no mark if the app did not write the mark. The task adds no
  repair code.

A **blocked track** (project term) is an explicit track with the setting off.

## Work: the rule

1. Add `api/src/play_block.rs` with these public items, exported from the crate root:
   - `PlayBlock` with the one value `ExplicitSetting`. Serde uses `snake_case`.
   - `PlayBlock::text(self, language) -> String`: "Explicit content is off in Settings."
   - `play_block(is_explicit: bool, show_explicit: bool) -> Option<PlayBlock>`: the only location of the rule. The app
     also uses this function for each Library row, playlist entry, search row and player item.
2. Add the message `play-block-explicit-setting` to `language/texts/en.ftl` and `language/texts/fr.ftl`, and to
   `language/src/lib.rs`. The French text is "Le contenu explicite est désactivé dans les Réglages."

## Work: the feed page

3. `FeedPageRow` gets `play_block: Option<PlayBlock>`. The value comes from the explicit value of the row and `show`.
   Thus only a saved explicit row can have it. The row keeps `item`, because **Add to Library** uses it.
4. A row with a block has `queue_index: None`, and it does not count in the index of the other rows. `can_play` is true
   only when a row has an item and no block. This includes the play state of the header.
5. `page_queue` uses only the rows with no block. A `row_id` with a block gives `None`.
6. `PageDownloads.states` becomes `Vec<PageTrackDownload>`. `PageTrackDownload` has `state: Option<LibraryItemState>`
   and `play_block: Option<PlayBlock>`. A blocked track does not make the entry **Download All** show. Its file or its
   job makes the entry to remove downloads show. An unknown state keeps its current meaning.
   When each track without a file is blocked, **Download All** thus does not show.

## Work: Add to Library

7. `can_add_release` of the view does not change: a page with hidden tracks shows the Add button.
8. `LibraryAddError` gets `HiddenTracks`: the page hides one or more tracks of the release. `library_add_items` gives it
   for `ReleaseFeed` when the page is correct in all other points and `hidden_count` is more than zero.
   `LibraryRelease::from_page` gives `None` for such a page. The comments of `library_add_page_open`,
   `library_add_items` and `FeedPageView.can_add_release` say that the app reads the page with
   `ExplicitItems { show: true }` for a release add. Play Next and Add to Queue can use the same read, because the
   queue removes the blocked tracks (work item 14).
9. Change the case `hidden-track-keeps-release-add-complete` for this rule. Add a case where the same page, read with
   `show: true`, gives a release with each playable track, also the explicit track with its mark.

## Work: the queue

10. `PlaybackQueue` gets a value `show_explicit` that it does not store. Its start value is `false`, also after `read`.
    The bytes of `queue.json` do not change.
11. New event `QueueEvent::ExplicitItems { show: bool, playing: bool }`. The app sends it after `new` or `read`, and
    after each change of the setting. `playing` is true when the current queue item plays. The model keeps `show`.
    If the current item is not blocked, the result is `None`. If the current item is blocked:
    - The model goes to the next playable item: the first one in Up Next, then the first one after the context position.
      It does not go back to the start of the context, and it does not use an end action.
    - It records the earlier item in History, as Next does.
    - The result is `Play` when `playing` is true, else `Cue`. The end state of the queue is empty after this `Cue`, so
      Play Next does not start by itself.
    - With no playable item, the item stays current and the result is `EndOfQueue`. The end state is `Finished`.
12. New result `QueueResult::NotPlayable { reason: PlayBlock }`. The app shows the reason. The queue does not change.
13. `StartContext` removes the blocked items from `items`. The start is the first playable item at or after `index`. If
    no such item exists, the result is `NotPlayable`, and the queue does not change. This includes Up Next with
    `clear_up_next`. An event with no blocked item has the same result as before, also with an index that is out of
    range.
14. `PlayNext` and `AddToQueue` add only the items with no block. If all items are blocked, the result is `NotPlayable`.
    An empty input continues to give `None`. A start when the player is idle uses the first playable row of Up Next.
    With `PlayNext`, that is the first added item.
15. `PlayRow` on a blocked row gives `NotPlayable`, also for the current context row.
16. `Next` skips the blocked rows of Up Next and the context. A skipped row of Up Next stays. The end actions `Repeat`
    and `Stop` use the first playable item of the context. If no such item exists, the result is `EndOfQueue`.
17. `Previous` goes to the newest playable history entry and removes only that entry. If none exists, the result is
    `Restart`. A blocked current item with no playable history gives `NotPlayable`.
18. `QueueRow` gets `play_block`, also for the History rows. `QueueView` gets `current_block: Option<PlayBlock>`, which
    has no key when it is `None`.
19. In a batch, `PlayNext`, `AddToQueue` and `Download` do not accept a blocked row. The other actions do.
20. `RestoreUpNext`, `RemoveAdded`, `MoveUpNext`, `ShuffleUpNext` and `feed_guids` do not change.
21. `playback_source` gets the parameter `show_explicit: bool`. A blocked item gives the new value
    `PlaybackSource::NotPlayable { reason: PlayBlock }`, also when the phone has its file. This is the last check before
    the player starts.

## Work: the Library tools

22. The Library model uses `show_explicit` of the filter from `LibraryEvent::Filter`. `None` means off. Give the module
    one private function for "playable track": the track has queue media and no block.
23. `random_album`: an album with queue media but no playable track is not selected. The sequence of the reasons is
    `LibraryNotRead`, `NoAlbumInLibrary`, `AllAlbumsInQueue`, and then `NothingToAdd` when no remaining album has a
    playable track. The result has only the playable tracks of the release.
24. `queue_more`: the album item and the artist item use only playable tracks. `ArtistReleasesInQueue` also uses only
    releases with a playable track. The releases in the result have only the playable tracks.
    When no item exists because of blocked tracks, the reason is `NothingToAdd`.
    `queue_more_tracks` also removes the blocked tracks. It uses the value of the queue.
25. The rows and the sequence of `LibraryView` do not change with the setting.
26. `TrackRowInput` gets `play_block: Option<PlayBlock>`, with a serde default. A blocked track has no Play Next, no
    Add to Queue and no Download in the menu and in the slide actions. It keeps Remove Download, Add to Playlist and the
    other actions. `leading_full` is then `None`. The place `Player` has the same rule.

## Work: the downloads

27. `DownloadJob` gets `is_explicit: bool`. The stored key is `isExplicit`. An absent key reads as `false`, and the writer
    writes no key for `false`. The conversion from `LibraryTrack` keeps the mark.
28. `DownloadModel` keeps `show_explicit`, with the start value `false`. New event
    `DownloadEvent::ExplicitItems { show: bool, now_ms: u64 }`. The app sends it before `Launch` and after each change.
    `Launch` keeps the value, although it makes the other state new.
29. With the setting off, `Enqueue` and `EnqueueBatch` ignore the explicit jobs. `batch_count` does not count them. An
    ignored job does not end a pending deletion.
30. `Launch` keeps the explicit jobs in the stored queue. With the setting off, `Recovered` cancels their tasks and removes
    the jobs. `may_store` is false for these jobs. A complete file stays.
    A change to off after `Launch` stops each queued, running and failed explicit job, as `Stop` does. It never deletes
    the file of a track with no job. Undo of a batch does not put an explicit job back when the setting is off.

## Work: a private feed

31. `PrivateFeed` and `PrivateItem` in `feed/` get `is_explicit: bool` from the field `explicit` of the parser. The value
    of an item is also true when its channel is explicit. The Library records of a private feed use these values. Remove
    the constant `false` in `api/src/library/private_feed.rs`.

## Work: the bindings and the documents

32. `ffi/`: each new type, field, event, result and parameter. No field and no parameter has a default. Correct the Swift
    and the Kotlin runners in `ffi/tests/`, so they run each new case.
33. `docs/tasks/explicit-task-002.md`: change the operator choice about "Add to Library", work item 9 and acceptance
    criterion 8 to the rule of ADR 0164 R-EXPLICIT-3 item 10. Name this task.
34. `api/README.md` and `feed/README.md`: describe the new API where they describe the related API. Do not change
    `AGENTS.md`.

If the code makes a rule of this task impossible, stop and report it.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Rule of the explicit flag | reuse | api/src/list_filter.rs | It gives the explicit value of a row. |
| Play block | new | api/src/play_block.rs | Searched api/src for a typed row reason. `QueueToolReason` is about a tool, not a row. |
| Feed page model | extend | api/src/feed_page.rs | The rows get the block. |
| Page actions | extend | api/src/page_header.rs | Download All ignores the blocked tracks. |
| Add to Library | extend | api/src/library/add.rs | It refuses an incomplete page. |
| Playback queue | extend | api/src/player/queue.rs | It skips the blocked items. |
| Queue rows and batch | extend | api/src/player/queue/select.rs | The rows get the block. |
| Playback source | extend | api/src/download/playback.rs | It is the last check. |
| Download model | extend | api/src/download/model.rs | It refuses the explicit jobs. |
| Track row actions | extend | api/src/download/track_actions.rs | A blocked track has fewer actions. |
| Library tools | extend | api/src/library/queue_more.rs | They use only playable tracks. |
| Private feed parse | extend | feed/src/private.rs | It gives the flag. |
| Client texts | extend | language/texts/en.ftl | They get the reason. |

## Acceptance criteria (mechanical)

Criteria 1 to 9 are cases in the case files of `api/cases/` and `feed/cases/`, so Swift and Kotlin also run the cases of
`api/`. Follow the form of the existing cases.

1. A saved release with one explicit track, setting off: the page shows each row. The explicit row has the block and no
   queue index. `page_queue` has only the other tracks. With the setting on, no row has a block.
2. A saved release with only explicit tracks, setting off: `can_play` is false, and the header has no Play.
3. Page actions: Download All shows only when a track with no block can download. A blocked track with a file shows the
   entry to remove downloads.
4. Add to Library: the two cases of work item 9, and the error `HiddenTracks`.
5. Queue, setting off: a case for each of `StartContext` (blocked first item, all items blocked), `PlayNext` and
   `AddToQueue` (mixed, all blocked, idle start with a blocked first row), `PlayRow` in each section, `Next` (Up Next,
   context, each end action), `Previous`, the batch and the row block. The same items play with the setting on.
6. Queue, change to off: a playing blocked item gives `Play` of the next playable item. A paused one gives `Cue`. With no
   playable item, the result is `EndOfQueue`. An item that is not blocked gives `None`. The stored bytes have no setting.
7. `playback_source` gives `NotPlayable` for a blocked item with a file and without a file.
8. Library tools: Random Album with mixed tracks, with only explicit albums (`NothingToAdd`) and with the setting on. More
   from… with a blocked album, a blocked artist release and mixed tracks.
9. Downloads: an explicit job is ignored, a change to off cancels the running job and keeps a complete file, a launch with
   its recovery removes the stored job, and a stored job with no key reads and writes with the same bytes. A private feed with an
   explicit item and one with an explicit channel give the mark in the Library record.
10. Rust tests: `play_block` for its four inputs, and the reason text in each language.

Existing cases that have an explicit item and expect a play must first send the setting on. Do not weaken a different
expectation. Name each changed existing case in the report.

## Checks

Run in `language`, `feed`, `api`, `ffi` and each other crate that you change: `cargo fmt --all --check`,
`cargo clippy --all-targets -- -D warnings` and `cargo test`. The main session runs the Swift and Kotlin checks, but
change their test sources. Write comments in Simplified Technical English
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Put temporary files of more than 100 MB in `target/`.

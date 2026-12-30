# Explicit Task 002: The Pages Hide The Explicit Items, And The Saved Rows Have The Mark

This task applies the setting for explicit items to the feed page model. It also carries the mark into the Library,
the personal playlists and Up Next.

The owner is musicindex ADR 0164, R-EXPLICIT-1, R-EXPLICIT-3, R-EXPLICIT-4 and R-EXPLICIT-5
(`/home/citizen/build/musicindex/docs/adr/0164-the-phone-apps-hide-explicit-items-by-default.md`). Read it first.
Then read `docs/tasks/explicit-task-001.md` for the API contract. Start after the commit of that task.
Task 003 (the report) is separate. Do not do its work here.

## Operator choices

These choices of this session fill points that the record leaves open. The operator can change them.

- A saved item is a release or a track in the Library, or a feed that the listener follows.
- On a release page, a saved release shows all its tracks. A saved track also shows when its release is not saved.
- The page of one selected track shows in full when the track is saved, also when its feed is explicit and not saved.
  The full page of that feed stays withheld.
- On a playlist page, a followed playlist shows all its items. A saved track also shows on each other playlist page.
- An artist page or a curator page always hides an explicit work that is not saved, also when the listener follows the
  artist.
- **Add to Library** saves each track of a release. See musicindex ADR 0164 R-EXPLICIT-3 item 10 and Explicit Task 006.
- A stored record from before this task has no mark until the app writes that record again.
- The saved items of a page are the items at the time when the page opens. A later change of the Library does not
  close or change the open page.

## Work: the pages

All paths are in `api/src/` when no folder is given.

1. A new type `SavedItems` has the feed GUIDs and the pairs of feed GUID and track GUID. The Library model gives it
   with `saved_items()`: each release, each track of a release, each single track, and the key of each follow that is a
   feed (not an artist name).
2. A new event `FeedPageEvent::ExplicitItems { show: bool, saved: SavedItems }`. The model keeps the values. Before the
   first event, `show` is `false` and no item is saved. The next page that opens uses the new saved items. A change of
   `show` opens the open page again from its first request, and the model ignores an old response. The same `show`
   starts no request.
3. One function in `feed_page.rs` decides if a page hides an item. It uses `is_explicit` of `list_filter.rs`, `show` and
   the saved items.
4. A release page or a playlist page removes each hidden row:
   - The flag of a release track is `explicit` of `TrackSummary` or of `TrackResponse`, or `explicit` of its feed.
   - The flag of a playlist item is `remote_explicit` of `FeedRemoteItemResponse` or `explicit` of `TrackResponse`. A
     null flag is unknown, and the item shows.
   - A hidden entry starts no track request when the feed answer gives its flag. An entry whose flag comes only with the
     track answer goes when the answer comes.
   - `FeedPageRow.id` stays the index of the entry in the feed. `queue_index` counts only the rows that show.
5. An artist page or a curator page removes each hidden work from `listed` and from `claims`. The flag is
   `remote_explicit` of `PublisherResponse`. The work count of the metadata line counts the works that show.
6. A page of an explicit feed that is not saved is a withheld page (project term), but not the page of one saved track.
   Its view has the header with the title and the page kind, and the mark. It has no image, type word, metadata line,
   description, subtitle, funding link, release, footer, row or work. `actions` has the play state `None`, no right
   button, and only **Share** in the menu. The page reads no more feed pages and no track after the first feed answer.
7. `FeedPageView` gets these fields:
   - `is_withheld: bool`: the page is a withheld page. The app then uses `header.actions` and makes no other call of
     `page_actions`.
   - `explicit_note: Option<String>`: the text "Explicit content is hidden." when the page hides a row, a work or the
     page itself. Add the message to `language/texts/en.ftl` with the name style of that file. The French file gets no
     text.
   - `hidden_count: u32`: the number of hidden rows and works.
   - `explicit_unknown: bool`: `show` is `false`, and a row or a work that shows has a null or absent flag and the
     track answer gave no flag. A row that the listener saved does not give it.
8. Play, Shuffle, Download All, the footer and the track count of the page actions use only the rows that show. The type
   word of a release and `FeedPageRelease.track_count` continue to use each entry of the feed.
9. The Add button can show when a page hides tracks. Read the release with `ExplicitItems { show: true }` before the add.
   `library_add_items` gives `HiddenTracks` if the release page hides tracks. See Explicit Task 006.
10. `NewAdd` in `library/new_items.rs` always shows the explicit items, because it adds the items of a follow.

## Work: the marks

11. `FeedPageHeader`, `FeedPageRow` and `PageWork` get `is_explicit: bool` for the mark.
12. `FeedPageItem`, `FeedPageRelease`, `FeedPageLibraryTrack`, `QueueItem`, `LibraryTrack` and `LibraryRelease` get
    `is_explicit: bool`. For a track it includes the flag of its feed. The conversions between them keep the value.
13. The stored forms of `QueueItem`, `LibraryTrack` and `LibraryRelease` have the key `isExplicit`. An absent key reads
    as `false`, and the writer writes no key for `false`. Thus an earlier file reads and writes with the same bytes.
14. `LibraryShowRow`, `LibraryArtistRow`, `NewRow` and each other Library row type with a title from a feed or a track
    get `is_explicit: bool`:
    - A show row uses the saved show. Without a saved show, it uses no mark.
    - An artist row uses `explicit` of the publisher facts. An artist name has no mark.
    - A release row or a track row of "New" uses the flag of the feed answer or of the saved record.
    - A playlist or curator row of "New" uses the source of `LibraryFollowRow`, if the row has it.
15. A private feed has no flag in `musicindex-feed`, so its records have no mark.
16. `ffi`: each new field, the event, `SavedItems` and `saved_items()` on the Library object. No field has a default.
    Correct the Swift and Kotlin runners.

If a rule of the record does not permit an item, stop and report it. For a row type that this task does not name, use
the flag of its response type, continue, and name the row in the report.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Rule of the explicit flag | reuse | api/src/list_filter.rs | `is_explicit` is the one rule. |
| Feed page model | extend | api/src/feed_page.rs | It gets the setting and the saved items. |
| Page actions | extend | api/src/page_header.rs | A withheld page has only Share. |
| Library records | extend | api/src/library/stored.rs | They get the mark. |
| Add to Library | extend | api/src/library/add.rs | Explicit Task 006 requires a full release page. |
| Queue items | extend | api/src/player/queue.rs | They get the mark. |
| Client texts | extend | language/texts/en.ftl | It gets one message. |

## Acceptance criteria (mechanical)

Criteria 1 to 9 are cases in the case files of `api/cases/`, so Swift and Kotlin also run them.

1. A release page with the flag on one track hides that row, starts no request for it, gives the note, and gives a queue
   with only the rows that show. With `show`, each row shows and the note is absent.
2. A release page whose track flag comes only with the track answer hides the row after that answer.
3. A playlist page hides an item with `remote_explicit` true and shows an item with null.
4. A page of an explicit feed is a withheld page and starts no request after the first answer. The same page shows in
   full when the feed is saved.
5. A saved track shows on a release page and on a playlist page that hide the other explicit tracks.
6. An artist page and a curator page hide an explicit work, and the work count agrees.
7. A change of `show` starts the first request again, and a response to the old request has no effect. A change of only
   the saved items starts no request.
8. Add to Library saves all tracks after the app reads the release with `ExplicitItems { show: true }`.
   A page with hidden tracks gives `HiddenTracks`. See Explicit Task 006.
9. An added track, an added release, a queue item and a personal playlist entry keep the mark after a write and a read.
   An earlier stored file with no key reads with no mark and writes with the same bytes.
10. The add of an explicit item by "New" is the same as before this task.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
The main session runs the Swift and Kotlin checks, but change their test sources.
Write comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit.
Put temporary files of more than 100 MB in `target/`.

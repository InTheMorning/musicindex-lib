# API Task 073: The Segment New, Its Rows, The Play Time And Mark As Heard

Owner: musicindex ADR 0155 R-NEW-1, R-NEW-4 to R-NEW-8 and R-NEW-10, at musicindex commit `3d5cdb6`. The
orchestrator session sent the task and its answers on 2026-12-20.

Source: [api task 072](api-task-072.md) gives the known GUIDs, the reads and the value `newItems`. Read it first.

Status: done.

## Decisions

1. `LibrarySegment` gets the variant `New` (JSON `"new"`) before `Artists`. `LibrarySegment::ALL` has six segments
   (R-NEW-1 item 1).
2. `LibraryListsView` gets the field `new: NewView`:
   - `sections: Vec<NewSection>`: each section has `heading` (`NewHeading::Today`, `ThisWeek` or `Earlier`), its
     text ("Today", "This Week", "Earlier") and its rows. A section with no row is not in the list.
   - `count: u32`: the number of New rows (R-NEW-1 item 3, R-NEW-7 item 3).
   - `badge_label: Option<String>`: "1 new item" or "N new items", and `None` when the count is 0 (R-NEW-7 item 5).
   - `new_track_guids: Vec<String>`: each new track GUID, for the dot on a page row (R-NEW-7 item 2).
   `LibraryModel::is_new_track(guid)` gives the same answer for one GUID.
3. The headings (R-NEW-4 item 7, orchestrator choice 2026-12-20). `LibraryEvent::Clock` gets the field
   `day_start_secs: i64`, the start of the local day in Unix seconds. The model keeps the last value.

   Before the first value, the model uses the start of the UTC day of `unix_secs`. "Today" is a row with its found time at or after
   `day_start_secs`. "This Week" is a row with its found time in the 6 days (518,400 seconds) before that value.
   "Earlier" is each older row. This is not a calendar week.
4. The rows (`NewRow`) and their sequence. The found time of a row is the latest `foundAt` of its new tracks. The rows
   have the latest found time first. Each row has `id`, `kind` (`NewRowKind`), `title`, `subtitle`, `image_url`,
   `new_count`, `found_at`, `accessibility_label` and `page_open` (the `FeedPageEvent::Open` of R-NEW-4 item 8).
   - A release row (R-NEW-4 items 1, 3 and 4). The id is `release:<feed GUID>`. It is the row of a feed with new
     tracks from an artist follow or a release follow. The feed is a new release, or it has two or more new tracks.

      The subtitle is "<artist> · <type word> · <count>". The type word comes from
     `release_type_word` with the medium `music`, `releaseKind` and `trackCount`. The count is "N tracks" while the
     release is new and each track of it is new, and "N new tracks" after that. One track gives "1 track" or
     "1 new track".
   - A track row (R-NEW-4 item 2). The id is `track:<track GUID>`. It is the row of a known feed with one new track.
     The title is the track title, and the subtitle is "<artist> · New track in <release title>". It opens the
     release page with the track GUID.
   - A playlist row (R-NEW-4 item 5). The id is `playlist:<key>`. It is the row of a playlist follow with new tracks.
     The title is the follow name, and the subtitle is "Playlist · N new tracks" ("1 new track" for one).
   - A curator row (R-NEW-4 item 6). The id is `curator:<playlist GUID>`. The title is the playlist title, and the
     subtitle is "New playlist from <curator name>". It opens the public playlist page.
   - `accessibility_label` is "<title>, <subtitle>, New" (R-NEW-7 item 5).
   - A track with an artist source and a playlist source shows in the two rows (R-NEW-3 item 6).
5. The Library add (R-NEW-5 items 1 and 2, plan choice (a) of the orchestrator answer). For each feed with new tracks
   of an artist or release source and `added: false`:
   - A new release, or a release that is in the Library: a `LibraryAddTarget::ReleaseFeed`. A release in the Library
     is complete, so the new record replaces it.
   - Else: a `LibraryAddTarget::Track` for each new track.
   The model runs an internal `FeedPage` for each target, one at a time, with `track_batch` off, so each request is a
   GET and `LibraryEffect::Send` does not change. Map the `FeedPage` request ids into the request ids of the model.
   When the page completes, use `library_add_items` or `library_add_tracks` and the existing add path. Then set
   `added: true` on each track of the target and give `SaveLibrary` and `SaveFollows`. A failed page leaves `added`
   false, and the next followed read tries again. Do not copy the `FeedPage` logic.
   The tracks of a playlist source and the curator items do not go into the Library (R-NEW-5 item 3).
6. Plan choice (b): a release row and a track row show only when their tracks have `added: true` and the release (for
   a release row) or the track (for a track row) is in the Library. A Library removal hides the row, and the undo of
   the app puts the item back and shows the row again (R-NEW-5 item 4). A playlist row and a curator row do not read
   the Library.
7. The play time (R-NEW-6, plan choice (c)). The new event `LibraryEvent::Played { track_guid, played_ms,
   duration_ms: Option<u64> }` gives the play time since the last `Played` event of the track. The model adds it to
   `playedMs` of a new track. The track stops being new when `playedMs` is at or above the lower of 30,000 and the
   duration. The duration is `duration_ms`, else `durationSecs` × 1000, else 30,000. When the track stops, the model
   removes it from `newItems.tracks`, removes each curator item whose `trackGuids` has the GUID (R-NEW-6 item 4), and
   gives `SaveFollows`. A `Played` event for a GUID that is not new does nothing. A `Played` event that stops no track
   gives no save effect.
8. A curator item also leaves when the person follows that playlist (`LibraryEvent::Follow` of the kind `Playlist`
   with the playlist GUID) (R-NEW-6 item 4).
9. **Mark as Heard** (R-NEW-10, plan choice (d)). The event `LibraryEvent::MarkHeard { row_id }` removes the new
   tracks of the row from `newItems.tracks`: each new track of a release row or a playlist row, the track of a track
   row. For a curator row, it removes the curator item only. The Library does not change. The model keeps the
   removed entries in memory under the row id, and the event `LibraryEvent::UndoMarkHeard { row_id }` puts them back
   with their sources and their play time. Each of the two events gives `SaveFollows`. The undo data is not stored in
   the file.
10. The pill. `RemovedItem` gets the variant `Heard`. `Removal::text` gives "Marked as heard" for each count, and the
    `undo_word` is "Undo" (R-NEW-10 item 5).
11. The row actions (R-NEW-10 items 2 and 4). `TrackRowAction` gets `MarkHeard` with the label "Mark as Heard", and
    `TrackRowPlace` gets `New`. For the place `New`, `trailing` has only `MarkHeard`, `trailing_full` is `MarkHeard`,
    and `leading` stays as for `List`. The menu is the menu of `List` with `MarkHeard` at its end. A release row, a
    playlist row and a curator row have `NewRow.menu` with only the item `MarkHeard`.
12. The empty state (R-NEW-1 item 4): `NewView.count` is 0 and `sections` is empty. The app gives its words.
13. The binding (`ffi/src/library.rs` and the files that export `RemovedItem` and `track_row_actions`) exports the
    new variants, `NewView`, `NewSection`, `NewHeading`, `NewRow`, `NewRowKind`, the events `Played`, `MarkHeard` and
    `UndoMarkHeard`, the field `day_start_secs` and `is_new_track`. A new variant breaks the exhaustive `switch` and
    `when` of the apps, and that is intended.

## Files

- Change: `api/src/library/new_items.rs`, `api/src/library/mod.rs`, `api/src/library/lists.rs`, `api/src/pill.rs`,
  `api/src/download/track_actions.rs`, `api/cases/new-items-cases.json`, `api/cases/pill-cases.json`,
  `api/cases/download/track-actions-cases.json`, `api/cases/library-podcast-cases.json` (the segment list),
  `api/tests/new_items_cases.rs`, the Rust tests of the changed case files, `ffi/src/library.rs`, `ffi/src/api.rs`,
  `ffi/src/download.rs`, `ffi/tests/swift/library/main.swift`, `ffi/tests/kotlin/library/LibraryCases.kt`, the Swift
  and Kotlin runners of the pill and track action cases, and `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`
  if a runner needs the new case file.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Library segments | extend | api/src/library/lists.rs | The segment `New` and the field `new`. |
| Known GUIDs and new items | extend | api/src/library/new_items.rs | API task 072 added this file. This task adds the rows, the play time and Mark as Heard to it. |
| Release page reads | reuse | api/src/feed_page.rs | The add of R-NEW-5 runs `FeedPage`. |
| Library add | reuse | api/src/library/add.rs | `library_add_items` and `library_add_tracks`. |
| Type word | reuse | publisher/src/row_text.rs | `release_type_word` gives the word of a release row. |
| Pill texts | extend | api/src/pill.rs | The removal `Heard`. |
| Row actions | extend | api/src/download/track_actions.rs | The place `New` and the action `MarkHeard`. |
| Library binding | extend | ffi/src/library.rs | The view, the events and the variants. |

## Case File

Add these cases to `api/cases/new-items-cases.json`. The Rust test, the Swift runner and the Kotlin runner run each
case (musicindex ADR 0117 R-CORE-5). Write the heading rule of decision 3 in the key `"format"`.

- "first read gives no row": `count` 0 and no section.
- "new release of an artist": one release row "Ava Lark · Album · 8 tracks", and the release is in the Library
  after the page reads.
- "one new track": one track row "Ava Lark · New track in Low Tide".
- "two new tracks": one release row with "2 new tracks".
- "playlist with three new items": "Playlist · 3 new tracks". The Library does not change.
- "curator": "New playlist from HeyCitizen".
- "track with no pubDate is new".
- "a GUID that comes back is not new".
- "two follows, one track": `Played` with 30,000 ms in two events of 15,000 ms. The track stops in the release row
  and in the playlist row.
- "short track": a track of 20 s stops after 20,000 ms of play.
- "release row leaves": the last new track of a release row stops, and the row leaves.
- "removal and undo": `RemoveRelease` hides the row, and `AddRelease` of the same release shows it again.
- "segments and count": the segment list starts with `new`, and `count` equals the number of rows.
- "second read within 15 minutes": no `Send`.
- "mark as heard on a release row": a release row with three new tracks. `MarkHeard` removes the row and the three
  new tracks, and the Library does not change. `UndoMarkHeard` puts back the row and the three tracks.
- "mark as heard on a track row": the track also leaves a playlist row that has it.
- "headings": three rows found today, 3 days ago and 10 days ago give "Today", "This Week" and "Earlier".
- "badge": the badge label of 1 and of 4 rows.

Add "marked as heard" to `api/cases/pill-cases.json`, and the place `new` to
`api/cases/download/track-actions-cases.json`.

## Review Fixes

The Astra review of 2026-12-20 found these defects in the first diff. Each fix is a choice of the main session in the
approved decisions. The final report names fixes 2, 4 and 6 as open points.

1. A stored value with a missing key must not erase the follows. Each key of `knownGuids`, of a `newItems` track, of
   a release and of a curator item is optional on read, with its default. When the value of `knownGuids` or
   `newItems` cannot be read, the read ignores only that value and keeps the follows. Add a case with a track that
   has no `added` key and a case with a `newItems` value that is not an object.
2. A release add must not lose a stored track. A `ReleaseFeed` target uses `library_add_items` only when each row of
   the page has an item. Else it uses `library_add_tracks` for the new tracks of the target. A new track whose page
   row has no item (status 404) gets `added: true`, so the next read does not try it again. Its track row does not
   show, because the track is not in the Library. Add a case with a 404 for one track of a release in the Library.
3. A play does not cancel a Library add. When the page of the current target completes, the model adds the items,
   also when a new track of the target stopped being new during the read. Add a case.
4. A release row shows when each of its new tracks has `added: true` and is in the Library (`contains_track`). It
   does not read `contains_feed`. This replaces the release part of decision 6. Add a case with two new tracks of a
   release that is not in the Library: one release row "2 new tracks".
5. When **Mark as Heard** removes a track, it also removes each curator item whose `trackGuids` has the GUID, as a
   play does. The undo puts these curator items back. Add a case.
6. The undo of **Mark as Heard** does not add the play time. When the track is new again at the undo, the model keeps
   the higher of the two `playedMs` values. When that value is at or above the limit of decision 7, the track does
   not come back.
7. A curator item of a followed playlist is not stored. `FollowList::record` drops each curator item whose playlist
   GUID is a `Playlist` follow. Add a case: a `Follow` of the playlist while the curator read waits for its answer.
8. A track row has no `menu`. The app calls `track_row_actions` with `TrackRowPlace::New` and the download state of the
   track, because the model does not know the download state. Release, playlist and curator rows keep the menu with
   only `MarkHeard`. Change the doc comment of `NewRow.menu`.
9. The case "migration keeps the follows" gets a step that gives `SaveFollows`, for example a `Follow`. The Rust test,
   the Swift runner and the Kotlin runner compare the saved JSON. A binding that loads no follow then fails.

## Checks

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `api/Cargo.toml` has no HTTP client.
- `ffi/tests/swift/run.sh`, and after it `ffi/tests/kotlin/run.sh`. Do not run the two at the same time.
- Do not commit. Write prose in ASD-STE100 (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).

## Open Points

1. The sum of the play time is in the file only after a save. A save occurs when a track stops being new, so an app
   stop can lose a part of a sum.
2. The undo data of **Mark as Heard** is only in memory. An app stop ends the undo, as it ends the pill.

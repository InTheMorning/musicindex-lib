# musicindex-api

`musicindex-api` gives the client view models and shared phone app logic.
musicindex ADR 0125 owns the API client rules. musicindex ADR 0121 owns the I/O boundary.
Rainbrook ADRs own the phone app rules that the modules name.

Rainbrook and Rainbrook for Android use the crate through `musicindex-ffi`. HitIt uses the artwork choice, the boost
routes, the time text and the host list types.
Research: `research_notes/client-apps/api-search-list-brief.md` in `../musicindex-research`.

## Song metadata

Studio ADR 0389 owns the shared song metadata rule.
`Song::from_search_row` reads a track search row. `Song::from_feed_track` reads a track and its feed response.
The two methods omit the release artist when its source is `placeholder`.

Each method requires a feed GUID and an item GUID. It keeps the text of each GUID.
`first_text` skips text that `musicindex_publisher::names::is_placeholder_text` identifies as a placeholder.
It removes whitespace from the start and end of the first text that it keeps.
The search list uses `first_text` to select the image for each row.

## Requests and screens

The app sends each request, runs each timer and returns each result as an event.
The app supplies clocks, formats dates and draws the views.

A read with no HTTP status is a transport error. The app gives it as `NetworkFailed`, and it sets the timeout.
The model then sends the same read one more time. A second transport error gives the failed state.
`ListState::Failed` and `StationState::Failed` have the field `failure`. `Transport` is a read that got no answer, and
`Answer` is an answer that the model cannot use. The text is the same for the two.
At `AppResumed`, a model reads again after a `Transport` failure. The app sends `AppResumed` to each open model.
The station list has no resume event, so it gives only the repeat. See musicindex ADR 0125 R-API-4.

`NodeOptionsRead` reads the options of the node with the same rule. Its state `Failed` is different from a node with no
capability, so the app shows an unavailable feature only in the state `Known`. A failed refresh keeps the known options.

Search results give a Sort menu when the scope has two or more rows.
All gives the menu when one group has two or more rows.
Send a `ListSort` in `SearchListEvent::Sort`. Relevance keeps the node sequence and is the default.

For an artist artwork mosaic in browse or search, the app must first get cover URLs for the row.
On an artist page, the app supplies the tracks of each listed release for the download menu.
Supply each track's `state` and `play_block` in a `PageTrackDownload`.
Send `ExplicitItems` to the feed page with the value of **Show explicit content** and the saved item keys.
Send it before `Open`, after each change of the setting and to each open page after each change of the Library.
Do the effects that it returns. The open page then shows or hides its explicit items.
A saved explicit row keeps its item and gives a play block when **Show explicit content** is off.
`page_queue` skips blocked rows. See musicindex ADR 0164 R-EXPLICIT-3.
The app keeps the scroll position, selected letter, dimensions and screen reader words of the browse rail.
The app opens `RecentTracksList` only when `NodeOptions.recent_tracks` is true.

For a station list, the app keeps the store, network and player.
`StationRow.row_state` is the state for the second line. The app shows it, and it gives **Playing** itself.
`StationRow.state` is the state of the last read. The app uses it only to end the wait for a play.
The app gives `unix_secs` in `Open`, `Play` and `Clock`. The station list uses it to find the next show.
The app sends `Close` when it leaves the list, or when a play from a closed list ends its wait.
`Close` ends the read each 60 s. If the list still shows, the app sends `Open` again.
The app supplies the local day start for the Library New segment.
At the first show of the Library, the app selects the segment of `LibraryModel::first_segment`. The method gives `None`
before `Load`. The segment that the person selects always wins. See musicindex ADR 0155 R-NEW-1.

The feed page gives the live row of a release or show page in `live_row` (musicindex ADR 0140 R-LIVEROW-1). The app
gives **Playing** from its player. The app gives the Unix time in `Response`, `Clock` and `AppResumed`. The page reads
the live items again each 60 s while an item is live. It also does this while the node keeps an item with a start time
in the upcoming view. A start that passed counts, because the show can become live after its start time. ADR 0140 does
not state this, and the operator can change it.

`FeedLiveRow.play_item` is the row that the app gives to its player. `None` gives no play button. `candidates` has the
media of the item, also for **Next**. The app compares them with the stream of its player, and they give no button.

## Singles groups

musicindex ADR 0169 owns this area.
A `RecentFeedsQuery` with `releases` gives the release filters and the items of Browse Releases.
An item is one release or a group of singles. Only Newest gives groups and reads more pages for an open group.
A query without `releases` gives rows only.
The app gets a copy of the group page from `singles_page` when the page opens, and it keeps that copy.
The app supplies the two local days and their texts for the date range.
`ReleaseSection` gives the two sections of an artist page. The count is empty until the list is complete.

## Row lines

musicindex ADR 0180 R-ROWTEXT-1 to R-ROWTEXT-4 own the lines below the title of a row.
`row_lines` gives the lines from the list, the facts of the item and the language.
Each row that belongs to one list has the result in `lines`.
The app calls `row_lines` with a `RowItem` for each other row, and it sets only the facts that it has.
These rows are a Library track, a Library release, a show, a personal playlist, a queue item and the live row of a page.
A Library episode uses the list `LibraryEpisodes`, and an episode on the Library page of a show uses `ShowPage`.

1. Draw the dot of the line, if the line has one.
2. Write each part in its sequence and put " · " between the parts. Do not add or remove a part.
3. Write a date, a play time and a start time from the number of the part. Each other part has its text.
4. Use the muted color for a credit with `fallback`.

musicindex ADR 0178 R-EPISODEROW-1 to R-EPISODEROW-4 own the row of an episode and its listening state.
`RowListening` is the state, and `row_listening_look` gives the progress line and the color of the title.
The store of plays has no design (R-LISTEN-4 item 7). Until it exists, each episode has `NotStarted`.

## Phone list controls

musicindex ADR 0180 R-CLIENT-6 and ADR 0181 own the list controls.
Each list type keeps its own sort and layout. Browse Releases and Podcasts get their default layout from the app.

1. Read the stored bytes with `ListSelections::read` or the binding function `read_list_selections`.
   Supply the default Browse layout.
2. Send the selections in `FeedPageEvent::Lists`, `RecentFeedsEvent::Lists` or `ArtistBrowseEvent::Lists`.
   `ArtistBrowseEvent::Lists` replaces `ArtistBrowseEvent::Sort`. The models keep the selections after `Closed`.
3. Show one symbol when the model gives a `ListMenu`. Use its `accessible_name`.
   Show the filter mark when `filter_active` is `true`.
   Show the groups in the given sequence, with a separator between groups.
   Show each heading, label and check mark that the menu gives.
4. Apply a selection with `select_sort` or `select_layout`. In the bindings, use the returned selections.
5. Keep the bytes from `write` and send the selections to the models again.

Sort and View require two or more entries. On a list that the app sorts, they also require two or more rows.
A Browse menu can give Sort for part of a list because the node sorts the full list.
An unavailable sort uses the default and keeps the saved selection.
A saved Relevance selection has no effect on a `PhoneList`.

Call `library_list_menu` with the current sort, filter and layout of the Library list.
Supply the number of shown rows and the number of selectable rows. Set `selecting` in Select mode.
Releases gives Show with a shown row or a filter other than All releases. Select requires a selectable row.
The menu omits Select in Select mode and on Playlists.

Browse Releases and Podcasts use `feeds/recent` for Newest and Oldest, and `feeds/by-name` for A to Z and Z to A.
When the kind row shows, Browse Releases offers name sorts if `feeds/by-name` accepts its filters.

Send the node options to Browse Releases and Podcasts with `RecentFeedsEvent::NodeOptions`.
Use the node options in `ArtistBrowseList::new` and `ArtistBrowseList::backstage`.
Without `NodeOptions::sort`, each Browse list uses its default sort.
Browse Artists and Backstage also require `artist_newest` for Newest and Oldest.

The letter rail and letter jumps follow the direction of the name sort.
A change to the Browse sort starts a read of the first page. A layout change uses the rows in the model.

Use the indexes of `ReleaseSection::rows` to show each section. Read the releases in `PageWorks::listed` sequence
for downloads, Play and Shuffle. For Play and Shuffle, pass their tracks to `artist_play_items`.
Call `singles_page_list` with the copy from `singles_page`. Use its sequence to show the rows and for **Play n Singles**.

Use `FeedPageView::episodes` to show the episodes of a show. Keep the source rows for `page_queue`.
For a Library show, pass the tracks from `LibraryModel::show_episodes` to `library_episodes_list`.

Give the page group and `FeedPageView::complete_tracks` to `page_actions`.
For a personal playlist, give `true` for `complete_tracks`.
The menu of a personal playlist ends with `PageMenuItem::DeletePlaylist` (Rainbrook ADR 0044 item 45).
The app gives the text and the red color of this item.
`PageMenuItem::ReverseOrder` requires two or more entries in a complete release or playlist.
A show page uses Newest and Oldest when the track reads are complete.
Use `track_order` for the display sequence. Use `can_move_rows` to control moves in a personal playlist.

## Information sheet

The sheet has Links, Payments and Credits. musicindex ADR 0167 owns the sheet.
musicindex ADR 0166 owns the Information button and the page menu.
`page_button` gives the function of the right button, its screen reader hint and the text for an unavailable button
(musicindex ADR 0179 R-LIBRARY-7 and ADR 0166 R-PAGEHEADER-3).

`FeedPage` gives the Information button and the sheet from the interactive page reads.
The background Library read skips the sheet data.
Each row with a track key gives the feed GUID and the track GUID, also when the row has no playable item.
`TrackInformation` reads the track when the person selects Information in a track menu.
`FeedPage` and `TrackInformation` close the view when `Open` gives a private GUID.

For a track with recipients, the model compares its value blocks with those of its release.
Equal blocks give “From the release”, because the node gives no source flag.

In an episode sheet, a remote split with only GUIDs can open a music page.
After the page reads finish, the model reads song and release details from the music path.
The sheet shows its current rows during these reads.
If the node returns 404 for a song, the model reads its release when the read limit permits it.

The model reads the songs in one batch when the node gives `track_batch`.
If the node refuses the batch with a 4xx status other than 429, the model reads each song separately.
The limit for one episode is 60 reads.
Each song in a batch counts as one read.
A 429 response pauses the reads until the wake time.
musicindex ADR 0106 R-PODCAST-3 item 6 and Stophammer ADR 0127 own the reads.

When the index does not have the track of a split, the row shows the chapter title that the node gives.
The status text then names the episode chapters as the source.
The row keeps its link to the named feed.
musicindex ADR 0019 item 4 owns the row, and Stophammer ADR 0136 §6 owns the field.

## Player and boosts

`shuffle` spreads tracks of the same artist and release apart (musicindex ADR 0166).
`PlaybackQueue::list_menu` gives the available Shuffle, Clear and Select entries (musicindex ADR 0181).
Shuffle requires at least two items in Up Next. Clear requires at least one item in Up Next.
Select requires at least one row in Up Next or Next from. The queue gives no menu in Select mode.
`ShuffleUpNext` shuffles the items in Up Next one time (Rainbrook ADR 0034).
Play Next and Add to Queue on the Play button can start Up Next when the player is idle (Rainbrook ADR 0034).
Random Album gives an album or EP that the queue does not have, or a cause (Rainbrook ADR 0034).
More from… gives one or two menu items, or a cause (Rainbrook ADR 0034).
The album item adds only the tracks that the queue does not have. The artist item skips a release that is partly in the queue.
Random Album and More from… use `show_explicit` from the Library filter.
The History tool gives the history rows, newest first, or the cause of empty history (Rainbrook ADR 0034).

Send `QueueEvent::ExplicitItems` after construction, after a read and after each change to **Show explicit content**.
The result gives the next playable item if the current item is blocked.
Queue rows and the current item give the applicable `PlayBlock`.
Use `play_block` for Library, playlist and search rows. For a blocked row, show the text that `PlayBlock::text` gives.
Give the value of **Show explicit content** to `playback_source` before playback from each source.

The app supplies identities and times. It keeps the files, settings store, audio player and clock.
The app runs the timer to each playback limit deadline and applies the resulting actions.

musicindex ADR 0165 R-SELECT-7 owns the Quality group for stations and live items.
Make one `Quality` object for each play. Give it the app maximum and the bandwidth from `StationPlay`.
Call `Quality::playback` for each source. Give it an empty variant list when the source has no variants.
Use the trial URL as the current source URL for the menu.

Send `SelectQuality` to the station list when the listener selects a quality for a typed station.
Use the bandwidth of the selected variant. For **Usual quality**, send no bandwidth.
Send `TrySameSource` to the trial after a quality selection or when `Quality::failed` gives `true`.
Use `Quality::source_changed` when the listener selects a different format.

The episode song model gives the song list, navigation and boost targets (Rainbrook ADR 0035 and ADR 0047).
It also gives the current song, the marks of the seek bar and the button text. The app gives the raw player position,
because the model adds the tolerance before the start of a song. Give `None` for a duration that is not known.
The play counter gives a song moment when playback leaves a song (Rainbrook ADR 0047).
No app uses `boost::overrides::on_demand_permitted` at this time. Rainbrook ADR 0047 owns its rule.

A manual boost during a song that the app cannot pay sends only the show part (musicindex ADR 0114 R-AMOUNT-12).
If the app cannot pay the recipients of a chapter, the manual boost sends only the show fees.
Use `sheet::unpaid_part` to show how many sats stay unpaid.
The Send button and the payment list footer show `sent_sats` from the preview.
`sent_sats` includes rounding differences and excludes routing fees.
Give the amount that the listener typed as the total of the boost record, and give `sent_sats` to the boost history
(musicindex ADR 0114 R-AMOUNT-12 item 13).
Show no Send button when there is no target.

The app reads the boost value, waits for the read and pays.
For boost payments, the app makes each request and wallet call and records the spending.
The app keeps the boost stores, settings keys, kept show title and feed title.
The app gives its version, the playback position and the feed of the record. The record has no URL of a private feed.

## Downloads and Library

The app runs the download effects in sequence. After the effect batch, it sends `TaskStarted` for each `StartDownload`,
before the next different event.
The app keeps the HTTP downloads, files, settings store and screens.

Send `DownloadEvent::ExplicitItems` before `Launch` and after each change to **Show explicit content**.
When **Show explicit content** is off, the model ignores new explicit downloads and stops existing explicit downloads.
A stored `DownloadJob` without `isExplicit` has no explicit mark.

Music and podcasts each have **Auto-download** and **Wi-Fi only** settings (musicindex ADR 0177).
Send `Settings` and `Network` before `Launch`. Send new values when they change.
Give the system task the network condition from `StartDownload`.
Send `AppPaused` before `Launch` when the app starts in the background.
Use `wait_reason` for the text of a queued download that waits for Wi-Fi.

Send `LibraryEvent::AutoDownloadPodcasts` at startup and after each change to **Auto-download** for podcasts.
The first read of a saved public show records its episode GUIDs. Subsequent reads add new episodes to the show.

The usual private feed fetch adds episodes to a saved private show, with **Auto-download** on or off.
With **Auto-download** on, an add records the item GUIDs or enclosure URLs.
If no record exists, the first fetch that succeeds records these values.
Subsequent fetches can download new episodes.

Private feeds with `medium` set to `music` or `musicL` use the Music settings.
Uppercase and lowercase letters give the same result.
All other private feeds use the Podcasts settings. This includes feeds with no `medium` value.

After the save effects, `LibraryEffect::Download` gives a maximum of three new episodes for each show.
It gives the newest episode first.
The app makes jobs from these episodes and sends `Enqueue`.

Removing an episode keeps its show in the Library.
A public show records the removed episode's track GUID in `removedEpisodes`.
A private show records the first available value of `match`, `itemGuid`, and the enclosure URL.
A read skips episodes in this list. Adding or restoring an episode removes its identity from the list.
For Undo, send `RestoreEpisodes` with the earlier show record and the GUIDs of the removed tracks.

Supply the play block to `track_row_actions` for the row menu and slide actions.
The app reads Library files and performs each save effect.
For a personal playlist, the app supplies identifiers and time and keeps the state for Undo.
For a private feed, the app makes the HTTP request and returns the response.
The Library keeps the explicit marks from the feed and its items.

`LibraryModel::view_revision` tells if an update changed the view. Keep the revision and the language of the last view.
Call `view` only when the revision or the language is different (musicindex ADR 0117 R-CORE-1).
Call `view_revision` after each `update`, because a `Clock` event can also change the view at a new local day.
A new revision can sometimes give an equal view, for example after `Load` or a change of the search text.

For Add to Library, read the release with `ExplicitItems { show: true }`.
A page with hidden tracks gives `HiddenTracks` when the app tries to add the release.
Play Next and Add to Queue can use the same read, because the queue removes the blocked tracks.

An action on more than one item uses `AddBatch` for the Library and then `EnqueueBatch` for the downloads
(musicindex ADR 0174). The app sends the two events with the undo number of the pill. When the action starts no
download, `jobs` is empty.
Each model gives the count of the added items for `PillEvent::Added`. It keeps each batch until the undo of that batch,
and the pill model decides which undo number is valid.
No event tells a model that the undo of an addition ended, so an old record stays until the process ends.

`AddBatch` also replaces a release that is in the Library, as `AddRelease` does. This release does not count, and
**Undo** puts the earlier release back. The app sends no `AddRelease` after the batch.

The app sends each track of a download action, also a track that has a file or a job. The download model starts no
second job, but **Undo** of an earlier batch then keeps the track (ADR 0174 R-NOTICE-6 item 9).

A new download of a track with a pending deletion ends this deletion. A subsequent `Commit` keeps its file.

For Undo, the app reads `later_downloads` from the downloads and then `batch_kept` from the Library. Then it sends
`UndoAddBatch` with the later downloads and `UndoEnqueueBatch` with the kept tracks.

## Stored data

The player reads and writes `queue.json` with Swift keys.
The origin of an item is `context`, `upNext` or `history` (musicindex ADR 0170).
An app version before that record cannot read a file with the origin `history`.
The queue gives an identity to each row. The file does not contain it, and it is valid only for one queue object.
After each queue change, the app calls `selection` and keeps the rows that it returns (musicindex ADR 0171).
`last-source.json` accepts the iPhone and Android forms. A missing or invalid file selects the queue.
The Library reads and writes the iPhone forms of `library.json`, `follows.json` and `playlists.json`.
It preserves stored date numbers. The crate enables `serde_json` `float_roundtrip` for this function.

Queue and Library records store `group` only for podcasts. A missing `group` means music.
The download queue, boost history and boost overrides use the iPhone JSON forms.

Rainbrook ADR 0034 owns player persistence. Rainbrook ADR 0044 owns Library and download persistence.
Rainbrook ADR 0047 owns boost persistence. musicindex ADR 0149 owns the medium group rules.

## Open choices

These choices of the crate are open for the operator:

- The Library sorts A to Z and Z to A use `order_key`.
- A work with no title shows its GUID.
- A curator page has no metadata line and no description.
- A page item with an audio URL that is not valid gives no track. A release page with only such items gives the error
  `UnplayableRelease`.
- An incomplete release also gives the error `UnplayableRelease`. The field `track_count` is the number of entries that
  the page received. Thus the Library can add a release with more pages than `PAGE_LIMIT` incomplete.
- The read cache of the follows uses only the kind and the key of a follow. The earlier Swift code also compared the
  name.
- The model reads the generated response types as they are. Thus a fixture must have each required field.
- An automatic Library add that got no answer waits for the next read of the followed feeds. The reads of the push
  registration and of the private feeds have no repeat.
- A follow of a publisher feed reads each linked release at each read, because a publisher link has no `updated_at`.

The task files `api-task-006`, `api-task-016`, `api-task-032`, `api-task-050`, `api-task-055`, `api-task-065`,
`api-task-067`, `api-task-068` and `api-task-069` in `docs/tasks/` hold more open choices.

## Generate and test

Run these commands from the workspace root:

```sh
cargo run -p musicindex-api-codegen
cargo test -p musicindex-api -p musicindex-api-codegen
```

Run the generator after a change to `api/openapi/openapi.json`.
The generator writes `api/src/generated.rs`. The app build does not run the generator.
musicindex ADR 0125 R-API-3 owns the generation rules.

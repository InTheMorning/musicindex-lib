# musicindex-lib

## What This Repository Is

This repository is for code that two or more apps of the suite use. These apps
are musicindex.org, musicindex-studio, HitIt, Rainbrook and Rainbrook for Android.
Some folders are also for stophammer, musicindex-live-relay,
musicindex-live-publisher and musicindex-covers. The repository has one folder for
each subject.

Code that only one app uses stays in that app. A player, an audio decoder and a
GPUI renderer are examples. Brand files, fonts, icons and tokens stay in
`../musicindex-assets`.

This repository states no rule. A rule about the code here lives in an ADR of the
repository that owns the subject. musicindex owns the shared interface rules.

## Where The Work Stands

Each folder has a `README.md` with its boundary to the apps, its commands and its open choices. The code documentation
gives the API. The case files in `cases/` are the contract that each implementation and each binding runs.

`search/` gives the query text of the suite: the parser, the request plan, the field list and the notes. It also gives
the saved filter, the Library match and the name order. HitIt, Studio and the phone apps use the crate
`musicindex-search`, and the website keeps a copy of `web/query-text.mjs`. Studio keeps a copy of `web/name-keys.mjs`.
It also groups the singles of one artist by a window of days (musicindex ADR 0169). HitIt and `api/` use the Rust form,
and the website keeps a copy of `web/window-groups.mjs`.
Owners: musicindex ADR 0049, ADR 0112, ADR 0117, ADR 0118 and ADR 0128. The [search move
plan](docs/plans/search-move-phase-plan.md) states the lowest Rust version.

`fit/` gives the browser fit check and the UI checks in `web/fit-check.mjs`, with a vendored axe-core. The website and
Studio keep a copy. Owners: musicindex ADR 0065 and ADR 0148.

`language/` gives the texts that a client shows, with one Fluent file for each language, and the number text of the
language. The client gives the language tag. The French texts are a draft that no French reader examined. It also gives
the list of the credit roles and their shown names (R-LANG-10). Owner: musicindex ADR 0162.

`value/` gives the split percentages, the split of a payment in millisats and the short form of an address. It
also gives the result of a song part for each show recipient, with the smallest boost that pays 1 full sat. It gives the
same result for a chapter with its own recipients. It gives the percents of a time split for the live publisher.
It gives the check of a recipient address. It gives the rows that compare the payment options of a show, and
the apps of each payment method. Studio keeps its JavaScript copy of the percentages, and that item is open in ADR 0075. Owners: musicindex ADR 0075, ADR 0076 and ADR 0114.

`build-info/` gives the version, the git revision and the build time of a Rust app. Owner: musicindex ADR 0083.

`tags/` writes and reads the podcast frames of an audio file. HitIt and musicindex-live-publisher use it. Owners:
musicindex ADR 0096, ADR 0099, ADR 0101 and ADR 0136.

`transcript/` parses transcript and lyrics files. The tag crate uses it, and no app pins it at this time. Owners:
musicindex ADR 0103 and ADR 0104.

`chapters/` reads and writes the JSON chapter file, and it makes one from the timed entries of an editor. It also gives the
start and the duration of each song of an episode. No app pins it at this time. Owner: Studio ADR 0389.

`fetch-guard/` gives the test for a public address, the guarded fetch and the `Retry-After` parser. Owners: musicindex
ADR 0104, ADR 0136 and ADR 0161.

`fetch/` reads feeds and remote items and downloads an enclosure. HitIt and musicindex-live-publisher use it. Owners:
musicindex ADR 0092 and ADR 0136.

`feed/` gives the feed parse with no network call, the media candidates, the versions of an item and the private feed.
It also gives the address of a cover copy, with the module `web/cover-address.mjs`. Owners: musicindex ADR 0101, ADR
0124, ADR 0150, ADR 0161 and ADR 0165.

`node/` checks a node address and gives the service bases of a client, with the base of the push sender. Owners:
musicindex ADR 0157 and ADR 0172.

`runner-common/` gives the shared code of the server runners. The cover runner uses it, and HitIt uses its file
writer. It is not a client crate, and its license has no app store permission. Owners: musicindex ADR 0160 and ADR
0161.

`convert/` converts WAV to FLAC and audio to MP3 with external programs. Its tests run only on Unix. Owners:
musicindex ADR 0094 and ADR 0095.

`publisher/` gives the publisher kind, the artist group, the curator rows, the row text and the link state. HitIt,
Studio and the phone apps use the crate, and the website keeps its own copy. Owners: musicindex ADR 0057, ADR 0119,
ADR 0180, ADR 0143 and ADR 0158.

`relay-client/` gives the client side of the live relay as step functions, and the live value of a live item. The
[relay client plan](docs/plans/relay-client-plan.md) gives its form. Owners: the Rainbrook ADRs that each module
names, and musicindex ADR 0150.

`stream/` gives the ICY text, the ICY sync, the track lines, the display session and the HLS playlists.
It also gives the player URL and bitrate limit for a variant.
A live spoken part is the shown track and the boost target until the next display state plays, and no ICY text ends it
(publisher ADR 0057 R-PART-11). Owners are the Rainbrook ADRs that each module names
and musicindex ADR 0165.

`nwc/` gives the Nostr Wallet Connect messages and the session. Owner: musicindex ADR 0123.

`moodbar/` calculates the colors of the seek bar from the loaded parts of an MP3 or MP4 file. It tells the app which
bytes it reads next and which bytes the app must load. It uses the Symphonia decoder (MPL-2.0). Owner: musicindex ADR
0176.

`api/` is the client of the musicindex API in the view model form. It holds the shared logic of the two phone apps:
search, browse, pages, the Information sheet, Library, player, boost and download.
A read that gets no answer goes out one more time, and again when the app resumes (musicindex ADR 0125 R-API-4).
It reads the node options, and a failed read is different from a node with no capability (musicindex ADR 0125 R-API-4).
It makes the metadata of a song from a search row or a feed track, for the timed entries of an episode (Studio ADR
0389).
Browse Releases gives the choice of a release kind, the groups of singles and the group page. An artist page gives a
section for the albums and EPs and a section for the singles (musicindex ADR 0169).
Each phone list gives its sorts and its layouts, and the app stores the selections. The node sorts the
Browse lists, and the client sorts the complete lists that it holds (musicindex ADR 0180 R-CLIENT-6 and R-CLIENT-7).
Each phone list has one list menu, also in the Library, in Queue and in the search results. The crate gives its groups,
the state of its filter mark and its accessible name (musicindex ADR 0181).
**Reverse order** starts at two tracks, and a personal playlist has it also (musicindex ADR 0180 R-CLIENT-6).
Each row gets its text lines as typed parts, and the lines depend on the list of the row (musicindex ADR 0180).
An episode row has fields for its listening state, and each episode is not started because no store of plays exists
(musicindex ADR 0178).
The API gives the song list, its marks and texts, navigation and boost targets for an episode (Rainbrook ADR 0035 and
ADR 0047).
The player gives the Quality menu and keeps the selection for stations and live items.
Music and podcasts have separate download settings. The download queue obeys them and the network kind, and a download
that waits for Wi-Fi gives its reason (musicindex ADR 0177).
The Library reads the saved shows for new episodes while **Auto-download** of Podcasts is on (musicindex ADR 0177).
A private show uses the Podcasts settings, and its own fetch gives the new episodes (musicindex ADR 0177 R-AUTODL-4).
The removal of one episode keeps its show, and an undo or an add puts the episode back into the show
(musicindex ADR 0177 R-KEEPSHOW-1).
The queue plays a tapped row of Up Next, the context or the history (musicindex ADR 0170).
With the explicit setting off, an explicit track does not play or download, and its row gives the reason
(musicindex ADR 0164).
The shuffle module spreads tracks of the same artist and release apart (musicindex ADR 0166).
The queue can shuffle the items in Up Next one time (Rainbrook ADR 0034).
Play Next and Add to Queue on the Play button can start Up Next when the player is idle (Rainbrook ADR 0034).
The Library model selects a random album or EP that is not in the queue (Rainbrook ADR 0034).
It gives the album and the artist release that **More from…** adds for the current track (Rainbrook ADR 0034).
Each tool of the queue screen gives its result, or the reason when it is not available (Rainbrook ADR 0034).
A new context can clear Queue, and Undo puts the removed items back (Rainbrook ADR 0034 and musicindex ADR 0174).
It gives each row an identity and does one action for all the selected rows (musicindex ADR 0171).
A track that the batch cannot use does not stop the other tracks, and the result names it (musicindex ADR 0171).
It gives the feeds that send a live now push, with the state of each bell and switch (musicindex ADR 0172).
It also gives the list of the shows with the bell on and the spoken names of the bell and of "Remove" (musicindex ADR 0172).
It gives the start time text of a show. A bell shows no pill (musicindex ADR 0172).
It gives the pill of a removal and the pill of an addition, each with its undo (musicindex ADR 0174).
The Library and the downloads keep the items that a batch added, and Undo removes only these items (musicindex ADR 0174).
It also gives the steps that make, confirm, renew and delete the push registration of the phone (musicindex ADR 0172).
The player gives the page of the top bar title, and the page and the color of the title, artist and album lines
(musicindex ADR 0173). An episode has the show title in its third line. The queue keeps the page of its context.
The station list gives the state for the second line of each row, and it reads the feeds again each 60 s
(musicindex ADR 0140).
The page menu gives Stop Downloads and Remove from Library for a release. It gives Add to Library only for a public
release (musicindex ADR 0179 R-LIBRARY-7). The right button of a page adds and
removes, or follows and unfollows. It gives a reason when the app cannot add the release, and it removes the downloads of
a release that is not in the Library (musicindex ADR 0179 and ADR 0166).
A download that a removal hides stops, and Undo starts it again (musicindex ADR 0179 and ADR 0174).
The artist name in the header of a release opens the page of the name when no artist feed exists
(musicindex ADR 0143).
The Library gives the live rows of a followed artist for the artist page (Rainbrook ADR 0057).
It opens New with one or more new rows, and Artists without them (musicindex ADR 0155).
Its view has a revision, and an app makes a new view only after the revision or the language changes
(musicindex ADR 0117 R-CORE-1).
The feed page tells if the feed has a live item, for the bell of the show page (musicindex ADR 0172).
It also gives the live row of the page, and it reads the live items again each 60 s (musicindex ADR 0140).
The station list stores the selected bandwidth for a typed station. Owners are musicindex ADR 0140 and ADR 0165.
`api-codegen/` writes its response
types from the stophammer OpenAPI document. Some choices are open for the operator, and the README lists them. Owners:
musicindex ADR 0125, ADR 0167 and the ADRs that each module names.

`ffi/` makes the Swift and Kotlin bindings for Rainbrook and Rainbrook for Android, and `wasm/` makes the JavaScript
binding for a web player. A binding only changes types, and it has no rule of its own. No app uses `wasm/` at this
time. Owner: musicindex ADR 0117.

The client crates have no network call, no timer and no async runtime (musicindex ADR 0121 R-IO-1). The app does the
I/O.

## How An App Uses This Code

musicindex ADR 0049 R-QUERY-4 owns these rules for `search/`:

- A Rust app uses a crate as a Git dependency, pinned to a commit.
- The website keeps a copy of each JavaScript file, because it has no build step. A
  check finds a copy with other bytes.

musicindex ADR 0065 R-FIT-5 item 3 gives the same procedure to `fit/` for the website and Studio.
musicindex ADR 0075 R-VALUE-4 item 5 gives the procedure for a Rust app to `value/`.

The orchestrator session decided this item on 2026-11-08, and no ADR states it:

- An app that merges its rows with node rows by name calls `name_order::check_vectors`
  in one of its own tests. Its toolchain and its lock file then run the vectors.

## License

The code is AGPL-3.0-only (`LICENSE`), with the app store permission in
`LICENSE-EXCEPTION`. musicindex ADR 0115 owns the permission and its text. Each
`Cargo.toml` gives `AGPL-3.0-only WITH AdditionRef-musicindex-app-store-permission`,
because SPDX has no identifier for this permission. Do not change the text of
`LICENSE-EXCEPTION`. Before you move code from a different author into this
repository, obey musicindex ADR 0115 R-LICENSE-4.

## Working Rules

These rules are advisory. The `project-baseline` skill owns them.

- Add a code folder only when an ADR accepts its subject and the code for it exists.
- Run the gate of `project-baseline` in each crate that you change.
- Run `node --test fit/tests/fit_check.test.mjs` when you change `fit/`. It needs Node.js 22 and Chromium.
  `deno test -A fit/tests/fit_check.test.mjs` also runs it.
- A crate must build with the lowest Rust version of an app that uses it. Each crate declares
  `rust-version = "1.93"`, the Studio minimum of the [search move plan](docs/plans/search-move-phase-plan.md).
  `scripts/check-rust-version.sh` checks each crate with Rust 1.93.1, and the CI job `rust-version` runs it.
- Run `scripts/check-library-size.sh` before a commit that changes the phone library. It has the baseline and the limit.
  Give the size in the report of the commit.
- Write prose in ASD-STE100 Simplified Technical English.

# musicindex-lib

## What This Repository Is

This repository is for code that two or more apps of the suite use. These apps
are musicindex.org, musicindex-studio and HitIt. `build-info/` is also for
stophammer, musicindex-live-relay and musicindex-live-publisher. The repository
has one folder for each subject.

Code that only one app uses stays in that app. A player, an audio decoder and a
GPUI renderer are examples. Brand files, fonts, icons and tokens stay in
`../musicindex-assets`.

This repository states no rule. A rule about the code here lives in an ADR of the
repository that owns the subject. musicindex owns the shared interface rules.

## Where The Work Stands

`search/` holds the crate `musicindex-search`, the JavaScript module
`web/query-text.mjs` and the case file. musicindex ADR 0049 accepts `search/`. HitIt and
Studio pin the crate. The website keeps a copy of the module, and its toolbar field uses
that copy. Each phase of the [search move plan](docs/plans/search-move-phase-plan.md) is
complete.

The crate and the module also give the field list rows, the note words and the example
queries of musicindex ADR 0118. The three apps use them. The module `examples` of the crate
and `exampleQueries` of the module give the examples that send a request with the plan
options of the app (R-QUERY-21). `field_list_rows_with` and `fieldListRows` take the
plan options, so a field that the node cannot search shows no row. A term with no letters, for example after a
space, gives no field row ([search task 007](docs/tasks/search-task-007.md)). After each change of the
example list, run `deno run --allow-net search/scripts/examples-give-rows.mjs`. It checks that
each example gives rows on the live node ([search task 001](docs/tasks/search-task-001.md)).
`apply_field_row` of the crate and the binding, and `applyFieldRow` of the module, apply a
field list row to the text (musicindex ADR 0117 R-CORE-1,
[search task 003](docs/tasks/search-task-003.md)).

The module `library_match` of the crate gives the Library rows that match a query, for the
section "In your Library" of design B item P-9 (musicindex ADR 0117 R-CORE-1). A word or a
phrase reads the title, the artist and the release title of a row, but `title:`, `artist:` and
`release:` read only their field. The compare ignores case and diacritics with the fold of
`order_key`. It also ignores punctuation as the search of the node does, so `guns n’ roses` matches
"Guns N' Roses" ([api task 083](docs/tasks/api-task-083.md)). The app applies the other fields, and
it sorts and groups the ids. The case file is `search/cases/library-match-cases.json`, and the JavaScript module has no
copy
([search task 004](docs/tasks/search-task-004.md)). No app calls the function by its own binding name. The Library
search of `LibraryModel` uses it.

The module `saved_filter` of the crate applies one saved filter, for example
`-host:wavlake.com`, to each catalog request (musicindex ADR 0128 R-QUERY-24 to R-QUERY-27,
[search task 005](docs/tasks/search-task-005.md)). `SavedFilter::parse` refuses each term that
the shared filter of Stophammer ADR 0126 cannot take. `apply_saved_filter` merges the saved
filter with the filter of a request, and sends only the fields that the capabilities answer
lists for the route. A field that does not go gives the state "not fully filtered" with its
token. `keeps_library_row` applies the saved filter to a Library row. The four lists of
`musicindex-api` take the event `Filter` and give the state `filter` in their view. The case
files are `search/cases/saved-filter-cases.json` and `api/cases/list-filter-cases.json`, with a
recorded capabilities answer.

The crate and the module also read the field `host:` of musicindex ADR 0062. They give the
host match function of its rule R-QUERY-16. HitIt pins a commit with this change, and the
copy of the website has it. Studio pins a commit from before this change.

The plan of the crate and of the module takes the option of musicindex ADR 0112 R-QUERY-18.
The option is `PlanOptions::send_exclusions_only` in the crate and `sendExclusionsOnly` in the
module. With the option, a text with only exclusions gives a request with only the `not_`
parameters. With no option, the plan gives the skip `exclusions_only`. A text with no word that can run, for
example `!!!`, sends no request (musicindex ADR 0118 R-QUERY-8). No app gives the option
at this time. After `host:`, the field list gives the field and the typed prefix, and the app
gives the host values (musicindex ADR 0112 R-QUERY-20).

The plan also takes the option `PlanOptions::search_medium` in the crate and `searchMedium` in
the module. The app gives it when the node states the capability `search_medium`. Then the feed
request also has `medium=music,musicL`, so a feed search also finds the playlists (Stophammer
ADR 0100 item 9, musicindex ADR 0085 R-SCOPE-1 item 2). A track or publisher request gets no
`medium`, because the node gives `400` for it. The type `FeedMedium` holds the value.
`kind:playlist` gives only the feed request with `medium=musicL` (musicindex ADR 0118
R-QUERY-22). `medium` is not a positive term, so `kind:playlist` also needs a word, a positive
filter or an exclusion (Stophammer ADR 0123 §1). Alone, it gives the note that asks for a
word. With no option, `kind:playlist` sends no request. `kind:playlist` with
`album` or `single` also sends no request. The track count filter removes each playlist
([search task 001](docs/tasks/search-task-001.md)).

The field `role:` of musicindex ADR 0118 R-QUERY-23 has the values `artist`, `label` and
`curator`. Its row shows only with the option `PlanOptions::search_role_filter` in the crate and
`searchRoleFilter` in the module. The app sets the option when the node states the capability
`search_role_filter` (Stophammer ADR 0124 §5). With the option, only the publisher request gets
`role` and `not_role`, because the node accepts them only with `type=publisher` (ADR 0124 §3).

`role:` takes one value, and a second positive `role:` is a field error. `-role:` can repeat.
Without the option, each plan with `role:` gives the skip `role_unavailable`
([search task 002](docs/tasks/search-task-002.md)).

The node takes 10 `not_` parameters at most in one request. A plan with a request that has more
gives the skip `too_many_exclusions` and the note "Music Index takes up to 10 exclusions"
([search task 002](docs/tasks/search-task-002.md)).

The module `name_order` of the crate is the client side of the name sort of Stophammer
ADR 0090. Stophammer keeps its own copy of the two functions. Its file
`tests/fixtures/order-key-vectors.json` is the contract, and
`search/cases/order-key-vectors.json` is a copy. The orchestrator session decided this
place on 2026-11-08. If Stophammer uses this crate, that change needs its own record.

The JavaScript module `search/web/name-keys.mjs` gives the name keys and the match fold to browser code with no build
step. Its exports are `sortKey`, `foldMarks`, `orderKey`, `headingLetter`, `foldMatchText`, `compareKeys` and
`ORDER_KEY_OTHER_GROUP`. `foldMatchText` is `library_match::fold_match_text` of the crate. A row matches when its match
form contains the match form of the typed text. `compareKeys` compares by code point, because the operator `<` of
JavaScript compares UTF-16 units. The crate and the module run `search/cases/name-keys-cases.json` and
`search/cases/order-key-vectors.json` ([search task 006](docs/tasks/search-task-006.md)). Studio asked for the module,
and no app uses it at this time.

`fit/` holds the JavaScript module `web/fit-check.mjs` of musicindex ADR 0065 R-FIT-5 and its
browser test. Its four helpers of R-FIT-3 find an edge cut, an overflow, an overlap of two
controls and a break inside a word. The fifth helper `unsizedIcons` of R-FIT-7 finds an `svg`
element with no author width or height. A text that must break inside a word has the
attribute `data-fit-allow-break`. The website and Studio keep a copy of the module from one
commit (musicindex ADR 0065 R-FIT-5 item 3).

The same module holds the UI checks of musicindex ADR 0148 R-UICHECK-1 to R-UICHECK-3. These functions run in the walk
script on the result of a protocol call. `unnamedControls` reads `Accessibility.getFullAXTree`. `contrastFindings`
reads the axe rule `color-contrast`, and `axeFindings` gives each other axe violation: the impacts critical and serious
are faults, and the other impacts are report lines. `termListFaults` checks the term list, and `labelFindings` checks
the names that `controlNames` gives. The format of the term list is in the module. `axeRun` runs in the page after
the walk injects `fit/vendor/axe-core/axe.min.js`, axe-core 4.14.1 with its MPL-2.0 license. The website and
Studio use the checks ([fit-check task 002](docs/tasks/fit-check-task-002.md)).

The gate of ADR 0148 R-UICHECK-4 is a ratchet with a baseline list in each app. `findingKey` gives the key of a
finding: its check, its rule and its element, with no width. The axe selector can hold page data, so the walk gives
the element of the key from the in-page helper `stableElements`. `baselineFindings` compares the findings of a whole
walk with the list. A gate finding with no entry is a fault, and an entry that no gate finding has is a report line.
The format of the list is in the module, and each entry has a cause. `baselineEntries` makes a first list.
`mergeGateRuns` does the compare over the findings or the entries of several walk cases. `edgeCuts` and
`overflows` skip a visually hidden element: a box of at most 1 px by 1 px that clips its content. axe-core gives no
contrast finding for a disabled control ([fit-check task 003](docs/tasks/fit-check-task-003.md)).

`overflows` also finds each box with `overflow-x` `hidden` or `clip` that cuts a text or a control at its right edge
(musicindex ADR 0065 R-FIT-3 item 1). The finding has the box `clip`. An ellipsis, a line clamp, a scroll area, a
closed box and content that matches the option `allowCut` give no finding. The helper does not find a cut at a
different edge ([fit-check task 004](docs/tasks/fit-check-task-004.md)).

`value/` holds the crate `musicindex-value` of musicindex ADR 0075 R-VALUE-4. Its function
`percentages` gives the percentage of each recipient of a value block with the shares method
of musicindex ADR 0075 R-VALUE-5. A fee share is in the total, and the fee flag does not change the
arithmetic. Its function `parse_share` reads the text of a split as Studio reads it. HitIt,
Studio and musicindex-live-publisher pin the crate. The JavaScript copy in Studio stays open
in ADR 0075, and `value/` has no JavaScript module.

The function `short_address` of the same crate gives the short form of a node address or a
Nostr public key (musicindex ADR 0076 R-ADDRESS-2). The file
`value/tests/short_address.json` holds its vectors. Each JavaScript copy of the function in an
app tests against a copy of that file.

The function `amount::split_amount` gives the part of each recipient entry of one payment in
millisats (musicindex ADR 0114 R-AMOUNT-1 to R-AMOUNT-5). It uses the same shares function as
`percentages`. The case file `value/cases/amounts.json` holds each example of ADR 0114, and
`value/tests/amounts.rs` runs each case. Rainbrook keeps a copy of that file with the same
bytes (musicindex ADR 0114 R-VALUE-4 item 9).

`build-info/` holds the crate `musicindex-build-info` of musicindex ADR 0083 R-VERSION-8. It gives the version, the git revision and
the build time of a Rust app. The build script of the app calls `build::emit`, and the app
code calls the macro `build_info!`. `BuildInfo::version_line` gives the line for
`--version`, and the serde form of `BuildInfo` is the JSON object of the info route.
stophammer, Studio, HitIt, musicindex-live-relay and musicindex-live-publisher pin the crate.

`tags/` holds the crate `musicindex-tags` of musicindex ADR 0101 R-TAG-1. It writes and reads
the podcast frames of an audio file with the names of R-TAG-2. `write_song_tags` writes the
GUIDs of a song file (R-TAG-3). `write_episode_tags` writes the GUIDs, the value routes and
the chapters of an episode file (R-TAG-4). A remote chapter entry holds the routes of its
song when the app gives them (musicindex ADR 0101 R-TAG-6).

Each chapter entry has the field `image_url`: the image URL of the song of a remote split,
or null. A reader accepts an entry with no `image_url` or with a field that it does not know
(musicindex ADR 0099 R-IMAGE-4 and R-IMAGE-5). `write_song_tags` and `write_episode_tags`
also write `TXXX:Podcast Image` when the app gives an image URL (musicindex ADR 0096
R-IMAGE-2). They write `TXXX:Podcast Group` only for an item of the group podcast (musicindex ADR 0149
R-PODSEARCH-5 item 5). The `CHAP` frame of a remote split has a `WPAY` subframe with the funding link of its song
when the app gives it (musicindex ADR 0101 R-TAG-12 item 4, [tags task 002](docs/tasks/tags-task-002.md)). Each write
removes the frames with the "MusicIndex " names of R-TAG-2 item 5.

Each read of an ID3v2 tag uses the frame loop of `tags/src/id3v2.rs` (musicindex ADR 0101
R-TAG-7). The loop keeps each good frame and returns the bad frames in `TagProblems`. Each
MP3 write gives an ID3v2.4 tag with ID3v2.4 frames only, and removes the ID3v1 tag (R-TAG-8).
The table `OLD_FRAME_IDS` in `tags/src/audio.rs` converts or removes the frames of an older
version.

The frame loop reads a tag body of at most 64 MiB. A larger tag is a bad tag, so the read shows no ID3v2 frame and
a write refuses the file. The read and the write keep no copy of the audio body in memory (musicindex ADR 0136
R-SIZE-2, [tags task 001](docs/tasks/tags-task-001.md)).

A write removes a bad frame, and writes a bad frame of the suite again from the data of the
app (R-TAG-9). `KnownBadFrame` is the list of known bad frames. Each entry needs a test file in
`tags/tests/id3v2.rs`.

A write keeps the `TLEN` of the file and ignores a `TLEN` edit (musicindex ADR 0101
R-TAG-11). When the file has no good `TLEN`, the MP3 write gives the length that lofty
measures, and else no `TLEN`.

`involved_people_value` gives the edit value of a `TIPL` or `TMCL` frame from (role, name)
pairs. The crate owns the separators of that value (musicindex ADR 0101 R-TAG-1 item 4).

`read_podcast_tags` and `track::read_tags` read only the new names. `track::canonical_musicindex_key` gives the field
name of a tag key.
`write_id3v24_edits` writes the field edits of HitIt, and the trait `ReferenceSource` gives it
the pictures and the transcripts, because the app owns the network. `write_id3v24_changes` also removes the frames of a
label list in the same file write, and `TagWriteResult.removed_labels` names each label that the file had
([tags task 003](docs/tasks/tags-task-003.md)).

The test `tests/words.rs` is the check of musicindex ADR 0087 R-WORD-14. HitIt and
musicindex-live-publisher pin the crate.

`transcript/` holds the crate `musicindex-transcript` of musicindex ADR 0103 R-LYRIC-3. Its
function `parse` reads an SRT, VTT, LRC, SUB, namespace JSON or plain text file. It gives the
cues in sequence by start time. It removes a BOM, and the first of two cues that overlap stops
at the start of the second.

`Transcript::to_namespace` gives the namespace JSON of R-LYRIC-2
with the field `line` of musicindex ADR 0104 R-LYRIC-2 item 3. The tag crate uses `parse` for
its `SYLT` and `USLT` frames. The crate has no dependency on `id3` or `lofty` (musicindex
ADR 0104 R-LYRIC-9 item 1). No app pins the crate at this time.

`fetch-guard/` holds the crate `musicindex-fetch-guard` of musicindex ADR 0104 R-LYRIC-9 item 2.
`is_public_ip` is the address test of stophammer ADR 0054 §1. `check_url` refuses a URL if its
scheme is not `http` or `https`. It also refuses a URL with a user name, a password or an
address that is not public. With the feature `fetch` (on by default), `GuardedFetch::fetch` fetches a URL. It
examines each hop of a redirect and connects only to the addresses that it examined.
`GuardedFetch::hop` sends one request with the validators of `HopRequest` and does not follow a redirect. It gives
the status, the body, `ETag`, `Last-Modified`, `Retry-After` and the `Location` of the hop, and the cover runner
follows the chain (musicindex ADR 0161 R-COVER-5 item 1, [fetch-guard task 001](docs/tasks/fetch-guard-task-001.md)).
`fetch` uses the same hop code. An error status keeps its status and headers when its body is too large or incomplete.

`RetryAfter` is the one parser of the `Retry-After` header: seconds or an HTTP date. `musicindex-fetch` and
`musicindex-api` use it. The clock of `musicindex-api` is monotonic, so a date gives its default of 30 s there
([api task 084](docs/tasks/api-task-084.md)).

The feature `test-support` gives `GuardedFetch::accept_address_for_tests`. Only a
dev-dependency turns on that feature. The crate has no dependency on a different crate of this
repository. stophammer uses `check_url`, and musicindex-covers uses the fetch.

`fetch/` holds the crate `musicindex-fetch` of musicindex ADR 0092 R-STATION-1 and
R-STATION-2. HitIt and musicindex-live-publisher use it. `FeedReader` reads a feed with
`stophammer-parser` and keeps the host limits. The reader follows each redirect itself, so the limits also apply to
each hop host (musicindex ADR 0092 R-STATION-1 item 2). `FetchDocument::fetch_hop` sends the request of one hop
([api task 084](docs/tasks/api-task-084.md)). `FeedReader::resolve` gives the data of one
`podcast:remoteItem`, and gets a missing feed URL from MusicIndex by the feed GUID.
`track_candidates` and `ResolvedItem::candidates` give the media candidates of an item
(musicindex ADR 0150 R-SOURCEORDER-3).
`ResolvedItem.image_url` and `image_url` give the image URL of an item from five sources in
a fixed order, with only an `http` or `https` URL of a maximum of 2,048 characters
(musicindex ADR 0096 R-IMAGE-1). `image_url` and the parse call of `FeedDocument::parse`
come from `musicindex-feed`, and the crate exports `image_url` again.
`FeedDocument.values.raw_medium` gives the channel `podcast:medium` text for
`stophammer_parser::medium_group::classify` (musicindex ADR 0149 R-PODSEARCH-5 item 5).
`FeedReader::episode_splits` gives the `Split` values of an episode for `write_episode_tags`.
Each remote split gets the `ResolvedItem.image_url` of its song, or `None` when the reader
cannot read the song feed (musicindex ADR 0099 R-IMAGE-4). It also gets the `ResolvedItem.funding_url` of its song.
`download_enclosure` writes one enclosure through a temporary file and gives the SHA-256
hash.
The feed read and the download refuse each address that is not public, at each redirect hop
(musicindex ADR 0136 R-PUBLIC-1). The clients use `check_url_without_dns` of
`musicindex-fetch-guard` at each hop and a DNS resolver that refuses an answer with a
nonpublic address. They use no proxy. `ReaderConfig.internal_addresses` and
`EnclosureConfig.internal_addresses` permit internal addresses. Only tests and local tools
set them. A decoded feed body stops at `ReaderConfig.max_feed_bytes` (default 32 MiB), and
an enclosure stops at `EnclosureConfig.max_bytes` (default 1 GiB) (musicindex ADR 0136
R-SIZE-1). A refusal gives `Blocked`, and a body over the limit gives `TooLarge`.

`musicindex-tags` has no dependency on `stophammer-parser` (musicindex ADR 0092 R-STATION-2
item 2).

`feed/` holds the crate `musicindex-feed`. It is the feed parse with no network call
(musicindex ADR 0121 R-IO-1). `read_values` reads the text of a feed with
`stophammer-parser` and the profile `stophammer` (musicindex ADR 0101 R-FEED-1). `image_url`
gives the image URL of an item (musicindex ADR 0096 R-IMAGE-1). A feed with very deep elements does not overflow the
stack, because the crate needs `roxmltree` 0.21.2 or later ([feed task 006](docs/tasks/feed-task-006.md)).
`funding_url` gives the funding link of an item, else of its channel (musicindex ADR 0101 R-TAG-12).

`media_candidates` gives the media candidates of an item in order. `SourceTrial` gives the
next source after a failure (musicindex ADR 0150 R-SOURCEORDER-1 and R-SOURCEORDER-2,
[feed task 002](docs/tasks/feed-task-002.md)). It also gives the next source when the
recovery of the player ends with no playback after the first audio (R-SOURCEORDER-2 item 4).

Each record that gives an app a playable item carries `candidates`. Examples are the feed page item, the queue item, the Library track, the
download job and the station records. A stored
record keeps `audioURL` for older app versions. A stored record with no `candidates` reads as
one candidate from `audioURL`. A download tries the next source after a failure that is not
429 (R-SOURCEORDER-3, [feed task 003](docs/tasks/feed-task-003.md)).

`parse_private_feed` takes the text and the URL of a private feed that a client app adds
(musicindex ADR 0124 R-PRIVATE-1). It gives the medium, the channel values, the value blocks
and the items with an audio enclosure. It gives the error `NoMedium` for a feed with no
`podcast:medium` text, and `NoAudioEnclosure` for a feed with no audio enclosure
(R-PRIVATE-5). A text that the parser cannot read gives `Unreadable`.

The case file is `feed/cases/private-feed-cases.json`. The choices of the function are in
[feed task 001](docs/tasks/feed-task-001.md).

`cover_address` gives the address `BASE/v1/KEY/SIDE.webp` of a cover copy, and `cover_key` gives `KEY`: the first 32
hexadecimal digits of the SHA-256 of the exact cover URL text (musicindex ADR 0161 R-COVER-1 and R-COVER-12). The
function removes one slash at the end of `BASE`, and `BASE` is not an input of the hash. The JavaScript module
`feed/web/cover-address.mjs` is synchronous and has its own SHA-256 code. The case file
`feed/cases/cover-address-cases.json` runs in Rust, in the module test, and in the Swift and Kotlin runners. The
module test runs in Node.js 22 or with `deno test -A`. `musicindex-ffi` exports `cover_address`, `cover_key`,
`CoverSide` and `default_cover_base`, and `musicindex-wasm` does not export the function at this time
([feed task 004](docs/tasks/feed-task-004.md)). `BASE` has the address
form of musicindex ADR 0157, so the function uses `check_base` of `musicindex-node`. The module has a copy of the
check, `checkBase`, and its test also runs the address cases of `node/cases/node-cases.json`.

`node/` holds the crate `musicindex-node` of musicindex ADR 0157 R-NODE-5. `check_base` is the one check of a node
address and of a service base: `https`, or `http` with a private IP address, with no query and no fragment
(R-NODE-1 items 3 to 5). A host name is never private. `parse_service_list` reads the bytes of
`NODE/.well-known/musicindex.json` (R-NODE-2), and `service_list_url` gives that address. `node_services` gives the
bases of a client from the node address, the list response (a body, 404 or a failure) and the overrides (R-NODE-3
and R-NODE-4). `Services.relay` is the relay override, else the list field `relay`, else the index base of the result
(R-NODE-8 item 2, [node task 002](docs/tasks/node-task-002.md)). The app sends the request and keeps the last good bases
after a failure (R-NODE-6). The crate has no
network call. `musicindex-ffi` exports the subject in `ffi/src/node.rs`, with `check_base` as `check_node_address`
and the error as `NodeAddressError`. The case file is `node/cases/node-cases.json`
([node task 001](docs/tasks/node-task-001.md)).

`runner-common/` holds the crate `musicindex-runner-common` of musicindex ADR 0160 and ADR 0161 R-COVER-9. It is the
shared code of the server runners: the settings from environment variables, the file write through a temporary file,
the sequential JSON requests to the index and the blocking fetch through `musicindex-fetch-guard`. The feature `feed`
adds the feed read of `musicindex-fetch`. The cover runner in `InTheMorning/musicindex-covers` uses it. It is not a
client crate, so musicindex ADR 0121 R-IO-1 does not apply, and `musicindex-ffi` and `musicindex-wasm` do not export
it. The crate has the license `AGPL-3.0-only` with no app store permission.

`convert/` holds the crate `musicindex-convert` of musicindex ADR 0094. It is the one WAV to
FLAC converter for HitIt and musicindex-live-publisher (R-CONVERT-1). It starts `flac` first
and then `ffmpeg`, and it probes each program with a time limit and an output limit. When no
program passes its probe, it gives `ConvertError::NoConverter`, and the app decides. The
crate also converts audio to MP3 with `ffmpeg` only, at 256 kbps CBR when the app sets no
other bit rate (musicindex ADR 0095 R-MP3-3). With no `ffmpeg`, it gives
`ConvertError::NoMp3Encoder`. The crate compiles on Unix and on Windows, and its tests run only on Unix. The probe reads
the output of a program through a pipe and a reader thread, with the same time limit and output limit.

`ffi/` holds the crate `musicindex-ffi` of musicindex ADR 0117 R-CORE-3 item 1. UniFFI
makes Swift and Kotlin bindings from it for Rainbrook and the Android client app. `wasm/`
holds the crate `musicindex-wasm` of R-CORE-3 item 2. wasm-bindgen makes the JavaScript
binding for a web player from it.

Each crate exports `split_amount`, `percentages` and `amount::whole_sats` of
`musicindex-value`. The wasm names are `splitAmount`, `percentages` and `wholeSats`. Each share is the text of a `split` attribute, and the
binding reads it with `parse_share`. A binding module only changes the types, and it has no
rule of its own (R-CORE-1). `musicindex-ffi` also exports `short_address` of
`musicindex-value` (musicindex ADR 0076 R-ADDRESS-2) for Rainbrook.

`musicindex-ffi` also exports the search subject of `musicindex-search` in `ffi/src/search.rs`
for Rainbrook (Rainbrook ADR 0042 items 13 and 14). The functions are `search_plan`,
`search_note`, `scope_note`, `field_list_rows`, `example_queries`, `sort_key`, `order_key`,
`library_match`, `saved_filter_check` and `library_filter`. `ffi/src/api.rs` also exports
`list_filter_params` for the routes that the crate does not build.
`field_list_rows` takes the plan options.
Each function reads the query text again, so the binding keeps no state. Each text position
at the binding is in UTF-16 code units, and the module changes it to the byte offset of the
crate. `musicindex-wasm` exports only `exampleQueries` of the search subject. It takes an
object with the plan options, and a missing option is `false`.

Each binding runs the case files of each subject that it exposes (R-CORE-5 item 2):

- `ffi/tests/swift/run.sh` compiles the Swift binding with `swiftc` on Linux. It runs
  `ffi/tests/swift/value/main.swift` on `value/cases/amounts.json` and
  `value/tests/short_address.json`, and
  `ffi/tests/swift/search/main.swift` on `search/cases/query-text-cases.json`,
  `search/cases/order-key-vectors.json` and `search/cases/library-match-cases.json`. The search
  run covers the sections of the functions that the binding exports. `ffi/tests/swift/publisher/main.swift` runs
  `publisher/cases/publisher-cases.json`. `ffi/tests/swift/relay/main.swift` runs the ten
  relay case files that the binding exposes, and `ffi/tests/swift/stream/main.swift` runs the
  five case files of `stream/cases/`. `ffi/tests/swift/nwc/main.swift` runs
  `nwc/cases/nwc-cases.json`. `ffi/tests/swift/feed/main.swift` runs
  `feed/cases/private-feed-cases.json`. `ffi/tests/swift/api/main.swift` runs
  `api/cases/search-list-cases.json`. `ffi/tests/swift/boost/main.swift` runs the case files of
  `api/cases/boost/`, and `ffi/tests/swift/download/main.swift` runs the case files of `api/cases/download/`. The CI job `ffi-swift` runs the script.
- `wasm/tests/run.sh` builds the WebAssembly binding in `target/wasm-js`.
  `wasm/tests/value_cases.test.mjs` then runs `value/cases/amounts.json`, and
  `wasm/tests/search_cases.test.mjs` runs the `example_cases` of
  `search/cases/query-text-cases.json`, in Node.js 22. The CI job `wasm-js` runs the steps.
  This test needs the `wasm32-unknown-unknown` target and `wasm-bindgen-cli`.
- `ffi/tests/kotlin/run.sh` compiles the Kotlin binding with `kotlinc` and runs it on the JVM
  with JNA. `ffi/tests/kotlin/value/ValueCases.kt`, `ffi/tests/kotlin/search/SearchCases.kt`,
  `ffi/tests/kotlin/publisher/PublisherCases.kt`, `ffi/tests/kotlin/relay/RelayCases.kt` and
  `ffi/tests/kotlin/stream/StreamCases.kt`, `ffi/tests/kotlin/nwc/NwcCases.kt`,
  `ffi/tests/kotlin/feed/FeedCases.kt`, `ffi/tests/kotlin/api/ApiCases.kt` and
  `ffi/tests/kotlin/boost/BoostCases.kt` and
  `ffi/tests/kotlin/download/DownloadCases.kt` run the case files of the Swift test.
  The script pins the Kotlin compiler, JNA and org.json with their SHA-256 values. It
  downloads them one time into `target/ffi-kotlin-tools`. The CI job `ffi-kotlin` runs it on JDK 17
  ([ffi task 001](docs/tasks/ffi-task-001.md)).

`ffi/notices/THIRD-PARTY-NOTICES.txt` gives the license and the license text of each third-party crate in the
`musicindex-ffi` binary for the iOS and Android targets, and the notices of the Rust standard library (musicindex ADR 0145 R-ABOUT-4). Each app copies it at build
time from its pinned revision and shows it. The test
`ffi/tests/third_party_notices.rs` makes the file from `cargo tree` and fails when the file is old. Run
`UPDATE_NOTICES=1 cargo test -p musicindex-ffi --test third_party_notices` to write it again
([api task 043](docs/tasks/api-task-043.md)). `rust-toolchain.toml`, CI and the two app builds use the same Rust
version, and the version line of the file names it. Each app build compares its toolchain with that line. A new
version in `rust-toolchain.toml` needs a new file and the same version in the app builds.

`publisher/` holds the crate `musicindex-publisher` of musicindex ADR 0117 R-CORE-1. It gives
the kind of a publisher feed, its artist group (musicindex ADR 0057 R-SITE-15), the artist
row of a release (musicindex ADR 0057 R-ARTIST-2) and the curator rows of the Playlists
browse (musicindex ADR 0119 R-CURATOR-7 to R-CURATOR-9). The module `row_text` gives the
credit line and the type word of a row (musicindex ADR 0122 R-CLIENT-2 item 4, R-CLIENT-3
and R-CLIENT-4), and the type word of a release for a search row, a release page and a Library
release (R-CLIENT-2). The credit line and the type word of a Library row take the medium of the feed
(musicindex ADR 0124 R-PRIVATE-4 items 2 and 3). A feed that is not music gets "Show" and "Episode", and its
credit line is the `itunes:author` value or no line ([feed task 001](docs/tasks/feed-task-001.md)). The case file `publisher/cases/publisher-cases.json` names the record of each case.
Each client implementation of the role label runs that file (musicindex ADR 0158 R-AGREED-5 item 1). An `agreed_roles`
value of the node is one role. `normalized_role_values` divides a role value that the node normalized, only at commas.
`rel_roles` and `rel_set` divide a raw `rel`, and `rel_roles` keeps the letter case and the sequence of the feed. No
binding exports these three functions ([publisher task 010](docs/tasks/publisher-task-010.md)).
`musicindex-ffi` exports the subject in `ffi/src/publisher.rs` for Rainbrook. The functions are
`publisher_kind`, `artist_group`, `publisher_credit_match`, `publisher_role_label`,
`release_artist_row`, `curator_rows`, `track_credit_line`, `release_credit_line`,
`item_type_word`, `search_row_type_word` and `release_type_word`. The module `link_state` gives the four states
of a link, with their labels, help texts, marker and row text (musicindex ADR 0143). A name with no feed starts a
search, and an entity page lists only the works of the confirmed links and of the links with the role from the
release. The binding functions are `link_state`, `link_state_view`, `link_row_text`, `link_tap` and
`entity_page_works` ([publisher task 005](docs/tasks/publisher-task-005.md)). The website and HitIt keep their own copies until each one moves to the crate
(R-CORE-6). `musicindex-wasm` does not export the subject
([publisher task 001](docs/tasks/publisher-task-001.md),
[publisher task 002](docs/tasks/publisher-task-002.md),
[publisher task 003](docs/tasks/publisher-task-003.md),
[publisher task 004](docs/tasks/publisher-task-004.md)).

`relay-client/` holds the crate `musicindex-relay-client` of musicindex ADR 0117 R-CORE-1. It
is the client side of the live relay of Rainbrook. It parses the event address, the live value
payload, the display payload and the SSE and Engine.IO frames, and it has the two relay clients.
It also gives the display delay of a streamed display state. The rules are in
the Rainbrook ADRs that each module names. The module `live_item` selects the live value of a
live item and parses the `musicindex` discovery document (Studio ADR 0323 item 4, relay ADR
0015 R-MI-2 and R-MI-3). It also gives the relay event of a live item: the plan of the live values, the event of a
document response, the event of a document and the source of a display response (Rainbrook ADR 0032 items 13 to 15
and rule 3). The app fetches the document.

Each client is a state machine with a step function: the app gives one input, and the machine
gives a list of commands. The crate has no network call, no timer and no async runtime
(musicindex ADR 0121 R-IO-1). Eleven of the twelve case files in `relay-client/cases/` come from the Swift tests of Rainbrook.
`live-item-cases.json` comes from Studio ADR 0323 and relay ADR 0015. The SSE and Engine.IO
case files run only in the Rust test.

`musicindex-ffi` exports the subject in `ffi/src/relay.rs` for Rainbrook and the Android client
app. Each client is an object with the method `handle`, and `SocketIoSongKeys` is an object
with the methods of the crate type. The functions are `parse_relay_event`, `relay_artwork_url`,
`relay_event_change`, `decode_live_value`, `decode_metadata_snapshot`, `payable_destination`,
`on_demand_payload`, `decode_track_display`, `relay_support_link`, `relay_block_type`, `relay_song_key`, `remote_value_track`,
`relay_payload_kind`, `display_delay_milliseconds`, `select_live_value`, `parse_live_item_document`, `plan_live_item`,
`resolve_live_item_document`, `live_item_event`, `decide_live_source` and `plan_live_values`. The date text of a publication day stays in the app, because it
uses the locale. `musicindex-wasm` does not export the subject
([relay client plan](docs/plans/relay-client-plan.md),
[relay task 001](docs/tasks/relay-task-001.md),
[relay task 002](docs/tasks/relay-task-002.md),
[relay task 003](docs/tasks/relay-task-003.md),
[relay task 004](docs/tasks/relay-task-004.md),
[relay task 005](docs/tasks/relay-task-005.md)).

`plan_live_values` and the object `LiveValueRotation` give the order of the live values and the
change after three failed connections. `parse_relay_event` also reads a thesplitkit share link
and a Socket.IO server with no event, the form `Server` (musicindex ADR 0150 R-LIVEORDER-1 and
R-LIVEORDER-2, [relay task 006](docs/tasks/relay-task-006.md)).

`read_live_document` gives the result of a document read: an event, no event, or a failure.
`backoff_seconds` gives the wait from `BACKOFF_SECONDS`. The input `Ended` of
`LiveValueRotation` changes the value at once. From the end that completes the set of values,
the change gives a wait from `backoff_seconds`. A live connection sets the count to 0
(R-LIVEORDER-1 items 4 and 5, [relay task 007](docs/tasks/relay-task-007.md)).

`stream/` holds the crate `musicindex-stream` of musicindex ADR 0117 R-CORE-1. It takes the
player metadata of Rainbrook. It parses the ICY text and the segment frame, and it selects the
track lines. It gives the station identity of a dead block, and it has the ICY sync of the relay
states. It also parses the HLS master and media playlists and gives the HLS window.

The crate uses the display state and the live value payload of `musicindex-relay-client`. The
rules are in the Rainbrook ADRs that each module names. The crate has no network call, no thread,
no timer and no async runtime (musicindex ADR 0121 R-IO-1). The five case files in
`stream/cases/` come from the Swift tests of Rainbrook.

`musicindex-ffi` exports the subject in `ffi/src/stream.rs` for Rainbrook and the Android client
app. The binding types keep the names of the Rainbrook Core types. `IcySync` and `HlsWindow` are
objects with the methods of the crate types. The other functions are `icy_title_parse`,
`icy_title_text`, `icy_title_icy_text`, `segment_frame_parse`, `track_lines_select`,
`track_lines_now_playing_artist`, `track_lines_with_station`,
`track_lines_default_now_playing_artist`, `station_identity`, `station_identity_artwork`,
`icy_normalize`, `icy_state_key`, `icy_state_identity`, `icy_sync_capacity`,
`hls_master_variants`, `hls_select_variant`, `hls_target_duration` and
`hls_window_back_seconds`. The stream quality and its maximum bandwidth stay in the app.
`musicindex-wasm` does not export the subject
([stream task 001](docs/tasks/stream-task-001.md)).

The app gives the fallback title, which is the name of the station, to `track_lines_select`,
`track_lines_with_station`, `IcySync::lines` and `DisplaySession::view`. The title is the track title, else the title
of the station identity (Rainbrook ADR 0028), else the fallback title. With no track, the lines are `None`, and
`track_lines_with_station` gives the title. The app gives the lines of a live item
([stream task 002](docs/tasks/stream-task-002.md)).

`nwc/` holds the crate `musicindex-nwc` of musicindex ADR 0123 R-NWC-1. It holds the Nostr
Wallet Connect (NIP-47) messages of the client apps. It parses the NWC URI, reads the wallet
information event, makes the signed request event and reads the response event (R-NWC-2).

The keys, the ciphers, the event and the signature come from `nostr` 0.45 with the features `std`,
`os-rng` and `nip47`. Studio uses the same minor version of `nostr` (R-NWC-1 item 3). The crate
has no network call, no timer and no store (musicindex ADR 0121 R-IO-1). The app keeps the socket,
the wake timer, the URI store and the screen labels (R-NWC-3). The cases in
`nwc/cases/nwc-cases.json` cover the Swift tests and the session sequence of Rainbrook.

`musicindex-ffi` exports the subject in `ffi/src/nwc.rs` for Rainbrook and the Android client
app. The functions are `parse_nwc_uri`, `nwc_wallet_info`, `nwc_request_event` and
`nwc_response`. Each message function parses the URI again.
`musicindex-wasm` does not export the subject ([nwc task 001](docs/tasks/nwc-task-001.md)).

The module `relay` builds the NIP-01 client messages and reads the relay messages (musicindex ADR
0123 R-NWC-2 item 5). `Session::step` takes one input of the app and gives the effects: the relay
messages, the request to sign, the wake time and the result of a connection test or of payments in
sequence. The session owns the time limits (R-NWC-2 item 6). The app signs each request with
`nwc_request_event` and gives the result in the input `RequestMade`.

`NwcSession` in `ffi/src/nwc.rs` exports the constructors `test` and `pay` and the method `step`.
The Rust test reads the sections `relay_messages` and `sessions` of `nwc/cases/nwc-cases.json`. The
Swift and Kotlin runners also read `sessions` ([nwc task 003](docs/tasks/nwc-task-003.md)).

The module `nwc/src/text.rs` gives the wallet summary and the texts of the Wallet section of
Settings, with the words of the iPhone app. The binding functions are `nwc_wallet_summary`,
`nwc_error_text`, `nwc_test_failure_text`, `nwc_connected_text`, `nwc_keysend_warning`,
`nwc_not_a_wallet_connection_text` and `nwc_storage_failure_text`. The storage text has no
platform word ([nwc task 002](docs/tasks/nwc-task-002.md)).

`musicindex-ffi` exports `parse_private_feed` of `musicindex-feed` in `ffi/src/feed.rs` for
Rainbrook and the Android client app. The error `Unreadable` has the field `detail`, because
the Kotlin exception has a field `message`. It also exports `media_candidates`,
`filter_candidates`, `no_audio_seconds` and the object `SourceTrial`. An app applies its list of
playable types to the candidates of a record with `filter_candidates` (musicindex ADR 0150
R-SOURCEORDER-3 item 5). `musicindex-wasm` does not export the subject
([feed task 001](docs/tasks/feed-task-001.md), [feed task 002](docs/tasks/feed-task-002.md)).

`api/` holds the crate `musicindex-api` of musicindex ADR 0125 R-API-1. It is the client of
the musicindex API in the view model form (R-VIEW-1). `SearchList` holds one search screen. The
app gives an event to `SearchList::update` and does each effect that it gets: it sends a request
or it starts a timer. `SearchList::view` gives the scopes and their rows, the scope "All" and the sort. The event
`Sort` sets the sort of the rows.

The scopes are All, Releases, Tracks, Artists, Backstage and Podcasts, and `SearchScope::title` gives the title of
each scope. Backstage holds each publisher row with an agreed role that is not `artist`, and `is_backstage` of
`musicindex-publisher` gives this test (musicindex ADR 0158 R-AGREED-1 to R-AGREED-3). A publisher row with the roles
`artist` and `label` shows in Artists and in Backstage. `BrowseTab::ALL` gives the browse tabs Releases, Artists,
Tracks, Podcasts and Backstage, and the binding functions are `browse_tabs`, `browse_tab_title` and
`search_scope_title` ([api task 075](docs/tasks/api-task-075.md)).

When `SearchListOptions::search_agreed_role_other_than` is true, the scope Backstage has its own publisher request
with `agreed_role_other_than=artist` (Stophammer ADR 0133). `Open` sends it with the other requests. The scopes
Artists and All keep the shared publisher request. `node_options` sets the flag when the node lists the field in
`search_filters`. Without the flag, Backstage reads the shared request with `is_backstage`
([api task 078](docs/tasks/api-task-078.md)).

The sixth scope Podcasts sends one request `GET /podcast/v1/search` with no `type`. A show row and an episode row
open in the group podcast (musicindex ADR 0149 R-PODSEARCH-3). The scope shows from the first view. After a 404
answer, the scope gives the note `NO_PODCASTS_TEXT` and the section of "All" does not show for the life of the list
(R-PODSEARCH-2). The fields `kind:`, `duration:` and `role:` give the note of a scope with no request.
`SearchListOptions.podcasts` turns the scope on, and its default is `true` in the crate, the binding and the case
file ([api task 047](docs/tasks/api-task-047.md), [api task 049](docs/tasks/api-task-049.md)).

`RecentFeedsQuery.group` with the group podcast reads `/podcast/v1/feeds/recent` for the browse tab "Podcasts" of
Search. A 404 answer gives the note `NO_PODCASTS_TEXT` (R-PODSEARCH-4). `RecentFeedRow.type_word` gives the type
word of a release row from `release_type_word`. A release row of the group podcast gets "Show" (musicindex ADR 0122
R-CLIENT-2, [api task 064](docs/tasks/api-task-064.md)).

`entity_artwork` gives the artwork of an artist, a label or a playlist: its own image, a mosaic of four cells from up
to four different cover URLs, or the placeholder (musicindex ADR 0021 R-ART-3 item 2, ADR 0040 R-ART-7 item 2 and
ADR 0132 item 21). Two covers give A, B, B, A, and three covers give A, B, C, A. Each URL must pass
`good_image_url` of `musicindex-feed`. The app gives the cover URLs. A browse or search artist row has no cover URLs,
so a mosaic there needs one more request for each row. The case file is `api/cases/artwork-cases.json`
([api task 069](docs/tasks/api-task-069.md)).

The crate holds the route, the paging, the 429 pause, the join of equal requests and the list state. It has no
network call, no clock and no timer (musicindex ADR 0121 R-IO-1). The case file is
`api/cases/search-list-cases.json`. A request URL keeps the path of the base, with no query, no fragment and no
slash at the end, and then the route path (musicindex ADR 0157 R-NODE-1 item 3,
[api task 076](docs/tasks/api-task-076.md)). A read that the crate continues automatically stops after 10 pages.
`SearchList`, `RecentFeedsList`, `ArtistBrowseList` and `RecentTracksList` have no limit, because the person scrolls
them ([api task 019](docs/tasks/api-task-019.md), [api task 020](docs/tasks/api-task-020.md),
[api task 021](docs/tasks/api-task-021.md) and [api task 022](docs/tasks/api-task-022.md)). The choices of the crate
are in [api task 001](docs/tasks/api-task-001.md) and [api task 002](docs/tasks/api-task-002.md). Rainbrook and
Rainbrook for Android use the crate.

The module `page_header` holds the page header logic of the two phone apps (musicindex ADR 0142 R-PAGEHEADER-5).
`page_actions` gives the action row (Shuffle, Play and the right icon) and the items of the ⋯ menu. The module also
gives the metadata line, the text below the list, the plain description, a shuffle sequence from a seed that the app
gives, and the play list of an artist page with the newest release first. The crate gives no date text. A date is a
Unix time with the part to show, and the app formats it in the language and the time zone of the reader
(R-PAGEHEADER-5 item 4). `FeedPage` puts these values in its header and its view. The case files are `api/cases/page-actions-cases.json` and `api/cases/page-header-cases.json`
([api task 031](docs/tasks/api-task-031.md)).

`page_actions` takes the track count. A release and a public playlist with 8 or more tracks have Reverse, and a
personal playlist has none (Rainbrook ADR 0048 item 35, musicindex ADR 0054 R-LIST-14). `track_order` gives the
reversed sequence of all tracks, and `reverse_item` gives the accessible name of the toggle. The binding names are
`page_has_reverse`, `page_track_order` and `page_reverse_item` ([api task 048](docs/tasks/api-task-048.md)).

`page_actions` also takes `PageDownloads`: the download state of each track and a flag for the full track list. The menu
of a release, an artist or a playlist then hides Download when each track downloads or is downloaded, and hides
`RemoveDownloads` when no track downloads or is downloaded. `download_word` and `remove_downloads_word` give the
labels. With no full state list, the menu has the two entries (musicindex ADR 0153 R-GROUPDL-1 to R-GROUPDL-4,
[api task 068](docs/tasks/api-task-068.md)). `RemoveDownloads` also shows when
no track can play. On an artist page, the app gives the tracks of each listed release.
The `FeedPage` header of an artist gives the track count 0, and the count 0 gives the words for more than one track
([api task 071](docs/tasks/api-task-071.md)).

`PillModel` keeps one pending undo and gives the removal and Up Next pill texts (musicindex ADR 0139 R-NOTICE-2
and R-NOTICE-4). A short pill pauses the covered undo pill and then returns it with its remaining time.
The undo stays after its pill leaves. The app keeps the clock, the timer and the data that it puts back.
`ffi/src/api.rs` exports the model and its types for the two phone apps. The Rust, Swift and Kotlin tests read
`api/cases/pill-cases.json` ([api task 024](docs/tasks/api-task-024.md)). `Pill.undo_word` gives the text of the
undo button. The removal `AllDownloads` of **Remove All Downloads** gives no result text and the button "Undo remove
all" (musicindex ADR 0153 R-GROUPDL-3 item 3, [api task 071](docs/tasks/api-task-071.md)). The removal `Heard` of
**Mark as Heard** gives "Marked as heard" (musicindex ADR 0155 R-NEW-10).

The module `player` holds the queue logic of the two phone apps (Rainbrook ADR 0034, ADR 0035, ADR 0047 and ADR 0022).
`PlaybackQueue` holds the context, Up Next, the history of 50 items and the current item. `Previous` and `Next` give
the item to play, a restart, the station or the end of the queue. It reads and writes the iPhone file `queue.json`
with the Swift key names. At the end with Stop, or with PlayStation and no station, `Next` gives `Cue` with the first
item of the context, at 0:00 and paused. A read sets a resume position at or after the duration of the current item to
0 ([api task 066](docs/tasks/api-task-066.md)). `queue_end_action_setting` gives the end action and moves the earlier switch value.
`LastSource` reads and writes the file `last-source.json` next to `queue.json`. It reads the iPhone form and the
Android form, and a missing or bad file gives the queue. `launch_shown` gives the start state: the station, the live
item, the queue item, nothing, or a wait for the live rows (Rainbrook ADR 0034 §Persistence).
`OnDemandPlays` counts the audio that played, and `PlaybackLog` keeps the last 500 playback lines. The app makes each
identity, and it keeps the files, the settings store, the audio player and the clock. `ffi/src/player.rs` exports the
models. The case files are in `api/cases/player/`, and the iPhone fixtures are in `api/cases/player/queue/`
([api task 025](docs/tasks/api-task-025.md)).

`QueueItem`, `LibraryRelease` and `LibraryTrack` keep the medium group of their feed. The page gives it in
`FeedPageItem` and `FeedPageView`, and `queue_item` and the two `from_page` functions copy it. A stored record has the
key `"group"` only for the group podcast, and a record with no key reads as music. The binding field is not optional.
The decision is in [api task 050](docs/tasks/api-task-050.md) (musicindex ADR 0149 open point 4). The case file is
`api/cases/stored-group-cases.json`.

The module `player` also gives the text and the controls of the player screen (Rainbrook ADR 0014, ADR 0021, ADR 0035
and ADR 0048 item 40). `player_screen` gives the title lines, the seek row and the source name from the playback
state. The module `transport` gives the lock screen commands, Previous and Next, the seek range and the main control
of each source kind. The module `play_time` gives the time text, the time behind live and the spoken time (musicindex
ADR 0085 R-DATE-1). The app gives its name to `source_name`. The case files are `screen-cases.json`,
`transport-cases.json` and `play-time-cases.json` in `api/cases/player/` ([api task 026](docs/tasks/api-task-026.md)).

`TransportSource::on_demand` gives the source of an on-demand item. A track is `Track`. An episode is
`EpisodeWithSongs` or `Episode`. With songs, Previous and Next go to the songs of the episode. With no songs, they are
the skips of 15 s back and 30 s forward (Rainbrook ADR 0035, [api task 081](docs/tasks/api-task-081.md)). No code gives
the song list of an episode.

`PlaybackLimits` gives the pause limit, the chime limit and the total drop limit of Rainbrook ADR 0053, and the chime
delay and the stall budget of Rainbrook ADR 0021. The app gives each event with its time. The model gives the actions of each deadline
that the time reached, and the view gives the next deadline for the timer of the app. After the pause limit, the app
sets `PlaybackState::Released`. The case file is `api/cases/player/limits-cases.json`
([api task 041](docs/tasks/api-task-041.md)).

The module `boost` holds the boost rules of the two phone apps (Rainbrook ADR 0047, ADR 0038, ADR 0039 and ADR 0024).
The module gives the URL and the decode of an on-demand track value read
(Rainbrook ADR 0047 §The value of an on-demand item). The URL is in the medium group of the record
(musicindex ADR 0149 R-PODSEARCH-5 item 4, [api task 053](docs/tasks/api-task-053.md)).
`on_demand_permitted` tells whether an on-demand item can get an auto-boost (Rainbrook ADR 0047 §Where auto-boost
applies, [api task 080](docs/tasks/api-task-080.md)). No app uses it at this time.
`BoostRoutes` gives the routes model of the boost sheet (Rainbrook ADR 0048 and musicindex ADR 0082).
The module gives the routing fee estimate, the manual boost preview and the sheet texts (Rainbrook ADR 0047 and ADR 0048).
The number texts use the en_US form. `status_text::count_text` gives a count with its singular or plural word.
`sheet::sats_label` gives the sats of a millisat amount with its word.
`BoostResult::spent_sats` gives the sats that the daily limit records.
`history::retry_spent_sats` gives the sats that the daily limit records for a retry.
`BoostHistoryEntry` holds one boost, and `BoostHistory` keeps the last 200 boosts.
The module gives the history texts, joins the session entries with the file entries, and reads and writes the
history file in the iPhone JSON form
(Rainbrook ADR 0047 §The history and ADR 0048 items 57 and 58).
`read_overrides` and `write_overrides` read and write the stored override list in the iPhone JSON format
(Rainbrook ADR 0047 §Overrides and ADR 0048 item 29).
`BoostTrigger` takes the ICY texts or the Socket.IO song keys and the selected tracks, and gives the completed
candidate. It also gives the running candidate for the heart, with the identifier `candidate-N`. `BoostPairing` pairs
each value payload with its audio time. `decide`, `decide_on_demand` and `decide_manual` give the payment parts or
the skip reason, and the split uses `split_amount` of `musicindex-value`. The module also gives the heart, the
auto-boost line, the heart mark, the status texts, the override amount, the daily limit and the daily song record
with its JSON file. `boost_record_json` and `boost_tlv_records` give the keysend records of each part (Rainbrook
ADR 0023). The record of a song payload names the song feed in `podcast`, and the song and the show in `episode`
(musicindex ADR 0146 R-BOOSTSONG-3). `LiveValuePayload::kind` gives the payload kind, `boost_show` gives the show, and
`kept_show_title` gives the kept show payload title. `BoostContext` takes the show and the song feed title, and the
app keeps the kept title and the feed title ([api task 046](docs/tasks/api-task-046.md)). `lightning_address` gives the URLs of a lightning address, the read of each answer, the callback URL and
the comment, and `bolt11::amount_msat` gives the amount of an invoice (Rainbrook ADR 0023). The app makes each
request and gives each answer body. The app gives each time, each play identifier and each stored value, and it
keeps the stores, the wallet and the payment. `ffi/src/boost.rs` exports the module. The case files are in
`api/cases/boost/` ([api task 029](docs/tasks/api-task-029.md)).

The module `play_feed` gives the URL and the decode of the feed read of the play, in the medium group of the
record ([api task 054](docs/tasks/api-task-054.md), [api task 058](docs/tasks/api-task-058.md)). It is for the value
read of an on-demand play and the track information read. `read_play_feed` gives the gate of the value payload, the
title, the website URL, the npub and the RSS URL. The app gives the body to this decode instead of its own decode
(musicindex ADR 0117 R-CORE-1). Rainbrook and Rainbrook for Android use `read_play_feed`. The cases are in
`api/cases/play-feed-cases.json`.

The module `info_menu` gives the groups of the player info menu and the song that plays
(Rainbrook ADR 0048 items 49 to 51, [api task 059](docs/tasks/api-task-059.md)). `info_menu_state` gives the groups
and the action of each entry, `track_song_select` gives the song, and `info_menu_support_links` gives the support
links (Rainbrook ADR 0031 items 17 and 18, [api task 060](docs/tasks/api-task-060.md)). The app draws the menu and does the action
(musicindex ADR 0117 R-CORE-1). `track_song_select` takes the group
of a relay song from the payload key `group` (musicindex ADR 0149 R-PODSEARCH-5 item 5,
[api task 062](docs/tasks/api-task-062.md)). The binding function `relay_payload_group` gives the group
of a payload by the same rule. The rule applies also to a dead block and to a payload with no item GUID (musicindex
ADR 0146 R-BOOSTSONG-3 item 2, [api task 063](docs/tasks/api-task-063.md)). The cases are in
`api/cases/info-menu-cases.json`.

The module `boost::play_values` keeps the value of each on-demand play from its start to its end. The owner is
Rainbrook ADR 0047 §Auto-boost of an on-demand item and §Manual boost ([api task 061](docs/tasks/api-task-061.md)). It gives the
gate of the payload, the release target and name, `has_value` for the heart, the manual target and one boost moment
for each play. The binding object is `BoostPlayValues`. The app reads the value, waits for the read and pays. The cases
are in `api/cases/boost/play-values-cases.json`.

The module `boost::payer` gives the payment and retry steps of a boost as a step function (Rainbrook ADR 0047 and
ADR 0023). It gives the part results and the result counts. The app does each request and each wallet call, and it
records the spending ([api task 036](docs/tasks/api-task-036.md)).

The module `boost::settings` gives the defaults, the number reads, the stored values and the text cuts of the boost
settings (Rainbrook ADR 0047). It gives the edit result of each settings field (Rainbrook ADR 0048 item 18). The app
keeps the store and the store keys. The boost settings have no app name, and a boost uses `DEFAULT_APP_NAME`
(musicindex ADR 0145 R-ABOUT-6, [api task 045](docs/tasks/api-task-045.md)).

The module `download` holds the download rules of the two phone apps (Rainbrook ADR 0044 items 25 to 33, musicindex
ADR 0126 R-LIBRARY-2 and R-LIBRARY-3). `DownloadQueue` gives the sequence of the jobs and the limit of running jobs.
It also gives the three tries and the stop of a host after status 429. It reads and writes the iPhone queue file with
the Swift keys. The module also gives the file name of a download and the GUID of a file name. It gives the state
and the words of a Library item, and the playback source.

`DownloadModel` holds the rules of the Swift `DownloadModel`. These are the pending deletions, the recovery after a
restart, the task match, the progress step and the file store decision `may_store`. The app sends `TaskStarted` for
each `StartDownload` before the next event. The app keeps the HTTP download, the files, the setting store and the
screens. `ffi/src/download.rs` exports the module, and the case files are in `api/cases/download/`
([api task 030](docs/tasks/api-task-030.md)).

`track_row_actions` gives the ⋯ menu and the two slides of a track row from one list, so each slide action is also
a menu item with the same label (musicindex ADR 0152 R-SLIDE-5). The input is the place (a list, Up Next, a
playlist or the segment New), the `LibraryItemState`, **Select**, a playable item and a private feed. The result gives the labels of
the Library toggle and the Download toggle, the sequence of each slide and the action of a full slide. The app shows
the result and does each action. The case file is `api/cases/download/track-actions-cases.json`
([api task 067](docs/tasks/api-task-067.md)). The place `New` has only **Mark as Heard** in its trailing slide
(musicindex ADR 0155 R-NEW-10, [api task 073](docs/tasks/api-task-073.md)).

The module `display_session` of `stream/` holds the relay display session (Rainbrook ADR 0008, ADR 0011, ADR 0018 and
ADR 0028 rule 13). `DisplaySession` takes the relay events and gives the waits and the shown track. The app runs each
wait on its audio clock and sends `Fire`. A fire of a timed track removes the older timed waits, as the Swift app
does. `AlternateStream` removes the ICY state and the timed track, and the relay states and the waits stay (Rainbrook
ADR 0017 §The fallback). The app makes one session for each playback, also with no relay event (Rainbrook ADR 0011
§The session). `EventChanged` sets a new relay event or no event. It removes the relay states, the timed track and the
waits, and the ICY state stays (Rainbrook ADR 0036). The case file is `stream/cases/display-session-cases.json`
([api task 026](docs/tasks/api-task-026.md)).

`ArtistBrowseList` holds the list of the Artists browse tab (musicindex ADR 0138 R-ARTIST-3). It gives the
three artist kinds in one sequence, from A to Z or with the newest release first. `Jump` goes to a letter, and
`LoadEarlier` reads the rows before it. After a page with no visible row, it reads the next page automatically, with
no limit (Rainbrook ADR 0050 item 18). `ArtistNamesList` stays the list of the search field panel
([api task 021](docs/tasks/api-task-021.md)). `ArtistNamesList::releases` gives the names for `release:`, and
`ArtistNamesList::hosts` gives the hosts for `host:` when `NodeOptions.host_list` is `true` (musicindex ADR 0112
R-QUERY-19 and R-QUERY-20, [api task 082](docs/tasks/api-task-082.md)). `ArtistBrowseList::backstage` holds the
Backstage browse tab: the publisher rows of the same list that `is_backstage` accepts (musicindex ADR 0158 R-AGREED-3
item 4).
`ArtistBrowseRow.link_state` is optional, because a Backstage row with no link has no state
([api task 075](docs/tasks/api-task-075.md)). With the sort A to Z, the Backstage list reads
`GET /v1/feeds/by-name?medium=publisher`. It sends `agreed_role_other_than=artist` when its constructor gets
`NodeOptions::browse_agreed_role_other_than`, and each row also goes through `is_backstage`. With the sort Newest, it
reads `GET /v1/artist-names`, because only that route gives the date of the newest release. `SearchListRow`,
`ArtistBrowseRow` and `LibraryArtistRow` have `cover_image_urls`, the covers of the releases of a publisher row or a
name row (Stophammer ADR 0126 item 14). The app gives them to `entity_artwork`
([api task 078](docs/tasks/api-task-078.md)).

`RecentTracksList` holds the list of the Tracks browse tab (Rainbrook ADR 0050 items 16 to 20). It reads
`GET /v1/recent-tracks`, and the node limits the tracks of each release (stophammer ADR 0128). The app opens it only
when `NodeOptions.recent_tracks` is `true`.
([api task 022](docs/tasks/api-task-022.md)).

`LiveTabList` holds the Live tab with the segments My Stations, Music and Podcasts (musicindex ADR 0140 R-LIVETAB-1 to
R-LIVETAB-3). Music shows first. The tab reads `/v1/live-items` for Music and `/podcast/v1/live-items` for Podcasts
when the segment opens, and each 60 s while it shows. The view gives the three segments from the first view. After a
404 answer from the podcast route, Podcasts stays, sends no read and gives the note `NO_PODCASTS_TEXT`
(R-LIVETAB-1 items 3 and 4). My Stations shows the station list and the followed sections. The module `station` holds `StationList`, with
the stations from a feed and the typed stations, and a maximum of 20 stations (R-STATION-1 to R-STATION-4). A station
from a feed stores no stream. The refresh takes the feed answer and selects the live item. The app keeps the store of
the JSON array, the network and the player. The app sends `Close` when it leaves the list or ends the wait for a play.
`Close` ends each pending read and each retry wait (Rainbrook ADR 0053, [api task 042](docs/tasks/api-task-042.md)).
The case files are `api/cases/live-tab-cases.json` and
`api/cases/station-cases.json`, and `ffi/src/station.rs` exports the model
([api task 027](docs/tasks/api-task-027.md)).

The crate holds the shared logic of the browse tabs (Rainbrook ADR 0050 items 18 to 29). `needs_more` tells the app
to send `LoadMore` at the visible end of one of the four lists. `needs_earlier` does the same for `LoadEarlier` at the
start of `ArtistBrowseList`. `ArtistBrowseView` gives the letter groups and `shows_letter_rail`. `rail_letters`,
`rail_letter_at`, `rail_marked_letter` and `rail_letter_step` give the letters of the rail. Each app keeps the scroll
position, the selected letter, the dimensions and the words for the screen reader. The case file of the rail is
`api/cases/letter-rail-cases.json` ([api task 023](docs/tasks/api-task-023.md)).

`FeedPage` holds one release page or one public playlist page (musicindex ADR 0125 R-VIEW-4). It reads
the feed and all its pages, then each track that the feed names. `FeedPageEvent::NodeOptions` gives the node
options. With `track_batch`, one POST request reads a maximum of 100 tracks (stophammer ADR 0127). Without it,
one request reads one track. Status 404 gives a row without a track, and status 429 gives a pause. Each other failure
gives the state `Failed`, and the rows with no answer stay pending. An `Open` for the same page sends the failed
request again ([api task 016](docs/tasks/api-task-016.md) and [api task 018](docs/tasks/api-task-018.md)).
`ListEffect::Send` has a `body` only for a POST request. Its view gives
the rows with their playable items, the header, `can_play` and, for a release, the release record that
the Library saves. `library_track` gives a Library track from a playable item and the release record
(Rainbrook ADR 0044 item 45). An `Open` with a track GUID reads the feed pages and then only that
track, and the view gives only its row ([api task 009](docs/tasks/api-task-009.md)). `page_actions` gives the header actions of each page kind (Rainbrook
ADR 0040 item 32). The case files are `api/cases/feed-page-cases.json`,
`api/cases/library-track-cases.json` and `api/cases/page-actions-cases.json`
([api task 006](docs/tasks/api-task-006.md) and [api task 007](docs/tasks/api-task-007.md)). The
binding exports them as `FeedPage`, `feed_page_library_track` and `page_actions`.

`FeedPage` also opens the publisher feed of an artist (`FeedPageKind::ArtistPublisher`) or of a curator
(`FeedPageKind::Curator`). `FeedPageView.works` gives the unique releases or playlists of the feed in feed sequence,
with the link state of each work. `entity_page_works` divides them into the listed works and the claims, and a
conflict is in no list (musicindex ADR 0143 R-LINKSTATE-1 item 2). The header has the ADR 0142 values of the artist
page and of the curator page. The cases are in `api/cases/feed-page-cases.json`
([api task 032](docs/tasks/api-task-032.md)).

`FeedPageEvent::Open` has the field `group`. With `MediumGroup::Podcast`, the page reads the feed, the tracks and the
track batch on `/podcast/v1`, and a show page has the type word "Show" (musicindex ADR 0149 R-PODSEARCH-1 item 5).
`page_total_text` takes the group, and a page of the group podcast counts episodes (R-PODSEARCH-1 item 6).
`RowTarget::page_open` gives the open event of a row target: a show opens a release page in the group podcast, and an
episode opens the same page with its track GUID. In the binding, `group` is not optional, and the app gives the group of
the record (musicindex ADR 0149 R-PODSEARCH-5 item 2, [api task 053](docs/tasks/api-task-053.md)).
The binding function is `row_target_page_open` ([api task 049](docs/tasks/api-task-049.md)).

`page_queue` gives the queue of a feed page from its rows: the playable items and the start position. With a row ID, the
queue starts at that row. The function reads the rows and not `queue_index`, so an app can first remove the item of a
row that its player refuses ([api task 085](docs/tasks/api-task-085.md)).

A row that names a person or a page has its link state (musicindex ADR 0143 R-LINKSTATE-2 item 2).
`SearchListRow.link_state` and `LibraryArtistRow.link_state` give the state of a publisher row or an artist row,
and `type_word` is then the row text, for example "Artist · role from the release". A publisher row with no
confirmed link is a claim when its `one_way_link_count` is above 0, and its word is "Claim". With a count of 0 or
no field, it has no state. A row with the state `Name` has
no dot and no ring. `ArtistBrowseRow.link_state` gives the state, and the subtitle starts with the row text.
Each `PageWork` of an artist page or a curator page has `row_text`, `dot` and `hollow` from `work_type_word`, for
example "Artist", "Label · role from the release" or "Claim". The dot has the color of the first role, and a claim
has the feed ring. The role word of a page work, a publisher search row, a Backstage row and a curator row is the
label of the agreed roles: the known roles first, then the other roles in alphabetical sequence with a capital first
letter, for example "Label · Host · Studio" (musicindex ADR 0158 R-AGREED-2). `hosting` stays "Publisher". The dot has
the color of the first known role. A label with only other roles has the filled dot `RowDot::Neutral`, the muted text
color. `PublisherKind.other_roles` holds the other roles. The binding function `publisher_role_label` gives the label
and its dot ([publisher task 007](docs/tasks/publisher-task-007.md)). A row with no link count stays "Feed" with a
ring.
`PageSubtitle.state` gives the state of the release credit. The crate selects the publisher row of the credit by
its feed GUID. A credit with no feed has the target `RowTarget::Search`. `TypeWord.state` in `publisher/src/row_text.rs` gives the
state from the same facts that set `hollow`. A conflict has no state. The open choices are in
[api task 032](docs/tasks/api-task-032.md).

`LibraryModel` in `api/src/library/` holds the Library contents and the follow list of the client
apps (musicindex ADR 0125, Rainbrook ADR 0044). It reads and writes the iPhone files `library.json`
and `follows.json` as bytes, also a file from before 2026-12-07. The app reads and writes the files.
A stored date stays the same JSON number. Thus `serde_json` has the feature `float_roundtrip`. The
load computes the type words again with `release_type_word` and the group of each record, so a podcast
record keeps "Show" ([api task 052](docs/tasks/api-task-052.md)). The case file is
`api/cases/library-cases.json`, and the iPhone fixtures are in `api/cases/library/`
([api task 010](docs/tasks/api-task-010.md)). The binding in `ffi/src/library.rs` exports
`LibraryModel` with `update`, `view`, `contains_feed`, `contains_track` and `is_followed`.
`LibraryView.lists` gives the sorted Artists, Releases and Tracks lists, their letter sections, the
saved filter result and the Library search rows. The A to Z sorts use `order_key`, and this choice
is open for the operator ([api task 011](docs/tasks/api-task-011.md)). The case file is
`api/cases/library-list-cases.json`, and `library_list_sorts` gives the sort menu sequence. The
model also reads the followed feeds with `Send` and `WakeAt` effects, with the saved catalog filter
on the artist reads and no request for a `private:` key. `followed_feeds_by_follow` gives the GUIDs of each
follow with a cached read ([api task 014](docs/tasks/api-task-014.md)). `library_add_items` and
`library_add_tracks` make the Library add items from a `FeedPageView`. A release add needs a complete
page, and `FeedPageView.can_add_release` tells when the page is complete
([api task 017](docs/tasks/api-task-017.md)). A target that names a feed has its medium group.
`LibraryAddTarget::page_open` and `library_add_track_page_opens` give the page opens in that group, and a
page in a different group resolves no item ([api task 051](docs/tasks/api-task-051.md)).
`library_add_tracks` uses the page row of each track, and uses the given item only when the page has no
row ([api task 055](docs/tasks/api-task-055.md)). The case file is
`api/cases/library-read-add-cases.json` ([api task 012](docs/tasks/api-task-012.md)). The model
also reads the publisher facts and the public curators and playlists. `LibraryListsView.public_rows`
gives the public follow rows, and the Playlists list has a fourth sort. The followed, facts and
public reads have one 429 pause, as the one Swift client has. The followed read has an interval of 15 minutes
(`FOLLOWED_READ_INTERVAL_SECS`, musicindex ADR 0155 R-NEW-8), and the facts and public reads have an interval of one
hour. The intervals use `now_ms`.
The case file is `api/cases/library-public-cases.json` ([api task 013](docs/tasks/api-task-013.md)).
Rainbrook and Rainbrook for Android use the model.

`LibraryModel::field_names` gives the Library names after `artist:` and `release:` for the search field panel
(musicindex ADR 0118 R-QUERY-7 item 2 and ADR 0112 R-QUERY-19 item 3). It reads the rows of the Library search with
the saved filter, and it gives a maximum of 8 different names that start with the prefix. A Library name and an equal
node name stay two rows, because each row states its source. The case file is `api/cases/library-name-cases.json`
([api task 085](docs/tasks/api-task-085.md)).

`LibraryListsView.segments` gives the six Library segments, and the Artists, Releases and Tracks lists read only the
records of the group music (musicindex ADR 0151 R-LIBPOD-1 and R-LIBPOD-2). `LibraryListsView.podcasts` gives the views
Shows and Episodes, the open view, the Shows rows from A to Z, the Episodes with the newest first and the empty states.
The event `PodcastView` selects a view, and `show_episodes` gives the episodes of a show page. A stored track keeps the
publish date of its item in the optional key `pubDate`. The saved filter also applies to the shows and the
episodes (musicindex ADR 0128 R-QUERY-27). The case file is `api/cases/library-podcast-cases.json`
([api task 065](docs/tasks/api-task-065.md)).

The first segment New gives the new items from the follows (musicindex ADR 0155). The follow kind `Release` follows
one release. The followed read keeps the known GUIDs of each follow in the key `knownGuids` of `follows.json`, and
the new items in the top-level key `newItems`. The first read of a follow marks nothing, and a GUID that comes back
is not new. An artist follow reads the tracks of a release only when its `updated_at` changes, and all releases one
time in 24 h ([api task 072](docs/tasks/api-task-072.md)). The model adds a new release or a new track to the Library
with an internal `FeedPage`. `LibraryListsView.new` gives the release, track, playlist and curator rows under the
headings Today, This Week and Earlier, the count, the badge label and the new track GUIDs. The app gives the start of
the local day in `Clock.day_start_secs`. The events `Played`, `MarkHeard` and `UndoMarkHeard` end the new state of a
track, and the undo data stays in memory. `AppPaused` gives `SaveFollows` when the follows changed after the last
save. The menu of a release page has the item `Follow` after Add to Playlist, and `page_follow_word` gives "Follow" or
"Following" ([api task 074](docs/tasks/api-task-074.md)). The case file is `api/cases/new-items-cases.json`
([api task 073](docs/tasks/api-task-073.md)).

`PlaylistsModel` in `api/src/library/playlists.rs` holds the personal playlists (Rainbrook ADR 0044 items 38 to 43).
It reads and writes the iPhone file `playlists.json` as bytes, with the Swift keys. The app gives each identifier and
the time, and it keeps the state before a removal for **Undo**. `playlists_sections` gives the sections of the
Playlists list (Rainbrook ADR 0046 items 17 to 19). The module `private_feed` holds the private feed rules of Rainbrook
ADR 0045. `PrivateFeedFetch` is the fetch decision as a step function with no state: it gives a request with the
validator headers, or an outcome with no request. The app does the HTTP call and gives the response. The Library events
`AddPrivateFeed` and `ApplyPrivateFeed` add and refresh a private release. The module also gives the private row text,
the error text and the value play of a private track. `is_private_key` tells if a feed or track key has the prefix
`private:` of a private feed, and the binding exports it. The case files are `api/cases/playlists-cases.json` and
`api/cases/private-feed-cases.json`, and `ffi/src/playlists.rs` and `ffi/src/library.rs` export the subject
([api task 028](docs/tasks/api-task-028.md)).

The response types in `api/src/generated.rs` come from the stophammer OpenAPI document. The copy
of the document is `api/openapi/openapi.json`, and the first line of `generated.rs` names its
revision. `api-codegen/` holds the tool crate `musicindex-api-codegen`, which writes the file with
`typify` (R-API-3). After a change of the document, run `cargo run -p musicindex-api-codegen`. The
test `api-codegen/tests/generated_is_current.rs` fails when the file is not current. No app build
runs the tool.

`musicindex-ffi` exports the search list in `ffi/src/api.rs` for Rainbrook and the Android client
app. `SearchList` and `FeedPage` are objects with the methods `update` and `view`. `musicindex-wasm` does not
export the subject.

The iOS and Android targets build `musicindex-ffi` as a static library with `cargo rustc
--crate-type staticlib`. The Android shared library needs the Android NDK.

No ADR accepts `moodbar/`, and it has no folder.

| Subject | Content | Research |
| --- | --- | --- |
| `search/` | The query crate for HitIt and Studio, the JavaScript module for the website, and the case file that both must pass | `research_notes/search/shared-query-text.md` in `../musicindex-research` |
| `value/` | The split crate for Studio, HitIt and musicindex-live-publisher | `research_notes/podcast-apps/value-split-fee-2026-11-15.md` in `../musicindex-research` |
| `build-info/` | The build values crate of musicindex ADR 0083 R-VERSION-8 for stophammer, Studio, HitIt, the relay and the publisher | `docs/plans/research-app-version-request.md` in `../musicindex` |
| `tags/` | The tag crate of musicindex ADR 0101 for HitIt and musicindex-live-publisher | No research document |
| `transcript/` | The transcript parser of musicindex ADR 0103 for the tag crate and the lyrics index of musicindex ADR 0104 | `research_notes/music-feeds/timed-lyrics.md` in `../musicindex-research` |
| `fetch-guard/` | The address test and the guarded fetch of musicindex ADR 0104 for stophammer and the lyrics index | `research_notes/music-feeds/timed-lyrics.md` in `../musicindex-research` |
| `fetch/` | The remote item read and the enclosure download of musicindex ADR 0092 for HitIt and musicindex-live-publisher | `research_notes/music-feeds/station-import-request.md` in `../musicindex-research` |
| `feed/` | The feed parse with no network call: the parser call, the image URL of an item and the private feed of musicindex ADR 0124 for the client apps and `fetch/` | `research_notes/client-apps/private-feed-parse-brief.md` in `../musicindex-research` |
| `node/` | The node address check, the service list parse and the service bases of musicindex ADR 0157 for HitIt, Rainbrook and Rainbrook for Android | `research_notes/client-apps/configurable-endpoints.md` in `../musicindex-research` |
| `runner-common/` | The shared code of the server runners of musicindex ADR 0160 for the cover runner | No research document |
| `convert/` | The WAV to FLAC converter of musicindex ADR 0094 and the MP3 converter of musicindex ADR 0095 for HitIt and musicindex-live-publisher | No research document |
| `publisher/` | The publisher kind, artist group, curator row and row text crate of musicindex ADR 0117 R-CORE-1 for the website, HitIt and Rainbrook | `research_notes/client-apps/row-rules-scope-brief.md` in `../musicindex-research` (row text) |
| `relay-client/` | The live relay client crate of musicindex ADR 0117 R-CORE-1 for Rainbrook and the Android client app | `research_notes/client-apps/relay-events-move-brief.md` in `../musicindex-research` |
| `stream/` | The ICY text, ICY sync and HLS playlist crate of musicindex ADR 0117 R-CORE-1 for Rainbrook and the Android client app | `research_notes/client-apps/icy-hls-text-move-brief.md` in `../musicindex-research` |
| `nwc/` | The NWC (NIP-47) message crate of musicindex ADR 0123 for Rainbrook and the Android client app | `research_notes/client-apps/nwc-shared-crate-comparison.md` in `../musicindex-research` |
| `api/` and `api-codegen/` | The search list of the musicindex API client of musicindex ADR 0125 for Rainbrook and the Android client app, and the tool that writes its types | `research_notes/client-apps/api-search-list-brief.md` in `../musicindex-research` |
| `ffi/` | The UniFFI binding crate of musicindex ADR 0117 for Rainbrook and the Android client app | `research_notes/client-apps/shared-client-core.md` in `../musicindex-research` |
| `wasm/` | The WebAssembly binding crate of musicindex ADR 0117 for a web player | `research_notes/client-apps/shared-client-core.md` in `../musicindex-research` |
| `fit/` | The browser fit check and the UI checks for the website and Studio, the vendored axe-core file, and the test in headless Chromium | `research_notes/agent-ui-checks/README.md` in `../musicindex-research` (UI checks) |
| `moodbar/` | The analysis crate for Studio and HitIt, the browser drawing code, and the test data | No research document |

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
- Write prose in ASD-STE100 Simplified Technical English.

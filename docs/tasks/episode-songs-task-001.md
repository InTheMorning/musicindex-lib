# Episode Songs Task 001: The Songs Of An Episode That Plays On Demand

Owners:

- Rainbrook ADR 0035 §The songs of an episode
- Rainbrook ADR 0047 §Auto-boost of an on-demand item and §The value of an on-demand item
- musicindex ADR 0114 R-AMOUNT-4
- musicindex ADR 0146 R-BOOSTSONG-2 to R-BOOSTSONG-4

The rules of this
packet come from `/home/citizen/build/xcode/rainbrook/docs/plans/2026-12-25-episode-songs.md`, §Rules That The Records Get.
Rainbrook moves them into its records with the code. Read the plan and the named sections first. The Rainbrook records
are in `/home/citizen/build/xcode/rainbrook/docs/adr/`, and the musicindex records are in
`/home/citizen/build/musicindex/docs/adr/`. When this packet and an ADR disagree, stop and report the difference.

Rules 1, 2 and 7 of the plan are accepted, and they replace these texts of the Rainbrook records:

- ADR 0035 item 1 and ADR 0047 item 2 name `start_time_secs` and `duration_secs`. The new rule uses the times with fractions.
- ADR 0047 item 2 ends the payable range at the next song. The new rule also ends it at a local split.

Rainbrook changes the two records when it uses this code. These two differences are not a cause to stop.

Request: operator, 2026-12-25, through the orchestrator session: "i expect VTS to work for podcast episodes in rainbrook".

## Goal

The two phone apps get one result for the songs of a podcast episode. It gives the payment of each song, the shown song and
the targets of **Previous** and **Next**. The app makes the requests and the payments.

## Terms

- **Split**: one `podcast:valueTimeSplit`. A **remote** split names a song. A **local** split has its own recipients.
- **Payable range**: the time in which a split pays. The start is in the range, and the end is not.
- **Navigation range**: from the start of a song to the start of the next song, or to the end of the episode.
- **Known song**: the index holds the song, and it has a minimum of one recipient that `payable_destination` accepts.
- **Unknown song**: a complete read that gives no known song. A split with an empty item GUID is also an unknown song.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Amounts | reuse | value/src/amount.rs | `split_amount` has the song block. |
| Batch and single read of tracks | reuse | api/src/feed_page.rs | `send_track_batch`, `read_track_batch` and `track_batch_refused` are internal to the crate. |
| Request, retry and 429 pause | reuse | api/src/request.rs | Each step model uses it. |
| Value read of a track | extend | api/src/boost/track_value.rs | It reads the splits only for `has_songs`. |
| Payload | extend | relay-client/src/live_value.rs | It holds no episode part. |
| Shares and parts of a boost | extend | api/src/boost/plan.rs | `boost_shares` gives each recipient to the episode block. |
| Preview of a boost | extend | api/src/boost/sheet.rs | It uses `boost_shares`. |
| Boost record | extend | api/src/boost/record.rs | It has no show source for an episode. |
| Play counter | extend | api/src/player/on_demand.rs | It counts one item, not each song. |
| Permission of an auto-boost | extend | api/src/boost/overrides.rs | Its text says that the song payment has no code. |
| Reads and state of the songs of an episode | new | api/src/boost/episode_songs.rs | Searched `api/src/information.rs`, `api/src/feed_page.rs` and `api/src/boost`. `SplitReads` holds shown rows of a sheet, reads releases and has no routes or retry. |

## Part 1: Reads, Ranges, Amounts And Record

1. **Value read.** In the podcast group, `track_value_url` also asks for `local_value_time_splits`. `TrackValue` gets
   `splits: Vec<EpisodeSplit>`: `start`, `duration: Option<f64>`, `percentage` and the target, which is remote (feed GUID and
   item GUID) or local (destinations).
   - `start` is `start_time`, or else `start_time_secs`. `duration` is `duration`, or else `duration_secs`.
   - `percentage` is `remote_percentage`, or else 100. Below 0 it is 0, and above 100 it is 100.
   - Ignore a split with a `value_type` that is not null and not `lightning`, and a split with no usable start. When the rest
     has more than one `block_index`, keep only the splits of the lowest one. Null is one value and the lowest.
   - The sequence is by `start`, then by `position` of the feed. An invalid split never removes the `TrackValue`.
   - Local recipients and song recipients pass `payable_destination`. Share one route function, and make no second copy.
   - `has_songs` keeps its meaning and its result.
2. **Ranges.** The payable range of a split ends at the earlier of `start` plus `duration` and the start of the next split,
   remote or local. With no duration and no next split, it has no end. With two equal starts, the range of the first one is
   empty. A duration of 0 or less gives an empty range. An earlier split does not start again after a subsequent one.

   The navigation range uses only the remote splits. With two equal starts, the navigation range of the first one
   is empty, so **Previous**, **Next** and `ranges()` use only the last one. Each remote split stays a song in `songs()`.
3. **`EpisodeSongs`** is a step model of one play. It has no network call, as the other models. `EpisodeSongs::new(base_url,
   value: TrackValue)` gives `None` for a private key of the feed or the item.
   - Events: `NodeOptions`, `Open`, `Position { position }`, `SheetOpened { position }`, `Response`, `NetworkFailed`, `Clock`,
     `AppResumed` and `AppPaused`. `Open` starts the reads. The effects are `ListEffect`.
   - The reads use `/v1` and `include=payment_routes`. With `NodeOptions.track_batch`, one `POST /v1/track-batch` reads a
     maximum of 100 songs, and more songs give more requests, one at a time. Without it, or after a refused batch, each song is one
     `GET /v1/feeds/{guid}/tracks/{track_guid}`, one at a time. Read the same song one time. A private key gives no read, and
     its split is an unknown song.
   - A result with no track and with `superseded_by` gives one more read with the new feed GUID and the same item GUID. This
     also applies to the 404 body of the single route. A second `superseded_by` gives an unknown song.
   - Each remote split is `Reading`, `Known`, `Unknown` or `Failed`. A wrong GUID, a body that does not parse, a network
     failure and each status other than 200, 404 and 429 give `Failed`. A 404 gives `Unknown`.
   - `Position` reads the failed songs again when the position enters the payable range of a failed split. It does this one
     time for each entry into a range. `SheetOpened` reads them again when the split at the position failed. The song of
     that split is the first one. No other event reads a failed song again.
4. **Results of `EpisodeSongs`** for a position:
   - `shown_song(position)`: title, artist and image of a known song in its payable range, else none. Use the title,
     `release_artist` and `track_image` of the answer, as `RemoteSplit::set_track` does.
   - `previous(position)`: a position. More than `RESTART_THRESHOLD_SECONDS` after the start of the current song, it is that
     start. Else it is the start of the song before it, or 0 for the first song. Before the first song it is 0.
   - `next(position)`: the start of the next song, or none for the next item of the queue.
   - `songs()`: one row for each remote split, also for two equal starts: split index, start, title, artist, image and state.
   - `ranges()`: for the counter, one item for each remote split of the navigation: split index, `start` and the end of its
     payable range.
   - `boost(position, play_id, language)`: state `Ready`, `Reading` or `Failed`, and with `Ready` an optional
     `ManualBoostTarget`, an optional `BoostShow` and an optional note. See item 5.
   - `song_payment(split, play_id)`: state `Reading`, `Known`, `Unknown` or `Failed`, and for `Known` the payload and the
     `BoostShow`. The auto-boost uses it.
5. **Payment of a position.**
   - In the range of a known song: the song payload, with the show of the episode as `BoostShowSource::Episode`.
   - In the range of an unknown song: the payload of the episode, no show and the note of item 9.
   - In the range of a song that is `Reading` or `Failed`: no target, and the state says it.
   - In the range of a local split: the local recipients as a song block of 100 %, with the title and the GUIDs of the
     episode and no show. A local split with no payable recipient gives the payload of the episode.
   - Outside each range: the payload of the episode and no show.
   - A payload with `is_payable` false gives no target.
6. **Payload.** `LiveValuePayload` gets `episode_part: Option<EpisodePart>`, with `song_percentage` and the `destinations` of
   the episode. `destinations` of the payload then holds the recipients of the song. The song payload has the title and the
   GUIDs of the song, and `podcast_name` is the `feed_title` of the song. `event_guid` is the `play_id` and `block_guid` is
   `play:{play_id}`, as `on_demand_payload` gives. A known song is payable also when the episode has no recipient.
   Each other source of a payload gives `None`.
7. **Amounts.** `boost_shares`, `boost_parts` and `ManualBoostPreview::new` get the optional `EpisodePart`. Without it, each
   result stays equal. With it, `split_amount` gets one song block, and the shares list the song recipients first and the
   episode recipients second. `percent` is the part of the full payment. Calculate it from `split_amount` with an amount
   of 100,000,000,000 msat, and make no second copy of the arithmetic. `decide`, `decide_on_demand` and `decide_manual` use the
   part of the payload. In the binding, the new parameter has the default none.
8. **Record.** `BoostShowSource::Episode` gives "<song title> on <show title>" (ADR 0146 R-BOOSTSONG-3 item 3). A blank feed
   title gives no show. The record of an episode, of an unknown song and of a local split names the episode, as today.
9. **Text.** Add one message to each language file: "The app cannot pay this song. The boost pays the show." The French
   text is a draft. `deno run -A search/scripts/write-module-texts.mjs` runs after a change of the texts.

## Part 2: Counter And Binding

1. `OnDemandPlays::update` gives `Vec<OnDemandResult>`, and the variant `None` goes away. An empty list is no result.
2. The event `Songs { item_id, ranges }` gives the ranges of the current item. A different `item_id` does nothing. The app
   sends it one time, after the value read. The current song then counts the audio of its payable range that already
   played without a gap up to the last position.
3. The current song is the last range with a start at or before the position. A `Played` step adds only its part in the
   payable range of each song. A step across a start leaves the song and enters the next one, and each gets its part.
4. The new result is `SongLeft { split, moment }`. It occurs when the current song changes or the item leaves. A seek during a
   pause also gives it. `Leave` gives `SongLeft` first and `Left` second. A song with no counted audio gives none.
   A seek in the same song, a pause and a resume give none, and the count continues.
5. A `Played` position less than 1 s before the last position does not change the song, because a player can report a
   position just before the target of a seek. The same applies to a resume with `Start`. The app sends `Seek` for a seek
   in a pause.
6. `moment.play_id` is `{play_id}:{split}:{visit}`. The visit starts at 1 for each play and increases at each entry into a
   song. Thus a return to a song has a new count and a new block GUID. `moment.duration_seconds` is the length of the payable
   range. The duration of the item limits the end when it is after the start. With no end, it is none.
7. A count that is less than 0.001 s below the length of the range becomes that length, because a sum of steps is not exact.
8. The view of the counter gets the current song: split, play identity, count and length.
9. `on_demand_permitted` gets the parameter `is_known_song`, which gives `true`. An episode with songs gives `false` for the
   item itself, as today. In the binding, the parameter has the default `false`.
10. The binding gives each new type and function to Swift and Kotlin with no logic of its own. Follow the form of
    `TrackInformation` in `ffi/src/api.rs` for the step model.
11. Update `api/README.md`, and the text of `AGENTS.md` for `api/` with one sentence.

## Session Choices, Open For The Operator

1. The note says "The app cannot pay this song", not "This song is not in the index". An unknown song can be in the index
   and have no recipient.
2. An indexed song with no recipient does not show in the player (rule 9 of the plan). Its row in `songs()` has its title.
3. A split with an empty item GUID is an unknown song. The app does not pay the recipients of its release.
4. The reads of the songs have no limit of 60. That limit of ADR 0106 R-PODCAST-3 is for the page of an episode.
5. Only the splits of the first Lightning block apply. A feed with two Lightning blocks can give each split two times.

## Known Limits

1. Stophammer removes an invalid remote split and keeps the number of each other split. If a local split and a remote split
   then have an equal start, their sequence can be incorrect on a node that gives no `position` for a remote split. A node
   with Stophammer `eb824e8` or later gives it (Stophammer ADR 0073 §4), and the library uses it.
2. The count of the episode includes the audio that plays again after a small step back. This is the earlier behavior of
   the counter. The count of a song does not include it.

## Acceptance criteria (mechanical)

Put the cases in `api/cases/boost/episode-songs-cases.json`, and add the counter cases to
`api/cases/player/on-demand-cases.json`. Rust, Swift and Kotlin run them. Each case names its owner.

1. The splits 1 and 2 of Episode 164 (550.844 plus 290.12, then 839.001) overlap. Position 838.9 pays split 1, and position
   839.001 pays split 2.
2. An unknown song between two known songs gives the episode the full amount and the note.
3. 1,000 sats to a song with 99 %, with a fee recipient in the episode and with a fee recipient in the song, give the parts of
   ADR 0114 R-AMOUNT-4. The parts, the percentages and the routing fee are in the case.
4. The percentages 0, 120 and none. An episode with no recipient gives the song the full amount.
5. Two splits with an equal start, a split with no duration, and a local split between two songs.
6. A batch, a refused batch, single reads, `superseded_by`, a 429 answer, and a failed read that `Position` and `SheetOpened`
   each repeat. A repeat occurs one time for each entry.
7. **Previous** and **Next** before the first song, at 3 s, after 3 s and in the last song.
8. The record of a song (ADR 0146 acceptance case 11), of an unknown song and of a local split.
9. The counter: a song that plays to its end, a seek out of a song and back, a seek in a song, a seek during a pause, a pause,
   an overlap, the late `Songs` event, a small step back after a seek, and the end of the episode in a song.
10. An empty payable range gives no moment.
11. Each earlier case gives an equal result. Only the form of the counter result changes, from one result to a list.

## Acceptance criteria (visual)

The player, the boost sheet and Now Playing on each phone show the song. These checks belong to the apps.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` and
`deno test -A search/tests/`. The main session runs Swift, Kotlin, Rust 1.93.1 and `scripts/check-library-size.sh`. Do not
change a stored format. Write comments in Simplified Technical English
(`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit. Put large files in `target/`, not in `/tmp`.

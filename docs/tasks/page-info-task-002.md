# Page Info Task 002: The Song Titles Of The Payment Splits Of An Episode

Owners: musicindex ADR 0106 R-PODCAST-3 item 6 (the reads and their limit), ADR 0019 item 4 (the text of a row) and ADR
0167 R-INFOSHEET-5 item 5. Read them in `/home/citizen/build/musicindex/docs/adr/`. Stophammer ADR 0127 owns the batch
request, in `/home/citizen/build/stophammer/docs/adr/`. When this packet and an ADR disagree, the ADR applies.

Do this packet after `docs/tasks/media-source-task-004.md`. The orchestrator session asked for it on 2026-12-24.

## Goal

A remote split of a podcast episode shows the title, the artist and the image of its song. At this time it shows "Track" or
"Release", because the podcast path gives only the GUIDs.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Remote splits | extend | api/src/information.rs | `track_splits` and `RemoteSplit` hold the row data. |
| Page model | extend | api/src/feed_page.rs | It holds the sheet of an episode page. |
| Request, retry and 429 pause | reuse | api/src/request.rs | Each page model uses it. |
| Batch body and answer | reuse | api/src/generated.rs | `TrackBatchRequest` and `TrackBatchPage` have the types. |
| Batch request | extend | api/src/feed_page.rs | Share its body and its answer check with the new reads. Do not copy them. |
| Page addresses | reuse | api/src/url.rs | `track_path`, `feed_path` and `url` make the addresses. |
| Split reads | new | api/src/information.rs | Searched `api/src/feed_page.rs`, `api/src/information.rs` and `api/src/boost`. None reads the songs of a split. |

## Work

1. A crate-internal type, for example `SplitReads`, holds the reads of one episode. `FeedPage` (a podcast page with a
   `track_guid`) and `TrackInformation` (the group podcast) use the same type.
2. It takes the remote splits with no `remote_track_guid` and no `remote_feed_title`. Splits with the same address give one
   read. A private key gives no read.
3. All reads use the music path `/v1`, not the podcast path.
   - A split with an item GUID reads the song. With `NodeOptions.track_batch`, one `POST /v1/track-batch` with no `include`
     reads all songs. When the node refuses the batch with a 4xx status other than 429, use the single route.
   - Without that option, each song is one `GET /v1/feeds/{guid}/tracks/{track_guid}`, one at a time.
   - A split with no item GUID reads its release with `GET /v1/feeds/{guid}`.
   - When the index does not hold a song, read its release. Read each release one time.
4. An episode has a maximum of 60 reads. Each song, also a song in a batch, and each release is one read. The splits after the
   limit keep their text.
5. The result of a read, by ADR 0019 item 4:
   - A song gives its title, the release artist and its image, or else the image of its release. The target is
     `RowTarget::Track` with the title.
   - A release for a split with no item GUID gives its title, the release artist and its image. The target is
     `RowTarget::Release` with the title.
   - A song that the index does not hold gives the release title, the release artist and the image of the release. The
     status is "Track not indexed", and the target is `RowTarget::Release`.
   - When the node does not hold the release (status 404), the status is "Track not indexed", or "Feed not indexed" for a
     split with no item GUID. The target is `None`, as in the group music.
   - Reject an answer with different GUIDs. Such an answer and a failed read leave the row as it is, and the next read starts.
6. The sheet shows immediately and does not wait for these reads. They do not change the `ListState` of the page or of
   `TrackInformation`, and a failure shows no error. The page can play and scroll as before.
7. A 429 pause applies to these reads also, and a wake effect ends it. `Closed` and an `Open` of a different
   item stop them. An `Open` of the same item, for example a retry, keeps them. An answer for an old
   request does nothing. The reads of the page come first, and the reads of the splits come last.
8. `TrackInformation` uses the event `NodeOptions`, which it ignores at this time.
9. The background read of the Library makes no split read. A withheld page or a hidden episode makes none.
10. The binding does not change: no type, field or function in `ffi/src/` changes. Add no text to `language/texts/`.
11. Update `api/README.md`. In `docs/tasks/page-info-task-001.md`, correct session choice 5 to the new condition.

## Session Choices, Open For The Operator

1. A song in a batch counts as one read for the limit of 60. The ADR counts requests of the single route.
2. A repeat of a read after a 429 answer is the same read, and it does not count again for the limit of 60. The single
   reads after a refused batch are also the same reads.
3. The reads are one at a time. The site makes 6 at a time.
4. A split shows the title of a song with the explicit mark. The sheet has no input for the setting of ADR 0164, and the type
   of the binding must not change.

## Acceptance criteria (mechanical)

Add the cases to `api/cases/information-cases.json`. Rust, Swift and Kotlin run them.

1. With `track_batch`, an episode with two songs makes one batch request to `/v1/track-batch`, and the two rows get their
   title, artist, image and target. The page and `TrackInformation` each have this case.
2. Without `track_batch`, the same episode makes two single reads, and the result is equal. When the node options come
   during a single read, the subsequent songs use the batch.
3. A refused batch continues with the single route.
4. A song that is not in the index gives the release title and "Track not indexed". Two such songs of one release make one
   release read, also when no split names the release alone.
5. A split with no item GUID gives the release title.
6. An episode with 61 different songs makes 60 reads. A Rust test can check this one.
7. A failed read, and an answer with different GUIDs, keep "Track" and do not change the `ListState`.
   An answer for a different episode gives no sheet and no split read.
8. A 429 answer gives a wake effect, and the read continues after it.
9. A music track with a remote split makes no such read. The Library read makes none.
10. `git diff --stat ffi/src` is empty.

## Acceptance criteria (visual)

The sheet of an episode on each phone shows the song titles. The check belongs to the apps.

## Checks

Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` and
`deno test -A search/tests/`. The main session runs Swift, Kotlin, Rust 1.93.1 and `scripts/check-library-size.sh`. Write
comments in Simplified Technical English (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`). Do not commit.

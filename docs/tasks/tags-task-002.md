# Tags Task 002: The Funding Link Of A Remote Split

Owner: musicindex ADR 0101 R-TAG-12 items 4 and 5. The audit of the publisher found that a `CHAP` frame had no `WPAY`
subframe.

Status: done.

## Decisions

1. `SplitTarget::Remote` has the field `funding_url`. The `CHAP` frame gets the subframe `WPAY` with this URL. An absent
   or empty URL gives no subframe.
2. The JSON of `TXXX:Podcast Chapters` has no funding field (R-TAG-4 item 4), so it does not change.
3. `funding_url` of `musicindex-feed` selects the link: the first valid link of the item, else of the channel.
   `ResolvedItem.funding_url` holds it, and `FeedReader::episode_splits` gives it to the split.
4. Operator choice, open: a link of more than 512 characters is not valid. This is the limit of publisher ADR 0043.
5. The publisher can use `musicindex_feed::funding_url` instead of its copy in `station-import/src/lib.rs`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Chapter frames | extend | tags/src/chapters.rs | The subframe and its read |
| Song resolve | extend | fetch/src/resolve.rs | The link of the resolved song |
| Funding link | new | feed/src/funding.rs | Searched `feed/`, `fetch/` and `tags/`. Only the publisher had this code. |

## Acceptance criteria

Mechanical:

- `episode_mp3_reads_back_each_frame` reads the link of the first chapter, and no link of the other chapters.
- `a_remote_split_gets_the_image_url_of_its_song` gives the item link, the channel link and no link.
- The tests in `feed/src/funding.rs` check the sequence and the URL limits.

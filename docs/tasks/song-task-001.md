# Song Task 001: One Rule Makes A Song From A Search Row Or A Feed Track

Status: complete.
Owner: Studio ADR 0389 items 30 and 32 (`../musicindex-studio/docs/adr/`). Studio task 389 gives the rules of the fields.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Search row type | reuse | `api/src/generated.rs` | `SearchResponseItem`, `TrackSummary` and `FeedResponse` give the fields. |
| Search row images | extend | `api/src/search_list.rs` | The two copies of the image rule call the new function. |
| Song | new | `api/src/song.rs` | Searched `api/src/search_list.rs`, `api/src/play_feed.rs` and `api/src/library/`. Each gives a row or a queue item, and none gives these fields alone. |

## Files

Add `api/src/song.rs`, `api/cases/song-cases.json` and `api/tests/song_cases.rs`.
Change `api/src/lib.rs`, `api/src/search_list.rs`, `api/cases/search-list-cases.json` and `api/README.md`.
Change no other file. Do not edit `../HitIt` or `../musicindex-studio`.

## Design

```rust
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Song {
    pub feed_guid: String,
    pub item_guid: String,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub duration_secs: Option<i64>,
    pub image_url: Option<String>,
    pub feed_title: Option<String>,
}
impl Song {
    pub fn from_search_row(row: &SearchResponseItem) -> Option<Self>;
    pub fn from_feed_track(track: &TrackSummary, feed: &FeedResponse) -> Option<Self>;
}
pub fn first_text<'a>(own: Option<&'a str>, other: Option<&'a str>) -> Option<&'a str>;
```

Use the real name of the generated feed type that has `tracks: Option<Vec<TrackSummary>>` and `release_artist`.
Export `Song` and `first_text` from the crate root.

1. `first_text` gives the first text that is not blank, with no space at its start and end. This one function gives the
   artist (`track_artist`, else `release_artist`) and the image (`track_image_url`, else `feed_image_url`).
2. `from_search_row` gives `None` when `entity_type` is not `track`, or when the feed GUID or the item GUID
   (`entity_id`) is blank. The GUIDs keep their text.
3. `from_feed_track` uses the release artist, the GUID and the title of the feed. Its image is `track_image_url`, else
   the `feed_image_url` of the track, else the `image_url` of the feed.
4. A duration of 0 or less is `None`. A blank title or feed title is `None`.
5. The two places in `search_list.rs` use `first_text` for the image. A blank track image then gives the feed image.
   No other value changes.

## Acceptance criteria (mechanical)

Each case has a test in the case file:

- A full search row, and a full feed track, give each field.
- The fallback of the artist and of the image, for an absent text and for a text of only spaces.
- A row of the type `feed`, a row with no feed GUID and a row with a blank feed GUID give nothing.
- A duration of 0 and of -1 gives no duration.
- A track of a feed with no artist and no image gives the values of the feed.
- One new case in `search-list-cases.json`: a track row with a blank track image shows the feed image.
- Each old case passes with no change.

## Checks

Run `cargo fmt --all --check`, `cargo clippy -p musicindex-api --all-targets -- -D warnings` and
`cargo test -p musicindex-api`. Write all prose in ASD-STE100 (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
Do not commit. Delete your temporary files. Report each choice that this packet does not give.

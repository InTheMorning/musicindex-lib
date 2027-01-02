# Chapters Task 002: The End Of Each Song

Status: complete. Studio confirmed the types on 2027-01-02.
Owner: Studio ADR 0389 item 30 for the entries. The orchestrator session gave the rule on 2027-01-02 for Studio step A5,
and no ADR states it. The operator has not decided the cut of an overlap.
Base: the crate of `docs/tasks/chapters-task-001.md`.

## Goal

One function gives the start and the duration of each song of an episode. Studio calls it first. HitIt and
musicindex-live-publisher can call it later.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Entry type | new | `chapters/src/lib.rs` | Searched `value/src`, `tags/src/chapters.rs` and `feed/src`. Task 001 adds `TimedEntry`, and this function uses it. |
| Song ends | new | `chapters/src/song_times.rs` | Searched `value/src`, `tags/src` and `transcript/src/lib.rs`. The function `finish` of `transcript` is private, and it cuts each cue at the next cue. A chapter must not cut a song. |

The position is the crate `musicindex-chapters`, because the function reads the entry list and has no amount.

## Types

```rust
pub struct SongIds { pub feed_guid: String, pub item_guid: Option<String> }

pub struct TimedSong {
    pub ids: SongIds,
    pub feed_url: Option<String>,
    /// Seconds.
    pub length: Option<f64>,
    /// The end that the host typed, in seconds from the start of the episode.
    pub typed_end: Option<f64>,
}

pub struct TimedEntry { pub start_time: f64, pub title: String, pub song: Option<TimedSong> }

pub enum EndCause { SongLength, NextSong, NextChapter, EpisodeEnd, Typed, NotKnown }

pub struct SongTime {
    /// The position of the entry in the input, from 0.
    pub entry: usize,
    pub start_time: f64,
    /// `None` only for `EndCause::NotKnown`.
    pub duration: Option<f64>,
    pub ids: SongIds,
    pub cause: EndCause,
    /// Seconds after the start of the next song. Only a typed end can give it.
    pub overlap: Option<f64>,
    /// Seconds after the end of the episode. Only a typed end can give it.
    pub after_episode: Option<f64>,
}

pub enum SongTimeError {
    StartTime { entry: usize },
    TypedEnd { entry: usize },
    SameStart { first: usize, second: usize },
    AfterEpisodeEnd { entry: usize },
}

pub struct SongTimes { pub songs: Vec<SongTime>, pub errors: Vec<SongTimeError> }

pub fn song_times(entries: &[TimedEntry], episode_length: Option<f64>) -> SongTimes;
```

## Rule

1. The end is the earliest of start + song length, the start of the next song and the end of the episode. One private
   function has this rule, so that a decision about the overlap changes one location.
2. A plain chapter does not end a song of known length. With no song length, the next entry of each type ends the song.
3. With no song length, no next entry and no episode length, the duration is `None` and the cause is `NotKnown`.
4. A typed end stays. `overlap` gives the seconds after the start of the next song.
5. The function changes each time to full milliseconds first, and it calculates and compares in milliseconds. The
   results thus have a maximum of 3 decimal places.
6. The output has the sequence of the start times. The input can have any sequence.

## Results and errors

1. The call gives the songs and the errors together, because the Chapters tab calls it while the host types. Studio
   refuses the save when `errors` is not empty.
2. An entry with an error gives no `SongTime`. When its start is valid, that start still ends the song before it. An entry
   with a start that is not valid has no effect on the other entries.
3. `errors` has the sequence of the positions in the input. One entry can have more than one error.
4. `SameStart` applies only to two songs. A chapter and a song with the same start, and two chapters with the same start,
   are correct. Neither of the two songs gets a `SongTime`. With three songs, `first` is the same in the two errors.
5. `AfterEpisodeEnd` applies to a song that starts at or after the end of the episode. A plain chapter there gives no
   error, because a chapter pays nobody and the length in a feed can be a small quantity too low.
6. A song with no item GUID is in the list, and it also ends the song before it.
7. `SongTimes`, `SongTime`, `EndCause` and `SongTimeError` have `serde::Serialize`. `EndCause` gives `song-length`,
   `next-song`, `next-chapter`, `episode-end`, `typed` and `not-known`. `SongTimeError` gives an object with the field
   `error` (`start-time`, `typed-end`, `same-start`, `after-episode-end`) and its positions.

## Details that the request does not give

1. A length of 0 or less, or a length that is not finite, is not known. Studio ADR 0389 has the same rule for a
   duration of 0. This applies to a song and to an episode.
2. The next entry has a later start. A chapter with the same start as the song does not end the song.
3. When two times are equal, the cause is the first of this list: song length, next song, next chapter, end of episode.
4. A start that is not valid is an error for a plain chapter also, because a chapter can end a song.

## Choices

The orchestrator session made these choices on 2027-01-02. They are open for the operator, who can change them.

1. A typed end after the end of the episode stays, and `after_episode` gives the seconds. The alternatives are an error,
   and no report.
2. The call gives the full list of errors, each with its position, together with the correct songs. The alternative is
   the first error only.

## Open point

The operator has not decided the cut of an overlap (rule 1).

## Files

Add `chapters/src/song_times.rs`, `chapters/cases/song-times.json` and `chapters/tests/song_times.rs`. Change
`chapters/src/lib.rs` and `chapters/README.md`. Change no other file.

## Acceptance criteria (mechanical)

- Each line of "Rule", "Results and errors" and "Details that the request does not give" has a case.
- An episode with a typed end that is incorrect gives its error, and it gives the times of the other songs.
- Times such as 0.1 + 0.2 and 12.3456 give results with a maximum of 3 decimal places.
- The JSON form of a result and of each error has the keys above.

## Checks

Run `cargo fmt --all --check`, `cargo clippy -p musicindex-chapters --all-targets -- -D warnings` and
`cargo test -p musicindex-chapters`. Write all prose in ASD-STE100 (`/home/citizen/.agents/skills/asd-ste100/SKILL.md`).
Do not commit. Put temporary files in `target/` and delete them. Report each choice that this packet does not give.

use serde::Serialize;

use crate::{SongIds, TimedEntry, valid_time};

/// The source of a song end
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum EndCause {
    /// The start plus the song length.
    SongLength,
    /// The start of the next song.
    NextSong,
    /// The start of the next plain chapter.
    NextChapter,
    /// The end of the episode.
    EpisodeEnd,
    /// The end that the host gives.
    Typed,
    /// No end is available.
    NotKnown,
}

/// The time and GUIDs of a song
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SongTime {
    /// The position of the entry in the input, from 0.
    pub entry: usize,
    /// Seconds from the start of the episode.
    pub start_time: f64,
    /// Seconds of play time. The value is `None` only for [`EndCause::NotKnown`].
    pub duration: Option<f64>,
    /// The GUIDs of the song.
    pub ids: SongIds,
    /// The source of the song end.
    pub cause: EndCause,
    /// Seconds after the next song starts. Only a typed end can give this value.
    pub overlap: Option<f64>,
    /// Seconds after the episode ends. Only a typed end can give this value.
    pub after_episode: Option<f64>,
}

/// An error in a timed entry
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "error", rename_all = "kebab-case")]
pub enum SongTimeError {
    /// The entry has an invalid start time.
    StartTime { entry: usize },
    /// The typed end is invalid or at or before the start.
    TypedEnd { entry: usize },
    /// Two songs have the same start after rounding.
    SameStart { first: usize, second: usize },
    /// The song starts at or after the end of the episode.
    AfterEpisodeEnd { entry: usize },
}

/// The song times and input errors
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SongTimes {
    /// The songs in the sequence of their start times.
    pub songs: Vec<SongTime>,
    /// The errors in input sequence. `SameStart` uses the position of the second song.
    pub errors: Vec<SongTimeError>,
}

struct EntryTime {
    entry: usize,
    start: u64,
    typed_end: Option<u64>,
}

/// Calculates song times to the nearest millisecond
///
/// After rounding, a typed end must be after the start.
/// An entry with an error can set a boundary if its start time is correct.
/// The maximum time is the maximum value of an unsigned 64-bit millisecond count.
///
/// # Examples
///
/// ```
/// use musicindex_chapters::{EndCause, SongIds, TimedEntry, TimedSong, song_times};
///
/// let entries = [TimedEntry {
///     start_time: 5.0,
///     title: String::from("Song"),
///     song: Some(TimedSong {
///         ids: SongIds { feed_guid: String::from("feed"), item_guid: None },
///         feed_url: None,
///         length: Some(12.0),
///         typed_end: None,
///     }),
/// }];
/// let times = song_times(&entries, Some(15.0));
/// assert_eq!(times.songs[0].duration, Some(10.0));
/// assert_eq!(times.songs[0].cause, EndCause::EpisodeEnd);
/// assert!(times.errors.is_empty());
/// ```
#[must_use]
pub fn song_times(entries: &[TimedEntry], episode_length: Option<f64>) -> SongTimes {
    let episode_end = known_length(episode_length);
    let mut errors = vec![Vec::new(); entries.len()];
    let mut times = Vec::with_capacity(entries.len());
    for (entry, input) in entries.iter().enumerate() {
        let start = milliseconds(input.start_time);
        if start.is_none() {
            errors[entry].push(SongTimeError::StartTime { entry });
        }
        let mut typed_end = None;
        if let Some(song) = &input.song {
            if let Some(end) = song.typed_end {
                typed_end = milliseconds(end).filter(|&end| start.is_none_or(|start| end > start));
                if typed_end.is_none() {
                    errors[entry].push(SongTimeError::TypedEnd { entry });
                }
            }
            if let (Some(start), Some(end)) = (start, episode_end)
                && start >= end
            {
                errors[entry].push(SongTimeError::AfterEpisodeEnd { entry });
            }
        }
        if let Some(start) = start {
            times.push(EntryTime {
                entry,
                start,
                typed_end,
            });
        }
    }

    times.sort_by_key(|time| time.start);
    let mut songs = Vec::new();
    let mut next_entry = None;
    let mut next_song = None;
    // Use the start times from last to first to find boundaries.
    for group in times
        .chunk_by(|left, right| left.start == right.start)
        .rev()
    {
        let start = group[0].start;
        let mut group_songs = group
            .iter()
            .filter_map(|time| Some((time, entries[time.entry].song.as_ref()?)))
            .peekable();

        let Some((time, song)) = group_songs.next() else {
            next_entry = Some((start, EndCause::NextChapter));
            continue;
        };
        let entry = time.entry;
        if group_songs.peek().is_some() {
            for (second, _) in group_songs {
                errors[second.entry].push(SongTimeError::SameStart {
                    first: entry,
                    second: second.entry,
                });
            }
        } else if errors[entry].is_empty() {
            let (duration, cause) = if let Some(end) = time.typed_end {
                (Some(end - start), EndCause::Typed)
            } else {
                inferred_duration(
                    start,
                    known_length(song.length),
                    next_song,
                    next_entry,
                    episode_end,
                )
            };
            songs.push(SongTime {
                entry,
                start_time: seconds(start),
                duration: duration.map(seconds),
                ids: song.ids.clone(),
                cause,
                overlap: time.typed_end.and_then(|end| excess(end, next_song)),
                after_episode: time.typed_end.and_then(|end| excess(end, episode_end)),
            });
        }

        next_song = Some(start);
        next_entry = Some((start, EndCause::NextSong));
    }
    songs.reverse();
    SongTimes {
        songs,
        errors: errors.into_iter().flatten().collect(),
    }
}

fn inferred_duration(
    start: u64,
    length: Option<u64>,
    next_song: Option<u64>,
    next_entry: Option<(u64, EndCause)>,
    episode_end: Option<u64>,
) -> (Option<u64>, EndCause) {
    let boundary = if length.is_some() {
        next_song.map(|end| (end, EndCause::NextSong))
    } else {
        next_entry
    };
    // When times are equal, the first candidate gives the cause.
    let candidates = [
        length.map(|length| (length, EndCause::SongLength)),
        boundary.map(|(end, cause)| (end - start, cause)),
        episode_end.map(|end| (end - start, EndCause::EpisodeEnd)),
    ];
    candidates
        .into_iter()
        .flatten()
        .min_by_key(|&(duration, _)| duration)
        .map_or((None, EndCause::NotKnown), |(duration, cause)| {
            (Some(duration), cause)
        })
}

fn milliseconds(time: f64) -> Option<u64> {
    let millis = (valid_time(time)? * 1000.0).round();
    // The limit excludes 2^64, which is the value of u64::MAX as f64.
    if millis < 18_446_744_073_709_551_616.0 {
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        return Some(millis as u64);
    }
    None
}

fn known_length(length: Option<f64>) -> Option<u64> {
    length.and_then(milliseconds).filter(|&length| length > 0)
}

fn seconds(millis: u64) -> f64 {
    #[expect(clippy::cast_precision_loss)]
    let millis = millis as f64;
    millis / 1000.0
}

fn excess(end: u64, boundary: Option<u64>) -> Option<f64> {
    end.checked_sub(boundary?)
        .filter(|&millis| millis > 0)
        .map(seconds)
}

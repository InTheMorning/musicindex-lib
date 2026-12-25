//! Played audio without a clock (Rainbrook ADR 0047).

use crate::boost::episode_songs::EpisodeSongRange;
use serde::{Deserialize, Serialize};

/// A smaller step back does not change the song, because a player can report a
/// position just before the target of a seek.
const MAX_BACK_STEP_SECONDS: f64 = 1.0;

/// A play moment that the app uses when an item leaves
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlayMoment {
    /// The app supplies this play identity.
    pub play_id: String,
    /// The app supplies this queue item identity.
    pub item_id: String,
    /// The app receives the counted audio seconds.
    pub played_seconds: f64,
    /// The app receives the duration given at the start.
    pub duration_seconds: Option<f64>,
}

/// The current play that the app shows or uses for a boost
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CurrentPlay {
    /// The app supplies this play identity at the first start.
    pub play_id: String,
    /// The app supplies this queue item identity.
    pub item_id: String,
    /// The app receives the counted audio seconds.
    pub played_seconds: f64,
    /// The app receives the duration given at the first start.
    pub duration_seconds: Option<f64>,
    /// The app receives true after the boost moment was taken.
    pub boosted: bool,
}

/// The count for the current visit to a song
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CurrentSong {
    /// The index of the split in the value of the episode.
    pub split: usize,
    /// The identity of this visit to the song.
    pub play_id: String,
    /// The counted audio seconds in the payable range.
    pub played_seconds: f64,
    /// The length of the payable range, or `None` when it has no end.
    pub duration_seconds: Option<f64>,
}

impl CurrentSong {
    fn rounded_count(&self) -> f64 {
        self.duration_seconds
            .filter(|duration| {
                self.played_seconds < *duration && duration - self.played_seconds < 0.001
            })
            .unwrap_or(self.played_seconds)
    }
}

/// The complete play count view for the app
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OnDemandView {
    /// The app receives the current play, if one exists.
    pub current: Option<CurrentPlay>,
    /// The app receives the current song of an episode, if one exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_song: Option<CurrentSong>,
}

/// An audio event that the app sends to the play counter
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OnDemandEvent {
    /// The app starts or resumes an item.
    Start {
        /// The app supplies the queue item identity.
        item_id: String,
        /// The app supplies a new play identity for a different item.
        play_id: String,
        /// The app supplies the duration when known.
        duration_seconds: Option<f64>,
        /// The app supplies the current audio position.
        position: f64,
    },
    /// The app supplies the song ranges after the value read.
    Songs {
        item_id: String,
        ranges: Vec<EpisodeSongRange>,
    },
    /// The app reports a position during playback.
    Played {
        /// The app supplies the current audio position.
        position: f64,
    },
    /// The app stops counting during a pause or station wait.
    Pause,
    /// The app reports a seek without adding play time.
    Seek {
        /// The app supplies the new audio position.
        position: f64,
    },
    /// The app leaves the item and receives its play moment.
    Leave {
        /// The app states whether playback reached the end.
        ended: bool,
    },
    /// The app checks whether this play reached its boost threshold.
    TakeBoostMoment {
        /// The app supplies the minimum play setting in seconds.
        minimum_play_seconds: i64,
    },
}

/// The result that the app receives after an audio event
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OnDemandResult {
    /// The app receives the count at the end of a song visit.
    SongLeft { split: usize, moment: PlayMoment },
    /// The app applies this final play moment.
    Left {
        /// The app receives the play that ended or was replaced.
        moment: PlayMoment,
    },
    /// The app can boost this play once.
    BoostMoment,
}

/// Gives the boost threshold from the duration and the app setting
#[must_use]
#[expect(
    clippy::cast_precision_loss,
    reason = "The Swift threshold uses Double seconds"
)]
pub fn boost_threshold_seconds(duration_seconds: Option<f64>, minimum_play_seconds: i64) -> f64 {
    let minimum = minimum_play_seconds.max(0) as f64;
    duration_seconds
        .filter(|v| v.is_finite())
        .map_or(minimum, |v| minimum.min(v.max(0.0)))
}

/// The play counter that the app updates with audio positions
///
/// # Examples
/// ```
/// use musicindex_api::player::OnDemandPlays;
/// assert!(OnDemandPlays::new().view().current.is_none());
/// ```
#[derive(Debug, Default)]
pub struct OnDemandPlays {
    current: Option<CurrentPlay>,
    last_position: Option<f64>,
    is_playing: bool,
    ranges: Option<Vec<EpisodeSongRange>>,
    /// The end of the counted audio.
    song_position: Option<f64>,
    /// The last position that the app gave. It can be before `song_position`.
    reported_position: Option<f64>,
    continuous_start: Option<f64>,
    song: Option<CurrentSong>,
    song_visit: usize,
}
impl OnDemandPlays {
    /// Makes an empty counter for the app
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Gives the complete counter view for the app
    #[must_use]
    pub fn view(&self) -> OnDemandView {
        OnDemandView {
            current: self.current.clone(),
            current_song: self.song.as_ref().map(|song| CurrentSong {
                played_seconds: song.rounded_count(),
                ..song.clone()
            }),
        }
    }
    /// Applies an `OnDemandEvent` and gives the moments in playback sequence
    pub fn update(&mut self, event: OnDemandEvent) -> Vec<OnDemandResult> {
        let mut results = Vec::new();
        match event {
            OnDemandEvent::Start {
                item_id,
                play_id,
                duration_seconds,
                position,
            } => {
                if self.current.as_ref().is_none_or(|v| v.item_id != item_id) {
                    self.leave(false, &mut results);
                    self.current = Some(CurrentPlay {
                        play_id,
                        item_id,
                        duration_seconds,
                        played_seconds: 0.0,
                        boosted: false,
                    });
                }
                if position.is_finite() {
                    self.last_position = Some(position);
                    self.is_playing = true;
                    // A resume near the last report is not a seek.
                    let is_same_place = self
                        .reported_position
                        .is_some_and(|last| (position - last).abs() < MAX_BACK_STEP_SECONDS)
                        && self.song_position.is_some_and(|last| position <= last);
                    if is_same_place {
                        self.reported_position = Some(position);
                    } else {
                        self.move_song(position, &mut results);
                    }
                }
            }
            OnDemandEvent::Songs { item_id, ranges } => self.set_songs(&item_id, ranges),
            OnDemandEvent::Played { position } => {
                if self.current.is_some() && position.is_finite() {
                    if self.is_playing {
                        self.add_step(position);
                        self.play_songs(position, &mut results);
                    }
                    self.last_position = Some(position);
                }
            }
            OnDemandEvent::Pause => {
                self.is_playing = false;
                self.last_position = None;
            }
            OnDemandEvent::Seek { position } => {
                if self.current.is_some() && position.is_finite() {
                    if self.is_playing {
                        self.last_position = Some(position);
                    }
                    self.move_song(position, &mut results);
                }
            }
            OnDemandEvent::Leave { ended } => self.leave(ended, &mut results),
            OnDemandEvent::TakeBoostMoment {
                minimum_play_seconds,
            } => {
                if let Some(current) = &mut self.current
                    && !current.boosted
                    && current.played_seconds
                        >= boost_threshold_seconds(current.duration_seconds, minimum_play_seconds)
                {
                    current.boosted = true;
                    results.push(OnDemandResult::BoostMoment);
                }
            }
        }
        results
    }

    fn set_songs(&mut self, item_id: &str, mut ranges: Vec<EpisodeSongRange>) {
        let Some(current) = &self.current else { return };
        if current.item_id != item_id || self.ranges.is_some() {
            return;
        }
        ranges.retain(|range| range.start.is_finite());
        ranges.sort_by(|a, b| a.start.total_cmp(&b.start));
        for index in 0..ranges.len() {
            let next = ranges.get(index + 1).map(|range| range.start);
            let range = &mut ranges[index];
            range.end = range
                .end
                .filter(|end| end.is_finite())
                .into_iter()
                .chain(next)
                .chain(
                    current
                        .duration_seconds
                        .filter(|end| end.is_finite() && *end > range.start),
                )
                .reduce(f64::min);
        }
        self.ranges = Some(ranges);
        if let Some(position) = self.song_position
            && let Some(range) = self.range_at(position)
        {
            self.enter_song(range);
            self.count_song(range, self.continuous_start.unwrap_or(position), position);
        }
    }

    fn range_at(&self, position: f64) -> Option<EpisodeSongRange> {
        let ranges = self.ranges.as_deref()?;
        let index = ranges.partition_point(|range| range.start <= position);
        index.checked_sub(1).map(|index| ranges[index])
    }

    fn enter_song(&mut self, range: EpisodeSongRange) {
        if let Some(current) = &self.current {
            self.song_visit += 1;
            self.song = Some(CurrentSong {
                split: range.split,
                play_id: format!("{}:{}:{}", current.play_id, range.split, self.song_visit),
                played_seconds: 0.0,
                duration_seconds: range.end.map(|end| (end - range.start).max(0.0)),
            });
        }
    }

    fn count_song(&mut self, range: EpisodeSongRange, from: f64, to: f64) {
        if let Some(song) = &mut self.song {
            let end = range.end.map_or(to, |end| end.min(to));
            song.played_seconds += (end - from.max(range.start)).max(0.0);
        }
    }

    fn finish_song(&mut self, results: &mut Vec<OnDemandResult>) {
        if let Some(song) = self.song.take()
            && song.played_seconds > 0.0
            && let Some(current) = &self.current
        {
            let played_seconds = song.rounded_count();
            results.push(OnDemandResult::SongLeft {
                split: song.split,
                moment: PlayMoment {
                    play_id: song.play_id,
                    item_id: current.item_id.clone(),
                    played_seconds,
                    duration_seconds: song.duration_seconds,
                },
            });
        }
    }

    fn move_song(&mut self, position: f64, results: &mut Vec<OnDemandResult>) {
        let range = self.range_at(position);
        if range.map(|range| range.split) != self.song.as_ref().map(|song| song.split) {
            self.finish_song(results);
            if let Some(range) = range {
                self.enter_song(range);
            }
        }
        self.song_position = Some(position);
        self.reported_position = Some(position);
        self.continuous_start = Some(position);
    }

    fn play_songs(&mut self, position: f64, results: &mut Vec<OnDemandResult>) {
        let Some(last) = self.song_position else {
            self.move_song(position, results);
            return;
        };
        let back_step = self.reported_position.unwrap_or(last) - position;
        if back_step >= MAX_BACK_STEP_SECONDS || position - last > 5.0 {
            self.move_song(position, results);
            return;
        }
        self.reported_position = Some(position);
        if position <= last {
            return;
        }
        if let Some(range) = self.range_at(last) {
            self.count_song(range, last, position);
        }
        let ranges = self.ranges.as_deref().unwrap_or_default();
        let first = ranges.partition_point(|range| range.start <= last);
        let end = ranges.partition_point(|range| range.start <= position);
        for index in first..end {
            let range = self.ranges.as_deref().unwrap_or_default()[index];
            self.finish_song(results);
            self.enter_song(range);
            self.count_song(range, range.start, position);
        }
        self.song_position = Some(position);
    }

    fn add_step(&mut self, position: f64) {
        if let (Some(last), Some(current)) = (self.last_position, &mut self.current) {
            let step = position - last;
            if step > 0.0 && step <= 5.0 {
                current.played_seconds += step;
            }
        }
    }

    fn leave(&mut self, ended: bool, results: &mut Vec<OnDemandResult>) {
        if ended
            && self.is_playing
            && let Some(duration) = self
                .current
                .as_ref()
                .and_then(|v| v.duration_seconds)
                .filter(|v| v.is_finite())
        {
            self.add_step(duration);
            if self.song_position.is_some_and(|last| duration > last) {
                self.play_songs(duration, results);
            }
        }
        self.finish_song(results);
        self.is_playing = false;
        self.last_position = None;
        self.ranges = None;
        self.song_position = None;
        self.reported_position = None;
        self.continuous_start = None;
        self.song_visit = 0;
        if let Some(v) = self.current.take() {
            results.push(OnDemandResult::Left {
                moment: PlayMoment {
                    play_id: v.play_id,
                    item_id: v.item_id,
                    played_seconds: v.played_seconds,
                    duration_seconds: v.duration_seconds,
                },
            });
        }
    }
}

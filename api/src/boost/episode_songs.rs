//! Reads the remote songs of an episode and gives its payment and navigation ranges.
//!
//! The app sends each request and supplies the response and playback position.
//! The model keeps the reads for one play (Rainbrook ADR 0035 and ADR 0047).

use super::{
    plan::ManualBoostTarget,
    record::{BoostShow, BoostShowSource, nonblank},
    track_value::{EpisodeSplit, EpisodeSplitTarget, TrackValue, song_destinations},
};
use crate::{
    ListEffect, MediumGroup, NodeOptions,
    feed_page::{
        TRACK_BATCH_LIMIT, TrackKey, read_track_batch, send_track_batch, track_batch_refused,
        track_image,
    },
    generated::TrackResponse,
    player::RESTART_THRESHOLD_SECONDS,
    request::{PagedRequest, Requests, Response},
    url::{is_private_key, track_path, url},
};
use musicindex_language::{Language, Message, Value};
use musicindex_relay_client::live_value::{
    EpisodePart, LiveValueDestination, LiveValuePayload, on_demand_payload,
    on_demand_payload_with_episode_part,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};

/// The seconds before the start of a song that count as that song. A player
/// counts the time in audio frames, so a seek to a start can give a position a
/// small time before it. Rainbrook records the value as an inference.
const START_TOLERANCE_SECONDS: f64 = 0.05;

/// An input to the episode song model.
#[derive(Clone, Debug, PartialEq)]
pub enum EpisodeSongsEvent {
    NodeOptions {
        options: NodeOptions,
    },
    Open,
    Position {
        position: f64,
    },
    SheetOpened {
        position: f64,
    },
    Response {
        request: u64,
        status: u16,
        retry_after: Option<String>,
        body: Vec<u8>,
        now_ms: u64,
    },
    NetworkFailed {
        request: u64,
    },
    Clock {
        now_ms: u64,
    },
    AppResumed {
        now_ms: u64,
    },
    AppPaused,
}

/// The read state of a song.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EpisodeSongState {
    Reading,
    Known,
    Unknown,
    Failed,
}

/// The title, artist and image shown for a song.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EpisodeSongDisplay {
    pub title: String,
    pub artist: Option<String>,
    pub image_url: Option<String>,
}

/// A remote split in the song list.
#[derive(Clone, Debug, PartialEq)]
pub struct EpisodeSongRow {
    pub split: usize,
    pub start: f64,
    /// `None` while the song is not read and after a failed read.
    pub title: Option<String>,
    /// `true` when the title is the text "Unknown song". The app shows it in its
    /// muted color. A song with no recipient is `Unknown` but has its own title.
    pub is_title_unknown: bool,
    pub artist: Option<String>,
    pub image_url: Option<String>,
    pub state: EpisodeSongState,
}

/// A song start used for navigation and the end used for payment.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct EpisodeSongRange {
    pub split: usize,
    pub start: f64,
    pub end: Option<f64>,
}

/// The result of a manual boost lookup.
#[derive(Clone, Debug, PartialEq)]
#[expect(
    clippy::large_enum_variant,
    reason = "the result owns the payment data"
)]
pub enum EpisodeBoost {
    Ready {
        target: Option<ManualBoostTarget>,
        show: Option<BoostShow>,
        note: Option<String>,
    },
    Reading,
    Failed,
}

/// The result of an automatic song payment lookup.
#[derive(Clone, Debug, PartialEq)]
#[expect(
    clippy::large_enum_variant,
    reason = "the result owns the payment data"
)]
pub enum EpisodeSongPayment {
    Reading,
    Known {
        payload: LiveValuePayload,
        show: Option<BoostShow>,
    },
    Unknown,
    Failed,
}

#[derive(Debug)]
struct Song {
    key: TrackKey,
    display: EpisodeSongDisplay,
    feed_title: String,
    destinations: Vec<LiveValueDestination>,
}

#[derive(Debug)]
enum ReadResult {
    Reading,
    Track(Song),
    Redirect(TrackKey),
    Unknown,
    Failed,
}

impl ReadResult {
    fn state(&self) -> EpisodeSongState {
        match self {
            Self::Reading => EpisodeSongState::Reading,
            Self::Track(song) if !song.destinations.is_empty() => EpisodeSongState::Known,
            Self::Failed => EpisodeSongState::Failed,
            Self::Track(_) | Self::Redirect(_) | Self::Unknown => EpisodeSongState::Unknown,
        }
    }

    fn song(&self) -> Option<&Song> {
        match self {
            Self::Track(song) => Some(song),
            _ => None,
        }
    }

    fn from_track(key: &TrackKey, track: TrackResponse) -> Self {
        if track.feed_guid != key.0 || track.track_guid != key.1 {
            return Self::Failed;
        }
        let image_url = track_image(&track);
        let destinations = song_destinations(track.payment_routes.as_deref().unwrap_or_default());
        Self::Track(Song {
            key: (track.feed_guid, track.track_guid),
            display: EpisodeSongDisplay {
                title: track.title,
                artist: track.release_artist,
                image_url,
            },
            feed_title: track.feed_title,
            destinations,
        })
    }

    fn missing(key: &TrackKey, superseded_by: Option<String>) -> Self {
        match superseded_by {
            Some(feed) if !feed.trim().is_empty() && !is_private_key(&feed) && feed != key.0 => {
                Self::Redirect((feed, key.1.clone()))
            }
            _ => Self::Unknown,
        }
    }

    fn single(key: &TrackKey, response: Response<'_>) -> Self {
        #[derive(Deserialize)]
        struct Answer {
            #[serde(deserialize_with = "Option::deserialize")]
            data: Option<TrackResponse>,
            superseded_by: Option<String>,
        }
        #[derive(Deserialize)]
        struct Missing {
            superseded_by: Option<String>,
        }
        match response.status {
            200 => serde_json::from_slice::<Answer>(response.body).map_or(Self::Failed, |answer| {
                match answer.data {
                    Some(track) => Self::from_track(key, track),
                    None => Self::missing(key, answer.superseded_by),
                }
            }),
            404 if response.body.is_empty() => Self::Unknown,
            404 => serde_json::from_slice::<Missing>(response.body)
                .map_or(Self::Failed, |answer| {
                    Self::missing(key, answer.superseded_by)
                }),
            _ => Self::Failed,
        }
    }
}

#[derive(Debug)]
struct TrackRequest {
    batch: bool,
    keys: Vec<TrackKey>,
    page: PagedRequest,
}

/// The song reads and ranges of one episode play.
#[derive(Debug)]
pub struct EpisodeSongs {
    base_url: String,
    value: TrackValue,
    ends: Vec<Option<f64>>,
    ranges: Vec<EpisodeSongRange>,
    keys: Vec<Option<TrackKey>>,
    reads: HashMap<TrackKey, ReadResult>,
    queue: VecDeque<TrackKey>,
    transport_failed: Vec<TrackKey>,
    /// The song that the model reads before the other songs of the queue.
    first: Option<TrackKey>,
    active: Option<TrackRequest>,
    requests: Requests,
    options: NodeOptions,
    batch_refused: bool,
    opened: bool,
    last_split: Option<usize>,
}

impl EpisodeSongs {
    /// Makes a model for a public episode.
    #[must_use]
    pub fn new(base_url: impl Into<String>, value: TrackValue) -> Option<Self> {
        if is_private_key(&value.feed_guid) || is_private_key(&value.item_guid) {
            return None;
        }
        let ends: Vec<_> = value
            .splits
            .iter()
            .enumerate()
            .map(|(i, split)| payable_end(split, value.splits.get(i + 1)))
            .collect();
        let mut ranges: Vec<EpisodeSongRange> = Vec::new();
        let mut keys = Vec::with_capacity(value.splits.len());
        for (split, row) in value.splits.iter().enumerate() {
            let key = match &row.target {
                EpisodeSplitTarget::Remote {
                    feed_guid,
                    item_guid,
                } => {
                    if ranges.last().is_some_and(|range| range.start >= row.start) {
                        ranges.pop();
                    }
                    ranges.push(EpisodeSongRange {
                        split,
                        start: row.start,
                        end: ends[split],
                    });
                    readable_key(feed_guid, item_guid)
                }
                EpisodeSplitTarget::Local { .. } => None,
            };
            keys.push(key);
        }
        Some(Self {
            base_url: base_url.into(),
            value,
            ends,
            ranges,
            keys,
            reads: HashMap::new(),
            queue: VecDeque::new(),
            transport_failed: Vec::new(),
            first: None,
            active: None,
            requests: Requests::default(),
            options: NodeOptions::default(),
            batch_refused: false,
            opened: false,
            last_split: None,
        })
    }

    /// Gives the display of the known song at the position.
    #[must_use]
    pub fn shown_song(&self, position: f64) -> Option<&EpisodeSongDisplay> {
        self.known_song(self.payable_split(position + START_TOLERANCE_SECONDS)?)
    }

    fn known_song(&self, split: usize) -> Option<&EpisodeSongDisplay> {
        self.read_result(split)
            .song()
            .filter(|song| !song.destinations.is_empty())
            .map(|song| &song.display)
    }

    /// Gives the target position of Previous.
    #[must_use]
    pub fn previous(&self, position: f64) -> f64 {
        let index = self.ranges.partition_point(|range| range.start <= position);
        let Some(current) = index.checked_sub(1) else {
            return 0.0;
        };
        let start = self.ranges[current].start;
        if position > start + RESTART_THRESHOLD_SECONDS {
            start
        } else {
            current.checked_sub(1).map_or(0.0, |i| self.ranges[i].start)
        }
    }

    /// Gives the start of the next song in the episode, or `None` for the next
    /// item of the queue. A song that starts at or after a known duration does
    /// not count.
    #[must_use]
    pub fn next(&self, position: f64, duration: Option<f64>) -> Option<f64> {
        let position = position + START_TOLERANCE_SECONDS;
        let index = self.ranges.partition_point(|range| range.start <= position);
        self.ranges
            .get(index)
            .map(|range| range.start)
            .filter(|&start| known_duration(duration).is_none_or(|duration| start < duration))
    }

    /// Gives the index in `songs` of the song whose navigation range has the
    /// position, or `None` before the first song.
    #[must_use]
    pub fn current_index(&self, position: f64) -> Option<usize> {
        let position = position + START_TOLERANCE_SECONDS;
        self.song_starts()
            .take_while(|&start| start <= position)
            .count()
            .checked_sub(1)
    }

    /// Gives the text of the button that opens the song list.
    #[must_use]
    pub fn button_text(&self, position: f64, language: Language) -> String {
        match self.current_index(position) {
            None => language.text(Message::PlayerSongs, &[]),
            Some(index) => language.text(
                Message::PlayerSongNumber,
                &[
                    ("number", Value::Count(count(index + 1))),
                    ("total", Value::Count(count(self.song_starts().count()))),
                ],
            ),
        }
    }

    /// Gives the position of each song mark as a part of the duration. With no
    /// known duration there are no marks.
    #[must_use]
    pub fn marks(&self, duration: Option<f64>) -> Vec<f64> {
        let Some(duration) = known_duration(duration) else {
            return Vec::new();
        };
        self.song_starts()
            .filter(|start| (0.0..duration).contains(start))
            .map(|start| start / duration)
            .collect()
    }

    /// The start of each row of `songs`. The splits are in the sequence of their
    /// starts.
    fn song_starts(&self) -> impl Iterator<Item = f64> {
        self.value
            .splits
            .iter()
            .filter(|split| matches!(split.target, EpisodeSplitTarget::Remote { .. }))
            .map(|split| split.start)
    }

    /// Gives one row for each remote split.
    #[must_use]
    pub fn songs(&self, language: Language) -> Vec<EpisodeSongRow> {
        self.value
            .splits
            .iter()
            .enumerate()
            .filter_map(|(split, row)| {
                if !matches!(row.target, EpisodeSplitTarget::Remote { .. }) {
                    return None;
                }
                let result = self.read_result(split);
                let display = result.song().map(|song| &song.display);
                let state = result.state();
                let is_title_unknown = display.is_none() && state == EpisodeSongState::Unknown;
                Some(EpisodeSongRow {
                    split,
                    start: row.start,
                    title: if is_title_unknown {
                        Some(language.text(Message::RowUnknownSong, &[]))
                    } else {
                        display.map(|song| song.title.clone())
                    },
                    is_title_unknown,
                    artist: display.and_then(|song| song.artist.clone()),
                    image_url: display.and_then(|song| song.image_url.clone()),
                    state,
                })
            })
            .collect()
    }

    /// Gives the song ranges used by navigation and the counter.
    #[must_use]
    pub fn ranges(&self) -> &[EpisodeSongRange] {
        &self.ranges
    }

    /// Gives the automatic payment of a remote split.
    #[must_use]
    pub fn song_payment(&self, split: usize, play_id: &str) -> EpisodeSongPayment {
        let result = self.read_result(split);
        match result {
            ReadResult::Reading => EpisodeSongPayment::Reading,
            ReadResult::Failed => EpisodeSongPayment::Failed,
            ReadResult::Track(song) => {
                let Some(payload) = on_demand_payload(
                    &song.display.title,
                    &song.key.0,
                    &song.key.1,
                    Some(&song.feed_title),
                    play_id,
                    song.destinations.clone(),
                )
                .filter(|payload| payload.is_payable) else {
                    return EpisodeSongPayment::Unknown;
                };
                let show = self
                    .value
                    .feed_title
                    .as_deref()
                    .and_then(nonblank)
                    .map(|title| BoostShow {
                        title: title.into(),
                        source: BoostShowSource::Episode,
                    });
                EpisodeSongPayment::Known {
                    payload: self.with_episode_part(payload, self.value.splits[split].percentage),
                    show,
                }
            }
            ReadResult::Unknown | ReadResult::Redirect(_) => EpisodeSongPayment::Unknown,
        }
    }

    /// Gives the manual target, show and note for the position.
    ///
    /// When the app cannot pay a song or chapter, a manual boost pays only the show part
    /// (musicindex ADR 0114 R-AMOUNT-12). The app shows no Send button when there is no target.
    #[must_use]
    pub fn boost(&self, position: f64, play_id: &str, language: Language) -> EpisodeBoost {
        let Some(split) = self.payable_split(position) else {
            return ready(self.value.payload.clone(), "", None, None);
        };
        let split_value = &self.value.splits[split];
        match &split_value.target {
            EpisodeSplitTarget::Local { destinations } => self.manual_split_boost(
                destinations,
                100.0,
                play_id,
                language,
                Message::BoostUnpaidOwnRecipients,
            ),
            EpisodeSplitTarget::Remote { .. } => match self.song_payment(split, play_id) {
                EpisodeSongPayment::Reading => EpisodeBoost::Reading,
                EpisodeSongPayment::Failed => EpisodeBoost::Failed,
                EpisodeSongPayment::Unknown => self.manual_split_boost(
                    &[],
                    split_value.percentage,
                    play_id,
                    language,
                    Message::BoostUnknownEpisodeSong,
                ),
                EpisodeSongPayment::Known { payload, show } => {
                    let artist = self
                        .known_song(split)
                        .and_then(|song| song.artist.as_deref())
                        .unwrap_or_default();
                    ready(Some(payload), artist, show, None)
                }
            },
        }
    }

    fn manual_split_boost(
        &self,
        destinations: &[LiveValueDestination],
        percentage: f64,
        play_id: &str,
        language: Language,
        unpaid_note: Message,
    ) -> EpisodeBoost {
        let payload = on_demand_payload_with_episode_part(
            &self.value.title,
            &self.value.feed_guid,
            &self.value.item_guid,
            self.value.feed_title.as_deref(),
            play_id,
            destinations.to_vec(),
            Some(EpisodePart {
                song_percentage: percentage,
                destinations: self.value.destinations.clone(),
            }),
        )
        .filter(|payload| payload.is_payable);
        let note = destinations.is_empty().then(|| {
            let message = if payload.is_some() {
                unpaid_note
            } else {
                Message::BoostNothingToPay
            };
            language.text(message, &[])
        });
        ready(payload, "", None, note)
    }

    fn with_episode_part(
        &self,
        mut payload: LiveValuePayload,
        song_percentage: f64,
    ) -> LiveValuePayload {
        payload.episode_part = Some(EpisodePart {
            song_percentage,
            destinations: self.value.destinations.clone(),
        });
        payload
    }

    fn payable_split(&self, position: f64) -> Option<usize> {
        let index = self
            .value
            .splits
            .partition_point(|split| split.start <= position);
        index
            .checked_sub(1)
            .filter(|&i| self.ends[i].is_none_or(|end| position < end))
    }

    fn result_key(&self, split: usize) -> Option<&TrackKey> {
        let key = self.keys.get(split)?.as_ref()?;
        match self.reads.get(key) {
            Some(ReadResult::Redirect(key)) => Some(key),
            _ => Some(key),
        }
    }

    fn read_result(&self, split: usize) -> &ReadResult {
        self.result_key(split).map_or(&ReadResult::Unknown, |key| {
            self.reads.get(key).unwrap_or(&ReadResult::Reading)
        })
    }

    /// Applies an event and gives the requests or wake effects for the app.
    pub fn update(&mut self, event: EpisodeSongsEvent) -> Vec<ListEffect> {
        let mut effects = Vec::new();
        match event {
            EpisodeSongsEvent::NodeOptions { options } => self.options = options,
            EpisodeSongsEvent::Open if !self.opened => {
                self.opened = true;
                for key in self.keys.iter().flatten() {
                    enqueue(&mut self.reads, &mut self.queue, key);
                }
            }
            EpisodeSongsEvent::Open => {}
            EpisodeSongsEvent::Position { position } => {
                let split = self.payable_split(position);
                if split != self.last_split {
                    self.retry(split);
                }
                self.last_split = split;
            }
            EpisodeSongsEvent::SheetOpened { position } => self.retry(self.payable_split(position)),
            EpisodeSongsEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            } => {
                if let Some(active) = self.take_request(request) {
                    self.response(
                        active,
                        Response {
                            status,
                            retry_after: retry_after.as_deref(),
                            body: &body,
                            now_ms,
                        },
                        &mut effects,
                    );
                }
            }
            EpisodeSongsEvent::NetworkFailed { request } => {
                let Some(mut active) = self.take_request(request) else {
                    return effects;
                };
                self.requests.network_failed(&mut active.page, &mut effects);
                if active.page.waiting() {
                    self.active = Some(active);
                } else {
                    self.transport_failed.extend(active.keys.iter().cloned());
                    self.fail(active.keys);
                }
            }
            EpisodeSongsEvent::Clock { now_ms } => {
                self.requests
                    .clock(now_ms, self.active.is_some(), &mut effects);
            }
            EpisodeSongsEvent::AppResumed { now_ms } => {
                for key in std::mem::take(&mut self.transport_failed) {
                    self.reads.insert(key.clone(), ReadResult::Reading);
                    self.queue.push_back(key);
                }
                self.requests.resume(
                    now_ms,
                    self.active.is_some() || !self.queue.is_empty(),
                    &mut effects,
                );
            }
            EpisodeSongsEvent::AppPaused => self.requests.pause_app(),
        }
        self.send(&mut effects);
        effects
    }

    /// Reads each failed song again when the song of the split failed. The song
    /// of the split is the first one.
    fn retry(&mut self, split: Option<usize>) {
        let Some(first) =
            split.filter(|&i| self.read_result(i).state() == EpisodeSongState::Failed)
        else {
            return;
        };
        for i in std::iter::once(first).chain(0..self.keys.len()) {
            if let Some(key) = self.result_key(i).cloned()
                && matches!(self.reads.get(&key), Some(ReadResult::Failed))
            {
                self.transport_failed.retain(|failed| *failed != key);
                self.reads.insert(key.clone(), ReadResult::Reading);
                if i == first {
                    self.first = Some(key.clone());
                }
                self.queue.push_back(key);
            }
        }
    }

    fn take_request(&mut self, request: u64) -> Option<TrackRequest> {
        if self
            .active
            .as_ref()
            .is_some_and(|active| active.page.sending(request))
        {
            self.active.take()
        } else {
            None
        }
    }

    fn send(&mut self, effects: &mut Vec<ListEffect>) {
        if !self.requests.app_is_active() {
            return;
        }
        if self.active.is_none() && !self.queue.is_empty() {
            if let Some(first) = self.first.take()
                && let Some(index) = self.queue.iter().position(|key| *key == first)
            {
                self.queue.remove(index);
                self.queue.push_front(first);
            }
            let batch = self.options.track_batch && !self.batch_refused;
            let count = if batch { TRACK_BATCH_LIMIT } else { 1 }.min(self.queue.len());
            self.active = Some(TrackRequest {
                batch,
                keys: self.queue.drain(..count).collect(),
                page: PagedRequest::new(true),
            });
        }
        let Some(active) = &mut self.active else {
            return;
        };
        let query = [("include", "payment_routes".into())];
        if active.batch {
            send_track_batch(
                &mut self.requests,
                &mut active.page,
                &self.base_url,
                MediumGroup::Music,
                active.keys.iter(),
                &query,
                effects,
            );
        } else if let Some((feed, item)) = active.keys.first() {
            self.requests.send(
                &mut active.page,
                |_| url(&self.base_url, &track_path(feed, item), &query),
                effects,
            );
        }
    }

    fn response(
        &mut self,
        mut active: TrackRequest,
        response: Response<'_>,
        effects: &mut Vec<ListEffect>,
    ) {
        if response.status == 429 {
            self.requests
                .rate_limited(&mut active.page, response, effects);
            if active.page.waiting() {
                self.active = Some(active);
            } else {
                self.fail(active.keys);
            }
        } else if active.batch {
            if track_batch_refused(response.status) {
                self.batch_refused = true;
                for key in active.keys.into_iter().rev() {
                    self.queue.push_front(key);
                }
            } else if let Some(rows) = read_track_batch(
                &mut self.requests,
                &mut active.page,
                response,
                active.keys.iter(),
                effects,
            ) {
                for (key, row) in active.keys.into_iter().zip(rows) {
                    let result = match row.track {
                        Some(track) => ReadResult::from_track(&key, track),
                        None => ReadResult::missing(&key, row.superseded_by),
                    };
                    self.finish(key, result);
                }
            } else {
                self.fail(active.keys);
            }
        } else if let Some(key) = active.keys.pop() {
            let result = ReadResult::single(&key, response);
            self.finish(key, result);
        }
    }

    fn finish(&mut self, key: TrackKey, result: ReadResult) {
        if let ReadResult::Redirect(next) = &result
            && self.keys.iter().flatten().any(|original| original == &key)
        {
            enqueue(&mut self.reads, &mut self.queue, next);
        }
        self.reads.insert(key, result);
    }

    fn fail(&mut self, keys: Vec<TrackKey>) {
        for key in keys {
            self.reads.insert(key, ReadResult::Failed);
        }
    }
}

fn enqueue(
    reads: &mut HashMap<TrackKey, ReadResult>,
    queue: &mut VecDeque<TrackKey>,
    key: &TrackKey,
) {
    reads.entry(key.clone()).or_insert_with(|| {
        queue.push_back(key.clone());
        ReadResult::Reading
    });
}

fn count(value: usize) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

fn known_duration(duration: Option<f64>) -> Option<f64> {
    duration.filter(|duration| duration.is_finite() && *duration > 0.0)
}

fn readable_key(feed: &str, item: &str) -> Option<TrackKey> {
    (!feed.trim().is_empty()
        && !item.trim().is_empty()
        && !is_private_key(feed)
        && !is_private_key(item))
    .then(|| (feed.into(), item.into()))
}

fn payable_end(split: &EpisodeSplit, next: Option<&EpisodeSplit>) -> Option<f64> {
    let duration_end = split
        .duration
        .map(|duration| split.start + duration.max(0.0));
    match (duration_end, next) {
        (Some(end), Some(next)) => Some(end.min(next.start)),
        (None, Some(next)) => Some(next.start),
        (end, None) => end,
    }
}

fn ready(
    payload: Option<LiveValuePayload>,
    artist: &str,
    show: Option<BoostShow>,
    note: Option<String>,
) -> EpisodeBoost {
    let target = payload
        .filter(|p| p.is_payable)
        .map(|payload| ManualBoostTarget::OnDemand {
            title: payload.title.clone(),
            artist: artist.into(),
            payload,
        });
    EpisodeBoost::Ready { target, show, note }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resume_queues_transport_failures_once() {
        let mut songs = EpisodeSongs::new(
            "https://node.example",
            TrackValue {
                title: "Episode".into(),
                feed_guid: "show".into(),
                item_guid: "episode".into(),
                feed_title: None,
                play_id: "play".into(),
                destinations: vec![],
                payload: None,
                has_songs: Some(true),
                splits: ["transport", "answer", "manual"]
                    .into_iter()
                    .enumerate()
                    .map(|(index, track)| EpisodeSplit {
                        start: [0.0, 10.0, 20.0][index],
                        duration: Some(10.0),
                        percentage: 100.0,
                        target: EpisodeSplitTarget::Remote {
                            feed_guid: "album".into(),
                            item_guid: track.into(),
                        },
                    })
                    .collect(),
            },
        )
        .unwrap();
        let send = |request, track| ListEffect::Send {
            request,
            url: format!(
                "https://node.example/v1/feeds/album/tracks/{track}?include=payment_routes"
            ),
            body: None,
        };
        let answer = |request| EpisodeSongsEvent::Response {
            request,
            status: 500,
            retry_after: None,
            body: vec![],
            now_ms: 2,
        };
        let fail = |request| EpisodeSongsEvent::NetworkFailed { request };
        let resume = EpisodeSongsEvent::AppResumed { now_ms: 1 };

        assert_eq!(
            songs.update(EpisodeSongsEvent::Open),
            [send(1, "transport")]
        );
        assert_eq!(songs.update(fail(1)), [send(2, "transport")]);
        assert_eq!(songs.update(fail(2)), [send(3, "answer")]);
        assert_eq!(songs.update(answer(3)), [send(4, "manual")]);
        assert_eq!(songs.update(fail(4)), [send(5, "manual")]);

        assert_eq!(songs.update(resume.clone()), [] as [ListEffect; 0]);
        assert_eq!(songs.update(resume.clone()), [] as [ListEffect; 0]);
        assert_eq!(songs.read_result(0).state(), EpisodeSongState::Reading);
        assert_eq!(songs.read_result(1).state(), EpisodeSongState::Failed);

        assert_eq!(songs.update(fail(5)), [send(6, "transport")]);
        assert_eq!(songs.update(fail(6)), [send(7, "transport")]);
        assert_eq!(songs.update(fail(7)), [] as [ListEffect; 0]);
        assert_eq!(
            songs.update(EpisodeSongsEvent::Position { position: 20.0 }),
            [send(8, "manual")]
        );
        assert_eq!(songs.transport_failed, [] as [TrackKey; 0]);
        assert_eq!(songs.update(resume), [] as [ListEffect; 0]);
        assert_eq!(songs.update(answer(8)), [send(9, "transport")]);
        assert_eq!(songs.update(answer(9)), [send(10, "answer")]);
        assert_eq!(songs.update(answer(10)), [] as [ListEffect; 0]);
    }
}

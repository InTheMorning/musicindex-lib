//! Station candidates and chapter changes (Rainbrook ADR 0047 and ADR 0024).
use musicindex_relay_client::track_display::TrackDisplay;
use musicindex_stream::icy_sync::normalize;

/// A candidate that reached its end
#[derive(Clone, Debug, PartialEq)]
pub struct BoostCompleted {
    /// The text of the completed candidate, as received.
    pub icy_text: String,
    /// The newest selected relay track.
    pub track: Option<TrackDisplay>,
    /// The counted audio time in seconds.
    pub played_seconds: f64,
    /// The station scope value when the candidate started.
    pub in_scope: bool,
}
/// The candidate that supplies the heart state
#[derive(Clone, Debug, PartialEq)]
pub struct BoostRunning {
    /// The identifier supplied by the app or the trigger.
    pub id: String,
    /// The newest selected relay track.
    pub track: Option<TrackDisplay>,
    /// The audio time when the candidate started.
    pub start_time: f64,
    /// The station scope value when the candidate started.
    pub in_scope: bool,
}
impl BoostRunning {
    /// Gives the elapsed audio time, with a minimum of zero
    #[must_use]
    pub fn played_seconds(&self, time: f64) -> f64 {
        (time - self.start_time).max(0.0)
    }
}
#[derive(Clone, Debug, PartialEq)]
struct Candidate {
    icy_text: String,
    running: BoostRunning,
}
impl Candidate {
    fn completed(&self, time: f64) -> BoostCompleted {
        BoostCompleted {
            icy_text: self.icy_text.clone(),
            track: self.running.track.clone(),
            played_seconds: time - self.running.start_time,
            in_scope: self.running.in_scope,
        }
    }
}
/// The trigger that the app updates with texts and selected tracks
#[derive(Clone, Debug, PartialEq)]
pub struct BoostTrigger {
    /// The scope setting for each new candidate.
    pub stations_and_live_items: bool,
    present_icy_text: Option<String>,
    present_text: Option<String>,
    previous_text: Option<String>,
    present_block: Option<String>,
    previous_block: Option<String>,
    present_song_line: Option<String>,
    previous_song_line: Option<String>,
    candidate: Option<Candidate>,
    next_candidate: u64,
}
impl Default for BoostTrigger {
    fn default() -> Self {
        Self {
            stations_and_live_items: true,
            present_icy_text: None,
            present_text: None,
            previous_text: None,
            present_block: None,
            previous_block: None,
            present_song_line: None,
            previous_song_line: None,
            candidate: None,
            next_candidate: 1,
        }
    }
}
impl BoostTrigger {
    /// Makes a trigger with station scope on
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Gives the running candidate, if one exists
    #[must_use]
    pub fn running(&self) -> Option<BoostRunning> {
        self.candidate.as_ref().map(|v| v.running.clone())
    }
    fn start(&mut self, text: &str, track: Option<TrackDisplay>, time: f64) {
        self.candidate = Some(Candidate {
            icy_text: text.into(),
            running: BoostRunning {
                id: format!("candidate-{}", self.next_candidate),
                track,
                start_time: time,
                in_scope: self.stations_and_live_items,
            },
        });
        self.next_candidate += 1;
    }
    /// Applies one ICY text or Socket.IO song key
    pub fn receive_text(
        &mut self,
        text: &str,
        track: Option<TrackDisplay>,
        time: f64,
    ) -> Option<BoostCompleted> {
        let track = track.filter(|track| track.kind.is_none());
        let normalized = normalize(text);
        let block = track
            .as_ref()
            .and_then(|t| t.value.as_ref())
            .map(|v| v.block_guid.clone());
        if self.present_text.is_none() {
            self.present_icy_text = Some(text.into());
            self.present_text = Some(normalized);
            self.present_block = block;
            self.present_song_line = song_line(track.as_ref());
            return None;
        }
        if self.present_text.as_ref() == Some(&normalized) {
            return None;
        }
        if self.candidate.is_some() && self.previous_text.as_ref() == Some(&normalized) {
            let real_switch = self
                .previous_block
                .as_ref()
                .zip(block.as_ref())
                .is_some_and(|(a, b)| a != b);
            if !real_switch {
                self.previous_text = self.present_text.take();
                self.present_text = Some(normalized);
                self.present_icy_text = Some(text.into());
                std::mem::swap(&mut self.previous_block, &mut self.present_block);
                std::mem::swap(&mut self.previous_song_line, &mut self.present_song_line);
                self.candidate = None;
                return None;
            }
        }
        let completed = self.candidate.as_ref().map(|c| c.completed(time));
        self.previous_text = self.present_text.take();
        self.previous_block = self.present_block.take();
        self.previous_song_line = self.present_song_line.take();
        self.present_text = Some(normalized.clone());
        self.present_icy_text = Some(text.into());
        self.present_block = block;
        self.present_song_line = song_line(track.as_ref());
        self.candidate = None;
        if !normalized.is_empty() {
            self.start(text, track, time);
        }
        completed
    }
    /// Applies the selected track and completes an earlier chapter when applicable
    pub fn selected_track(
        &mut self,
        track: Option<TrackDisplay>,
        time: f64,
    ) -> Option<BoostCompleted> {
        let track = track.filter(|track| track.kind.is_none())?;
        let mut completed = None;
        if let Some(value) = &track.value {
            let line = song_line(Some(&track));
            if line.is_some()
                && self.present_text.as_ref().is_some_and(|t| !t.is_empty())
                && self
                    .present_block
                    .as_ref()
                    .is_some_and(|b| *b != value.block_guid)
                && line == self.present_song_line
            {
                completed = self.candidate.as_ref().map(|c| c.completed(time));
                if let Some(text) = self.present_icy_text.clone() {
                    self.start(&text, Some(track.clone()), time);
                }
            }
            self.present_block = Some(value.block_guid.clone());
            self.present_song_line = line;
        }
        if let Some(candidate) = &mut self.candidate {
            candidate.running.track = Some(track);
        }
        completed
    }
    /// Drops the candidate and starts a new session without resetting its counter
    pub fn end_session(&mut self) {
        let next = self.next_candidate;
        let scope = self.stations_and_live_items;
        *self = Self::default();
        self.next_candidate = next;
        self.stations_and_live_items = scope;
    }
}
fn song_line(track: Option<&TrackDisplay>) -> Option<String> {
    let track = track?;
    track.value.as_ref()?;
    track.song_line.as_deref().map(normalize)
}

//! Value payloads paired with heard audio (Rainbrook ADR 0047).
use musicindex_relay_client::{
    live_value::{LiveValuePayload, PayloadKind},
    track_display::TrackDisplay,
};
use musicindex_stream::icy_sync::{key, normalize};

/// The maximum number of stored payloads
pub const CAPACITY: usize = 8;
#[derive(Clone, Debug, PartialEq)]
struct Waiting {
    block_guid: String,
    is_dead_block: bool,
    audio_at: f64,
    live_at: f64,
}
/// The payload list and the audio state
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoostPairing {
    payloads: Vec<LiveValuePayload>,
    waiting: Vec<Waiting>,
    heard_newest: Option<String>,
    heard_is_dead_block: bool,
}
impl BoostPairing {
    /// The maximum number of stored payloads
    pub const CAPACITY: usize = CAPACITY;
    /// Makes an empty pairing
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Adds or replaces a payload and retains the first time of a repeat
    pub fn receive(
        &mut self,
        payload: LiveValuePayload,
        audio_at: Option<f64>,
        live_at: Option<f64>,
    ) {
        self.payloads.retain(|p| p.block_guid != payload.block_guid);
        self.payloads.insert(0, payload.clone());
        self.payloads.truncate(CAPACITY);
        let Some(audio_at) = audio_at else {
            self.waiting.clear();
            self.heard_newest = Some(payload.block_guid);
            self.heard_is_dead_block = payload.is_dead_block;
            return;
        };
        let last = self
            .waiting
            .last()
            .map(|w| &w.block_guid)
            .or(self.heard_newest.as_ref());
        if last == Some(&payload.block_guid) {
            return;
        }
        self.waiting.push(Waiting {
            block_guid: payload.block_guid,
            is_dead_block: payload.is_dead_block,
            audio_at,
            live_at: live_at.unwrap_or(audio_at),
        });
    }
    /// Hears all payloads through the last payload whose audio time has arrived
    pub fn hear(&mut self, now: f64) {
        if let Some(last) = self.waiting.iter().rposition(|w| w.audio_at <= now) {
            self.heard_newest = Some(self.waiting[last].block_guid.clone());
            self.heard_is_dead_block = self.waiting[last].is_dead_block;
            self.waiting.drain(..=last);
        }
    }
    /// Clears the heard dead block after a seek
    pub fn position_jumped(&mut self) {
        self.heard_is_dead_block = false;
    }
    /// Moves each waiting payload to its live time after a pause
    pub fn position_lost(&mut self) {
        for w in &mut self.waiting {
            w.audio_at = w.live_at;
        }
    }
    /// Gives the earliest waiting audio time
    #[must_use]
    pub fn next_audio_time(&self) -> Option<f64> {
        self.waiting.iter().map(|w| w.audio_at).reduce(f64::min)
    }
    /// States if the newest heard payload is a dead block
    #[must_use]
    pub fn dead_block_is_heard(&self) -> bool {
        self.heard_is_dead_block
    }
    /// Gives a manual target only while the song value has not ended
    #[must_use]
    pub fn manual_payload(
        &self,
        track: &TrackDisplay,
        value_ended: bool,
    ) -> Option<LiveValuePayload> {
        if value_ended || self.heard_is_dead_block {
            None
        } else {
            self.payload(track)
        }
    }
    /// Gives the payload for the player lines while the track value is active.
    #[must_use]
    pub fn song_payload(
        &self,
        track: &TrackDisplay,
        value_ended: bool,
    ) -> Option<LiveValuePayload> {
        if value_ended {
            return None;
        }
        let payload = if let Some(value) = &track.value {
            self.payloads
                .iter()
                .find(|payload| payload.block_guid == value.block_guid)
        } else if track.kind.is_some() {
            return None;
        } else {
            let text = key(track);
            self.payloads
                .iter()
                .find(|payload| normalize(&payload.title) == text)
        }?;
        if self.heard_is_dead_block
            && !(self.heard_newest.as_ref() == Some(&payload.block_guid)
                && payload.kind() == PayloadKind::Song
                && payload
                    .feed_guid
                    .as_deref()
                    .is_some_and(|guid| !guid.is_empty()))
        {
            return None;
        }
        Some(payload.clone())
    }
    /// Removes each payload and audio state
    pub fn clear(&mut self) {
        *self = Self::default();
    }
    /// Finds a payable payload by block GUID or song key
    ///
    /// A spoken part requires a block GUID. A song with no block GUID uses its key.
    /// The key is the song line, or else "artist - title".
    #[must_use]
    pub fn payload(&self, track: &TrackDisplay) -> Option<LiveValuePayload> {
        if let Some(value) = &track.value {
            return self
                .payloads
                .iter()
                .find(|p| p.block_guid == value.block_guid)
                .filter(|p| p.is_payable)
                .cloned();
        }
        if track.kind.is_some() {
            return None;
        }
        let text = key(track);
        self.payloads
            .iter()
            .find(|p| p.is_payable && normalize(&p.title) == text)
            .cloned()
    }
}

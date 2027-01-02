//! The relay display session (Rainbrook ADR 0008, 0011, 0018 and 0028 rule 13).
//!
//! The app runs each wait on its audio clock and returns the wait identifier.
//! Dropping the session ends one playback. A canceled wait can no longer change the view.
//!
//! # Examples
//!
//! ```
//! use musicindex_relay_client::event::parse_relay_event;
//! use musicindex_stream::display_session::{DisplaySession, DisplayEvent};
//!
//! let event = parse_relay_event("https://relay.example/v1/liveitems/demo")?;
//! let mut session = DisplaySession::new(Some(event));
//! assert!(!session.update(DisplayEvent::Fire { id: 99 }).changed);
//! assert!(session.view("Radio Test").shown.is_none());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use crate::{
    icy_sync::{HeldValueEnd, IcySync},
    icy_title::IcyText,
    track_lines::TrackLines,
};
use musicindex_relay_client::{
    display_timing::display_delay_milliseconds,
    event::{RelayEvent, artwork_url},
    event_stream::{EventStreamStatus, EventStreamStopReason, EventStreamUpdate},
    track_display::{Artwork, TrackDisplay, decode_track_display},
};

/// One input of the display session
#[derive(Clone, Debug, PartialEq)]
pub enum DisplayEvent {
    /// A relay update and the buffered audio duration
    Relay {
        update: EventStreamUpdate,
        buffered_ahead_seconds: f64,
    },
    /// The metadata at its audio play time
    IcyText(IcyText),
    /// A wait that reached its audio play time
    Fire { id: u64 },
    /// The player started the alternate stream (Rainbrook ADR 0017 §The fallback)
    ///
    /// This clears the ICY text and the timed song.
    /// The selected spoken part, relay states and waits stay.
    /// A wait that fires after this event sets the timed track.
    AlternateStream,
    /// The playback got a new relay event, or lost it (Rainbrook ADR 0011 and ADR 0036)
    ///
    /// The session keeps the ICY state. The relay states, the relay track, the timed track and
    /// each wait go, as in Swift `TrackInfoModel.applyEvent`.
    EventChanged { event: Option<RelayEvent> },
}
/// One wait for the app
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayWait {
    /// The wait identifier
    pub id: u64,
    /// The wait duration on the audio clock
    pub milliseconds: u64,
}
/// The result of one update
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayResult {
    /// The new waits
    pub waits: Vec<DisplayWait>,
    /// Indicates a change to the shown track or spoken part target
    ///
    /// Removal of older relay states can also change the boost target.
    pub changed: bool,
}
/// The track shown before the app applies its overlays
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownTrack {
    /// The artist
    pub artist: Option<String>,
    /// The title
    pub title: String,
    /// The artwork URL
    pub artwork_url: Option<String>,
}
/// The complete display selection
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayView {
    /// The shown track
    pub shown: Option<ShownTrack>,
    /// True after the first ICY text
    pub has_icy: bool,
    /// The relay track for the boost selection
    pub relay_track: Option<TrackDisplay>,
    /// The selected lines before app overlays
    pub lines: Option<TrackLines>,
    /// True when the selected track value ended
    pub value_ended: bool,
}
#[derive(Clone, Debug)]
enum Pending {
    Track {
        track: Option<Box<TrackDisplay>>,
        sequence: u64,
        keep_on_first_icy: bool,
        held_value_end: Option<HeldValueEnd>,
    },
    ValueEnd(HeldValueEnd),
}
/// The relay display state of one playback
#[derive(Clone, Debug)]
pub struct DisplaySession {
    event: Option<RelayEvent>,
    sync: IcySync,
    timed: Option<TrackDisplay>,
    unnamed_sequence: Option<u64>,
    pending: Vec<(u64, Pending)>,
    next_id: u64,
}
impl DisplaySession {
    /// Starts the display session of one playback
    ///
    /// With no relay event, the lines come from the ICY text, and no artwork URL comes from a relay.
    #[must_use]
    pub fn new(event: Option<RelayEvent>) -> Self {
        Self {
            event,
            sync: IcySync::new(),
            timed: None,
            unnamed_sequence: None,
            pending: Vec::new(),
            next_id: 0,
        }
    }
    fn wait(&mut self, pending: Pending, milliseconds: u64) -> DisplayWait {
        self.next_id = self.next_id.wrapping_add(1);
        self.pending.push((self.next_id, pending));
        DisplayWait {
            id: self.next_id,
            milliseconds,
        }
    }

    fn part_selected_or_pending(&self) -> bool {
        is_part(self.timed.as_ref())
            || self.pending.iter().any(|(_, pending)| {
                matches!(pending, Pending::Track { track, .. } if is_part(track.as_deref()))
            })
    }

    /// Removes the states that are older than a part or an unnamed state. Gives true when the removal applies now.
    fn remove_older_states(&mut self, track: Option<&TrackDisplay>, sequence: u64) -> bool {
        if is_part(track) || (is_unnamed(track) && self.sync.has_icy()) {
            self.sync.remove_before(sequence)
        } else {
            if is_unnamed(track) {
                self.unnamed_sequence = self.unnamed_sequence.max(Some(sequence));
            }
            false
        }
    }

    fn apply_track(&mut self, track: Option<TrackDisplay>, sequence: u64) -> bool {
        let states_removed = self.remove_older_states(track.as_ref(), sequence);
        self.timed = track;
        states_removed
    }

    fn receive_snapshot(&mut self, track: Option<TrackDisplay>) -> bool {
        let applies = !self.sync.has_icy()
            || is_part(track.as_ref())
            || is_unnamed(track.as_ref())
            || self.part_selected_or_pending();
        self.sync.receive(track.clone(), false);
        if !applies {
            return false;
        }
        let sequence = self.sync.receive_sequence();
        let states_removed = self.drop_tracks_before(sequence);
        if !self.sync.has_icy() {
            self.pending.clear();
        }
        self.apply_track(track, sequence) || states_removed
    }

    /// Adds a state of the history. The snapshot is newer than each replay, so a replay selects no timed track.
    fn receive_replay(&mut self, track: Option<&TrackDisplay>) -> bool {
        self.sync.receive(track.cloned(), false);
        let sequence = self.sync.receive_sequence();
        if is_part(self.timed.as_ref()) {
            // The part of the snapshot is newer than this state.
            return self.sync.remove_before(sequence + 1);
        }
        self.remove_older_states(track, sequence)
    }

    /// Removes the waits for a track that are older than the sequence number.
    ///
    /// The play time of such a wait is in the past. Thus its value end applies now, and a part that did not show also
    /// removes the older states. Gives true when states went.
    fn drop_tracks_before(&mut self, sequence: u64) -> bool {
        let mut states_removed = false;
        for (id, pending) in std::mem::take(&mut self.pending) {
            match pending {
                Pending::Track {
                    track,
                    sequence: earlier,
                    held_value_end,
                    ..
                } if earlier < sequence => {
                    if let Some(held) = held_value_end {
                        self.sync.release_value_end(&held);
                    }
                    states_removed |= self.remove_older_states(track.as_deref(), earlier);
                }
                pending => self.pending.push((id, pending)),
            }
        }
        states_removed
    }

    fn receive_event(
        &mut self,
        track: Option<TrackDisplay>,
        buffered_ahead_seconds: f64,
    ) -> Option<DisplayWait> {
        let has_icy = self.sync.has_icy();
        let timed_transition = is_part(track.as_ref())
            || is_unnamed(track.as_ref())
            || self.part_selected_or_pending();
        let held = self.sync.receive(track.clone(), has_icy);
        let pending = if timed_transition || !has_icy {
            Pending::Track {
                track: track.map(Box::new),
                sequence: self.sync.receive_sequence(),
                keep_on_first_icy: timed_transition,
                held_value_end: held,
            }
        } else {
            Pending::ValueEnd(held?)
        };
        Some(self.wait(pending, display_delay_milliseconds(buffered_ahead_seconds)))
    }

    fn fire(&mut self, id: u64) -> bool {
        let Some(index) = self
            .pending
            .iter()
            .position(|(pending_id, _)| *pending_id == id)
        else {
            return false;
        };
        match self.pending.remove(index).1 {
            Pending::Track {
                track,
                sequence,
                held_value_end,
                ..
            } => {
                let dropped = self.drop_tracks_before(sequence);
                let states_removed = self.apply_track(track.map(|track| *track), sequence);
                if let Some(held) = held_value_end {
                    self.sync.release_value_end(&held);
                }
                states_removed || dropped
            }
            Pending::ValueEnd(held) => {
                self.sync.release_value_end(&held);
                false
            }
        }
    }

    /// Applies one input and gives new waits
    pub fn update(&mut self, event: DisplayEvent) -> DisplayResult {
        let before = self.view("");
        let mut states_removed = false;
        let mut waits = Vec::new();
        match event {
            DisplayEvent::Relay {
                update,
                buffered_ahead_seconds,
            } => match update {
                EventStreamUpdate::Snapshot(body) => {
                    if let Ok(track) = decode_track_display(&body) {
                        states_removed = self.receive_snapshot(track);
                    }
                }
                EventStreamUpdate::Event(event) => {
                    if let Ok(track) = decode_track_display(event.data.as_bytes()) {
                        waits.extend(self.receive_event(track, buffered_ahead_seconds));
                    }
                }
                EventStreamUpdate::Replay(event) => {
                    if let Ok(track) = decode_track_display(event.data.as_bytes()) {
                        states_removed = self.receive_replay(track.as_ref());
                    }
                }
                EventStreamUpdate::Status(status) => match status {
                    EventStreamStatus::Stopped(
                        EventStreamStopReason::NotFound | EventStreamStopReason::NotReserved,
                    ) => {
                        self.pending.clear();
                        self.sync.clear_states();
                        self.timed = None;
                        self.unnamed_sequence = None;
                    }
                    EventStreamStatus::Waiting { .. } if !self.sync.has_icy() => {
                        states_removed = self.drop_tracks_before(u64::MAX);
                        self.pending.clear();
                        self.timed = None;
                    }
                    _ => {}
                },
            },
            DisplayEvent::IcyText(text) => {
                let first = !self.sync.has_icy();
                self.sync.receive_icy_text(text);
                if first {
                    self.pending.retain(|(_, pending)| {
                        matches!(
                            pending,
                            Pending::Track {
                                keep_on_first_icy: true,
                                ..
                            }
                        )
                    });
                    if let Some(sequence) = self.unnamed_sequence.take() {
                        states_removed = self.sync.remove_before(sequence);
                    }
                }
            }
            DisplayEvent::AlternateStream => {
                self.sync.reset_icy();
                if !is_part(self.timed.as_ref()) {
                    self.timed = None;
                }
            }
            DisplayEvent::EventChanged { event } => {
                self.event = event;
                self.pending.clear();
                self.sync.clear_states();
                self.timed = None;
                self.unnamed_sequence = None;
            }
            DisplayEvent::Fire { id } => {
                states_removed = self.fire(id);
            }
        }
        let after = self.view("");
        let target_changed = before.relay_track != after.relay_track
            && (is_part(before.relay_track.as_ref())
                || is_part(after.relay_track.as_ref())
                || states_removed);
        DisplayResult {
            waits,
            changed: before.shown != after.shown || target_changed,
        }
    }

    /// Gives the complete selection with the supplied fallback title.
    /// If there is no track, `lines` and `shown` are `None`.
    #[must_use]
    pub fn view(&self, fallback_title: &str) -> DisplayView {
        let relay = if is_part(self.timed.as_ref()) {
            self.timed.as_ref()
        } else {
            self.sync.track_without_icy(self.timed.as_ref())
        };
        let lines = TrackLines::select(relay, self.sync.icy_track(), fallback_title);
        let shown = lines.as_ref().map(|lines| ShownTrack {
            artist: lines.artist.clone(),
            title: lines.title.clone(),
            artwork_url: match &lines.artwork {
                Some(Artwork::Relay { sha256, .. }) => self
                    .event
                    .as_ref()
                    .and_then(|event| artwork_url(event, sha256)),
                Some(Artwork::Url { url }) => Some(url.clone()),
                None => None,
            },
        });
        DisplayView {
            shown,
            has_icy: self.sync.has_icy(),
            relay_track: relay.cloned(),
            lines,
            value_ended: self.sync.value_ended(relay),
        }
    }
}

fn is_part(track: Option<&TrackDisplay>) -> bool {
    track.is_some_and(|track| track.kind.is_some())
}

fn is_unnamed(track: Option<&TrackDisplay>) -> bool {
    track.is_some_and(|track| {
        track.kind.is_none()
            && track.artist.is_empty()
            && track.song_line.is_none()
            && track.play_id.is_none()
    })
}

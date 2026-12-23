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
    /// The ICY state and the timed track go. The list of relay states and each wait stay, as in Swift.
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
    /// True when the shown track changed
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
    Track(Box<Option<TrackDisplay>>),
    ValueEnd(HeldValueEnd),
}
/// The relay display state of one playback
#[derive(Clone, Debug)]
pub struct DisplaySession {
    event: Option<RelayEvent>,
    sync: IcySync,
    timed: Option<TrackDisplay>,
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
    /// Applies one input and gives new waits
    pub fn update(&mut self, event: DisplayEvent) -> DisplayResult {
        let before = self.shown_for_update();
        let mut waits = Vec::new();
        match event {
            DisplayEvent::Relay {
                update,
                buffered_ahead_seconds,
            } => match update {
                EventStreamUpdate::Snapshot(body) => {
                    if let Ok(track) = decode_track_display(&body) {
                        self.sync.receive(track.clone(), false);
                        if !self.sync.has_icy() {
                            self.pending.clear();
                            self.timed = track;
                        }
                    }
                }
                EventStreamUpdate::Event(event) => {
                    if let Ok(track) = decode_track_display(event.data.as_bytes()) {
                        let delay = display_delay_milliseconds(buffered_ahead_seconds);
                        let held = self.sync.receive(track.clone(), self.sync.has_icy());
                        if self.sync.has_icy() {
                            if let Some(held) = held {
                                waits.push(self.wait(Pending::ValueEnd(held), delay));
                            }
                        } else {
                            waits.push(self.wait(Pending::Track(Box::new(track)), delay));
                        }
                    }
                }
                EventStreamUpdate::Replay(event) => {
                    if let Ok(track) = decode_track_display(event.data.as_bytes()) {
                        self.sync.receive(track, false);
                    }
                }
                EventStreamUpdate::Status(status) => match status {
                    EventStreamStatus::Stopped(
                        EventStreamStopReason::NotFound | EventStreamStopReason::NotReserved,
                    ) => {
                        self.pending.clear();
                        self.sync.clear_states();
                        self.timed = None;
                    }
                    EventStreamStatus::Waiting { .. } if !self.sync.has_icy() => {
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
                    self.pending.clear();
                }
            }
            DisplayEvent::AlternateStream => {
                self.sync.reset_icy();
                self.timed = None;
            }
            DisplayEvent::EventChanged { event } => {
                self.event = event;
                self.pending.clear();
                self.sync.clear_states();
                self.timed = None;
            }
            DisplayEvent::Fire { id } => {
                if let Some(index) = self
                    .pending
                    .iter()
                    .position(|(pending_id, _)| *pending_id == id)
                {
                    let (_, pending) = self.pending.remove(index);
                    match pending {
                        Pending::Track(track) => {
                            // Swift removes earlier timed applies when a newer timed apply fires.
                            let mut at = 0;
                            self.pending.retain(|(_, p)| {
                                let keep = at >= index || !matches!(p, Pending::Track(_));
                                at += 1;
                                keep
                            });
                            self.timed = *track;
                        }
                        Pending::ValueEnd(held) => {
                            self.sync.release_value_end(&held);
                        }
                    }
                }
            }
        }
        DisplayResult {
            waits,
            changed: before != self.shown_for_update(),
        }
    }
    fn shown_for_update(&self) -> Option<ShownTrack> {
        self.view("").shown
    }

    /// Gives the complete selection with the supplied fallback title.
    /// If there is no track, `lines` and `shown` are `None`.
    #[must_use]
    pub fn view(&self, fallback_title: &str) -> DisplayView {
        let relay = self.sync.track_without_icy(self.timed.as_ref());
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

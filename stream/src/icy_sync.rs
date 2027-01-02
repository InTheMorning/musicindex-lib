//! The sync of the relay display states with the ICY text.
//!
//! - Rainbrook ADR 0011: display states are early, and the ICY text releases them.
//! - Rainbrook ADR 0024: the key of a state with a song line is that song line.
//! - Rainbrook ADR 0027: when the ICY text gives no match, the ID3 title alone can give the match.
//! - Rainbrook ADR 0028: a state with no value block after a state of the same key with a value
//!   block ends that value block.
//! - Rainbrook ADR 0030: on HLS, a segment frame with a play ID releases the held state with the
//!   same play ID.
//!
//! `IcySync` keeps a state and gives no commands, so it has no step function
//! (musicindex ADR 0121 R-IO-2).

use crate::icy_title::{self, IcyText, IcyTrack, SegmentFrame};
use crate::text;
use crate::track_lines::TrackLines;
use musicindex_relay_client::track_display::TrackDisplay;
use std::collections::{BTreeMap, BTreeSet};
use unicode_normalization::UnicodeNormalization;

/// The highest number of display states that the list keeps (Rainbrook ADR 0030 §The list).
pub const CAPACITY: usize = 8;
/// The minimum count of normalized ICY text characters for a prefix match.
pub const MINIMUM_PREFIX_CHARACTERS: usize = 8;

/// A value end that waits for the play time (Rainbrook ADR 0028 rule 13)
///
/// `IcySync::release_value_end` applies it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HeldValueEnd {
    /// The key of the state whose value block ended
    pub key: String,
    /// The number of the hold
    pub number: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ReceivedTrack {
    sequence: u64,
    track: TrackDisplay,
}

/// The display states and the ICY text that selects one of them
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct IcySync {
    has_icy: bool,
    relay_track: Option<ReceivedTrack>,
    icy_track: Option<IcyTrack>,
    /// The display states, newest first, with a maximum of `CAPACITY` states.
    states: Vec<ReceivedTrack>,
    receive_sequence: u64,
    /// The raw text of the last ICY text, or `None` before the first ICY text.
    icy_text: Option<String>,
    /// The ID3 title alone of the last ICY text (Rainbrook ADR 0027).
    icy_title_alone: Option<String>,
    /// The segment frame of the last ICY text (Rainbrook ADR 0030).
    segment_frame: Option<SegmentFrame>,
    /// True after the first segment frame with a play ID in this ICY session (Rainbrook ADR 0030
    /// rule 11).
    has_play_id_frame: bool,
    /// Rainbrook ADR 0028: the keys of the states whose value block ended. The publisher sends
    /// this during a jingle and between songs.
    value_ended_keys: BTreeSet<String>,
    /// The keys of the songs with a value that `remove_before` removed. A new state of the song with no value must
    /// not become a boost target again.
    removed_value_keys: BTreeSet<String>,
    /// Rainbrook ADR 0028 rule 13: the value ends that wait for the play time, with the number of
    /// each hold.
    held_value_ends: BTreeMap<String, u64>,
    next_hold_number: u64,
}

impl IcySync {
    /// Makes a sync with an empty list and no ICY text
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// True after the first ICY text, also an empty one
    #[must_use]
    pub fn has_icy(&self) -> bool {
        self.has_icy
    }

    /// The newest state whose key matches the ICY text, or `None`
    #[must_use]
    pub fn relay_track(&self) -> Option<&TrackDisplay> {
        self.relay_track.as_ref().map(|state| &state.track)
    }

    /// The parsed ICY text, or `None` for an empty text or before the first ICY text
    #[must_use]
    pub fn icy_track(&self) -> Option<&IcyTrack> {
        self.icy_track.as_ref()
    }

    /// Gives the selected lines with the fallback title if the relay title is empty.
    /// Gives `None` if there is no track.
    #[must_use]
    pub fn lines(&self, fallback_title: &str) -> Option<TrackLines> {
        TrackLines::select(self.relay_track(), self.icy_track.as_ref(), fallback_title)
    }

    /// The relay track of the screen, the boost model and the log
    ///
    /// After the first ICY text, the track that the ICY text selects. Before it, `timed_track`:
    /// the relay track of the timed apply (Rainbrook ADR 0008), which the screen shows.
    #[must_use]
    pub fn track_without_icy<'a>(
        &'a self,
        timed_track: Option<&'a TrackDisplay>,
    ) -> Option<&'a TrackDisplay> {
        if self.has_icy {
            self.relay_track()
        } else {
            timed_track
        }
    }

    /// True when the track has no value block and the value block of its key ended
    /// (Rainbrook ADR 0028)
    #[must_use]
    pub fn value_ended(&self, track: Option<&TrackDisplay>) -> bool {
        match track {
            Some(track) if track.kind.is_none() && track.value.is_none() => {
                let key = key(track);
                self.value_ended_keys.contains(&key) || self.removed_value_keys.contains(&key)
            }
            _ => false,
        }
    }

    /// Adds a display state from the snapshot or the stream, and selects again
    ///
    /// The list excludes spoken parts.
    /// With `hold_value_end`, the result is the held value end (Rainbrook ADR 0028 rule 13).
    /// The caller uses `release_value_end` at the play time of the audio.
    pub fn receive(
        &mut self,
        track: Option<TrackDisplay>,
        hold_value_end: bool,
    ) -> Option<HeldValueEnd> {
        self.receive_sequence += 1;
        let mut held = None;
        if let Some(track) = track.filter(|track| track.kind.is_none()) {
            let new_key = key(&track);
            if track.value.is_some() {
                self.value_ended_keys.remove(&new_key);
                self.removed_value_keys.remove(&new_key);
                self.held_value_ends.remove(&new_key);
            } else if self
                .states
                .iter()
                .find(|state| key(&state.track) == new_key)
                .is_some_and(|state| state.track.value.is_some())
            {
                // Rainbrook ADR 0030 rule 8: compare with the newest state of the key, because
                // the list can hold more than one.
                if hold_value_end {
                    self.next_hold_number = self.next_hold_number.wrapping_add(1);
                    self.held_value_ends
                        .insert(new_key.clone(), self.next_hold_number);
                    held = Some(HeldValueEnd {
                        key: new_key.clone(),
                        number: self.next_hold_number,
                    });
                } else {
                    self.value_ended_keys.insert(new_key.clone());
                }
            }
            // A state with an equal identity replaces the older state, at the front
            // (Rainbrook ADR 0030 §The list).
            let new_identity = identity(&track);
            self.states
                .retain(|state| identity(&state.track) != new_identity);
            self.states.insert(
                0,
                ReceivedTrack {
                    sequence: self.receive_sequence,
                    track,
                },
            );
            self.states.truncate(CAPACITY);
            self.keep_value_ends_of_states();
        }
        self.select();
        held
    }

    fn keep_value_ends_of_states(&mut self) {
        let kept_keys: BTreeSet<String> =
            self.states.iter().map(|state| key(&state.track)).collect();
        self.value_ended_keys.retain(|k| kept_keys.contains(k));
        self.held_value_ends.retain(|k, _| kept_keys.contains(k));
    }

    pub(crate) fn receive_sequence(&self) -> u64 {
        self.receive_sequence
    }

    /// Removes each state that the sync received before the sequence number, and selects again
    ///
    /// Gives true when a state went.
    pub(crate) fn remove_before(&mut self, sequence: u64) -> bool {
        let (kept, mut removed): (Vec<_>, Vec<_>) = std::mem::take(&mut self.states)
            .into_iter()
            .partition(|state| state.sequence >= sequence);
        self.states = kept;
        // Rainbrook ADR 0030 rule 9.2 must not keep a removed state. The list can have no copy of this state.
        removed.extend(
            self.relay_track
                .take_if(|selected| selected.sequence < sequence),
        );
        // A song whose value ended is also in this set, because a different ICY text clears the ended keys.
        let mut keys: BTreeSet<String> = removed
            .iter()
            .filter(|state| state.track.value.is_some())
            .map(|state| key(&state.track))
            .collect();
        keys.extend(self.value_ended_keys.iter().cloned());
        keys.extend(self.held_value_ends.keys().cloned());
        for state in &self.states {
            if state.track.value.is_some() {
                keys.remove(&key(&state.track));
            }
        }
        self.removed_value_keys.extend(keys);
        self.keep_value_ends_of_states();
        self.select();
        !removed.is_empty()
    }

    /// Applies a held value end, and gives true when the value end applies now
    ///
    /// Rainbrook ADR 0028 rule 13: a newer state of the key with a value block, a different ICY
    /// text, or a clear cancels the hold.
    pub fn release_value_end(&mut self, held: &HeldValueEnd) -> bool {
        if self.held_value_ends.get(&held.key) != Some(&held.number) {
            return false;
        }
        self.held_value_ends.remove(&held.key);
        self.value_ended_keys.insert(held.key.clone());
        true
    }

    /// Sets the ICY text of one metadata group, and selects again
    ///
    /// An empty text is a valid input. `title_alone` is the ID3 title alone when the text joins
    /// an artist and a title (Rainbrook ADR 0027). `segment_frame` is the `musicindex.hls/2`
    /// frame of the same group (Rainbrook ADR 0030).
    pub fn receive_icy_text(&mut self, icy: IcyText) {
        // Rainbrook ADR 0028: a different ICY text starts a new song, so the ended value blocks
        // of earlier songs are old.
        if let Some(old) = &self.icy_text
            && text::normalize(old) != text::normalize(&icy.text)
        {
            self.value_ended_keys.clear();
            self.held_value_ends.clear();
        }
        self.has_icy = true;
        self.icy_text = Some(icy.text);
        self.icy_title_alone = icy.title_alone;
        if icy
            .segment_frame
            .as_ref()
            .is_some_and(|frame| frame.play_id.is_some())
        {
            self.has_play_id_frame = true;
        }
        self.segment_frame = icy.segment_frame;
        self.select();
    }

    /// Removes all display states, and selects again. The ICY text stays.
    pub fn clear_states(&mut self) {
        self.states.clear();
        // Rainbrook ADR 0030 rule 12: a clear also ends the released state of rule 9.2.
        self.relay_track = None;
        self.removed_value_keys.clear();
        self.value_ended_keys.clear();
        self.held_value_ends.clear();
        self.select();
    }

    /// Starts a new ICY session (Rainbrook ADR 0017 §The fallback)
    ///
    /// After this call `has_icy` is false, and there is no ICY text and no selection. The list of
    /// display states stays.
    pub fn reset_icy(&mut self) {
        self.has_icy = false;
        self.icy_text = None;
        self.icy_title_alone = None;
        self.segment_frame = None;
        self.has_play_id_frame = false;
        self.select();
    }

    /// Selects the ICY track and the relay track from the list and the current ICY text.
    fn select(&mut self) {
        let normalized = match (&self.icy_text, self.has_icy) {
            (Some(icy_text), true) => text::normalize(icy_text),
            _ => String::new(),
        };
        if normalized.is_empty() {
            self.relay_track = None;
            self.icy_track = None;
            return;
        }
        self.icy_track = self.icy_text.as_deref().and_then(icy_title::parse);
        let frame_play_id = self
            .segment_frame
            .as_ref()
            .map(|frame| frame.play_id.as_deref());
        self.relay_track = match frame_play_id {
            Some(Some(play_id)) => self.frame_selection(Some(play_id), &normalized),
            // Rule 11: after the first frame of the session, a group with no frame uses rules
            // 9.2 and 9.3.
            None if self.has_play_id_frame => self.frame_selection(None, &normalized),
            _ => self.icy_match(&normalized, self.states.iter()),
        }
        .cloned();
    }

    /// Rainbrook ADR 0030 §The selection: rules 9.1 to 9.3. With no play ID, the selection starts
    /// at rule 9.2.
    fn frame_selection<'a>(
        &'a self,
        play_id: Option<&str>,
        normalized: &str,
    ) -> Option<&'a ReceivedTrack> {
        // Rule 9.1: the frame releases the held state with the same play ID.
        if let Some(play_id) = play_id
            && let Some(released) = self.states.iter().find(|state| {
                state
                    .track
                    .play_id
                    .as_deref()
                    .is_some_and(|id| text::canonical_eq(id, play_id))
            })
        {
            return Some(released);
        }
        // Rule 9.2: a frame that names no held state keeps a released state while the ICY text
        // names it. The newest state in the list with the same play ID replaces it.
        if let Some(present) = &self.relay_track
            && let Some(present_play_id) = &present.track.play_id
            && self
                .icy_match(normalized, std::iter::once(present))
                .is_some()
        {
            return Some(
                self.states
                    .iter()
                    .find(|state| {
                        state
                            .track
                            .play_id
                            .as_deref()
                            .is_some_and(|id| text::canonical_eq(id, present_play_id))
                    })
                    .unwrap_or(present),
            );
        }
        // Rule 9.3: else the ICY rule selects from the states with no play ID. A state with a
        // play ID waits for its frame.
        self.icy_match(
            normalized,
            self.states
                .iter()
                .filter(|state| state.track.play_id.is_none()),
        )
    }

    /// Rainbrook ADR 0011 and ADR 0027: the match of the ICY text, else the match of the ID3
    /// title alone.
    fn icy_match<'a>(
        &self,
        normalized: &str,
        states: impl Iterator<Item = &'a ReceivedTrack> + Clone,
    ) -> Option<&'a ReceivedTrack> {
        match_text(normalized, states.clone()).or_else(|| {
            let title = text::normalize(self.icy_title_alone.as_deref()?);
            if title.is_empty() {
                return None;
            }
            match_text(&title, states)
        })
    }
}

/// Finds the newest state whose key equals the ICY text, or else starts with it.
fn match_text<'a>(
    normalized: &str,
    states: impl Iterator<Item = &'a ReceivedTrack> + Clone,
) -> Option<&'a ReceivedTrack> {
    if let Some(exact) = states.clone().find(|state| key(&state.track) == normalized) {
        return Some(exact);
    }
    if text::character_count(normalized) < MINIMUM_PREFIX_CHARACTERS
        || !has_character_after_first_separator(normalized)
    {
        return None;
    }
    let mut states = states;
    states.find(|state| text::has_character_prefix(&key(&state.track), normalized))
}

/// True when the text has a minimum of one character after its first " - ".
fn has_character_after_first_separator(text: &str) -> bool {
    text.split_once(" - ")
        .is_some_and(|(_, after)| !after.is_empty())
}

/// Trims, changes each run of white space to one space, applies Unicode NFC and lowercases
#[must_use]
pub fn normalize(text: &str) -> String {
    text::normalize(text)
}

/// The identity of a state: the play ID when the state has one, else the key
///
/// Rainbrook ADR 0030 §The list: a state replaces an older state with an equal identity.
#[must_use]
pub fn identity(track: &TrackDisplay) -> String {
    match &track.play_id {
        Some(play_id) => format!("playId:{}", play_id.nfc().collect::<String>()),
        None => format!("key:{}", key(track)),
    }
}

/// The key of a state
///
/// Rainbrook ADR 0024: the normalized song line when the state has a song line. Else Rainbrook
/// ADR 0011: the normalized "artist - title".
#[must_use]
pub fn key(track: &TrackDisplay) -> String {
    match &track.song_line {
        Some(song_line) => text::normalize(song_line),
        None => text::normalize(&format!("{} - {}", track.artist, track.title)),
    }
}

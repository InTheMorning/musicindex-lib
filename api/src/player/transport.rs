//! Playback controls (Rainbrook ADR 0035).
//!
//! The source determines the commands, seek range and main control.
//! The app sends each command to its audio player.
//!
//! # Examples
//!
//! ```
//! use musicindex_api::player::{MainControl, PlaybackState, TransportSource};
//!
//! assert_eq!(TransportSource::Track.main_control(&PlaybackState::Playing), MainControl::Pause);
//! ```
use crate::MediumGroup;
use crate::url::is_private_key;
use musicindex_language::{Language, Message};
use serde::{Deserialize, Serialize};

/// The backward skip interval in seconds
pub const SKIP_BACKWARD_SECONDS: f64 = 15.0;
/// The forward skip interval of an episode with no songs, in seconds
pub const SKIP_FORWARD_SECONDS: f64 = 30.0;
/// The restart threshold in seconds
pub const RESTART_THRESHOLD_SECONDS: f64 = 3.0;

/// The playback state of the audio player
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PlaybackState {
    /// Playback stopped
    Stopped,
    /// The player connects
    Connecting,
    /// Audio plays
    Playing,
    /// Playback is paused
    Paused,
    /// The pause limit released the player (Rainbrook ADR 0053 §The pause limit).
    /// The relay rule treats it as stopped. The main control is Play, and the position stays.
    Released,
    /// Playback was interrupted
    Interrupted,
    /// Playback failed with a message
    Failed { message: String },
    /// The total drop limit ended.
    FailedAtDropLimit,
    /// The stall budget ended.
    FailedAtStallBudget,
}
impl PlaybackState {
    /// Gives the status text of the state
    #[must_use]
    pub fn status_text(&self, language: Language) -> Option<String> {
        match self {
            Self::Interrupted => Some(language.text(Message::PlayerInterrupted, &[])),
            Self::Failed { .. } | Self::FailedAtDropLimit | Self::FailedAtStallBudget => {
                Some(language.text(Message::PlayerCannotPlay, &[]))
            }
            _ => None,
        }
    }
    /// Gives true when the player can stop
    #[must_use]
    pub fn can_stop(&self) -> bool {
        matches!(
            self,
            Self::Connecting | Self::Playing | Self::Paused | Self::Interrupted
        )
    }
    /// Gives the failure message
    #[must_use]
    pub fn error_message(&self, language: Language) -> Option<String> {
        match self {
            Self::Failed { message } => Some(message.clone()),
            Self::FailedAtDropLimit => Some(super::drop_limit_message(language)),
            Self::FailedAtStallBudget => Some(super::stall_budget_message(language)),
            _ => None,
        }
    }
}

/// The source of the audio
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransportSource {
    /// An Icecast station
    IcecastStation,
    /// An HLS station
    HlsStation,
    /// A track of an album or a playlist
    Track,
    /// An episode with a minimum of one song
    EpisodeWithSongs,
    /// An episode with no songs
    Episode,
}
/// A command for the lock screen
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LockCommand {
    /// The play control
    Play,
    /// The pause control
    Pause,
    /// The stop control
    Stop,
    /// The play or pause command
    TogglePlayPause,
    /// The backward skip command
    SkipBackward,
    /// The forward skip command
    SkipForward,
    /// The next track command
    NextTrack,
    /// The previous track command
    PreviousTrack,
    /// The seek command
    ChangePlaybackPosition,
}
/// The previous and next actions
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PreviousNext {
    /// The previous and next queue tracks
    QueueTracks,
    /// The back control only
    BackOnly,
    /// The previous and next songs of the episode
    EpisodeSongs,
    /// Back [`SKIP_BACKWARD_SECONDS`] and forward [`SKIP_FORWARD_SECONDS`]
    SkipBackForward,
    /// No action or range
    None,
}
/// The seek range of the source
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeekRange {
    /// The item duration
    Item,
    /// The server seek window
    ServerWindow,
    /// No action or range
    None,
}
/// The main playback control
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MainControl {
    /// The play control
    Play,
    /// The pause control
    Pause,
    /// The stop control
    Stop,
}
impl TransportSource {
    /// Gives the source of an on-demand item (Rainbrook ADR 0035 §The sources).
    ///
    /// A private feed has the group `music` (musicindex ADR 0149 R-PODSEARCH-5),
    /// so its `private_medium` tells a track from an episode. Without a medium, a
    /// private item is an episode. An item of the node does not read
    /// `private_medium`. An episode with an unknown `has_songs` gives
    /// [`Self::Episode`], because the app has no song to go to.
    #[must_use]
    pub fn on_demand(
        feed_guid: &str,
        group: MediumGroup,
        private_medium: Option<&str>,
        has_songs: Option<bool>,
    ) -> Self {
        let is_track = group.is_music()
            && (!is_private_key(feed_guid)
                || private_medium.map(str::trim).is_some_and(|medium| {
                    medium.eq_ignore_ascii_case("music") || medium.eq_ignore_ascii_case("musicL")
                }));
        if is_track {
            Self::Track
        } else if has_songs == Some(true) {
            Self::EpisodeWithSongs
        } else {
            Self::Episode
        }
    }
    /// Gives true for an on-demand item, which needs no station
    #[must_use]
    pub fn is_on_demand(self) -> bool {
        matches!(self, Self::Track | Self::EpisodeWithSongs | Self::Episode)
    }
    /// Gives the commands in lock command order
    #[must_use]
    pub fn lock_commands(self) -> Vec<LockCommand> {
        use LockCommand::{
            ChangePlaybackPosition, NextTrack, Pause, Play, PreviousTrack, SkipBackward,
            SkipForward, Stop, TogglePlayPause,
        };
        match self {
            Self::IcecastStation => vec![Play, Pause, Stop, TogglePlayPause],
            Self::HlsStation => vec![Play, Pause, TogglePlayPause, SkipBackward],
            Self::Episode => vec![
                Play,
                Pause,
                TogglePlayPause,
                SkipBackward,
                SkipForward,
                ChangePlaybackPosition,
            ],
            Self::Track | Self::EpisodeWithSongs => vec![
                Play,
                Pause,
                TogglePlayPause,
                NextTrack,
                PreviousTrack,
                ChangePlaybackPosition,
            ],
        }
    }
    /// Gives the previous and next actions
    #[must_use]
    pub fn previous_next(self) -> PreviousNext {
        match self {
            Self::IcecastStation => PreviousNext::None,
            Self::HlsStation => PreviousNext::BackOnly,
            Self::Track => PreviousNext::QueueTracks,
            Self::EpisodeWithSongs => PreviousNext::EpisodeSongs,
            Self::Episode => PreviousNext::SkipBackForward,
        }
    }
    /// Gives the seek range
    #[must_use]
    pub fn seek_range(self) -> SeekRange {
        match self {
            Self::IcecastStation => SeekRange::None,
            Self::HlsStation => SeekRange::ServerWindow,
            Self::Track | Self::EpisodeWithSongs | Self::Episode => SeekRange::Item,
        }
    }
    /// Gives true for an HLS station
    #[must_use]
    pub fn has_window(self) -> bool {
        self == Self::HlsStation
    }
    /// Gives the main control for the state
    #[must_use]
    pub fn main_control(self, state: &PlaybackState) -> MainControl {
        if self == Self::IcecastStation {
            if state.can_stop() {
                MainControl::Stop
            } else {
                MainControl::Play
            }
        } else if matches!(state, PlaybackState::Connecting | PlaybackState::Playing) {
            MainControl::Pause
        } else {
            MainControl::Play
        }
    }
}

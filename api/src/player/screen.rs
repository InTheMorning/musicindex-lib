//! Player screen values (Rainbrook ADR 0014, 0021, 0035 and 0048 item 40).
//!
//! The app supplies its player state, position and seek window.
//! The result has no clock or timer.
//!
//! # Examples
//!
//! ```
//! use musicindex_api::player::{SeekRow, source_name};
//! use musicindex_language::Language;
//!
//! assert_eq!(SeekRow::new(65.0, 200.0, Language::En).elapsed, "1:05");
//! assert_eq!(source_name(None, None, None, "Rainbrook").title, "Rainbrook");
//! ```
use super::{MainControl, PlaybackState, SeekRange, TransportSource, play_time};
use crate::LiveTabRow;
use musicindex_language::{Language, Message, Value};
use musicindex_stream::hls_window::HlsWindow;
use serde::Serialize;

/// The status while the player waits for a network path
#[must_use]
pub fn waiting_for_network_status(language: Language) -> String {
    language.text(Message::PlayerWaitingForNetwork, &[])
}
/// The status when no station is saved
#[must_use]
pub fn no_station_status(language: Language) -> String {
    language.text(Message::PlayerNoStation, &[])
}
/// The inputs of one player screen
#[derive(Clone, Debug, PartialEq)]
pub struct PlayerScreenInput {
    /// The playback state
    pub state: PlaybackState,
    /// True when the app has a saved station
    pub has_saved_stream: bool,
    /// True while a connection attempt waits for a network path
    pub waiting_for_network: bool,
    /// The source of the audio
    pub source: TransportSource,
    /// The current HLS seek window
    pub window: Option<HlsWindow>,
    /// The play position in seconds
    pub position: Option<f64>,
    /// The item duration in seconds
    pub duration_seconds: Option<f64>,
}
/// The HLS window row
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WindowRow {
    /// The start of the seek window in seconds
    pub start: f64,
    /// The latest seek position in seconds
    pub latest_position: f64,
    /// The play position in seconds
    pub position: f64,
    /// The play position limited to the seek window
    pub bar_position: f64,
    /// The distance text when Go live shows
    pub behind_live: Option<String>,
    /// The spoken distance text when Go live shows
    pub spoken_behind_live: Option<String>,
    /// True when the distance exceeds the Go live threshold
    pub shows_go_live: bool,
}
/// The seek row of an on-demand item
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SeekRow {
    /// The elapsed time text
    pub elapsed: String,
    /// The remaining time text with a minus sign
    pub remaining: String,
    /// The spoken position and duration
    pub spoken_value: String,
    /// The position as a fraction of the duration
    pub fraction: f64,
}
impl SeekRow {
    /// Gives the row with valid times
    #[must_use]
    pub fn new(position: f64, duration_seconds: f64, language: Language) -> Self {
        let duration = if duration_seconds.is_finite() {
            duration_seconds.max(0.0)
        } else {
            0.0
        };
        let position = if position.is_finite() {
            position.clamp(0.0, duration)
        } else {
            0.0
        };
        Self {
            elapsed: play_time::text(position),
            remaining: format!("-{}", play_time::text(duration - position)),
            spoken_value: language.text(
                Message::PlayerSeekSpoken,
                &[
                    (
                        "position",
                        Value::Text(&play_time::spoken(position, language)),
                    ),
                    (
                        "duration",
                        Value::Text(&play_time::spoken(duration, language)),
                    ),
                ],
            ),
            fraction: if duration > 0.0 {
                position / duration
            } else {
                0.0
            },
        }
    }
}
/// The complete player screen value
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlayerScreenView {
    /// The status text, or none
    pub status: Option<String>,
    /// The main playback control
    pub control: MainControl,
    /// True when the main control is enabled
    pub is_control_enabled: bool,
    /// True when the connection control pulses
    pub is_connecting: bool,
    /// The HLS window row, or none
    pub window_row: Option<WindowRow>,
    /// The item seek row, or none
    pub seek_row: Option<SeekRow>,
}
/// Gives the player screen without changing state
#[must_use]
pub fn player_screen(input: &PlayerScreenInput, language: Language) -> PlayerScreenView {
    let control = input.source.main_control(&input.state);
    let has_source = input.has_saved_stream || input.source.is_on_demand();
    let status = if let Some(message) = input.state.error_message(language) {
        Some(message)
    } else if !has_source && !input.state.can_stop() {
        Some(no_station_status(language))
    } else if input.waiting_for_network && input.state == PlaybackState::Connecting {
        Some(waiting_for_network_status(language))
    } else {
        input.state.status_text(language)
    };
    let seek_row = input
        .duration_seconds
        .filter(|d| input.source.seek_range() == SeekRange::Item && d.is_finite() && *d > 0.0)
        .map(|d| SeekRow::new(input.position.unwrap_or(0.0), d, language));
    let window_row = if input.source.has_window()
        && input.state.can_stop()
        && input.state != PlaybackState::Interrupted
    {
        input
            .window
            .zip(input.position.filter(|p| p.is_finite()))
            .map(|(w, position)| {
                let shows_go_live = w.shows_go_live(position);
                let distance = w.distance_behind(position);
                WindowRow {
                    start: w.start,
                    latest_position: w.latest_position(),
                    position,
                    bar_position: w.clamp(position),
                    behind_live: shows_go_live.then(|| play_time::behind_live(distance, language)),
                    spoken_behind_live: shows_go_live
                        .then(|| play_time::spoken_behind_live(distance, language)),
                    shows_go_live,
                }
            })
    } else {
        None
    };
    PlayerScreenView {
        status,
        control,
        is_control_enabled: control != MainControl::Play || has_source,
        is_connecting: input.state == PlaybackState::Connecting && !input.waiting_for_network,
        window_row,
        seek_row,
    }
}
/// The source title and optional episode subtitle
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SourceName {
    /// The source title
    pub title: String,
    /// The episode subtitle, or none
    pub subtitle: Option<String>,
}
/// Gives the source name in source priority order
#[must_use]
pub fn source_name(
    live_item: Option<&LiveTabRow>,
    queue_context_title: Option<&str>,
    station_name: Option<&str>,
    app_name: &str,
) -> SourceName {
    if let Some(live) = live_item {
        if let Some(show) = live.feed_title.as_deref().filter(|s| !s.is_empty()) {
            return SourceName {
                title: show.into(),
                subtitle: Some(live.title.clone()),
            };
        }
        return SourceName {
            title: live.title.clone(),
            subtitle: None,
        };
    }
    SourceName {
        title: queue_context_title
            .filter(|s| !s.is_empty())
            .or_else(|| station_name.filter(|s| !s.is_empty()))
            .unwrap_or(app_name)
            .into(),
        subtitle: None,
    }
}

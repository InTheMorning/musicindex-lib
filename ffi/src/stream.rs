//! The binding of the musicindex-stream crate (musicindex ADR 0117 R-CORE-1).
//!
//! The binding types keep the names of the Rainbrook Core types. No function makes a network call,
//! starts a thread or a timer, or panics (musicindex ADR 0121 R-IO-1 and R-IO-3). The crate gives
//! no commands, so `IcySync` has no step function (R-IO-2).
use crate::relay::{RelayArtwork, RelayPublicationDay, RelayTrackDisplay, RelayValuePayload};
use musicindex_language::Language;
use musicindex_relay_client::live_value::LiveValuePayload;
use musicindex_stream::{
    hls_master_playlist, hls_media_playlist, hls_window, icy_sync, icy_title, station_identity,
    track_lines,
};
use std::sync::{Mutex, MutexGuard};

/// The binding type for `icy_title::IcyTrack`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct IcyTrack {
    /// The artist, or none when the ICY text has no artist part.
    pub artist: Option<String>,
    /// The title.
    pub title: String,
}
impl From<icy_title::IcyTrack> for IcyTrack {
    fn from(value: icy_title::IcyTrack) -> Self {
        Self {
            artist: value.artist,
            title: value.title,
        }
    }
}
impl From<IcyTrack> for icy_title::IcyTrack {
    fn from(value: IcyTrack) -> Self {
        Self {
            artist: value.artist,
            title: value.title,
        }
    }
}

/// The binding type for `icy_title::SegmentFrame`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct SegmentFrame {
    /// The play ID, or none for a null, missing or empty play ID.
    pub play_id: Option<String>,
}
impl From<icy_title::SegmentFrame> for SegmentFrame {
    fn from(value: icy_title::SegmentFrame) -> Self {
        Self {
            play_id: value.play_id,
        }
    }
}
impl From<SegmentFrame> for icy_title::SegmentFrame {
    fn from(value: SegmentFrame) -> Self {
        Self {
            play_id: value.play_id,
        }
    }
}

/// The binding type for `icy_title::IcyText`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct IcyText {
    /// The ICY text.
    pub text: String,
    /// The trimmed title when the text joins an artist and a title.
    pub title_alone: Option<String>,
    /// The segment frame of the metadata group.
    pub segment_frame: Option<SegmentFrame>,
}
impl From<icy_title::IcyText> for IcyText {
    fn from(value: icy_title::IcyText) -> Self {
        Self {
            text: value.text,
            title_alone: value.title_alone,
            segment_frame: value.segment_frame.map(Into::into),
        }
    }
}
impl From<IcyText> for icy_title::IcyText {
    fn from(value: IcyText) -> Self {
        Self {
            text: value.text,
            title_alone: value.title_alone,
            segment_frame: value.segment_frame.map(Into::into),
        }
    }
}

/// The binding type for `track_lines::TrackLines`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct TrackLines {
    /// The title line.
    pub title: String,
    /// The artist line.
    pub artist: Option<String>,
    /// The artwork.
    pub artwork: Option<RelayArtwork>,
    /// The album.
    pub album: Option<String>,
    /// The publication day. The app makes the date text, because the text uses the locale.
    pub date: Option<RelayPublicationDay>,
}
impl From<track_lines::TrackLines> for TrackLines {
    fn from(value: track_lines::TrackLines) -> Self {
        Self {
            title: value.title,
            artist: value.artist,
            artwork: value.artwork.map(Into::into),
            album: value.album,
            date: value.date.map(Into::into),
        }
    }
}
impl From<TrackLines> for track_lines::TrackLines {
    fn from(value: TrackLines) -> Self {
        Self {
            title: value.title,
            artist: value.artist,
            artwork: value.artwork.map(Into::into),
            album: value.album,
            date: value.date.map(Into::into),
        }
    }
}

/// The binding type for `station_identity::StationIdentity`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct StationIdentity {
    /// The station title.
    pub title: Option<String>,
    /// The HTTP or HTTPS station image URL.
    pub image: Option<String>,
}
impl From<station_identity::StationIdentity> for StationIdentity {
    fn from(value: station_identity::StationIdentity) -> Self {
        Self {
            title: value.title,
            image: value.image,
        }
    }
}
impl From<StationIdentity> for station_identity::StationIdentity {
    fn from(value: StationIdentity) -> Self {
        Self {
            title: value.title,
            image: value.image,
        }
    }
}

/// The binding type for `icy_sync::HeldValueEnd`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct HeldValueEnd {
    /// The song key of the held value end.
    pub key: String,
    /// The number that identifies the hold.
    pub number: u64,
}
impl From<icy_sync::HeldValueEnd> for HeldValueEnd {
    fn from(value: icy_sync::HeldValueEnd) -> Self {
        Self {
            key: value.key,
            number: value.number,
        }
    }
}
impl From<HeldValueEnd> for icy_sync::HeldValueEnd {
    fn from(value: HeldValueEnd) -> Self {
        Self {
            key: value.key,
            number: value.number,
        }
    }
}

/// The binding type for `hls_master_playlist::HlsVariant`
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct HlsVariant {
    /// The `BANDWIDTH` attribute.
    pub bandwidth: i64,
    /// The variant URL.
    pub url: String,
    pub average_bandwidth: Option<i64>,
    pub height: Option<i64>,
    pub codecs: Option<String>,
    pub separate_audio: bool,
}
impl From<hls_master_playlist::HlsVariant> for HlsVariant {
    fn from(value: hls_master_playlist::HlsVariant) -> Self {
        Self {
            bandwidth: value.bandwidth,
            url: value.url,
            average_bandwidth: value.average_bandwidth,
            height: value.height,
            codecs: value.codecs,
            separate_audio: value.separate_audio,
        }
    }
}
impl From<HlsVariant> for hls_master_playlist::HlsVariant {
    fn from(value: HlsVariant) -> Self {
        Self {
            bandwidth: value.bandwidth,
            url: value.url,
            average_bandwidth: value.average_bandwidth,
            height: value.height,
            codecs: value.codecs,
            separate_audio: value.separate_audio,
        }
    }
}

/// The player URL and the selected variant
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct HlsPlayback {
    pub url: String,
    pub variant: HlsVariant,
    pub maximum_bitrate: Option<i64>,
}

impl From<hls_master_playlist::HlsPlayback> for HlsPlayback {
    fn from(value: hls_master_playlist::HlsPlayback) -> Self {
        Self {
            url: value.url,
            variant: value.variant.into(),
            maximum_bitrate: value.maximum_bitrate,
        }
    }
}

/// Gives the player URL and bitrate limit for a variant
#[uniffi::export]
#[must_use]
pub fn hls_playback(master_url: &str, variant: HlsVariant) -> HlsPlayback {
    hls_master_playlist::playback(master_url, &variant.into()).into()
}

/// An invalid base URL or HLS window
#[derive(Clone, Debug, PartialEq, uniffi::Error)]
pub enum StreamError {
    /// The base URL is not a valid absolute URL.
    InvalidUrl,
    /// The window inputs give no window (Rainbrook ADR 0035).
    InvalidWindow,
}
impl std::fmt::Display for StreamError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for StreamError {}

/// Parses an ICY `StreamTitle` text (Rainbrook ADR 0011).
#[uniffi::export]
#[must_use]
pub fn icy_title_parse(text: &str) -> Option<IcyTrack> {
    icy_title::parse(text).map(Into::into)
}
/// Gives the ICY text of one metadata group (Rainbrook ADR 0025).
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI exposes owned strings"
)]
pub fn icy_title_text(
    stream_title: Option<String>,
    artist: Option<String>,
    title: Option<String>,
) -> Option<String> {
    icy_title::text(stream_title.as_deref(), artist.as_deref(), title.as_deref())
}
/// Gives the ICY text and the title alone of one metadata group (Rainbrook ADR 0025 and ADR 0027).
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI exposes owned strings"
)]
pub fn icy_title_icy_text(
    stream_title: Option<String>,
    artist: Option<String>,
    title: Option<String>,
) -> Option<IcyText> {
    icy_title::icy_text(stream_title.as_deref(), artist.as_deref(), title.as_deref())
        .map(Into::into)
}
/// Parses the value of a segment frame (Rainbrook ADR 0030).
#[uniffi::export]
#[must_use]
pub fn segment_frame_parse(value: &str) -> Option<SegmentFrame> {
    icy_title::SegmentFrame::parse(value).map(Into::into)
}
/// Selects the track lines with the supplied fallback title (Rainbrook ADR 0008).
/// Gives `None` if there is no track.
#[uniffi::export]
#[must_use]
pub fn track_lines_select(
    relay: Option<RelayTrackDisplay>,
    icy: Option<IcyTrack>,
    fallback_title: &str,
) -> Option<TrackLines> {
    let relay = relay.map(Into::into);
    let icy = icy.map(Into::into);
    track_lines::TrackLines::select(relay.as_ref(), icy.as_ref(), fallback_title).map(Into::into)
}
/// Gives the Now Playing artist of the lines (Rainbrook ADR 0008).
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn track_lines_now_playing_artist(lines: TrackLines, language: String) -> String {
    track_lines::TrackLines::from(lines).now_playing_artist(Language::from_tag(&language))
}
/// Gives track lines or a title from the station identity or the fallback title.
#[uniffi::export]
#[must_use]
pub fn track_lines_with_station(
    lines: Option<TrackLines>,
    station: Option<StationIdentity>,
    value_ended: bool,
    fallback_title: &str,
) -> TrackLines {
    let station = station.map(Into::into);
    track_lines::TrackLines::with_station(
        lines.map(Into::into),
        station.as_ref(),
        value_ended,
        fallback_title,
    )
    .into()
}
/// Gives the default Now Playing artist (Rainbrook ADR 0008).
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn track_lines_default_now_playing_artist(language: String) -> String {
    track_lines::default_now_playing_artist(Language::from_tag(&language))
}
/// Gives the station identity of a dead block payload (Rainbrook ADR 0028).
#[uniffi::export]
#[must_use]
pub fn station_identity(payload: RelayValuePayload) -> Option<StationIdentity> {
    station_identity::StationIdentity::from_payload(&LiveValuePayload::from(payload))
        .map(Into::into)
}
/// Gives the artwork of the station image (Rainbrook ADR 0028).
#[uniffi::export]
#[must_use]
pub fn station_identity_artwork(station: StationIdentity) -> Option<RelayArtwork> {
    station_identity::StationIdentity::from(station)
        .artwork()
        .map(Into::into)
}
/// Normalizes a text for the ICY match (Rainbrook ADR 0011).
#[uniffi::export]
#[must_use]
pub fn icy_normalize(text: &str) -> String {
    icy_sync::normalize(text)
}
/// Gives the song key of a track (Rainbrook ADR 0011 and ADR 0024).
#[uniffi::export]
#[must_use]
pub fn icy_state_key(track: RelayTrackDisplay) -> String {
    icy_sync::key(&track.into())
}
/// Gives the identity of a state in the list (Rainbrook ADR 0030).
#[uniffi::export]
#[must_use]
pub fn icy_state_identity(track: RelayTrackDisplay) -> String {
    icy_sync::identity(&track.into())
}
/// Gives the number of states that the list keeps (Rainbrook ADR 0030).
#[uniffi::export]
#[must_use]
pub fn icy_sync_capacity() -> u32 {
    u32::try_from(icy_sync::CAPACITY).unwrap_or(u32::MAX)
}
/// Gives the variants of a master playlist in file order (Rainbrook ADR 0020).
///
/// # Errors
/// Returns `InvalidUrl` when the base URL is not a valid absolute URL.
#[uniffi::export]
pub fn hls_master_variants(text: &str, base_url: &str) -> Result<Vec<HlsVariant>, StreamError> {
    let base_url = url::Url::parse(base_url).map_err(|_| StreamError::InvalidUrl)?;
    Ok(hls_master_playlist::variants(text, &base_url)
        .into_iter()
        .map(Into::into)
        .collect())
}
/// Selects the variant for a maximum bandwidth, or the highest with no maximum (Rainbrook ADR 0020).
#[uniffi::export]
#[must_use]
pub fn hls_select_variant(
    maximum_bandwidth: Option<i64>,
    variants: Vec<HlsVariant>,
) -> Option<HlsVariant> {
    let variants: Vec<hls_master_playlist::HlsVariant> =
        variants.into_iter().map(Into::into).collect();
    hls_master_playlist::select(maximum_bandwidth, &variants)
        .cloned()
        .map(Into::into)
}
/// Gives the target duration of a media playlist (Rainbrook ADR 0035).
#[uniffi::export]
#[must_use]
pub fn hls_target_duration(text: &str) -> Option<i64> {
    hls_media_playlist::target_duration(text)
}
/// Gives the seconds of one step back (Rainbrook ADR 0035).
#[uniffi::export]
#[must_use]
pub fn hls_window_back_seconds() -> f64 {
    hls_window::BACK_SECONDS
}

/// The seekable range of an HLS stream (Rainbrook ADR 0035)
#[derive(Debug, uniffi::Object)]
pub struct HlsWindow {
    window: hls_window::HlsWindow,
}

#[uniffi::export]
impl HlsWindow {
    /// Makes a window
    ///
    /// # Errors
    /// Returns `InvalidWindow` when the inputs give no window.
    #[uniffi::constructor]
    pub fn new(
        start: f64,
        live_edge: f64,
        target_duration: f64,
        buffer_setting: f64,
    ) -> Result<Self, StreamError> {
        hls_window::HlsWindow::new(start, live_edge, target_duration, buffer_setting)
            .map(|window| Self { window })
            .ok_or(StreamError::InvalidWindow)
    }
    /// Gives the start of the range
    #[must_use]
    pub fn start(&self) -> f64 {
        self.window.start
    }
    /// Gives the live edge
    #[must_use]
    pub fn live_edge(&self) -> f64 {
        self.window.live_edge
    }
    /// Gives the target duration
    #[must_use]
    pub fn target_duration(&self) -> f64 {
        self.window.target_duration
    }
    /// Gives the buffer setting
    #[must_use]
    pub fn buffer_setting(&self) -> f64 {
        self.window.buffer_setting
    }
    /// Gives the length of the range
    #[must_use]
    pub fn length(&self) -> f64 {
        self.window.length()
    }
    /// Gives the offset from the live edge
    #[must_use]
    pub fn effective_offset(&self) -> f64 {
        self.window.effective_offset()
    }
    /// Gives the latest position that the player can play
    #[must_use]
    pub fn latest_position(&self) -> f64 {
        self.window.latest_position()
    }
    /// Keeps a position in the range
    #[must_use]
    pub fn clamp(&self, position: f64) -> f64 {
        self.window.clamp(position)
    }
    /// Gives the position of one step back
    #[must_use]
    pub fn back_position(&self, position: f64) -> f64 {
        self.window.back_position(position)
    }
    /// Gives the position of the Go Live control
    #[must_use]
    pub fn go_live_position(&self) -> f64 {
        self.window.go_live_position()
    }
    /// Gives the distance behind the latest position
    #[must_use]
    pub fn distance_behind(&self, position: f64) -> f64 {
        self.window.distance_behind(position)
    }
    /// Tells if the screen shows the Go Live control
    #[must_use]
    pub fn shows_go_live(&self, position: f64) -> bool {
        self.window.shows_go_live(position)
    }
    /// Tells if the range contains a position
    #[must_use]
    pub fn contains(&self, position: f64) -> bool {
        self.window.contains(position)
    }
}

/// The ICY sync of the relay states (Rainbrook ADR 0011, ADR 0024, ADR 0027, ADR 0028 and ADR 0030)
#[derive(Debug, Default, uniffi::Object)]
pub struct IcySync {
    sync: Mutex<icy_sync::IcySync>,
}

impl IcySync {
    fn sync(&self) -> MutexGuard<'_, icy_sync::IcySync> {
        crate::lock(&self.sync)
    }
}

#[uniffi::export]
impl IcySync {
    /// Makes an empty sync
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Adds a relay state; with `hold_value_end`, gives the held value end (Rainbrook ADR 0028)
    pub fn receive(
        &self,
        track: Option<RelayTrackDisplay>,
        hold_value_end: bool,
    ) -> Option<HeldValueEnd> {
        self.sync()
            .receive(track.map(Into::into), hold_value_end)
            .map(Into::into)
    }
    /// Applies a held value end, and tells if it applied (Rainbrook ADR 0028)
    pub fn release_value_end(&self, held: HeldValueEnd) -> bool {
        self.sync().release_value_end(&held.into())
    }
    /// Receives the ICY text of one metadata group
    pub fn receive_icy_text(&self, icy: IcyText) {
        self.sync().receive_icy_text(icy.into());
    }
    /// Removes the states and keeps the ICY text
    pub fn clear_states(&self) {
        self.sync().clear_states();
    }
    /// Ends the ICY session and keeps the states
    pub fn reset_icy(&self) {
        self.sync().reset_icy();
    }
    /// Tells if an ICY text came after the last reset
    #[must_use]
    pub fn has_icy(&self) -> bool {
        self.sync().has_icy()
    }
    /// Gives the selected relay state
    #[must_use]
    pub fn relay_track(&self) -> Option<RelayTrackDisplay> {
        self.sync().relay_track().cloned().map(Into::into)
    }
    /// Gives the parsed ICY track
    #[must_use]
    pub fn icy_track(&self) -> Option<IcyTrack> {
        self.sync().icy_track().cloned().map(Into::into)
    }
    /// Gives the selected lines with the supplied fallback title, or `None` if there is no track.
    #[must_use]
    pub fn lines(&self, fallback_title: &str) -> Option<TrackLines> {
        self.sync().lines(fallback_title).map(Into::into)
    }
    /// Gives the selected state after the first ICY text, and the timed track before it
    #[must_use]
    pub fn track_without_icy(
        &self,
        timed_track: Option<RelayTrackDisplay>,
    ) -> Option<RelayTrackDisplay> {
        let timed_track = timed_track.map(Into::into);
        self.sync()
            .track_without_icy(timed_track.as_ref())
            .cloned()
            .map(Into::into)
    }
    /// Tells if the value block of the track ended (Rainbrook ADR 0028)
    #[must_use]
    pub fn value_ended(&self, track: Option<RelayTrackDisplay>) -> bool {
        let track = track.map(Into::into);
        self.sync().value_ended(track.as_ref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::poison;

    #[test]
    fn a_poisoned_icy_sync_does_not_panic() {
        let sync = IcySync::new();
        poison(&sync.sync);
        sync.clear_states();
        assert!(!sync.has_icy());
    }
}

impl HlsWindow {
    pub(crate) fn core_window(&self) -> hls_window::HlsWindow {
        self.window
    }
}

/// One input of a display session
#[derive(Clone, Debug, uniffi::Enum)]
pub enum DisplayEvent {
    Relay {
        update: crate::relay::RelayUpdate,
        buffered_ahead_seconds: f64,
    },
    IcyText {
        value: IcyText,
    },
    Fire {
        id: u64,
    },
    /// The player started the alternate stream.
    AlternateStream,
    /// The playback got a new relay event, or lost it.
    EventChanged {
        event: Option<crate::relay::RelayEvent>,
    },
}
/// The binding type for `DisplayWait`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DisplayWait {
    /// The `id` value
    pub id: u64,
    /// The `milliseconds` value
    pub milliseconds: u64,
}
impl From<musicindex_stream::display_session::DisplayWait> for DisplayWait {
    fn from(value: musicindex_stream::display_session::DisplayWait) -> Self {
        Self {
            id: value.id,
            milliseconds: value.milliseconds,
        }
    }
}
/// The binding type for `DisplayResult`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DisplayResult {
    /// The `waits` value
    pub waits: Vec<DisplayWait>,
    /// The `changed` value
    pub changed: bool,
}
impl From<musicindex_stream::display_session::DisplayResult> for DisplayResult {
    fn from(value: musicindex_stream::display_session::DisplayResult) -> Self {
        Self {
            waits: value.waits.into_iter().map(Into::into).collect(),
            changed: value.changed,
        }
    }
}
/// The binding type for `ShownTrack`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ShownTrack {
    /// The `artist` value
    pub artist: Option<String>,
    /// The `title` value
    pub title: String,
    /// The `artwork_url` value
    pub artwork_url: Option<String>,
}
impl From<musicindex_stream::display_session::ShownTrack> for ShownTrack {
    fn from(value: musicindex_stream::display_session::ShownTrack) -> Self {
        Self {
            artist: value.artist,
            title: value.title,
            artwork_url: value.artwork_url,
        }
    }
}
/// The binding type for `DisplayView`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DisplayView {
    /// The `shown` value
    pub shown: Option<ShownTrack>,
    /// The `has_icy` value
    pub has_icy: bool,
    /// The `relay_track` value
    pub relay_track: Option<RelayTrackDisplay>,
    /// The `lines` value
    pub lines: Option<TrackLines>,
    /// The `value_ended` value
    pub value_ended: bool,
}
impl From<musicindex_stream::display_session::DisplayView> for DisplayView {
    fn from(value: musicindex_stream::display_session::DisplayView) -> Self {
        Self {
            shown: value.shown.map(Into::into),
            has_icy: value.has_icy,
            relay_track: value.relay_track.map(Into::into),
            lines: value.lines.map(Into::into),
            value_ended: value.value_ended,
        }
    }
}
/// The display session of one playback
#[derive(Debug, uniffi::Object)]
pub struct DisplaySession {
    model: Mutex<musicindex_stream::display_session::DisplaySession>,
}
#[uniffi::export]
impl DisplaySession {
    /// Starts a display session
    #[uniffi::constructor]
    #[must_use]
    pub fn new(event: Option<crate::relay::RelayEvent>) -> Self {
        Self {
            model: Mutex::new(musicindex_stream::display_session::DisplaySession::new(
                event.map(Into::into),
            )),
        }
    }
    /// Applies one input
    pub fn update(&self, event: DisplayEvent) -> DisplayResult {
        use crate::relay::RelayUpdate as R;
        use musicindex_relay_client::{event_stream::EventStreamUpdate as U, sse::ServerSentEvent};
        use musicindex_stream::display_session::DisplayEvent as E;
        let sse = |v: crate::relay::RelayServerSentEvent| ServerSentEvent {
            event: v.event,
            id: v.id,
            data: v.data,
        };
        let event = match event {
            DisplayEvent::Relay {
                update,
                buffered_ahead_seconds,
            } => E::Relay {
                update: match update {
                    R::Snapshot { value } => U::Snapshot(value),
                    R::Event { value } => U::Event(sse(value)),
                    R::Replay { value } => U::Replay(sse(value)),
                    R::Status { value } => U::Status(value.into()),
                },
                buffered_ahead_seconds,
            },
            DisplayEvent::IcyText { value } => E::IcyText(value.into()),
            DisplayEvent::Fire { id } => E::Fire { id },
            DisplayEvent::AlternateStream => E::AlternateStream,
            DisplayEvent::EventChanged { event } => E::EventChanged {
                event: event.map(Into::into),
            },
        };
        crate::lock(&self.model).update(event).into()
    }
    /// Gives the complete selection with the supplied fallback title.
    #[must_use]
    pub fn view(&self, fallback_title: &str) -> DisplayView {
        crate::lock(&self.model).view(fallback_title).into()
    }
}

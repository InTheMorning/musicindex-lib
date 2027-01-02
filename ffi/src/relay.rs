//! Relay types and clients for Swift and Kotlin (musicindex ADR 0117)
//!
//! The relay crate owns the behavior. These functions only convert types.
//! Each object keeps its state in a mutex. A call to a poisoned mutex uses its
//! value and does not panic (musicindex ADR 0121 R-IO-3).

use musicindex_relay_client::{change, event, event_stream, live_value, socket_io, song_keys, sse};
use std::sync::Mutex;

/// The binding type for `event::Form`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum RelayEventForm {
    /// The liveitems path.
    LiveItems,
    /// The event query.
    EventQuery,
    /// A Socket.IO server with no event.
    Server,
}

impl From<event::Form> for RelayEventForm {
    fn from(value: event::Form) -> Self {
        match value {
            event::Form::LiveItems => Self::LiveItems,
            event::Form::EventQuery => Self::EventQuery,
            event::Form::Server => Self::Server,
        }
    }
}

impl From<RelayEventForm> for event::Form {
    fn from(value: RelayEventForm) -> Self {
        match value {
            RelayEventForm::LiveItems => Self::LiveItems,
            RelayEventForm::EventQuery => Self::EventQuery,
            RelayEventForm::Server => Self::Server,
        }
    }
}

/// The binding type for `event::RelayEvent`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RelayEvent {
    /// The HTTPS origin, with an explicit port.
    pub origin: String,
    /// The event identifier.
    pub event_id: String,
    /// The input address form.
    pub form: RelayEventForm,
    /// The display snapshot URL.
    pub display_url: String,
    /// The display stream URL.
    pub display_events_url: String,
    /// The metadata snapshot URL.
    pub metadata_url: String,
    /// The value stream URL.
    pub value_events_url: String,
    /// The polling URL.
    pub socket_io_polling_url: String,
}

impl From<event::RelayEvent> for RelayEvent {
    fn from(value: event::RelayEvent) -> Self {
        Self {
            origin: value.origin,
            event_id: value.event_id,
            form: value.form.into(),
            display_url: value.display_url,
            display_events_url: value.display_events_url,
            metadata_url: value.metadata_url,
            value_events_url: value.value_events_url,
            socket_io_polling_url: value.socket_io_polling_url,
        }
    }
}

impl From<RelayEvent> for event::RelayEvent {
    fn from(value: RelayEvent) -> Self {
        Self {
            origin: value.origin,
            event_id: value.event_id,
            form: value.form.into(),
            display_url: value.display_url,
            display_events_url: value.display_events_url,
            metadata_url: value.metadata_url,
            value_events_url: value.value_events_url,
            socket_io_polling_url: value.socket_io_polling_url,
        }
    }
}

/// The binding type for `change::RelayEventChange`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RelayEventChange {
    /// Clears the clients and relay state.
    pub clears_relay: bool,
    /// Starts a display client.
    pub starts_client: bool,
}

impl From<change::RelayEventChange> for RelayEventChange {
    fn from(value: change::RelayEventChange) -> Self {
        Self {
            clears_relay: value.clears_relay,
            starts_client: value.starts_client,
        }
    }
}

/// The binding type for `live_value::DestinationKind`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum RelayDestinationKind {
    /// A lowercase node public key.
    Node {
        /// The lowercase node public key.
        pubkey: String,
    },
    /// A lowercase lightning address.
    LightningAddress {
        /// The event or recipient name.
        name: String,
        /// The lowercase host.
        host: String,
    },
}

impl From<live_value::DestinationKind> for RelayDestinationKind {
    fn from(value: live_value::DestinationKind) -> Self {
        match value {
            live_value::DestinationKind::Node { pubkey } => Self::Node { pubkey },
            live_value::DestinationKind::LightningAddress { name, host } => {
                Self::LightningAddress { name, host }
            }
        }
    }
}

impl From<RelayDestinationKind> for live_value::DestinationKind {
    fn from(value: RelayDestinationKind) -> Self {
        match value {
            RelayDestinationKind::Node { pubkey } => Self::Node { pubkey },
            RelayDestinationKind::LightningAddress { name, host } => {
                Self::LightningAddress { name, host }
            }
        }
    }
}

/// The binding type for `live_value::LiveValueDestination`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RelayValueDestination {
    /// The destination kind.
    pub kind: RelayDestinationKind,
    /// The recipient name.
    pub name: Option<String>,
    /// The positive finite share.
    pub split: f64,
    /// The fee flag.
    pub fee: bool,
    /// The custom key.
    pub custom_key: Option<String>,
    /// The custom value.
    pub custom_value: Option<String>,
}

impl From<live_value::LiveValueDestination> for RelayValueDestination {
    fn from(value: live_value::LiveValueDestination) -> Self {
        Self {
            kind: value.kind.into(),
            name: value.name,
            split: value.split,
            fee: value.fee,
            custom_key: value.custom_key,
            custom_value: value.custom_value,
        }
    }
}

impl From<RelayValueDestination> for live_value::LiveValueDestination {
    fn from(value: RelayValueDestination) -> Self {
        Self {
            kind: value.kind.into(),
            name: value.name,
            split: value.split,
            fee: value.fee,
            custom_key: value.custom_key,
            custom_value: value.custom_value,
        }
    }
}

/// The episode recipients and the percentage for the song
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct EpisodePart {
    pub song_percentage: f64,
    pub destinations: Vec<RelayValueDestination>,
}

impl From<EpisodePart> for live_value::EpisodePart {
    fn from(value: EpisodePart) -> Self {
        Self {
            song_percentage: value.song_percentage,
            destinations: value.destinations.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<live_value::EpisodePart> for EpisodePart {
    fn from(value: live_value::EpisodePart) -> Self {
        Self {
            song_percentage: value.song_percentage,
            destinations: value.destinations.into_iter().map(Into::into).collect(),
        }
    }
}

/// The binding type for `live_value::LiveValuePayload`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RelayValuePayload {
    /// The title.
    pub title: String,
    /// The event GUID.
    pub event_guid: String,
    /// The block GUID.
    pub block_guid: String,
    /// The feed GUID.
    pub feed_guid: Option<String>,
    /// The item GUID.
    pub item_guid: Option<String>,
    /// The payable destinations in source sequence.
    pub destinations: Vec<RelayValueDestination>,
    /// The nonempty podcast name.
    pub podcast_name: Option<String>,
    /// The HTTP or HTTPS image URL.
    pub image: Option<String>,
    /// Identifies a dead block.
    pub is_dead_block: bool,
    /// Indicates that the payload can receive payment.
    pub is_payable: bool,
    /// The `type` text of the payload, for example `music` (musicindex ADR 0146 R-BOOSTSONG-1).
    #[uniffi(default = None)]
    pub payload_type: Option<String>,
    /// The `group` text of the payload, for example `podcast` (musicindex ADR 0149 R-PODSEARCH-5 item 5).
    #[uniffi(default = None)]
    pub group: Option<String>,
    /// The episode part of a song payment.
    #[uniffi(default = None)]
    pub episode_part: Option<EpisodePart>,
}

impl From<live_value::LiveValuePayload> for RelayValuePayload {
    fn from(value: live_value::LiveValuePayload) -> Self {
        Self {
            title: value.title,
            event_guid: value.event_guid,
            block_guid: value.block_guid,
            feed_guid: value.feed_guid,
            item_guid: value.item_guid,
            destinations: value.destinations.into_iter().map(Into::into).collect(),
            episode_part: value.episode_part.map(Into::into),
            podcast_name: value.podcast_name,
            image: value.image,
            is_dead_block: value.is_dead_block,
            is_payable: value.is_payable,
            payload_type: value.payload_type,
            group: value.group,
        }
    }
}
impl From<RelayValuePayload> for live_value::LiveValuePayload {
    fn from(value: RelayValuePayload) -> Self {
        Self {
            title: value.title,
            event_guid: value.event_guid,
            block_guid: value.block_guid,
            feed_guid: value.feed_guid,
            item_guid: value.item_guid,
            destinations: value.destinations.into_iter().map(Into::into).collect(),
            episode_part: value.episode_part.map(Into::into),
            podcast_name: value.podcast_name,
            image: value.image,
            is_dead_block: value.is_dead_block,
            is_payable: value.is_payable,
            payload_type: value.payload_type,
            group: value.group,
        }
    }
}

/// The binding type for `event_stream::EventStreamStopReason`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum RelayStopReason {
    /// The app requested the stop.
    Requested,
    /// The event was not found.
    NotFound,
    /// The event is not reserved.
    NotReserved,
}

impl From<event_stream::EventStreamStopReason> for RelayStopReason {
    fn from(value: event_stream::EventStreamStopReason) -> Self {
        match value {
            event_stream::EventStreamStopReason::Requested => Self::Requested,
            event_stream::EventStreamStopReason::NotFound => Self::NotFound,
            event_stream::EventStreamStopReason::NotReserved => Self::NotReserved,
        }
    }
}

impl From<RelayStopReason> for event_stream::EventStreamStopReason {
    fn from(value: RelayStopReason) -> Self {
        match value {
            RelayStopReason::Requested => Self::Requested,
            RelayStopReason::NotFound => Self::NotFound,
            RelayStopReason::NotReserved => Self::NotReserved,
        }
    }
}

/// The binding type for `event_stream::EventStreamStatus`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum RelayStatus {
    /// An attempt starts.
    Connecting,
    /// The stream is live.
    Live,
    /// The client waits before the next attempt.
    Waiting {
        /// The timer interval in seconds.
        seconds: u32,
    },
    /// The client stopped.
    Stopped { value: RelayStopReason },
}

impl From<event_stream::EventStreamStatus> for RelayStatus {
    fn from(value: event_stream::EventStreamStatus) -> Self {
        match value {
            event_stream::EventStreamStatus::Connecting => Self::Connecting,
            event_stream::EventStreamStatus::Live => Self::Live,
            event_stream::EventStreamStatus::Waiting { seconds } => Self::Waiting { seconds },
            event_stream::EventStreamStatus::Stopped(value) => Self::Stopped {
                value: value.into(),
            },
        }
    }
}

impl From<RelayStatus> for event_stream::EventStreamStatus {
    fn from(value: RelayStatus) -> Self {
        match value {
            RelayStatus::Connecting => Self::Connecting,
            RelayStatus::Live => Self::Live,
            RelayStatus::Waiting { seconds } => Self::Waiting { seconds },
            RelayStatus::Stopped { value } => Self::Stopped(value.into()),
        }
    }
}

/// The binding type for `sse::ServerSentEvent`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RelayServerSentEvent {
    /// The event name.
    pub event: String,
    /// The stored event identifier.
    pub id: Option<String>,
    /// The joined data lines.
    pub data: String,
}

impl From<sse::ServerSentEvent> for RelayServerSentEvent {
    fn from(value: sse::ServerSentEvent) -> Self {
        Self {
            event: value.event,
            id: value.id,
            data: value.data,
        }
    }
}

/// The binding type for `event_stream::EventStreamUpdate`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum RelayUpdate {
    /// The snapshot body, without decoding.
    Snapshot { value: Vec<u8> },
    /// A current event.
    Event { value: RelayServerSentEvent },
    /// An event in the initial replay range.
    Replay { value: RelayServerSentEvent },
    /// A connection status.
    Status { value: RelayStatus },
}

impl From<event_stream::EventStreamUpdate> for RelayUpdate {
    fn from(value: event_stream::EventStreamUpdate) -> Self {
        match value {
            event_stream::EventStreamUpdate::Snapshot(value) => Self::Snapshot { value },
            event_stream::EventStreamUpdate::Event(value) => Self::Event {
                value: value.into(),
            },
            event_stream::EventStreamUpdate::Replay(value) => Self::Replay {
                value: value.into(),
            },
            event_stream::EventStreamUpdate::Status(value) => Self::Status {
                value: value.into(),
            },
        }
    }
}

/// The binding type for `event_stream::EventStreamConfig`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RelayEventStreamConfig {
    /// The snapshot URL.
    pub snapshot_url: String,
    /// The stream URL.
    pub stream_url: String,
    /// The selected event name.
    pub event_name: String,
    /// The initial replay count, or zero.
    pub replay_count: u64,
    /// Snapshot 404 error codes that permit a stream.
    pub continue_codes: Vec<String>,
    /// The line watchdog interval, usually 35 seconds.
    pub watchdog_seconds: u32,
}

impl From<RelayEventStreamConfig> for event_stream::EventStreamConfig {
    fn from(value: RelayEventStreamConfig) -> Self {
        Self {
            snapshot_url: value.snapshot_url,
            stream_url: value.stream_url,
            event_name: value.event_name,
            replay_count: value.replay_count,
            continue_codes: value.continue_codes,
            watchdog_seconds: value.watchdog_seconds,
        }
    }
}

/// The binding type for `event_stream::EventStreamInput`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum RelayEventStreamInput {
    /// Starts the client one time.
    Start,
    /// A snapshot response.
    SnapshotResponse {
        /// The operation token.
        token: u64,
        /// The HTTP status.
        status: u16,
        /// The response or request bytes.
        body: Vec<u8>,
    },
    /// A snapshot request error.
    SnapshotFailed {
        /// The operation token.
        token: u64,
    },
    /// The stream response status.
    StreamResponse {
        /// The operation token.
        token: u64,
        /// The HTTP status.
        status: u16,
    },
    /// A stream request error.
    StreamFailed {
        /// The operation token.
        token: u64,
    },
    /// A line without its terminator.
    Line {
        /// The operation token.
        token: u64,
        /// The line without its terminator.
        line: String,
    },
    /// The end of the stream.
    StreamEnded {
        /// The operation token.
        token: u64,
    },
    /// A completed timer.
    TimerFired {
        /// The operation token.
        token: u64,
    },
    /// A changed network path.
    NetworkChanged,
    /// Stops the client permanently.
    Stop,
}

impl From<RelayEventStreamInput> for event_stream::EventStreamInput {
    fn from(value: RelayEventStreamInput) -> Self {
        match value {
            RelayEventStreamInput::Start => Self::Start,

            RelayEventStreamInput::SnapshotResponse {
                token,
                status,
                body,
            } => Self::SnapshotResponse {
                token,
                status,
                body,
            },
            RelayEventStreamInput::SnapshotFailed { token } => Self::SnapshotFailed { token },
            RelayEventStreamInput::StreamResponse { token, status } => {
                Self::StreamResponse { token, status }
            }

            RelayEventStreamInput::StreamFailed { token } => Self::StreamFailed { token },
            RelayEventStreamInput::Line { token, line } => Self::Line { token, line },
            RelayEventStreamInput::StreamEnded { token } => Self::StreamEnded { token },
            RelayEventStreamInput::TimerFired { token } => Self::TimerFired { token },
            RelayEventStreamInput::NetworkChanged => Self::NetworkChanged,
            RelayEventStreamInput::Stop => Self::Stop,
        }
    }
}

/// The binding type for `event_stream::EventStreamCommand`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum RelayEventStreamCommand {
    /// Fetches the snapshot.
    FetchSnapshot {
        /// The operation token.
        token: u64,
        /// The operation URL.
        url: String,
    },
    /// Opens the line stream.
    OpenStream {
        /// The operation token.
        token: u64,
        /// The operation URL.
        url: String,
        /// The last event identifier.
        last_event_id: Option<String>,
    },
    /// Starts a timer.
    StartTimer {
        /// The operation token.
        token: u64,
        /// The timer interval in seconds.
        seconds: u32,
    },
    /// Cancels an operation.
    Cancel {
        /// The operation token.
        token: u64,
    },
    /// Gives an update.
    Update { value: RelayUpdate },
}

impl From<event_stream::EventStreamCommand> for RelayEventStreamCommand {
    fn from(value: event_stream::EventStreamCommand) -> Self {
        match value {
            event_stream::EventStreamCommand::FetchSnapshot { token, url } => {
                Self::FetchSnapshot { token, url }
            }

            event_stream::EventStreamCommand::OpenStream {
                token,
                url,
                last_event_id,
            } => Self::OpenStream {
                token,
                url,
                last_event_id,
            },
            event_stream::EventStreamCommand::StartTimer { token, seconds } => {
                Self::StartTimer { token, seconds }
            }

            event_stream::EventStreamCommand::Cancel { token } => Self::Cancel { token },
            event_stream::EventStreamCommand::Update(value) => Self::Update {
                value: value.into(),
            },
        }
    }
}

/// The binding type for `socket_io::SocketIoInput`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum RelaySocketIoInput {
    /// Starts the client one time.
    Start,
    /// An HTTP response.
    HttpResponse {
        /// The operation token.
        token: u64,
        /// The HTTP status.
        status: u16,
        /// The response or request bytes.
        body: Vec<u8>,
    },
    /// An HTTP operation error.
    HttpFailed {
        /// The operation token.
        token: u64,
    },
    /// A completed backoff timer.
    TimerFired {
        /// The operation token.
        token: u64,
    },
    /// A changed network path.
    NetworkChanged,
    /// Stops the client permanently.
    Stop,
}

impl From<RelaySocketIoInput> for socket_io::SocketIoInput {
    fn from(value: RelaySocketIoInput) -> Self {
        match value {
            RelaySocketIoInput::Start => Self::Start,

            RelaySocketIoInput::HttpResponse {
                token,
                status,
                body,
            } => Self::HttpResponse {
                token,
                status,
                body,
            },
            RelaySocketIoInput::HttpFailed { token } => Self::HttpFailed { token },
            RelaySocketIoInput::TimerFired { token } => Self::TimerFired { token },
            RelaySocketIoInput::NetworkChanged => Self::NetworkChanged,
            RelaySocketIoInput::Stop => Self::Stop,
        }
    }
}

/// The binding type for `socket_io::SocketIoCommand`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum RelaySocketIoCommand {
    /// Starts a GET request.
    Get {
        /// The operation token.
        token: u64,
        /// The operation URL.
        url: String,
        /// The request timeout in seconds.
        timeout_seconds: f64,
    },
    /// Starts a POST request.
    Post {
        /// The operation token.
        token: u64,
        /// The operation URL.
        url: String,
        /// The response or request bytes.
        body: Vec<u8>,
        /// The request timeout in seconds.
        timeout_seconds: f64,
    },
    /// Starts the backoff timer.
    StartTimer {
        /// The operation token.
        token: u64,
        /// The timer interval in seconds.
        seconds: u32,
    },
    /// Cancels an operation.
    Cancel {
        /// The operation token.
        token: u64,
    },
    /// Gives a client update.
    Update { value: RelayUpdate },
}

impl From<socket_io::SocketIoCommand> for RelaySocketIoCommand {
    fn from(value: socket_io::SocketIoCommand) -> Self {
        match value {
            socket_io::SocketIoCommand::Get {
                token,
                url,
                timeout_seconds,
            } => Self::Get {
                token,
                url,
                timeout_seconds,
            },

            socket_io::SocketIoCommand::Post {
                token,
                url,
                body,
                timeout_seconds,
            } => Self::Post {
                token,
                url,
                body,
                timeout_seconds,
            },
            socket_io::SocketIoCommand::StartTimer { token, seconds } => {
                Self::StartTimer { token, seconds }
            }

            socket_io::SocketIoCommand::Cancel { token } => Self::Cancel { token },
            socket_io::SocketIoCommand::Update(value) => Self::Update {
                value: value.into(),
            },
        }
    }
}

/// The binding type for `song_keys::Action`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum RelaySongKeyAction {
    /// Keep the trigger.
    None,
    /// Give the key to the trigger.
    Give { value: String },
    /// Start the trigger again with the key.
    Restart { value: String },
}

impl From<song_keys::Action> for RelaySongKeyAction {
    fn from(value: song_keys::Action) -> Self {
        match value {
            song_keys::Action::None => Self::None,
            song_keys::Action::Give(value) => Self::Give { value },
            song_keys::Action::Restart(value) => Self::Restart { value },
        }
    }
}

/// An invalid relay address
#[derive(Clone, Debug, PartialEq, uniffi::Error)]
pub enum RelayParseError {
    /// The scheme is invalid.
    Scheme,
    /// The path is invalid.
    Path,
    /// The event identifier is invalid.
    EventId,
}
impl std::fmt::Display for RelayParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for RelayParseError {}

/// An invalid value body or configuration URL
#[derive(Clone, Debug, PartialEq, uniffi::Error)]
pub enum RelayError {
    /// The value body is invalid.
    InvalidPayload,
    /// The configuration URL is invalid.
    InvalidUrl,
}
impl std::fmt::Display for RelayError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for RelayError {}

/// Parses a relay address
///
/// # Errors
/// Returns the address error kind from the crate.
#[uniffi::export]
pub fn parse_relay_event(uri: &str) -> Result<RelayEvent, RelayParseError> {
    event::parse_relay_event(uri)
        .map(Into::into)
        .map_err(|e| match e {
            event::ParseError::Scheme => RelayParseError::Scheme,
            event::ParseError::Path => RelayParseError::Path,
            event::ParseError::EventId => RelayParseError::EventId,
        })
}

/// Gives an artwork URL, or `None` when the origin or the event identifier is not a parse result
#[uniffi::export]
#[must_use]
pub fn relay_artwork_url(event: RelayEvent, sha256: &str) -> Option<String> {
    event::artwork_url(&event.into(), sha256)
}

/// Gives the effects of a relay change
#[uniffi::export]
#[must_use]
pub fn relay_event_change(
    current: Option<RelayEvent>,
    new: Option<RelayEvent>,
    playback_active: bool,
    client_exists: bool,
) -> RelayEventChange {
    change::relay_event_change(
        current.map(Into::into).as_ref(),
        new.map(Into::into).as_ref(),
        playback_active,
        client_exists,
    )
    .into()
}

/// Decodes a live value body
///
/// # Errors
/// Returns `InvalidPayload` for a body that the crate cannot decode.
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI exposes owned bytes as Kotlin arrays"
)]
pub fn decode_live_value(body: Vec<u8>) -> Result<Option<RelayValuePayload>, RelayError> {
    live_value::decode_live_value(&body)
        .map(|p| p.map(Into::into))
        .map_err(|_| RelayError::InvalidPayload)
}

/// The binding type for `live_value::PayloadKind`
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum RelayPayloadKind {
    /// A payload of one song.
    Song,
    /// A payload of the show that plays the songs.
    Show,
    /// Each other payload, for example `type` `chapter`.
    Other,
}

impl From<live_value::PayloadKind> for RelayPayloadKind {
    fn from(value: live_value::PayloadKind) -> Self {
        match value {
            live_value::PayloadKind::Song => Self::Song,
            live_value::PayloadKind::Show => Self::Show,
            live_value::PayloadKind::Other => Self::Other,
        }
    }
}

/// Gives the kind of a payload (musicindex ADR 0146 R-BOOSTSONG-1).
#[must_use]
#[uniffi::export]
pub fn relay_payload_kind(payload: RelayValuePayload) -> RelayPayloadKind {
    live_value::LiveValuePayload::from(payload).kind().into()
}

/// Decodes a metadata snapshot
///
/// # Errors
/// Returns `InvalidPayload` for a body that the crate cannot decode.
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI exposes owned bytes as Kotlin arrays"
)]
pub fn decode_metadata_snapshot(body: Vec<u8>) -> Result<Option<RelayValuePayload>, RelayError> {
    live_value::decode_metadata_snapshot(&body)
        .map(|p| p.map(Into::into))
        .map_err(|_| RelayError::InvalidPayload)
}

/// The plain fields of a payment route
#[derive(Clone, Debug, uniffi::Record)]
pub struct RelayRoute {
    /// The route type, `node` or `lnaddress`.
    pub kind: String,
    /// The node public key or the lightning address.
    pub address: String,
    /// The recipient name.
    pub name: Option<String>,
    /// The share of the route.
    pub split: Option<f64>,
    /// The fee flag.
    pub fee: bool,
    /// The custom key.
    pub custom_key: Option<String>,
    /// The custom value.
    pub custom_value: Option<String>,
}

/// Validates one payment route through the crate
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn payable_destination(route: RelayRoute) -> Option<RelayValueDestination> {
    live_value::payable_destination(
        &route.kind,
        &route.address,
        route.name.as_deref(),
        route.split,
        route.fee,
        route.custom_key.as_deref(),
        route.custom_value.as_deref(),
    )
    .map(Into::into)
}

/// The plain fields of one track play
#[derive(Clone, Debug, uniffi::Record)]
pub struct RelayTrackPlay {
    /// The track title.
    pub title: String,
    /// The feed GUID.
    pub feed_guid: String,
    /// The track GUID.
    pub item_guid: String,
    /// The feed title.
    pub feed_title: Option<String>,
    /// The identifier of the play.
    pub play_id: String,
    /// The payable destinations of the track.
    pub destinations: Vec<RelayValueDestination>,
}

/// Gives a value payload for one track play
#[uniffi::export]
#[must_use]
pub fn on_demand_payload(play: RelayTrackPlay) -> Option<RelayValuePayload> {
    live_value::on_demand_payload(
        &play.title,
        &play.feed_guid,
        &play.item_guid,
        play.feed_title.as_deref(),
        &play.play_id,
        play.destinations.into_iter().map(Into::into).collect(),
    )
    .map(Into::into)
}

/// The polling client configuration
#[derive(Clone, Debug, uniffi::Record)]
pub struct RelaySocketIoConfig {
    /// The polling URL.
    pub polling_url: String,
    /// The namespace, usually `/event`.
    pub namespace: String,
    /// The event name, usually `remoteValue`.
    pub event_name: String,
}

/// The event stream client state
#[derive(Debug, uniffi::Object)]
pub struct RelayEventStreamClient {
    machine: Mutex<event_stream::EventStreamClient>,
}

#[uniffi::export]
impl RelayEventStreamClient {
    /// Makes an idle client
    #[uniffi::constructor]
    #[must_use]
    pub fn new(config: RelayEventStreamConfig) -> Self {
        Self {
            machine: Mutex::new(event_stream::EventStreamClient::new(config.into())),
        }
    }
    /// Gives the commands for one input
    ///
    /// # Panics
    /// Panics if the crate exhausts its operation tokens.
    pub fn handle(&self, input: RelayEventStreamInput) -> Vec<RelayEventStreamCommand> {
        crate::lock(&self.machine)
            .step(input.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }
}

/// The polling client state
#[derive(Debug, uniffi::Object)]
pub struct RelaySocketIoEventClient {
    machine: Mutex<socket_io::SocketIoEventClient>,
}

#[uniffi::export]
impl RelaySocketIoEventClient {
    /// Makes an idle client
    ///
    /// # Errors
    /// Returns `InvalidUrl` if the URL parser rejects the polling URL.
    #[uniffi::constructor]
    pub fn new(config: RelaySocketIoConfig) -> Result<Self, RelayError> {
        Ok(Self {
            machine: Mutex::new(socket_io::SocketIoEventClient::new(
                socket_io::SocketIoConfig {
                    polling_url: config
                        .polling_url
                        .parse()
                        .map_err(|_| RelayError::InvalidUrl)?,
                    namespace: config.namespace,
                    event_name: config.event_name,
                },
            )),
        })
    }
    /// Gives the commands for one input
    ///
    /// # Panics
    /// Panics if the crate exhausts its operation tokens.
    pub fn handle(&self, input: RelaySocketIoInput) -> Vec<RelaySocketIoCommand> {
        crate::lock(&self.machine)
            .step(input.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }
}

/// Song keys and connection history
#[derive(Debug, Default, uniffi::Object)]
pub struct SocketIoSongKeys {
    machine: Mutex<song_keys::SocketIoSongKeys>,
}

#[uniffi::export]
impl SocketIoSongKeys {
    /// Makes an empty song key history
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Records a connection status
    pub fn status(&self, status: RelayStatus) {
        crate::lock(&self.machine).status(&status.into());
    }
    /// Gives the action for a song key
    pub fn key(&self, key: &str) -> RelaySongKeyAction {
        crate::lock(&self.machine).key(key).into()
    }
    /// Ends a gap after a repeated state
    pub fn repeated_state(&self) {
        crate::lock(&self.machine).repeated_state();
    }
    /// Starts a new session
    pub fn new_session(&self) {
        crate::lock(&self.machine).new_session();
    }
    /// Clears the song key history
    pub fn reset(&self) {
        crate::lock(&self.machine).reset();
    }
}

use musicindex_relay_client::{display_timing, remote_value_display, track_display};

/// The artwork source (Rainbrook ADR 0008).
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum RelayArtwork {
    /// Artwork in the relay cache (Rainbrook ADR 0008).
    Relay {
        /// The lowercase SHA-256 hash (Rainbrook ADR 0008).
        sha256: String,
        /// The JPEG or PNG MIME type (Rainbrook ADR 0008).
        mime: String,
    },
    /// Artwork at a web URL (Rainbrook ADR 0008).
    Url {
        /// The payload URL text (Rainbrook ADR 0008).
        url: String,
    },
}

/// The paired value identifiers (Rainbrook ADR 0012).
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RelayValueIdentity {
    /// The event GUID (Rainbrook ADR 0012).
    pub event_guid: String,
    /// The block GUID (Rainbrook ADR 0012).
    pub block_guid: String,
}

/// One funding link (Rainbrook ADR 0031).
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RelaySupportLink {
    /// The payload URL text (Rainbrook ADR 0031).
    pub url: String,
    /// The nonempty label (Rainbrook ADR 0031).
    pub label: Option<String>,
    /// The label or host name (Rainbrook ADR 0031 rule 15).
    pub shown_text: String,
}

/// A Gregorian calendar day (Rainbrook ADR 0031).
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RelayPublicationDay {
    /// The year (Rainbrook ADR 0031).
    pub year: u32,
    /// The month (Rainbrook ADR 0031).
    pub month: u32,
    /// The day (Rainbrook ADR 0031).
    pub day: u32,
}

/// The type of spoken part (publisher ADR 0057 R-PART-11)
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Enum)]
pub enum SpokenPartKind {
    /// A talk break
    Talk,
    /// A live set
    LiveSet,
}

impl From<track_display::SpokenPartKind> for SpokenPartKind {
    fn from(value: track_display::SpokenPartKind) -> Self {
        match value {
            track_display::SpokenPartKind::Talk => Self::Talk,
            track_display::SpokenPartKind::LiveSet => Self::LiveSet,
        }
    }
}

impl From<SpokenPartKind> for track_display::SpokenPartKind {
    fn from(value: SpokenPartKind) -> Self {
        match value {
            SpokenPartKind::Talk => Self::Talk,
            SpokenPartKind::LiveSet => Self::LiveSet,
        }
    }
}

/// A decoded display state (Rainbrook ADR 0008).
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RelayTrackDisplay {
    /// The artist (Rainbrook ADR 0008).
    pub artist: String,
    /// The title (Rainbrook ADR 0008).
    pub title: String,
    /// The artwork (Rainbrook ADR 0008).
    pub artwork: Option<RelayArtwork>,
    /// The value identity (Rainbrook ADR 0012).
    pub value: Option<RelayValueIdentity>,
    /// The nonempty album (Rainbrook ADR 0019).
    pub album: Option<String>,
    /// The ICY title (Rainbrook ADR 0024).
    pub song_line: Option<String>,
    /// The segment identity (Rainbrook ADR 0030).
    pub play_id: Option<String>,
    /// The correct links in the first three entries (Rainbrook ADR 0031).
    pub funding: Vec<RelaySupportLink>,
    /// The publication day (Rainbrook ADR 0031).
    pub pub_date: Option<RelayPublicationDay>,
    /// The type of spoken part
    #[uniffi(default = None)]
    pub kind: Option<SpokenPartKind>,
}

/// The live block type (Rainbrook ADR 0038).
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum RelayBlockType {
    /// A music block (Rainbrook ADR 0038).
    Music,
    /// A chapter block (Rainbrook ADR 0038).
    Chapter,
    /// A podcast block (Rainbrook ADR 0038).
    Podcast,
    /// A different block (Rainbrook ADR 0038).
    Other,
}

/// The block types selected for auto-boost (Rainbrook ADR 0038).
///
/// The field defaults are the default selection: music only. In Swift and Kotlin, a new record
/// with no arguments gives that selection.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Rainbrook ADR 0038 selects four independent block types"
)]
pub struct RelayBlockSelection {
    /// Selects music (Rainbrook ADR 0038).
    #[uniffi(default = true)]
    pub music: bool,
    /// Selects chapters (Rainbrook ADR 0038).
    #[uniffi(default = false)]
    pub chapter: bool,
    /// Selects podcasts (Rainbrook ADR 0038).
    #[uniffi(default = false)]
    pub podcast: bool,
    /// Selects other blocks (Rainbrook ADR 0038).
    #[uniffi(default = false)]
    pub other: bool,
}
impl From<track_display::Artwork> for RelayArtwork {
    fn from(value: track_display::Artwork) -> Self {
        match value {
            track_display::Artwork::Relay { sha256, mime } => Self::Relay { sha256, mime },
            track_display::Artwork::Url { url } => Self::Url { url },
        }
    }
}
impl From<RelayArtwork> for track_display::Artwork {
    fn from(value: RelayArtwork) -> Self {
        match value {
            RelayArtwork::Relay { sha256, mime } => Self::Relay { sha256, mime },
            RelayArtwork::Url { url } => Self::Url { url },
        }
    }
}
impl From<track_display::ValueIdentity> for RelayValueIdentity {
    fn from(value: track_display::ValueIdentity) -> Self {
        Self {
            event_guid: value.event_guid,
            block_guid: value.block_guid,
        }
    }
}
impl From<RelayValueIdentity> for track_display::ValueIdentity {
    fn from(value: RelayValueIdentity) -> Self {
        Self {
            event_guid: value.event_guid,
            block_guid: value.block_guid,
        }
    }
}
impl From<track_display::SupportLink> for RelaySupportLink {
    fn from(value: track_display::SupportLink) -> Self {
        Self {
            url: value.url,
            label: value.label,
            shown_text: value.shown_text,
        }
    }
}
impl From<RelaySupportLink> for track_display::SupportLink {
    fn from(value: RelaySupportLink) -> Self {
        Self {
            url: value.url,
            label: value.label,
            shown_text: value.shown_text,
        }
    }
}
impl From<track_display::PublicationDay> for RelayPublicationDay {
    fn from(value: track_display::PublicationDay) -> Self {
        Self {
            year: value.year,
            month: value.month,
            day: value.day,
        }
    }
}
impl From<RelayPublicationDay> for track_display::PublicationDay {
    fn from(value: RelayPublicationDay) -> Self {
        Self {
            year: value.year,
            month: value.month,
            day: value.day,
        }
    }
}
impl From<track_display::TrackDisplay> for RelayTrackDisplay {
    fn from(value: track_display::TrackDisplay) -> Self {
        Self {
            artist: value.artist,
            title: value.title,
            artwork: value.artwork.map(Into::into),
            value: value.value.map(Into::into),
            album: value.album,
            song_line: value.song_line,
            play_id: value.play_id,
            funding: value.funding.into_iter().map(Into::into).collect(),
            pub_date: value.pub_date.map(Into::into),
            kind: value.kind.map(Into::into),
        }
    }
}
impl From<RelayTrackDisplay> for track_display::TrackDisplay {
    fn from(value: RelayTrackDisplay) -> Self {
        Self {
            artist: value.artist,
            title: value.title,
            artwork: value.artwork.map(Into::into),
            value: value.value.map(Into::into),
            album: value.album,
            song_line: value.song_line,
            play_id: value.play_id,
            funding: value.funding.into_iter().map(Into::into).collect(),
            pub_date: value.pub_date.map(Into::into),
            kind: value.kind.map(Into::into),
        }
    }
}
impl From<remote_value_display::LiveBlockType> for RelayBlockType {
    fn from(value: remote_value_display::LiveBlockType) -> Self {
        match value {
            remote_value_display::LiveBlockType::Music => Self::Music,
            remote_value_display::LiveBlockType::Chapter => Self::Chapter,
            remote_value_display::LiveBlockType::Podcast => Self::Podcast,
            remote_value_display::LiveBlockType::Other => Self::Other,
        }
    }
}
impl From<RelayBlockType> for remote_value_display::LiveBlockType {
    fn from(value: RelayBlockType) -> Self {
        match value {
            RelayBlockType::Music => Self::Music,
            RelayBlockType::Chapter => Self::Chapter,
            RelayBlockType::Podcast => Self::Podcast,
            RelayBlockType::Other => Self::Other,
        }
    }
}
impl From<remote_value_display::LiveBlockSelection> for RelayBlockSelection {
    fn from(value: remote_value_display::LiveBlockSelection) -> Self {
        Self {
            music: value.music,
            chapter: value.chapter,
            podcast: value.podcast,
            other: value.other,
        }
    }
}
impl From<RelayBlockSelection> for remote_value_display::LiveBlockSelection {
    fn from(value: RelayBlockSelection) -> Self {
        Self {
            music: value.music,
            chapter: value.chapter,
            podcast: value.podcast,
            other: value.other,
        }
    }
}

/// Decodes a display payload (Rainbrook ADR 0008).
///
/// # Errors
/// Returns `InvalidPayload` for invalid track data or artwork.
#[uniffi::export]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI exposes owned bytes")]
pub fn decode_track_display(body: Vec<u8>) -> Result<Option<RelayTrackDisplay>, RelayError> {
    track_display::decode_track_display(&body)
        .map(|v| v.map(Into::into))
        .map_err(|_| RelayError::InvalidPayload)
}
/// Gives the block type (Rainbrook ADR 0038).
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI exposes owned bytes")]
pub fn relay_block_type(payload: Vec<u8>) -> Option<RelayBlockType> {
    remote_value_display::block_type(&payload).map(Into::into)
}
/// Gives the selected song key (Rainbrook ADR 0038).
#[uniffi::export]
#[must_use]
pub fn relay_song_key(
    track: RelayTrackDisplay,
    block_type: RelayBlockType,
    selection: RelayBlockSelection,
) -> String {
    remote_value_display::song_key(&track.into(), block_type.into(), &selection.into())
}
/// Maps a remote payload to a track (Rainbrook ADR 0032).
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI exposes owned bytes")]
pub fn remote_value_track(payload: Vec<u8>) -> Option<RelayTrackDisplay> {
    remote_value_display::remote_value_track(&payload).map(Into::into)
}
/// Gives one funding link with the check of the funding entries of `decode_track_display`
/// (Rainbrook ADR 0031 rule 2). A URL that is not `http` or `https` with a host gives no link.
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI exposes owned strings"
)]
pub fn relay_support_link(url: String, label: Option<String>) -> Option<RelaySupportLink> {
    track_display::support_link(&url, label.as_deref()).map(Into::into)
}
/// Gives the display delay in milliseconds (Rainbrook ADR 0008).
#[uniffi::export]
#[must_use]
pub fn display_delay_milliseconds(buffered_ahead: f64) -> u64 {
    display_timing::display_delay_milliseconds(buffered_ahead)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::poison;

    #[test]
    fn a_poisoned_event_stream_client_does_not_panic() {
        let client = RelayEventStreamClient::new(RelayEventStreamConfig {
            snapshot_url: "https://example.org/snapshot".to_owned(),
            stream_url: "https://example.org/stream".to_owned(),
            event_name: "remoteValue".to_owned(),
            replay_count: 0,
            continue_codes: Vec::new(),
            watchdog_seconds: 35,
        });
        poison(&client.machine);
        assert_ne!(client.handle(RelayEventStreamInput::Start).len(), 0);
    }

    #[test]
    fn a_poisoned_socket_io_client_does_not_panic() {
        let client = RelaySocketIoEventClient::new(RelaySocketIoConfig {
            polling_url: "https://example.org/socket.io/".to_owned(),
            namespace: "/event".to_owned(),
            event_name: "remoteValue".to_owned(),
        })
        .expect("valid polling URL");
        poison(&client.machine);
        assert_ne!(client.handle(RelaySocketIoInput::Start).len(), 0);
    }

    #[test]
    fn poisoned_song_keys_do_not_panic() {
        let keys = SocketIoSongKeys::new();
        poison(&keys.machine);
        keys.repeated_state();
        keys.new_session();
        let _action = keys.key("a");
        keys.reset();
    }
}

use musicindex_relay_client::live_item;

/// One `podcast:liveValue` of a live item
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct LiveValueTag {
    /// The `uri` attribute.
    pub uri: String,
    /// The `protocol` attribute.
    pub protocol: String,
}

/// The protocol of a selected live value
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Enum)]
pub enum LiveValueProtocol {
    /// `musicindex`: the `uri` gives a discovery document.
    MusicIndex,
    /// `socket.io`: the `uri` is a Socket.IO address.
    SocketIo,
}

/// The live value that the client uses
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct SelectedLiveValue {
    /// The `uri` of the value, as the feed gives it.
    pub uri: String,
    /// The protocol of the value.
    pub protocol: LiveValueProtocol,
}

/// Selects the live value of a live item (Studio ADR 0323 item 4)
#[uniffi::export]
#[must_use]
pub fn select_live_value(values: Vec<LiveValueTag>) -> Option<SelectedLiveValue> {
    let values: Vec<_> = values.into_iter().map(Into::into).collect();
    live_item::select_live_value(&values).map(|v| SelectedLiveValue {
        uri: v.uri,
        protocol: match v.protocol {
            live_item::LiveValueProtocol::MusicIndex => LiveValueProtocol::MusicIndex,
            live_item::LiveValueProtocol::SocketIo => LiveValueProtocol::SocketIo,
        },
    })
}

/// The resolved URLs of a `musicindex` discovery document (relay ADR 0015 R-MI-2)
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct LiveItemDocument {
    /// The event id.
    pub event_id: String,
    /// The latest snapshot.
    pub metadata_url: String,
    /// The current `remoteValue`.
    pub remote_value_url: String,
    /// The SSE stream.
    pub events_url: String,
    /// The Socket.IO address.
    pub socket_io_url: String,
    /// The display snapshot of a reserved event.
    pub display_url: Option<String>,
    /// The display stream of a reserved event.
    pub display_events_url: Option<String>,
}

/// An error of a discovery document
#[derive(Clone, Debug, PartialEq, uniffi::Error)]
pub enum LiveItemDocumentError {
    /// The document URL is not an absolute HTTPS URL.
    DocumentUrl,
    /// The body is not a JSON object.
    Json,
    /// The field `protocol` is not `musicindex`.
    OtherProtocol,
    /// The field `version` is a number other than 1.
    OtherVersion,
    /// A field is missing or not valid.
    Field {
        /// The name of the field.
        name: String,
    },
}
impl std::fmt::Display for LiveItemDocumentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for LiveItemDocumentError {}

/// Parses a `musicindex` discovery document (relay ADR 0015 R-MI-2 and R-MI-3)
///
/// `document_url` is the URL of the response after each redirect.
///
/// # Errors
/// Returns the document error kind from the crate.
#[uniffi::export]
pub fn parse_live_item_document(
    body: &str,
    document_url: &str,
) -> Result<LiveItemDocument, LiveItemDocumentError> {
    live_item::parse_live_item_document(body, document_url)
        .map(Into::into)
        .map_err(|e| match e {
            live_item::DocumentError::DocumentUrl => LiveItemDocumentError::DocumentUrl,
            live_item::DocumentError::Json => LiveItemDocumentError::Json,
            live_item::DocumentError::Protocol => LiveItemDocumentError::OtherProtocol,
            live_item::DocumentError::Version => LiveItemDocumentError::OtherVersion,
            live_item::DocumentError::Field(name) => LiveItemDocumentError::Field {
                name: name.to_owned(),
            },
        })
}

impl From<LiveValueTag> for live_item::LiveValueTag {
    fn from(value: LiveValueTag) -> Self {
        Self {
            uri: value.uri,
            protocol: value.protocol,
        }
    }
}

impl From<live_item::LiveValueTag> for LiveValueTag {
    fn from(value: live_item::LiveValueTag) -> Self {
        Self {
            uri: value.uri,
            protocol: value.protocol,
        }
    }
}

impl From<LiveItemDocument> for live_item::LiveItemDocument {
    fn from(value: LiveItemDocument) -> Self {
        Self {
            event_id: value.event_id,
            metadata_url: value.metadata_url,
            remote_value_url: value.remote_value_url,
            events_url: value.events_url,
            socket_io_url: value.socket_io_url,
            display_url: value.display_url,
            display_events_url: value.display_events_url,
        }
    }
}

impl From<live_item::LiveItemDocument> for LiveItemDocument {
    fn from(value: live_item::LiveItemDocument) -> Self {
        Self {
            event_id: value.event_id,
            metadata_url: value.metadata_url,
            remote_value_url: value.remote_value_url,
            events_url: value.events_url,
            socket_io_url: value.socket_io_url,
            display_url: value.display_url,
            display_events_url: value.display_events_url,
        }
    }
}

/// The live data source (Rainbrook ADR 0032 rule 3)
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Enum)]
pub enum LiveSource {
    /// The relay display routes.
    Relay,
    /// The Socket.IO event.
    SocketIo,
}
/// The event and source of a live item (Rainbrook ADR 0032 item 15)
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct LiveItemEvent {
    /// The relay address and routes.
    pub event: RelayEvent,
    /// The document source, or no source when rule 3 selects it.
    pub source: Option<LiveSource>,
}
/// The next step for the live values (Rainbrook ADR 0032 item 13)
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum LiveItemPlan {
    /// No value can be read.
    None,
    /// Read this event.
    Event {
        /// The event and its source.
        value: LiveItemEvent,
    },
    /// Fetch this document.
    Document {
        /// The document URL.
        url: String,
        /// The event of the first Socket.IO value.
        fallback: Option<LiveItemEvent>,
    },
}

impl From<LiveSource> for live_item::LiveSource {
    fn from(value: LiveSource) -> Self {
        match value {
            LiveSource::Relay => Self::Relay,
            LiveSource::SocketIo => Self::SocketIo,
        }
    }
}

impl From<live_item::LiveSource> for LiveSource {
    fn from(value: live_item::LiveSource) -> Self {
        match value {
            live_item::LiveSource::Relay => Self::Relay,
            live_item::LiveSource::SocketIo => Self::SocketIo,
        }
    }
}

impl From<LiveItemEvent> for live_item::LiveItemEvent {
    fn from(value: LiveItemEvent) -> Self {
        Self {
            event: value.event.into(),
            source: value.source.map(Into::into),
        }
    }
}

impl From<live_item::LiveItemEvent> for LiveItemEvent {
    fn from(value: live_item::LiveItemEvent) -> Self {
        Self {
            event: value.event.into(),
            source: value.source.map(Into::into),
        }
    }
}

/// Plans the live value read (Rainbrook ADR 0032 item 13)
#[uniffi::export]
#[must_use]
pub fn plan_live_item(values: Vec<LiveValueTag>) -> LiveItemPlan {
    let values: Vec<_> = values.into_iter().map(Into::into).collect();
    match live_item::plan_live_item(&values) {
        live_item::LiveItemPlan::None => LiveItemPlan::None,
        live_item::LiveItemPlan::Event(value) => LiveItemPlan::Event {
            value: value.into(),
        },
        live_item::LiveItemPlan::Document { url, fallback } => LiveItemPlan::Document {
            url,
            fallback: fallback.map(Into::into),
        },
    }
}
/// The binding type for `live_item::LiveDocumentResult`.
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum LiveDocumentResult {
    /// The document gives a relay event.
    Event {
        /// The event and its source.
        event: LiveItemEvent,
    },
    /// The relay reports a missing event.
    NoEvent,
    /// The app counts this result as one `LiveValueInput::ConnectionFailed`.
    Failed,
}

/// Reads a live document response. The app gives the response URL after redirects.
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI exposes owned bytes")]
pub fn read_live_document(status: u16, body: Vec<u8>, document_url: &str) -> LiveDocumentResult {
    match live_item::read_live_document(status, &body, document_url) {
        live_item::LiveDocumentResult::Event(event) => LiveDocumentResult::Event {
            event: event.into(),
        },
        live_item::LiveDocumentResult::NoEvent => LiveDocumentResult::NoEvent,
        live_item::LiveDocumentResult::Failed => LiveDocumentResult::Failed,
    }
}

/// Gives the wait interval in seconds. Use 0 for the first retry.
#[uniffi::export]
#[must_use]
pub fn backoff_seconds(attempt: u32) -> u32 {
    event_stream::backoff_seconds(attempt)
}

/// Gives the event of a document response (Rainbrook ADR 0032 items 14 and 15)
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI exposes owned bytes")]
pub fn resolve_live_item_document(
    status: u16,
    body: Vec<u8>,
    document_url: &str,
    fallback: Option<LiveItemEvent>,
) -> Option<LiveItemEvent> {
    live_item::resolve_live_item_document(status, &body, document_url, fallback.map(Into::into))
        .map(Into::into)
}
/// Gives the event and source of a document (Rainbrook ADR 0032 item 15)
#[uniffi::export]
#[must_use]
pub fn live_item_event(document: LiveItemDocument) -> Option<LiveItemEvent> {
    live_item::live_item_event(&document.into()).map(Into::into)
}
/// Selects the source from a display response (Rainbrook ADR 0032 rule 3)
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI exposes owned bytes")]
pub fn decide_live_source(status: Option<u16>, body: Option<Vec<u8>>) -> LiveSource {
    live_item::decide_live_source(status, body.as_deref()).into()
}

/// The binding type for `live_item::LiveValuePlan`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum LiveValuePlan {
    /// Fetch this document.
    Document {
        /// The document URL.
        url: String,
    },
    /// Read this event.
    Event {
        /// The event and its source.
        event: LiveItemEvent,
    },
}

/// Plans each usable live value in protocol sequence
#[uniffi::export]
#[must_use]
pub fn plan_live_values(values: Vec<LiveValueTag>) -> Vec<LiveValuePlan> {
    let values: Vec<_> = values.into_iter().map(Into::into).collect();
    live_item::plan_live_values(&values)
        .into_iter()
        .map(|plan| match plan {
            live_item::LiveValuePlan::Document { url } => LiveValuePlan::Document { url },
            live_item::LiveValuePlan::Event(event) => LiveValuePlan::Event {
                event: event.into(),
            },
        })
        .collect()
}

/// The binding type for `live_item::LiveValueInput`
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Enum)]
pub enum LiveValueInput {
    /// The connection is live.
    Connected,
    /// A connection failure.
    ConnectionFailed,
    /// The live value has no event or the relay stopped with a terminal status.
    Ended,
}

impl From<LiveValueInput> for live_item::LiveValueInput {
    fn from(value: LiveValueInput) -> Self {
        match value {
            LiveValueInput::Connected => Self::Connected,
            LiveValueInput::ConnectionFailed => Self::ConnectionFailed,
            LiveValueInput::Ended => Self::Ended,
        }
    }
}

impl From<live_item::LiveValueInput> for LiveValueInput {
    fn from(value: live_item::LiveValueInput) -> Self {
        match value {
            live_item::LiveValueInput::Connected => Self::Connected,
            live_item::LiveValueInput::ConnectionFailed => Self::ConnectionFailed,
            live_item::LiveValueInput::Ended => Self::Ended,
        }
    }
}

/// Gives the live value input for a relay stop.
#[uniffi::export]
#[must_use]
pub fn live_value_input_for_stop(reason: RelayStopReason) -> Option<LiveValueInput> {
    live_item::live_value_input_for_stop(reason.into()).map(Into::into)
}

/// The binding type for `live_item::LiveValueChange`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct LiveValueChange {
    /// The current index, or no index for no values.
    pub current: Option<u32>,
    /// The index changed.
    pub changed: bool,
    /// The time in seconds before the app connects to the current value.
    pub wait_seconds: u32,
}

impl From<live_item::LiveValueChange> for LiveValueChange {
    fn from(value: live_item::LiveValueChange) -> Self {
        Self {
            current: value.current,
            changed: value.changed,
            wait_seconds: value.wait_seconds,
        }
    }
}

/// The binding object for `live_item::LiveValueRotation`
#[derive(Debug, uniffi::Object)]
pub struct LiveValueRotation {
    machine: Mutex<live_item::LiveValueRotation>,
}

#[uniffi::export]
impl LiveValueRotation {
    /// Starts at the first value
    #[uniffi::constructor]
    #[must_use]
    pub fn new(value_count: u32) -> Self {
        Self {
            machine: Mutex::new(live_item::LiveValueRotation::new(value_count)),
        }
    }

    /// Gives the current index, or no index for no values
    #[must_use]
    pub fn current(&self) -> Option<u32> {
        self.machine
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .current()
    }

    /// Applies one connection result and gives the current index
    pub fn step(&self, input: LiveValueInput) -> LiveValueChange {
        self.machine
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .step(input.into())
            .into()
    }
}

//! The live value of a live item and the `musicindex` discovery document (Studio ADR
//! 0323 item 4, relay ADR 0015 R-MI-2 and R-MI-3).
//!
//! A live item can have more than one `podcast:liveValue`, each with a `uri` and a
//! `protocol`, in the sequence of the feed. [`select_live_value`] selects the value
//! that the client uses. [`parse_live_item_document`] reads the document at the
//! `uri` of a `musicindex` value. The app fetches the document. This module makes no
//! network call (musicindex ADR 0121 R-IO-1).

use std::fmt;

use serde_json::{Map, Value};
use url::Url;

use crate::event_stream::{EventStreamStopReason, backoff_seconds};

/// The protocol name of the Music Index value (Studio ADR 0323 item 5).
const MUSICINDEX: &str = "musicindex";

/// The protocol name of the Socket.IO value.
const SOCKET_IO: &str = "socket.io";

/// The document version that this client reads (relay ADR 0015 R-MI-3).
const VERSION: u64 = 1;

/// The longest resolved URL, in bytes. A longer URL is not valid. The limit keeps
/// each text of the result far below the string limit of the binding (musicindex
/// ADR 0121 R-IO-3).
const MAX_URL_BYTES: usize = 65_536;

/// One `podcast:liveValue` of a live item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveValueTag {
    /// The `uri` attribute.
    pub uri: String,
    /// The `protocol` attribute.
    pub protocol: String,
}

/// The protocol of a selected live value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiveValueProtocol {
    /// `musicindex`: the `uri` gives a discovery document (relay ADR 0015).
    MusicIndex,
    /// `socket.io`: the `uri` is a Socket.IO address.
    SocketIo,
}

/// The live value that the client uses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectedLiveValue {
    /// The `uri` of the value, as the feed gives it.
    pub uri: String,
    /// The protocol of the value.
    pub protocol: LiveValueProtocol,
}

fn protocol_of(tag: &LiveValueTag) -> Option<LiveValueProtocol> {
    if tag.uri.trim().is_empty() {
        return None;
    }
    let protocol = tag.protocol.trim();
    if protocol.eq_ignore_ascii_case(MUSICINDEX) {
        Some(LiveValueProtocol::MusicIndex)
    } else if protocol.eq_ignore_ascii_case(SOCKET_IO) {
        Some(LiveValueProtocol::SocketIo)
    } else {
        None
    }
}

/// Selects the live value of a live item: the first `musicindex` value, else the
/// first `socket.io` value, else `None` (Studio ADR 0323 item 4).
///
/// The protocol is read with no case and with no white space at its ends. A value
/// with an empty `uri` is not a value.
#[must_use]
pub fn select_live_value(values: &[LiveValueTag]) -> Option<SelectedLiveValue> {
    [LiveValueProtocol::MusicIndex, LiveValueProtocol::SocketIo]
        .into_iter()
        .find_map(|wanted| {
            values
                .iter()
                .find(|tag| protocol_of(tag) == Some(wanted))
                .map(|tag| SelectedLiveValue {
                    uri: tag.uri.clone(),
                    protocol: wanted,
                })
        })
}

/// The resolved URLs of a `musicindex` discovery document (relay ADR 0015 R-MI-2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveItemDocument {
    /// The event id.
    pub event_id: String,
    /// The latest snapshot. It follows the instant timeline.
    pub metadata_url: String,
    /// The current `remoteValue`. It follows the listener timeline.
    pub remote_value_url: String,
    /// The SSE stream. It follows the instant timeline.
    pub events_url: String,
    /// The Socket.IO address. It follows the listener timeline.
    pub socket_io_url: String,
    /// The display snapshot of a reserved event. `None` for an other event.
    pub display_url: Option<String>,
    /// The display stream of a reserved event. `None` for an other event.
    pub display_events_url: Option<String>,
}

/// An error of a discovery document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DocumentError {
    /// The document URL is not an absolute HTTPS URL.
    DocumentUrl,
    /// The body is not a JSON object.
    Json,
    /// The field `protocol` is not `musicindex`.
    Protocol,
    /// The field `version` is a number other than 1. The document has a change
    /// that this client cannot read (relay ADR 0015 R-MI-3).
    Version,
    /// A field is missing or not valid. The value is the name of the field.
    Field(&'static str),
}

impl fmt::Display for DocumentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Field(name) => write!(f, "the field {name} is missing or not valid"),
            other => write!(f, "{other:?}"),
        }
    }
}

impl std::error::Error for DocumentError {}

/// Resolves the URL field `name` against the document URL (RFC 3986 §5). The
/// result is an HTTPS URL.
fn resolve(
    base: &Url,
    fields: &Map<String, Value>,
    name: &'static str,
) -> Result<String, DocumentError> {
    let reference = fields
        .get(name)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .ok_or(DocumentError::Field(name))?;
    base.join(reference)
        .ok()
        .filter(|url| url.scheme() == "https" && url.as_str().len() <= MAX_URL_BYTES)
        .map(String::from)
        .ok_or(DocumentError::Field(name))
}

/// Resolves a URL field that only a reserved event has. A missing field or `null`
/// gives `None`.
fn resolve_optional(
    base: &Url,
    fields: &Map<String, Value>,
    name: &'static str,
) -> Result<Option<String>, DocumentError> {
    match fields.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(_) => resolve(base, fields, name).map(Some),
    }
}

/// Parses a `musicindex` discovery document (relay ADR 0015 R-MI-2 and R-MI-3).
///
/// `body` is the body of a `200` response. `document_url` is the URL of the
/// response, after each redirect. Each URL of the document resolves against it.
/// A field that the client does not know is ignored.
///
/// # Errors
///
/// Returns [`DocumentError`] for a document URL that is not HTTPS, a body that is
/// not a JSON object, a different protocol, a different version, or a missing or
/// not valid field.
pub fn parse_live_item_document(
    body: &str,
    document_url: &str,
) -> Result<LiveItemDocument, DocumentError> {
    let base = Url::parse(document_url)
        .ok()
        .filter(|url| url.scheme() == "https" && url.has_host())
        .ok_or(DocumentError::DocumentUrl)?;
    let Ok(Value::Object(fields)) = serde_json::from_str::<Value>(body) else {
        return Err(DocumentError::Json);
    };
    if fields.get("protocol").and_then(Value::as_str) != Some(MUSICINDEX) {
        return Err(DocumentError::Protocol);
    }
    let version = fields
        .get("version")
        .and_then(Value::as_u64)
        .ok_or(DocumentError::Field("version"))?;
    if version != VERSION {
        return Err(DocumentError::Version);
    }
    let event_id = fields
        .get("event_id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
        .ok_or(DocumentError::Field("event_id"))?
        .to_owned();
    Ok(LiveItemDocument {
        event_id,
        metadata_url: resolve(&base, &fields, "metadata_url")?,
        remote_value_url: resolve(&base, &fields, "remote_value_url")?,
        events_url: resolve(&base, &fields, "events_url")?,
        socket_io_url: resolve(&base, &fields, "socket_io_url")?,
        display_url: resolve_optional(&base, &fields, "display_url")?,
        display_events_url: resolve_optional(&base, &fields, "display_events_url")?,
    })
}

/// The live data source (Rainbrook ADR 0032 rule 3)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiveSource {
    /// The relay display routes.
    Relay,
    /// The Socket.IO event.
    SocketIo,
}

/// The relay event of a live item (Rainbrook ADR 0032 item 15)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveItemEvent {
    /// The relay address and routes.
    pub event: crate::event::RelayEvent,
    /// The document source, or `None` when rule 3 selects the source.
    pub source: Option<LiveSource>,
}

/// The next step for the live values (Rainbrook ADR 0032 item 13)
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LiveItemPlan {
    /// No value can be read.
    None,
    /// Read this event.
    Event(LiveItemEvent),
    /// Fetch this document.
    Document {
        /// The selected document URL.
        url: String,
        /// The event of the first Socket.IO value.
        fallback: Option<LiveItemEvent>,
    },
}

/// Plans the live value read (Rainbrook ADR 0032 item 13)
///
/// # Examples
/// ```
/// use musicindex_relay_client::live_item::{plan_live_item, LiveItemPlan};
/// assert_eq!(plan_live_item(&[]), LiveItemPlan::None);
/// ```
#[must_use]
pub fn plan_live_item(values: &[LiveValueTag]) -> LiveItemPlan {
    let Some(selected) = select_live_value(values) else {
        return LiveItemPlan::None;
    };
    // Only the first `socket.io` value can be the fallback, as in Swift.
    let fallback = values
        .iter()
        .find(|tag| protocol_of(tag) == Some(LiveValueProtocol::SocketIo))
        .and_then(|tag| crate::event::parse_relay_event(&tag.uri).ok())
        .map(socket_io_event);
    match selected.protocol {
        LiveValueProtocol::MusicIndex if Url::parse(&selected.uri).is_ok() => {
            LiveItemPlan::Document {
                url: selected.uri,
                fallback,
            }
        }
        LiveValueProtocol::MusicIndex | LiveValueProtocol::SocketIo => {
            fallback.map_or(LiveItemPlan::None, LiveItemPlan::Event)
        }
    }
}

/// The result of a live document read (musicindex ADR 0150 R-LIVEORDER-1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LiveDocumentResult {
    /// The document gives a relay event.
    Event(LiveItemEvent),
    /// The relay reports a missing event.
    NoEvent,
    /// The app counts this result as one `LiveValueInput::ConnectionFailed`.
    Failed,
}

/// Reads a live document response. The app gives the response URL after redirects.
#[must_use]
pub fn read_live_document(status: u16, body: &[u8], document_url: &str) -> LiveDocumentResult {
    if status == 404
        && let Ok(Value::Object(fields)) = serde_json::from_slice::<Value>(body)
        && fields.get("error").and_then(Value::as_str) == Some("event_not_found")
    {
        return LiveDocumentResult::NoEvent;
    }
    if status == 200
        && let Ok(text) = std::str::from_utf8(body)
        && let Ok(document) = parse_live_item_document(text, document_url)
        && let Some(event) = live_item_event(&document)
    {
        return LiveDocumentResult::Event(event);
    }
    LiveDocumentResult::Failed
}

/// Gives the event of a document response (Rainbrook ADR 0032 items 14 and 15)
///
/// The app gives the response URL after each redirect. A missing event removes the fallback.
///
/// # Examples
/// ```
/// use musicindex_relay_client::live_item::resolve_live_item_document;
/// assert_eq!(resolve_live_item_document(500, b"", "https://example.org", None), None);
/// ```
#[must_use]
pub fn resolve_live_item_document(
    status: u16,
    body: &[u8],
    document_url: &str,
    fallback: Option<LiveItemEvent>,
) -> Option<LiveItemEvent> {
    match read_live_document(status, body, document_url) {
        LiveDocumentResult::Event(event) => Some(event),
        LiveDocumentResult::NoEvent => None,
        LiveDocumentResult::Failed => fallback,
    }
}

/// Gives the event and source of a document (Rainbrook ADR 0032 item 15)
///
/// # Examples
/// ```
/// use musicindex_relay_client::live_item::{live_item_event, LiveItemDocument, LiveSource};
/// let document = LiveItemDocument {
///     event_id: "abc".into(),
///     socket_io_url: "https://example.org/event?event_id=abc".into(),
///     metadata_url: "https://example.org/metadata".into(),
///     remote_value_url: "https://example.org/value".into(),
///     events_url: "https://example.org/events".into(),
///     display_url: None,
///     display_events_url: None,
/// };
/// assert_eq!(live_item_event(&document).unwrap().source, Some(LiveSource::SocketIo));
/// ```
#[must_use]
pub fn live_item_event(document: &LiveItemDocument) -> Option<LiveItemEvent> {
    use crate::event::{Form, RelayEvent, parse_relay_event};
    let base = parse_relay_event(&document.socket_io_url).ok()?;
    if base.form == Form::Server {
        return Some(socket_io_event(base));
    }
    if base.event_id != document.event_id {
        return None;
    }
    let reserved = document.display_url.is_some() && document.display_events_url.is_some();
    Some(LiveItemEvent {
        event: RelayEvent {
            origin: base.origin,
            event_id: document.event_id.clone(),
            form: if reserved {
                Form::LiveItems
            } else {
                Form::EventQuery
            },
            display_url: document.display_url.clone().unwrap_or(base.display_url),
            display_events_url: document
                .display_events_url
                .clone()
                .unwrap_or(base.display_events_url),
            metadata_url: document.metadata_url.clone(),
            value_events_url: document.events_url.clone(),
            socket_io_polling_url: base.socket_io_polling_url,
        },
        source: Some(if reserved {
            LiveSource::Relay
        } else {
            LiveSource::SocketIo
        }),
    })
}

/// Selects the source from a display response (Rainbrook ADR 0032 rule 3)
///
/// The status value does not select the source. Each JSON value selects the relay.
///
/// # Examples
/// ```
/// use musicindex_relay_client::live_item::{decide_live_source, LiveSource};
/// assert_eq!(decide_live_source(Some(500), Some(b"null")), LiveSource::Relay);
/// ```
#[must_use]
pub fn decide_live_source(status: Option<u16>, body: Option<&[u8]>) -> LiveSource {
    match (status, body) {
        (Some(_), Some(body)) if serde_json::from_slice::<Value>(body).is_err() => {
            LiveSource::SocketIo
        }
        _ => LiveSource::Relay,
    }
}

/// One usable live value (musicindex ADR 0150 R-LIVEORDER-1)
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LiveValuePlan {
    /// Fetch this document.
    Document {
        /// The document URL.
        url: String,
    },
    /// Read this event.
    Event(LiveItemEvent),
}

fn socket_io_event(event: crate::event::RelayEvent) -> LiveItemEvent {
    LiveItemEvent {
        source: (event.form == crate::event::Form::Server).then_some(LiveSource::SocketIo),
        event,
    }
}

/// Plans each usable live value in protocol sequence (musicindex ADR 0150 R-LIVEORDER-1)
#[must_use]
pub fn plan_live_values(values: &[LiveValueTag]) -> Vec<LiveValuePlan> {
    [LiveValueProtocol::MusicIndex, LiveValueProtocol::SocketIo]
        .into_iter()
        .flat_map(|wanted| {
            values.iter().filter_map(move |tag| {
                if protocol_of(tag) != Some(wanted) {
                    return None;
                }
                match wanted {
                    LiveValueProtocol::MusicIndex => {
                        Url::parse(&tag.uri).ok().map(|_| LiveValuePlan::Document {
                            url: tag.uri.clone(),
                        })
                    }
                    LiveValueProtocol::SocketIo => crate::event::parse_relay_event(&tag.uri)
                        .ok()
                        .map(socket_io_event)
                        .map(LiveValuePlan::Event),
                }
            })
        })
        .collect()
}

/// The failures before a value change (musicindex ADR 0150 R-LIVEORDER-1)
pub const LIVE_VALUE_FAILURES: u32 = 3;

/// One connection result (musicindex ADR 0150 R-LIVEORDER-1)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiveValueInput {
    /// The connection is live.
    Connected,
    /// A connection failure.
    ConnectionFailed,
    /// The live value has no event or the relay stopped with a terminal status.
    Ended,
}

/// Gives the live value input for a relay stop.
#[must_use]
pub fn live_value_input_for_stop(reason: EventStreamStopReason) -> Option<LiveValueInput> {
    match reason {
        EventStreamStopReason::NotFound | EventStreamStopReason::NotReserved => {
            Some(LiveValueInput::Ended)
        }
        EventStreamStopReason::Requested => None,
    }
}

/// The current value after one input (musicindex ADR 0150 R-LIVEORDER-1)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiveValueChange {
    /// The current index, or `None` for no values.
    pub current: Option<u32>,
    /// The index changed.
    pub changed: bool,
    /// The time in seconds before the app connects to the current value.
    pub wait_seconds: u32,
}

/// Connection failures and the current value (musicindex ADR 0150 R-LIVEORDER-1)
#[derive(Debug)]
pub struct LiveValueRotation {
    value_count: u32,
    index: u32,
    failures: u32,
    ends: u64,
}

impl LiveValueRotation {
    /// Starts at the first value
    #[must_use]
    pub fn new(value_count: u32) -> Self {
        Self {
            value_count,
            index: 0,
            failures: 0,
            ends: 0,
        }
    }

    /// Gives the current index, or `None` for no values
    #[must_use]
    pub fn current(&self) -> Option<u32> {
        (self.value_count > 0).then_some(self.index)
    }

    /// Applies one connection result and gives the current index
    pub fn step(&mut self, input: LiveValueInput) -> LiveValueChange {
        let before = self.current();
        let mut wait_seconds = 0;
        match input {
            LiveValueInput::Connected => {
                self.failures = 0;
                self.ends = 0;
            }
            LiveValueInput::ConnectionFailed if self.value_count > 0 => {
                self.failures += 1;
                if self.failures == LIVE_VALUE_FAILURES {
                    self.index = (self.index + 1) % self.value_count;
                    self.failures = 0;
                }
            }
            LiveValueInput::Ended if self.value_count > 0 => {
                self.index = (self.index + 1) % self.value_count;
                self.failures = 0;
                self.ends = self.ends.saturating_add(1);
                if let Some(attempt) = self.ends.checked_sub(u64::from(self.value_count)) {
                    wait_seconds = backoff_seconds(u32::try_from(attempt).unwrap_or(u32::MAX));
                }
            }
            LiveValueInput::ConnectionFailed | LiveValueInput::Ended => {}
        }
        let current = self.current();
        LiveValueChange {
            current,
            changed: before != current,
            wait_seconds,
        }
    }
}

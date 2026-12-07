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

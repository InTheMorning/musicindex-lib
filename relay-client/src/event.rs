//! Relay addresses (Rainbrook ADR 0008).

use std::fmt;
use url::Url;

/// The address form (Rainbrook ADR 0008).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Form {
    /// The liveitems path (Rainbrook ADR 0008).
    LiveItems,
    /// The event query (Rainbrook ADR 0032).
    EventQuery,
    /// A Socket.IO server with no event (musicindex ADR 0150).
    Server,
}

/// An address error kind (Rainbrook ADR 0008).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParseError {
    /// The scheme is not HTTPS (Rainbrook ADR 0008).
    Scheme,
    /// The path or host is invalid (Rainbrook ADR 0008).
    Path,
    /// The event identifier is invalid (Rainbrook ADR 0008).
    EventId,
}
impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for ParseError {}

/// A validated relay address (Rainbrook ADR 0008).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RelayEvent {
    /// The HTTPS origin, with an explicit port (Rainbrook ADR 0008).
    pub origin: String,
    /// The event identifier (Rainbrook ADR 0008).
    pub event_id: String,
    /// The input address form (Rainbrook ADR 0032).
    pub form: Form,
    /// The display snapshot URL (Rainbrook ADR 0008).
    pub display_url: String,
    /// The display stream URL (Rainbrook ADR 0008).
    pub display_events_url: String,
    /// The metadata snapshot URL (Rainbrook ADR 0018).
    pub metadata_url: String,
    /// The value stream URL (Rainbrook ADR 0018).
    pub value_events_url: String,
    /// The polling URL (Rainbrook ADR 0032).
    pub socket_io_polling_url: String,
}

// URLComponents decodes one time and keeps dot segments. Url::parse normalizes them.
pub(crate) fn decode(text: &str) -> Option<String> {
    let mut bytes = Vec::new();
    let mut rest = text.as_bytes().iter().copied();
    while let Some(byte) = rest.next() {
        if byte == b'%' {
            let high = char::from(rest.next()?).to_digit(16)?;
            let low = char::from(rest.next()?).to_digit(16)?;
            bytes.push(u8::try_from(high * 16 + low).ok()?);
        } else {
            bytes.push(byte);
        }
    }
    String::from_utf8(bytes).ok()
}

/// Parses a relay address (Rainbrook ADR 0008 and ADR 0032).
///
/// # Errors
/// Returns the scheme, path or event identifier error kind.
pub fn parse_relay_event(uri: &str) -> Result<RelayEvent, ParseError> {
    let text = uri.trim();
    let (scheme, rest) = text.split_once(':').ok_or(ParseError::Scheme)?;
    if !scheme.eq_ignore_ascii_case("https") {
        return Err(ParseError::Scheme);
    }
    let rest = rest.strip_prefix("//").ok_or(ParseError::Path)?;
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = rest[..authority_end].rsplit('@').next().unwrap_or_default();
    if authority.is_empty() {
        return Err(ParseError::Path);
    }
    let parsed = Url::parse(text).map_err(|_| ParseError::Scheme)?;
    let parsed_host = parsed.host_str().ok_or(ParseError::Path)?;
    let raw_host = if authority.starts_with('[') {
        authority
            .split_once(']')
            .map(|(host, _)| format!("{host}]"))
    } else {
        Some(authority.split(':').next().unwrap_or_default().to_owned())
    };
    let raw_host = raw_host
        .and_then(|host| decode(&host))
        .ok_or(ParseError::Scheme)?;
    let host = if raw_host.is_ascii() {
        raw_host.as_str()
    } else {
        parsed_host
    };
    let explicit_port = if authority.starts_with('[') {
        authority
            .split_once(']')
            .and_then(|(_, tail)| tail.strip_prefix(':'))
    } else {
        authority.rsplit_once(':').map(|(_, port)| port)
    };
    let port = explicit_port
        .filter(|p| !p.is_empty())
        .map(|p| p.parse::<u16>().map_err(|_| ParseError::Scheme))
        .transpose()?;
    let mut origin = port.map_or_else(
        || format!("https://{host}"),
        |p| format!("https://{host}:{p}"),
    );
    let tail = rest[authority_end..].split('#').next().unwrap_or_default();
    let (raw_path, query) = tail
        .split_once('?')
        .map_or((tail, None), |(p, q)| (p, Some(q)));
    let path = decode(raw_path).ok_or(ParseError::Path)?;
    let normalized = path.strip_suffix('/').unwrap_or(&path);
    if matches!(path.as_str(), "" | "/") && query.is_none() {
        return Ok(event_routes(origin, String::new(), Form::Server));
    }
    let (id, form) = if (host.eq_ignore_ascii_case("thesplitkit.com")
        || host.eq_ignore_ascii_case("www.thesplitkit.com"))
        && explicit_port.is_none()
        && !rest[..authority_end].contains('@')
        && query.is_none()
        && normalized.starts_with("/live/")
    {
        let id = normalized.strip_prefix("/live/").ok_or(ParseError::Path)?;
        if id.is_empty() {
            return Err(ParseError::Path);
        }
        origin = "https://curiohoster.com".into();
        (id.to_owned(), Form::EventQuery)
    } else if let Some(id) = normalized
        .strip_prefix("/v1/liveitems/")
        .filter(|id| !id.is_empty() && query.is_none())
    {
        (id.to_owned(), Form::LiveItems)
    } else if path == "/event" {
        let item = query
            .into_iter()
            .flat_map(|q| q.split('&'))
            .find_map(|item| {
                let (key, value) = item
                    .split_once('=')
                    .map_or((item, None), |(k, v)| (k, Some(v)));
                (decode(key).as_deref() == Some("event_id")).then_some(value)
            })
            .flatten()
            .and_then(decode)
            .filter(|v| !v.is_empty())
            .ok_or(ParseError::Path)?;
        (item, Form::EventQuery)
    } else {
        return Err(ParseError::Path);
    };
    if id.len() > 128
        || !id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
    {
        return Err(ParseError::EventId);
    }
    Ok(event_routes(origin, id, form))
}

fn event_routes(origin: String, id: String, form: Form) -> RelayEvent {
    if form == Form::Server {
        return RelayEvent {
            socket_io_polling_url: format!("{origin}/socket.io/?EIO=4&transport=polling"),
            origin,
            event_id: String::new(),
            form: Form::Server,
            display_url: String::new(),
            display_events_url: String::new(),
            metadata_url: String::new(),
            value_events_url: String::new(),
        };
    }
    let base = format!("{origin}/v1/liveitems/{id}");
    RelayEvent {
        display_url: format!("{base}/display"),
        display_events_url: format!("{base}/display/events"),
        metadata_url: format!("{base}/metadata"),
        value_events_url: format!("{base}/events"),
        socket_io_polling_url: format!("{origin}/socket.io/?EIO=4&transport=polling&event_id={id}"),
        origin,
        event_id: id,
        form,
    }
}

/// Gives an artwork URL (Rainbrook ADR 0008).
///
/// Gives `None` when the origin and the event identifier of the record are not a result of
/// [`parse_relay_event`]. An app can make a record with any field values.
#[must_use]
pub fn artwork_url(event: &RelayEvent, sha256: &str) -> Option<String> {
    if event.form == Form::Server {
        return None;
    }
    let base = format!("{}/v1/liveitems/{}", event.origin, event.event_id);
    let parsed = parse_relay_event(&base).ok()?;
    if parsed.origin != event.origin || parsed.event_id != event.event_id {
        return None;
    }
    // Path segments encode the supplied text as URLComponents.appending(path:) does.
    let mut url = Url::parse(&format!("{base}/artwork/")).ok()?;
    url.path_segments_mut()
        .ok()?
        .pop_if_empty()
        .extend(sha256.split('/'));
    // Keep the explicit origin port that Url normalizes.
    Some(format!("{}{}", event.origin, url.path()))
}

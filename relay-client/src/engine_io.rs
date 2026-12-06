//! Polling packets (Rainbrook ADR 0032).
use serde_json::Value;

/// The handshake fields (Rainbrook ADR 0032 rule 5).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EngineIoOpen {
    /// The session identifier (Rainbrook ADR 0032).
    pub sid: String,
    /// The ping interval in milliseconds (Rainbrook ADR 0032).
    pub ping_interval: i64,
    /// The ping timeout in milliseconds (Rainbrook ADR 0032).
    pub ping_timeout: i64,
}
/// An Engine.IO packet (Rainbrook ADR 0032 rule 5).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EngineIoPacket {
    /// An open packet (Rainbrook ADR 0032).
    Open(EngineIoOpen),
    /// A close packet (Rainbrook ADR 0032).
    Close,
    /// A ping packet (Rainbrook ADR 0032).
    Ping,
    /// A pong packet (Rainbrook ADR 0032).
    Pong,
    /// A message packet (Rainbrook ADR 0032).
    Message(String),
    /// A no-operation packet (Rainbrook ADR 0032).
    Noop,
    /// An unknown packet (Rainbrook ADR 0032).
    Unknown(String),
}

// JSONSerialization also accepts integral doubles and booleans as Int here.
pub(crate) fn swift_integer(value: &Value) -> Option<i64> {
    if let Some(n) = value.as_i64() {
        return Some(n);
    }
    if let Some(b) = value.as_bool() {
        return Some(i64::from(b));
    }
    let n = value.as_f64()?;
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    (n.is_finite() && n.fract() == 0.0 && n >= i64::MIN as f64 && n < -(i64::MIN as f64))
        .then_some(n as i64)
}

/// Decodes polling packets separated by U+001E (Rainbrook ADR 0032 rule 5).
#[must_use]
pub fn decode_payload(text: &str) -> Vec<EngineIoPacket> {
    text.split('\u{001e}')
        .filter(|s| !s.is_empty())
        .map(|text| {
            let mut chars = text.chars();
            match chars.next() {
                Some('0') => {
                    let open = serde_json::from_str::<Value>(chars.as_str())
                        .ok()
                        .and_then(|v| {
                            Some(EngineIoOpen {
                                sid: v.get("sid")?.as_str()?.into(),
                                ping_interval: swift_integer(v.get("pingInterval")?)?,
                                ping_timeout: swift_integer(v.get("pingTimeout")?)?,
                            })
                        });
                    open.map_or_else(
                        || EngineIoPacket::Unknown(text.into()),
                        EngineIoPacket::Open,
                    )
                }
                Some('1') => EngineIoPacket::Close,
                Some('2') => EngineIoPacket::Ping,
                Some('3') => EngineIoPacket::Pong,
                Some('4') => EngineIoPacket::Message(chars.as_str().into()),
                Some('6') => EngineIoPacket::Noop,
                _ => EngineIoPacket::Unknown(text.into()),
            }
        })
        .collect()
}
/// A Socket.IO packet (Rainbrook ADR 0032 rule 5).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SocketIoPacket {
    /// The namespace connected (Rainbrook ADR 0032).
    Connected,
    /// The namespace disconnected (Rainbrook ADR 0032).
    Disconnected,
    /// A namespace connection error (Rainbrook ADR 0032).
    ConnectError,
    /// A named event and its JSON data (Rainbrook ADR 0032).
    Event {
        /// The event or recipient name (Rainbrook ADR 0032).
        name: String,
        /// The JSON event data (Rainbrook ADR 0032).
        data: String,
    },
    /// A packet outside the selected namespace or format (Rainbrook ADR 0032).
    Other,
}
/// Parses one message for the selected namespace (Rainbrook ADR 0032 rule 5).
#[must_use]
pub fn parse_socket_packet(message: &str, namespace: &str) -> SocketIoPacket {
    let Some(packet) = message.strip_prefix('4') else {
        return SocketIoPacket::Other;
    };
    let mut chars = packet.chars();
    let Some(kind) = chars.next() else {
        return SocketIoPacket::Other;
    };
    let body = chars.as_str();
    let content = if body.starts_with('/') {
        let (ns, content) = body.split_once(',').unwrap_or((body, ""));
        if ns != namespace {
            return SocketIoPacket::Other;
        }
        content
    } else {
        if namespace != "/" {
            return SocketIoPacket::Other;
        }
        body
    };
    match kind {
        '0' => SocketIoPacket::Connected,
        '1' => SocketIoPacket::Disconnected,
        '4' => SocketIoPacket::ConnectError,
        '2' => {
            let Some(array) = serde_json::from_str::<Value>(content)
                .ok()
                .and_then(|v| v.as_array().cloned())
            else {
                return SocketIoPacket::Other;
            };
            let Some(name) = array.first().and_then(Value::as_str) else {
                return SocketIoPacket::Other;
            };
            SocketIoPacket::Event {
                name: name.into(),
                data: array.get(1).map_or_else(|| "{}".into(), Value::to_string),
            }
        }
        _ => SocketIoPacket::Other,
    }
}

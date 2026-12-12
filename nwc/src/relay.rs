//! The NIP-01 relay messages (musicindex ADR 0123 R-NWC-2 item 5).

use serde_json::{Value, json};

/// A message from a Nostr relay
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RelayMessage {
    Event {
        subscription_id: String,
        event_json: String,
    },
    Ok {
        event_id: String,
        accepted: bool,
        message: String,
    },
    Eose {
        subscription_id: String,
    },
    Notice {
        message: String,
    },
    Closed {
        subscription_id: String,
        message: String,
    },
}

/// A relay message that the parser cannot read
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RelayError {
    Malformed,
    UnknownType(String),
}

impl std::fmt::Display for RelayError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Malformed => f.write_str("the relay message is malformed"),
            Self::UnknownType(label) => write!(f, "unknown relay message type: {label}"),
        }
    }
}
impl std::error::Error for RelayError {}

impl RelayMessage {
    /// Reads one relay text message
    ///
    /// # Errors
    /// Returns `Malformed` for an incorrect shape, or `UnknownType` for a different type.
    pub fn parse(text: &str) -> Result<Self, RelayError> {
        let value: Value = serde_json::from_str(text).map_err(|_| RelayError::Malformed)?;
        let a = value.as_array().ok_or(RelayError::Malformed)?;
        let label = a
            .first()
            .and_then(Value::as_str)
            .ok_or(RelayError::Malformed)?;
        let string = |i: usize| {
            a.get(i)
                .and_then(Value::as_str)
                .map(str::to_owned)
                .ok_or(RelayError::Malformed)
        };
        match label {
            "EVENT" if a.len() == 3 && a[2].is_object() => Ok(Self::Event {
                subscription_id: string(1)?,
                event_json: a[2].to_string(),
            }),
            "OK" if a.len() == 4 => Ok(Self::Ok {
                event_id: string(1)?,
                accepted: a[2].as_bool().ok_or(RelayError::Malformed)?,
                message: string(3)?,
            }),
            "EOSE" if a.len() == 2 => Ok(Self::Eose {
                subscription_id: string(1)?,
            }),
            "NOTICE" if a.len() == 2 => Ok(Self::Notice {
                message: string(1)?,
            }),
            "CLOSED" if a.len() == 3 => Ok(Self::Closed {
                subscription_id: string(1)?,
                message: string(2)?,
            }),
            "EVENT" | "OK" | "EOSE" | "NOTICE" | "CLOSED" => Err(RelayError::Malformed),
            _ => Err(RelayError::UnknownType(label.to_owned())),
        }
    }
}

/// Gives the wallet information subscription
#[must_use]
pub fn info_request(key: &str) -> String {
    json!(["REQ", "info", {"kinds": [13194], "authors": [key], "limit": 1}]).to_string()
}

/// Gives the response subscription
#[must_use]
pub fn response_request(id: &str, key: &str, request_id: &str) -> String {
    json!(["REQ", id, {"kinds": [23195], "authors": [key], "#e": [request_id]}]).to_string()
}

/// Gives the subscription close message
#[must_use]
pub fn close_subscription(id: &str) -> String {
    json!(["CLOSE", id]).to_string()
}

/// Gives the request event message
#[must_use]
pub fn publish_event(event_json: &str) -> String {
    format!("[\"EVENT\",{event_json}]")
}

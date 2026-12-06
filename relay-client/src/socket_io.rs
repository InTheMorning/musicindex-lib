//! Engine.IO polling client state (Rainbrook ADR 0032 and ADR 0038).
use crate::engine_io::{EngineIoPacket, SocketIoPacket, decode_payload, parse_socket_packet};
use crate::event_stream::{
    BACKOFF_SECONDS, EventStreamStatus, EventStreamStopReason, EventStreamUpdate, Tokens,
};
use crate::sse::ServerSentEvent;
use std::collections::VecDeque;
use url::Url;

/// Polling client configuration (Rainbrook ADR 0032).
#[derive(Clone, Debug)]
pub struct SocketIoConfig {
    /// The polling URL (Rainbrook ADR 0032).
    pub polling_url: Url,
    /// The namespace, usually `/event` (Rainbrook ADR 0032).
    pub namespace: String,
    /// The event name, usually `remoteValue` (Rainbrook ADR 0032).
    pub event_name: String,
}
/// One polling client input (Rainbrook ADR 0032).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SocketIoInput {
    /// Starts the client one time (Rainbrook ADR 0032).
    Start,
    /// An HTTP response (Rainbrook ADR 0032).
    HttpResponse {
        /// The operation token (Rainbrook ADR 0032).
        token: u64,
        /// The HTTP status (Rainbrook ADR 0032).
        status: u16,
        /// The response or request bytes (Rainbrook ADR 0032).
        body: Vec<u8>,
    },
    /// A failed HTTP operation (Rainbrook ADR 0032).
    HttpFailed {
        /// The operation token (Rainbrook ADR 0032).
        token: u64,
    },
    /// A completed backoff timer (Rainbrook ADR 0032).
    TimerFired {
        /// The operation token (Rainbrook ADR 0032).
        token: u64,
    },
    /// A changed network path (Rainbrook ADR 0038).
    NetworkChanged,
    /// Stops the client permanently (Rainbrook ADR 0032).
    Stop,
}
/// One polling client command (Rainbrook ADR 0032).
#[derive(Clone, Debug, PartialEq)]
pub enum SocketIoCommand {
    /// Starts a GET request (Rainbrook ADR 0032).
    Get {
        /// The operation token (Rainbrook ADR 0032).
        token: u64,
        /// The operation URL (Rainbrook ADR 0032).
        url: String,
        /// The request timeout in seconds (Rainbrook ADR 0032).
        timeout_seconds: f64,
    },
    /// Starts a POST request (Rainbrook ADR 0032).
    Post {
        /// The operation token (Rainbrook ADR 0032).
        token: u64,
        /// The operation URL (Rainbrook ADR 0032).
        url: String,
        /// The response or request bytes (Rainbrook ADR 0032).
        body: Vec<u8>,
        /// The request timeout in seconds (Rainbrook ADR 0032).
        timeout_seconds: f64,
    },
    /// Starts the backoff timer (Rainbrook ADR 0032).
    StartTimer {
        /// The operation token (Rainbrook ADR 0032).
        token: u64,
        /// The timer interval in seconds (Rainbrook ADR 0032).
        seconds: u32,
    },
    /// Cancels an operation (Rainbrook ADR 0032).
    Cancel {
        /// The operation token (Rainbrook ADR 0032).
        token: u64,
    },
    /// Gives a client update (Rainbrook ADR 0032).
    Update(EventStreamUpdate),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Phase {
    Idle,
    Handshake,
    Connect,
    Poll,
    Pong,
    Waiting,
    Finished,
}
/// A polling client without network calls (Rainbrook ADR 0032).
#[derive(Debug)]
pub struct SocketIoEventClient {
    config: SocketIoConfig,
    phase: Phase,
    tokens: Tokens,
    operation: Option<u64>,
    backoff: usize,
    cache: u64,
    sid: Option<String>,
    timeout: f64,
    packets: VecDeque<EngineIoPacket>,
}
impl SocketIoEventClient {
    /// Makes an idle polling client (Rainbrook ADR 0032).
    #[must_use]
    pub fn new(config: SocketIoConfig) -> Self {
        Self {
            config,
            phase: Phase::Idle,
            tokens: Tokens::default(),
            operation: None,
            backoff: 0,
            cache: 0,
            sid: None,
            timeout: 30.0,
            packets: VecDeque::new(),
        }
    }
    fn status(out: &mut Vec<SocketIoCommand>, status: EventStreamStatus) {
        out.push(SocketIoCommand::Update(EventStreamUpdate::Status(status)));
    }
    fn cancel(&mut self, out: &mut Vec<SocketIoCommand>) {
        if let Some(token) = self.operation.take() {
            out.push(SocketIoCommand::Cancel { token });
        }
    }
    fn next_url(&mut self) -> String {
        let mut url = self.config.polling_url.clone();
        // URLComponents keeps a plus sign and a query item without an equals sign.
        let mut pairs: Vec<(String, Option<String>)> = url
            .query()
            .filter(|query| !query.is_empty())
            .into_iter()
            .flat_map(|query| query.split('&'))
            .map(|item| {
                let (key, value) = item
                    .split_once('=')
                    .map_or((item, None), |(k, v)| (k, Some(v)));
                (
                    crate::event::decode(key).unwrap_or_else(|| key.into()),
                    value.map(|v| crate::event::decode(v).unwrap_or_else(|| v.into())),
                )
            })
            .filter(|(key, _)| key != "t" && (self.sid.is_none() || key != "sid"))
            .collect();
        if let Some(sid) = &self.sid {
            pairs.push(("sid".into(), Some(sid.clone())));
        }
        self.cache = self.cache.wrapping_add(1);
        pairs.push(("t".into(), Some(self.cache.to_string())));
        let query = pairs
            .iter()
            .map(|(key, value)| {
                let key = query_item(key);
                value.as_ref().map_or_else(
                    || key.clone(),
                    |value| format!("{key}={}", query_item(value)),
                )
            })
            .collect::<Vec<_>>()
            .join("&");
        url.set_query(None);
        let mut text = url.to_string();
        let fragment = text.find('#').map(|index| text.split_off(index));
        text.push('?');
        text.push_str(&query);
        if let Some(fragment) = fragment {
            text.push_str(&fragment);
        }
        text
    }
    fn get(&mut self, timeout_seconds: f64, out: &mut Vec<SocketIoCommand>) {
        let token = self.tokens.next();
        self.operation = Some(token);
        let url = self.next_url();
        out.push(SocketIoCommand::Get {
            token,
            url,
            timeout_seconds,
        });
    }
    fn post(&mut self, body: String, out: &mut Vec<SocketIoCommand>) {
        let token = self.tokens.next();
        self.operation = Some(token);
        let url = self.next_url();
        out.push(SocketIoCommand::Post {
            token,
            url,
            body: body.into_bytes(),
            timeout_seconds: 15.0,
        });
    }
    fn attempt(&mut self, out: &mut Vec<SocketIoCommand>) {
        self.sid = None;
        self.packets.clear();
        self.phase = Phase::Handshake;
        Self::status(out, EventStreamStatus::Connecting);
        self.get(30.0, out);
    }
    fn retry(&mut self, out: &mut Vec<SocketIoCommand>) {
        self.sid = None;
        self.packets.clear();
        self.phase = Phase::Waiting;
        let seconds = BACKOFF_SECONDS[self.backoff];
        Self::status(out, EventStreamStatus::Waiting { seconds });
        let token = self.tokens.next();
        self.operation = Some(token);
        out.push(SocketIoCommand::StartTimer { token, seconds });
    }
    fn packets(&mut self, out: &mut Vec<SocketIoCommand>) {
        while let Some(packet) = self.packets.pop_front() {
            match packet {
                EngineIoPacket::Ping => {
                    self.phase = Phase::Pong;
                    self.post("3".into(), out);
                    return;
                }
                EngineIoPacket::Close => {
                    self.retry(out);
                    return;
                }
                EngineIoPacket::Message(message) => {
                    match parse_socket_packet(&format!("4{message}"), &self.config.namespace) {
                        SocketIoPacket::Connected => {
                            self.backoff = 0;
                            Self::status(out, EventStreamStatus::Live);
                        }
                        SocketIoPacket::Disconnected | SocketIoPacket::ConnectError => {
                            self.retry(out);
                            return;
                        }
                        SocketIoPacket::Event { name, data } if name == self.config.event_name => {
                            out.push(SocketIoCommand::Update(EventStreamUpdate::Event(
                                ServerSentEvent {
                                    event: name,
                                    id: None,
                                    data,
                                },
                            )));
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        self.phase = Phase::Poll;
        self.get(self.timeout, out);
    }
    /// Applies one input and gives commands in sequence (Rainbrook ADR 0032 and ADR 0038).
    ///
    /// # Panics
    /// Panics if the client exhausts all u64 operation tokens.
    pub fn step(&mut self, input: SocketIoInput) -> Vec<SocketIoCommand> {
        let mut out = Vec::new();
        if self.phase == Phase::Finished {
            return out;
        }
        match input {
            SocketIoInput::Stop => {
                self.cancel(&mut out);
                self.sid = None;
                self.packets.clear();
                if self.phase != Phase::Idle {
                    Self::status(
                        &mut out,
                        EventStreamStatus::Stopped(EventStreamStopReason::Requested),
                    );
                }
                self.phase = Phase::Finished;
            }
            SocketIoInput::Start if self.phase == Phase::Idle => self.attempt(&mut out),
            SocketIoInput::NetworkChanged if self.phase != Phase::Idle => {
                self.cancel(&mut out);
                self.attempt(&mut out);
            }
            SocketIoInput::TimerFired { token }
                if self.phase == Phase::Waiting && self.operation == Some(token) =>
            {
                self.operation = None;
                self.backoff = (self.backoff + 1).min(BACKOFF_SECONDS.len() - 1);
                self.attempt(&mut out);
            }
            SocketIoInput::HttpFailed { token }
                if self.operation == Some(token) && self.phase != Phase::Waiting =>
            {
                self.operation = None;
                self.retry(&mut out);
            }
            SocketIoInput::HttpResponse {
                token,
                status,
                body,
            } if self.operation == Some(token) && self.phase != Phase::Waiting => {
                self.operation = None;
                if status != 200 {
                    self.retry(&mut out);
                    return out;
                }
                match self.phase {
                    Phase::Handshake => {
                        self.packets = decode_payload(&String::from_utf8_lossy(&body)).into();
                        if let Some(EngineIoPacket::Open(open)) = self.packets.pop_front() {
                            self.sid = Some(open.sid);
                            #[allow(clippy::cast_precision_loss)]
                            {
                                self.timeout =
                                    (open.ping_interval as f64 + open.ping_timeout as f64) / 1000.0
                                        + 5.0;
                            }
                            self.phase = Phase::Connect;
                            self.post(format!("40{},", self.config.namespace), &mut out);
                        } else {
                            self.retry(&mut out);
                        }
                    }
                    Phase::Connect | Phase::Pong => self.packets(&mut out),
                    Phase::Poll => {
                        self.packets = decode_payload(&String::from_utf8_lossy(&body)).into();
                        self.packets(&mut out);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        out
    }
}

// URLComponents query item characters, without separators and percent escapes.
fn query_item(text: &str) -> String {
    use std::fmt::Write;
    let mut encoded = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~!$'()*+,/:;?@".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            write!(encoded, "%{byte:02X}").expect("writing to a String succeeds");
        }
    }
    encoded
}

//! The snapshot and SSE state machine (Rainbrook ADR 0008 and ADR 0018).
use crate::sse::{EventStreamParser, ServerSentEvent};
use serde_json::Value;

/// The retry delays in seconds (Rainbrook ADR 0008).
pub const BACKOFF_SECONDS: [u32; 6] = [1, 2, 4, 8, 16, 30];

/// Gives the wait interval in seconds. Use 0 for the first retry.
#[must_use]
pub fn backoff_seconds(attempt: u32) -> u32 {
    usize::try_from(attempt)
        .ok()
        .and_then(|index| BACKOFF_SECONDS.get(index))
        .or_else(|| BACKOFF_SECONDS.last())
        .copied()
        .unwrap_or_default()
}

/// A reason for a stopped client (Rainbrook ADR 0008).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EventStreamStopReason {
    /// The app requested the stop (Rainbrook ADR 0008).
    Requested,
    /// The event was not found (Rainbrook ADR 0008).
    NotFound,
    /// The event is not reserved (Rainbrook ADR 0008).
    NotReserved,
}
/// The connection status (Rainbrook ADR 0008).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EventStreamStatus {
    /// An attempt starts (Rainbrook ADR 0008).
    Connecting,
    /// The stream is live (Rainbrook ADR 0008).
    Live,
    /// The client waits before the next attempt (Rainbrook ADR 0008).
    Waiting {
        /// The timer interval in seconds (Rainbrook ADR 0008).
        seconds: u32,
    },
    /// The client stopped (Rainbrook ADR 0008).
    Stopped(EventStreamStopReason),
}
/// A client update (Rainbrook ADR 0008 and ADR 0018).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EventStreamUpdate {
    /// The snapshot body, without decoding (Rainbrook ADR 0008).
    Snapshot(Vec<u8>),
    /// A current event (Rainbrook ADR 0008).
    Event(ServerSentEvent),
    /// An event in the initial replay range (Rainbrook ADR 0018).
    Replay(ServerSentEvent),
    /// A connection status (Rainbrook ADR 0008).
    Status(EventStreamStatus),
}
/// SSE client configuration (Rainbrook ADR 0008 and ADR 0018).
#[derive(Clone, Debug)]
pub struct EventStreamConfig {
    /// The snapshot URL (Rainbrook ADR 0008).
    pub snapshot_url: String,
    /// The stream URL (Rainbrook ADR 0008).
    pub stream_url: String,
    /// The selected event name (Rainbrook ADR 0008).
    pub event_name: String,
    /// The initial replay count, or zero (Rainbrook ADR 0018).
    pub replay_count: u64,
    /// Snapshot 404 error codes that permit a stream (Rainbrook ADR 0018).
    pub continue_codes: Vec<String>,
    /// The line watchdog interval, usually 35 seconds (Rainbrook ADR 0008).
    pub watchdog_seconds: u32,
}
/// One app input (Rainbrook ADR 0008 and ADR 0018).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EventStreamInput {
    /// Starts the client one time (Rainbrook ADR 0008).
    Start,
    /// A snapshot response (Rainbrook ADR 0008).
    SnapshotResponse {
        /// The operation token (Rainbrook ADR 0008).
        token: u64,
        /// The HTTP status (Rainbrook ADR 0008).
        status: u16,
        /// The response or request bytes (Rainbrook ADR 0008).
        body: Vec<u8>,
    },
    /// A failed snapshot request (Rainbrook ADR 0008).
    SnapshotFailed {
        /// The operation token (Rainbrook ADR 0008).
        token: u64,
    },
    /// The stream response status (Rainbrook ADR 0008).
    StreamResponse {
        /// The operation token (Rainbrook ADR 0008).
        token: u64,
        /// The HTTP status (Rainbrook ADR 0008).
        status: u16,
    },
    /// A failed stream request (Rainbrook ADR 0008).
    StreamFailed {
        /// The operation token (Rainbrook ADR 0008).
        token: u64,
    },
    /// A line without its terminator (Rainbrook ADR 0008).
    Line {
        /// The operation token (Rainbrook ADR 0008).
        token: u64,
        /// The line without its terminator (Rainbrook ADR 0008).
        line: String,
    },
    /// The end of the stream (Rainbrook ADR 0008).
    StreamEnded {
        /// The operation token (Rainbrook ADR 0008).
        token: u64,
    },
    /// A completed timer (Rainbrook ADR 0008).
    TimerFired {
        /// The operation token (Rainbrook ADR 0008).
        token: u64,
    },
    /// A changed network path (Rainbrook ADR 0008).
    NetworkChanged,
    /// Stops the client permanently (Rainbrook ADR 0008).
    Stop,
}
/// One command for the app (Rainbrook ADR 0008 and ADR 0018).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EventStreamCommand {
    /// Fetches the snapshot (Rainbrook ADR 0008).
    FetchSnapshot {
        /// The operation token (Rainbrook ADR 0008).
        token: u64,
        /// The operation URL (Rainbrook ADR 0008).
        url: String,
    },
    /// Opens the line stream (Rainbrook ADR 0008 and ADR 0018).
    OpenStream {
        /// The operation token (Rainbrook ADR 0008).
        token: u64,
        /// The operation URL (Rainbrook ADR 0008).
        url: String,
        /// The last event identifier (Rainbrook ADR 0008).
        last_event_id: Option<String>,
    },
    /// Starts a timer (Rainbrook ADR 0008).
    StartTimer {
        /// The operation token (Rainbrook ADR 0008).
        token: u64,
        /// The timer interval in seconds (Rainbrook ADR 0008).
        seconds: u32,
    },
    /// Cancels an operation (Rainbrook ADR 0008).
    Cancel {
        /// The operation token (Rainbrook ADR 0008).
        token: u64,
    },
    /// Gives an update (Rainbrook ADR 0008).
    Update(EventStreamUpdate),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Phase {
    Idle,
    Snapshot,
    Opening,
    Stream,
    Waiting,
    Finished,
}

#[derive(Debug, Default)]
pub(crate) struct Tokens(u64);
impl Tokens {
    pub(crate) fn next(&mut self) -> u64 {
        self.0 = self.0.checked_add(1).expect("operation tokens exhausted");
        self.0
    }
}
/// A client that gives commands through `step` (Rainbrook ADR 0008 and ADR 0018).
#[derive(Debug)]
pub struct EventStreamClient {
    config: EventStreamConfig,
    phase: Phase,
    tokens: Tokens,
    operation: Option<u64>,
    timer: Option<u64>,
    backoff: u32,
    parser: EventStreamParser,
    replay_through: Option<i64>,
}
impl EventStreamClient {
    /// Makes an idle client (Rainbrook ADR 0008).
    #[must_use]
    pub fn new(config: EventStreamConfig) -> Self {
        Self {
            config,
            phase: Phase::Idle,
            tokens: Tokens::default(),
            operation: None,
            timer: None,
            backoff: 0,
            parser: EventStreamParser::default(),
            replay_through: None,
        }
    }
    fn update(out: &mut Vec<EventStreamCommand>, status: EventStreamStatus) {
        out.push(EventStreamCommand::Update(EventStreamUpdate::Status(
            status,
        )));
    }
    fn cancel(&mut self, out: &mut Vec<EventStreamCommand>) {
        for token in self.operation.take().into_iter().chain(self.timer.take()) {
            out.push(EventStreamCommand::Cancel { token });
        }
    }
    fn attempt(&mut self, out: &mut Vec<EventStreamCommand>) {
        self.phase = Phase::Snapshot;
        self.replay_through = None;
        Self::update(out, EventStreamStatus::Connecting);
        let token = self.tokens.next();
        self.operation = Some(token);
        out.push(EventStreamCommand::FetchSnapshot {
            token,
            url: self.config.snapshot_url.clone(),
        });
    }
    fn finish(&mut self, reason: EventStreamStopReason, out: &mut Vec<EventStreamCommand>) {
        self.cancel(out);
        self.phase = Phase::Finished;
        Self::update(out, EventStreamStatus::Stopped(reason));
    }
    fn retry(&mut self, out: &mut Vec<EventStreamCommand>) {
        self.cancel(out);
        self.phase = Phase::Waiting;
        let seconds = backoff_seconds(self.backoff);
        Self::update(out, EventStreamStatus::Waiting { seconds });
        let token = self.tokens.next();
        self.timer = Some(token);
        out.push(EventStreamCommand::StartTimer { token, seconds });
    }
    fn watchdog(&mut self, out: &mut Vec<EventStreamCommand>) {
        if let Some(token) = self.timer.take() {
            out.push(EventStreamCommand::Cancel { token });
        }
        let token = self.tokens.next();
        self.timer = Some(token);
        out.push(EventStreamCommand::StartTimer {
            token,
            seconds: self.config.watchdog_seconds,
        });
    }
    fn snapshot(&mut self, status: u16, body: Vec<u8>, out: &mut Vec<EventStreamCommand>) {
        let json = serde_json::from_slice::<Value>(&body).ok();
        let mut seq = None;
        match status {
            200 => {
                seq = json
                    .as_ref()
                    .and_then(|v| v.get("seq"))
                    .filter(|v| !v.is_boolean())
                    .and_then(crate::engine_io::swift_integer)
                    .filter(|n| *n >= 0);
                out.push(EventStreamCommand::Update(EventStreamUpdate::Snapshot(
                    body,
                )));
            }
            404 if json
                .as_ref()
                .and_then(|v| v.get("error"))
                .and_then(Value::as_str)
                .is_some_and(|code| self.config.continue_codes.iter().any(|c| c == code)) => {}
            404 => {
                self.finish(EventStreamStopReason::NotFound, out);
                return;
            }
            409 => {
                self.finish(EventStreamStopReason::NotReserved, out);
                return;
            }
            _ => {
                self.retry(out);
                return;
            }
        }
        self.backoff = 0;
        let last_event_id = if let Some(id) = self.parser.last_event_id() {
            Some(id.to_owned())
        } else if let Some(seq) = seq.filter(|_| self.config.replay_count > 0) {
            self.replay_through = Some(seq);
            Some(
                u64::try_from(seq)
                    .expect("a nonnegative sequence")
                    .saturating_sub(self.config.replay_count)
                    .to_string(),
            )
        } else {
            None
        };
        self.phase = Phase::Opening;
        let token = self.tokens.next();
        self.operation = Some(token);
        out.push(EventStreamCommand::OpenStream {
            token,
            url: self.config.stream_url.clone(),
            last_event_id,
        });
    }
    /// Applies one input and gives commands in sequence (Rainbrook ADR 0008 and ADR 0018).
    ///
    /// # Panics
    /// Panics if the client exhausts all u64 operation tokens.
    pub fn step(&mut self, input: EventStreamInput) -> Vec<EventStreamCommand> {
        let mut out = Vec::new();
        if self.phase == Phase::Finished {
            return out;
        }
        match input {
            EventStreamInput::Stop => {
                if self.phase == Phase::Idle {
                    self.phase = Phase::Finished;
                } else {
                    self.finish(EventStreamStopReason::Requested, &mut out);
                }
            }
            EventStreamInput::Start if self.phase == Phase::Idle => self.attempt(&mut out),
            EventStreamInput::NetworkChanged if self.phase != Phase::Idle => {
                self.cancel(&mut out);
                self.attempt(&mut out);
            }
            EventStreamInput::SnapshotResponse {
                token,
                status,
                body,
            } if self.phase == Phase::Snapshot && self.operation == Some(token) => {
                self.operation = None;
                self.snapshot(status, body, &mut out);
            }
            EventStreamInput::SnapshotFailed { token }
                if self.phase == Phase::Snapshot && self.operation == Some(token) =>
            {
                self.operation = None;
                self.retry(&mut out);
            }
            EventStreamInput::StreamResponse { token, status }
                if self.phase == Phase::Opening && self.operation == Some(token) =>
            {
                match status {
                    200 => {
                        self.phase = Phase::Stream;
                        Self::update(&mut out, EventStreamStatus::Live);
                        self.watchdog(&mut out);
                    }
                    404 => self.finish(EventStreamStopReason::NotFound, &mut out),
                    409 => self.finish(EventStreamStopReason::NotReserved, &mut out),
                    _ => self.retry(&mut out),
                }
            }
            EventStreamInput::StreamFailed { token }
                if self.phase == Phase::Opening && self.operation == Some(token) =>
            {
                self.operation = None;
                self.retry(&mut out);
            }
            EventStreamInput::StreamEnded { token }
                if matches!(self.phase, Phase::Opening | Phase::Stream)
                    && self.operation == Some(token) =>
            {
                self.operation = None;
                self.retry(&mut out);
            }
            EventStreamInput::Line { token, line }
                if self.phase == Phase::Stream && self.operation == Some(token) =>
            {
                self.watchdog(&mut out);
                if let Some(event) = self
                    .parser
                    .feed(&line)
                    .filter(|event| event.event == self.config.event_name)
                {
                    let replay = self.replay_through.is_some_and(|seq| {
                        event
                            .id
                            .as_ref()
                            .and_then(|s| s.parse::<i64>().ok())
                            .is_some_and(|id| id <= seq)
                    });
                    out.push(EventStreamCommand::Update(if replay {
                        EventStreamUpdate::Replay(event)
                    } else {
                        EventStreamUpdate::Event(event)
                    }));
                }
            }
            EventStreamInput::TimerFired { token } if self.timer == Some(token) => {
                self.timer = None;
                if self.phase == Phase::Waiting {
                    self.backoff = self.backoff.saturating_add(1);
                    self.attempt(&mut out);
                } else if self.phase == Phase::Stream {
                    self.retry(&mut out);
                }
            }
            _ => {}
        }
        out
    }
}

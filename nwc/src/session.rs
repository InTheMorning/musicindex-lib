//! The NWC session step function (musicindex ADR 0123 R-NWC-2 item 6).

use crate::relay::{self, RelayMessage};
use crate::{
    Connection, MessageError, RequestEvent, Response, TestFailure, UriError, WalletInfo,
    WalletRequest, response, wallet_info,
};

/// One input from the app
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionInput {
    Start {
        now_ms: u64,
    },
    Opened {
        now_ms: u64,
    },
    Received {
        text: String,
        now_ms: u64,
    },
    ConnectionFailed {
        now_ms: u64,
    },
    Wake {
        now_ms: u64,
    },
    RequestMade {
        number: u64,
        result: Result<RequestEvent, MessageError>,
        now_ms: u64,
    },
}

/// The connection test result
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TestResult {
    Success {
        alias: Option<String>,
        methods: Vec<String>,
        cipher: crate::Cipher,
    },
    Failure {
        failure: TestFailure,
    },
}

/// The outcome of one payment
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PaymentOutcome {
    Paid,
    Unsupported,
    WalletError { code: String, message: String },
    Timeout,
    InvalidResponse,
    NotSent,
}

/// The results of the payment session
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PaymentsResult {
    Success { outcomes: Vec<PaymentOutcome> },
    Failure { failure: TestFailure },
}

/// One operation that the app executes in sequence
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionEffect {
    Open {
        relay: String,
    },
    Send {
        text: String,
    },
    MakeRequest {
        number: u64,
        request: WalletRequest,
        info: WalletInfo,
    },
    WakeAt {
        at_ms: u64,
    },
    Close,
    TestFinished {
        result: TestResult,
    },
    PaymentsFinished {
        result: PaymentsResult,
    },
}

#[derive(Clone, Debug)]
enum State {
    Idle,
    Opening,
    ReadingInfo,
    Making,
    Waiting { event_id: String },
    Finished,
}

/// A session without a socket, clock or timer
#[derive(Clone, Debug)]
pub struct Session {
    connection: Connection,
    payments: Option<Vec<WalletRequest>>,
    state: State,
    info: Option<Result<WalletInfo, MessageError>>,
    outcomes: Vec<PaymentOutcome>,
    deadline: Option<u64>,
}

impl Session {
    /// Makes a connection test session
    ///
    /// # Errors
    /// Returns the URI error when the URI cannot be parsed.
    pub fn test(uri: &str) -> Result<Self, UriError> {
        Self::new(uri, None)
    }

    /// Makes a payment session
    ///
    /// # Errors
    /// Returns the URI error when the URI cannot be parsed.
    pub fn pay(uri: &str, payments: Vec<WalletRequest>) -> Result<Self, UriError> {
        Self::new(uri, Some(payments))
    }

    fn new(uri: &str, payments: Option<Vec<WalletRequest>>) -> Result<Self, UriError> {
        Ok(Self {
            connection: Connection::parse(uri)?,
            payments,
            state: State::Idle,
            info: None,
            outcomes: Vec::new(),
            deadline: None,
        })
    }

    fn number(&self) -> u64 {
        self.outcomes.len() as u64 + 1
    }
    fn subscription(&self) -> String {
        format!("request-{}", self.number())
    }

    /// Applies one input and gives the app operations
    pub fn step(&mut self, input: SessionInput) -> Vec<SessionEffect> {
        let mut effects = Vec::new();
        if matches!(self.state, State::Finished) {
            return effects;
        }
        match input {
            SessionInput::Start { now_ms } if matches!(self.state, State::Idle) => {
                if self.payments.as_ref().is_some_and(Vec::is_empty) {
                    self.state = State::Finished;
                    effects.push(SessionEffect::PaymentsFinished {
                        result: PaymentsResult::Success {
                            outcomes: Vec::new(),
                        },
                    });
                } else {
                    self.state = State::Opening;
                    effects.push(SessionEffect::Open {
                        relay: self.connection.relays()[0].clone(),
                    });
                    self.set_deadline(
                        now_ms.saturating_add(if self.payments.is_some() {
                            30_000
                        } else {
                            10_000
                        }),
                        &mut effects,
                    );
                }
            }
            SessionInput::Opened { .. } if matches!(self.state, State::Opening) => {
                self.state = State::ReadingInfo;
                effects.push(SessionEffect::Send {
                    text: relay::info_request(self.connection.wallet_public_key()),
                });
            }
            SessionInput::Received { text, .. } => {
                if let Ok(message) = RelayMessage::parse(&text) {
                    self.receive(message, &mut effects);
                }
            }
            SessionInput::RequestMade {
                number,
                result,
                now_ms,
            } if matches!(self.state, State::Making) && number == self.number() => {
                self.request_made(result, now_ms, &mut effects);
            }
            SessionInput::Wake { now_ms } if self.deadline.is_some_and(|at| now_ms >= at) => {
                if self.payments.is_some() && matches!(self.state, State::Waiting { .. }) {
                    self.payment_done(PaymentOutcome::Timeout, &mut effects);
                } else {
                    self.fail(TestFailure::Timeout, &mut effects);
                }
            }
            SessionInput::ConnectionFailed { .. } if !matches!(self.state, State::Idle) => {
                if self.payments.is_some()
                    && matches!(self.state, State::Making | State::Waiting { .. })
                {
                    let sent = matches!(self.state, State::Waiting { .. });
                    self.payment_connection_failed(sent, &mut effects);
                } else {
                    self.fail(TestFailure::RelayConnection, &mut effects);
                }
            }
            _ => {}
        }
        effects
    }

    fn set_deadline(&mut self, at_ms: u64, effects: &mut Vec<SessionEffect>) {
        self.deadline = Some(at_ms);
        effects.push(SessionEffect::WakeAt { at_ms });
    }

    fn make_request(&mut self, effects: &mut Vec<SessionEffect>) {
        let Some(Ok(info)) = self.info.as_ref() else {
            return;
        };
        let request = if let Some(payments) = &self.payments {
            let Some(request) = payments.get(self.outcomes.len()) else {
                return;
            };
            request.clone()
        } else {
            WalletRequest::GetInfo
        };
        self.state = State::Making;
        if self.payments.is_some() {
            self.deadline = None;
        }
        effects.push(SessionEffect::MakeRequest {
            number: self.number(),
            request,
            info: info.clone(),
        });
    }

    fn receive(&mut self, message: RelayMessage, effects: &mut Vec<SessionEffect>) {
        match (&self.state, message) {
            (
                State::ReadingInfo,
                RelayMessage::Event {
                    subscription_id,
                    event_json,
                },
            ) if subscription_id == "info" && self.info.is_none() => {
                let result = wallet_info(&self.connection, &event_json);
                if !matches!(result, Err(MessageError::InvalidEvent)) {
                    self.info = Some(result);
                }
            }
            (
                State::ReadingInfo,
                RelayMessage::Eose { subscription_id }
                | RelayMessage::Closed {
                    subscription_id, ..
                },
            ) if subscription_id == "info" => {
                effects.push(SessionEffect::Send {
                    text: relay::close_subscription("info"),
                });
                match self.info {
                    None => self.fail(TestFailure::NoInfoEvent, effects),
                    Some(Err(_)) => self.fail(TestFailure::UnsupportedEncryption, effects),
                    Some(Ok(_)) => self.make_request(effects),
                }
            }
            (
                State::Waiting { event_id },
                RelayMessage::Ok {
                    event_id: id,
                    accepted: false,
                    message,
                },
            ) if *event_id == id => {
                if self.payments.is_some() {
                    self.payment_done(
                        PaymentOutcome::WalletError {
                            code: "RELAY_REJECTED".to_owned(),
                            message,
                        },
                        effects,
                    );
                } else {
                    self.fail(TestFailure::RelayRejected, effects);
                }
            }
            (
                State::Waiting { .. },
                RelayMessage::Closed {
                    subscription_id, ..
                },
            ) if subscription_id == self.subscription() => {
                if self.payments.is_some() {
                    self.payment_done(PaymentOutcome::Timeout, effects);
                } else {
                    self.fail(TestFailure::Timeout, effects);
                }
            }
            (
                State::Waiting { event_id },
                RelayMessage::Event {
                    subscription_id,
                    event_json,
                },
            ) if subscription_id == self.subscription() => {
                let Some(Ok(info)) = &self.info else {
                    return;
                };
                let reply = response(&self.connection, info, event_id, &event_json);
                self.response_received(reply, effects);
            }
            _ => {}
        }
    }

    fn response_received(&mut self, reply: Response, effects: &mut Vec<SessionEffect>) {
        match reply {
            Response::NotForRequest => {}
            Response::Success { alias, methods } => {
                if self.payments.is_some() {
                    self.payment_done(PaymentOutcome::Paid, effects);
                } else {
                    let Some(Ok(info)) = &self.info else {
                        return;
                    };
                    let cipher = info.cipher;
                    self.finish_test(
                        TestResult::Success {
                            alias,
                            methods,
                            cipher,
                        },
                        effects,
                    );
                }
            }
            Response::WalletError { code, message } => {
                if self.payments.is_some() {
                    self.payment_done(PaymentOutcome::WalletError { code, message }, effects);
                } else {
                    self.fail(TestFailure::WalletError { code }, effects);
                }
            }
            Response::InvalidResponse => {
                if self.payments.is_some() {
                    self.payment_done(PaymentOutcome::InvalidResponse, effects);
                } else {
                    self.fail(TestFailure::InvalidResponse, effects);
                }
            }
        }
    }

    fn request_made(
        &mut self,
        result: Result<RequestEvent, MessageError>,
        now_ms: u64,
        effects: &mut Vec<SessionEffect>,
    ) {
        match result {
            Ok(event) => {
                effects.push(SessionEffect::Send {
                    text: relay::response_request(
                        &self.subscription(),
                        self.connection.wallet_public_key(),
                        &event.event_id,
                    ),
                });
                effects.push(SessionEffect::Send {
                    text: relay::publish_event(&event.event_json),
                });
                self.state = State::Waiting {
                    event_id: event.event_id,
                };
                if self.payments.is_some() {
                    self.set_deadline(now_ms.saturating_add(30_000), effects);
                }
            }
            Err(MessageError::Unsupported) if self.payments.is_some() => {
                self.payment_done(PaymentOutcome::Unsupported, effects);
            }
            // The iPhone counts this error as a timeout (`NWCClient.swift` lines 317 to 327).
            Err(_) if self.payments.is_some() => self.payment_connection_failed(true, effects),
            Err(_) => self.fail(TestFailure::RelayConnection, effects),
        }
    }

    fn payment_done(&mut self, outcome: PaymentOutcome, effects: &mut Vec<SessionEffect>) {
        // An unsupported payment has no subscription to close.
        if matches!(self.state, State::Waiting { .. }) {
            effects.push(SessionEffect::Send {
                text: relay::close_subscription(&self.subscription()),
            });
        }
        self.outcomes.push(outcome);
        if self
            .payments
            .as_ref()
            .is_some_and(|p| p.len() == self.outcomes.len())
        {
            self.finish_payments(effects);
        } else {
            self.make_request(effects);
        }
    }

    /// Ends the payments after a failure. `current_unknown` gives `Timeout` to the current
    /// payment, because its result is not known (ADR 0012 §The limits). Else the current payment
    /// is not sent: in `Making`, the app has sent nothing for it.
    fn payment_connection_failed(
        &mut self,
        current_unknown: bool,
        effects: &mut Vec<SessionEffect>,
    ) {
        if current_unknown {
            self.outcomes.push(PaymentOutcome::Timeout);
        }
        if let Some(payments) = &self.payments {
            self.outcomes
                .resize(payments.len(), PaymentOutcome::NotSent);
        }
        self.finish_payments(effects);
    }

    fn finish_payments(&mut self, effects: &mut Vec<SessionEffect>) {
        self.state = State::Finished;
        effects.push(SessionEffect::Close);
        effects.push(SessionEffect::PaymentsFinished {
            result: PaymentsResult::Success {
                outcomes: std::mem::take(&mut self.outcomes),
            },
        });
    }

    fn finish_test(&mut self, result: TestResult, effects: &mut Vec<SessionEffect>) {
        self.state = State::Finished;
        effects.push(SessionEffect::Close);
        effects.push(SessionEffect::TestFinished { result });
    }

    fn fail(&mut self, failure: TestFailure, effects: &mut Vec<SessionEffect>) {
        if self.payments.is_some() {
            self.state = State::Finished;
            effects.push(SessionEffect::Close);
            effects.push(SessionEffect::PaymentsFinished {
                result: PaymentsResult::Failure { failure },
            });
        } else {
            self.finish_test(TestResult::Failure { failure }, effects);
        }
    }
}

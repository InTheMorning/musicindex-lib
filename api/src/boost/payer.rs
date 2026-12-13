//! Boost payments without requests or a clock (Rainbrook ADR 0047 and ADR 0023).
use super::{
    BoostPart, BoostResult, lightning_address as address,
    record::{BoostContext, BoostSender, BoostTlvRecord, boost_tlv_records},
};
use musicindex_relay_client::live_value::{DestinationKind, LiveValuePayload};
use unicode_segmentation::UnicodeSegmentation;

/// The result of one payment of a boost part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoostPaymentResult {
    Confirmed,
    Failed,
    Unknown,
}
/// The failure of one boost part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoostFailure {
    WalletError { code: String, message: String },
    Unsupported,
    InvalidResponse,
    NotSent,
    LightningAddress,
}
impl BoostFailure {
    /// Gives `true` when the part can be sent again.
    #[must_use]
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            Self::WalletError { .. } | Self::NotSent | Self::LightningAddress
        )
    }
    /// Reads the failure and keeps at most 200 grapheme clusters of its message.
    #[must_use]
    pub fn from_outcome(outcome: &WalletOutcome) -> Option<Self> {
        Some(match outcome {
            WalletOutcome::Paid | WalletOutcome::Timeout => return None,
            WalletOutcome::WalletError { code, message } => Self::WalletError {
                code: code.clone(),
                message: message.graphemes(true).take(200).collect(),
            },
            WalletOutcome::Unsupported => Self::Unsupported,
            WalletOutcome::InvalidResponse => Self::InvalidResponse,
            WalletOutcome::NotSent => Self::NotSent,
        })
    }
}
impl From<&WalletOutcome> for BoostPaymentResult {
    fn from(outcome: &WalletOutcome) -> Self {
        match outcome {
            WalletOutcome::Paid => Self::Confirmed,
            WalletOutcome::Timeout => Self::Unknown,
            _ => Self::Failed,
        }
    }
}
/// The data to send one part again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoostRetryPayment {
    Keysend {
        pubkey: String,
        amount_msat: i64,
        tlv_records: Vec<BoostTlvRecord>,
    },
    LightningAddress {
        name: String,
        host: String,
        amount_msat: i64,
        comment: String,
        tlv_records: Option<Vec<BoostTlvRecord>>,
        payer_name: Option<String>,
    },
}
/// The payment path that succeeded or failed last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoostPaymentPath {
    Keysend,
    Invoice,
}
/// The destination type of a boost part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoostPartKind {
    Keysend,
    LightningAddress,
}
/// The result and retry data of one boost part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoostPartResult {
    pub name: Option<String>,
    pub kind: BoostPartKind,
    pub msat: i64,
    pub result: BoostPaymentResult,
    pub failure: Option<BoostFailure>,
    pub retry: Option<BoostRetryPayment>,
    pub attempts: i64,
    pub path: Option<BoostPaymentPath>,
}
impl BoostPartResult {
    /// Applies the failure, retry, and path rules of the part result.
    #[must_use]
    #[expect(
        clippy::too_many_arguments,
        reason = "the constructor applies the part result rules"
    )]
    pub fn new(
        name: Option<String>,
        kind: BoostPartKind,
        msat: i64,
        result: BoostPaymentResult,
        failure: Option<BoostFailure>,
        retry: Option<BoostRetryPayment>,
        attempts: i64,
        path: Option<BoostPaymentPath>,
    ) -> Self {
        let failure = if result == BoostPaymentResult::Failed {
            failure
        } else {
            None
        };
        let retry = if failure.as_ref().is_some_and(BoostFailure::is_retryable) {
            retry
        } else {
            None
        };
        Self {
            name,
            kind,
            msat,
            result,
            failure,
            retry,
            attempts,
            path: if kind == BoostPartKind::Keysend {
                Some(BoostPaymentPath::Keysend)
            } else {
                path
            },
        }
    }
    /// Gives `true` when the part can be sent again.
    #[must_use]
    pub fn is_retryable(&self) -> bool {
        self.result == BoostPaymentResult::Failed && self.retry.is_some()
    }
}
/// One payment for the wallet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WalletPayment {
    Keysend {
        pubkey: String,
        amount_msat: i64,
        tlv_records: Vec<BoostTlvRecord>,
    },
    Invoice {
        invoice: String,
    },
}
/// The wallet outcome of one payment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WalletOutcome {
    Paid,
    Unsupported,
    WalletError { code: String, message: String },
    Timeout,
    InvalidResponse,
    NotSent,
}
/// The result of one operation from the app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PayerInput {
    Fetched { status: u16, body: Vec<u8> },
    FetchFailed,
    WalletAnswered { outcomes: Vec<WalletOutcome> },
    WalletFailed,
}
/// The next operation for the app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PayerEffect {
    Fetch { url: String },
    Pay { payments: Vec<WalletPayment> },
    Finished { parts: Vec<BoostPartResult> },
}
#[derive(Clone, Debug)]
struct Item {
    index: usize,
    payment: WalletPayment,
    path: BoostPaymentPath,
    fallback: bool,
}
#[derive(Clone, Copy, Debug)]
enum State {
    Preparing,
    Keysend(usize),
    PayRequest(usize),
    Invoice(usize),
    Wallet,
    Finished,
}
/// The payer keeps the payment sequence. The app does each operation.
#[derive(Clone, Debug)]
pub struct BoostPayer {
    parts: Vec<BoostPartResult>,
    payments: Vec<Option<BoostRetryPayment>>,
    done: Vec<bool>,
    pending: Vec<usize>,
    cursor: usize,
    items: Vec<Item>,
    state: State,
    fallback: bool,
}
impl BoostPayer {
    /// Makes a payer for a new boost and gives its first operation.
    #[must_use]
    pub fn pay(
        parts: &[BoostPart],
        payload: &LiveValuePayload,
        total_sats: i64,
        sender: &BoostSender,
        context: &BoostContext,
    ) -> (Self, PayerEffect) {
        let mut results = Vec::new();
        for part in parts {
            let records = boost_tlv_records(part, payload, total_sats, sender, context);
            let (kind, retry) = match &part.destination.kind {
                DestinationKind::Node { pubkey } => (
                    BoostPartKind::Keysend,
                    BoostRetryPayment::Keysend {
                        pubkey: pubkey.clone(),
                        amount_msat: part.msat,
                        tlv_records: records,
                    },
                ),
                DestinationKind::LightningAddress { name, host } => (
                    BoostPartKind::LightningAddress,
                    BoostRetryPayment::LightningAddress {
                        name: name.clone(),
                        host: host.clone(),
                        amount_msat: part.msat,
                        comment: address::comment(sender),
                        tlv_records: Some(records),
                        payer_name: sender
                            .sender_name
                            .as_deref()
                            .and_then(super::record::nonblank)
                            .map(str::to_owned),
                    },
                ),
            };
            results.push(BoostPartResult::new(
                part.destination.name.clone(),
                kind,
                part.msat,
                BoostPaymentResult::Failed,
                Some(BoostFailure::NotSent),
                Some(retry),
                0,
                None,
            ));
        }
        Self::retry(results)
    }
    /// Makes a payer for the retryable parts and gives its first operation.
    #[must_use]
    pub fn retry(parts: Vec<BoostPartResult>) -> (Self, PayerEffect) {
        let payments: Vec<_> = parts
            .iter()
            .map(|p| {
                if p.is_retryable() {
                    p.retry.clone()
                } else {
                    None
                }
            })
            .collect();
        let pending = payments
            .iter()
            .enumerate()
            .filter_map(|(i, p)| p.as_ref().map(|_| i))
            .collect();
        let done = payments.iter().map(Option::is_none).collect();
        let mut payer = Self {
            parts,
            payments,
            done,
            pending,
            cursor: 0,
            items: Vec::new(),
            state: State::Preparing,
            fallback: false,
        };
        let effect = payer.advance();
        (payer, effect)
    }
    fn record(&mut self, index: usize, outcome: &WalletOutcome, path: BoostPaymentPath) {
        let part = &self.parts[index];
        self.parts[index] = BoostPartResult::new(
            part.name.clone(),
            part.kind,
            part.msat,
            outcome.into(),
            BoostFailure::from_outcome(outcome),
            self.payments[index].clone(),
            part.attempts.saturating_add(1),
            Some(path),
        );
        self.done[index] = true;
    }
    fn address_failed(&mut self, index: usize) {
        self.record(index, &WalletOutcome::NotSent, BoostPaymentPath::Invoice);
        self.parts[index].failure = Some(BoostFailure::LightningAddress);
    }
    fn finish(&mut self) -> PayerEffect {
        for i in 0..self.parts.len() {
            if !self.done[i] {
                let path = if matches!(self.payments[i], Some(BoostRetryPayment::Keysend { .. })) {
                    BoostPaymentPath::Keysend
                } else {
                    BoostPaymentPath::Invoice
                };
                self.record(i, &WalletOutcome::NotSent, path);
            }
        }
        self.state = State::Finished;
        PayerEffect::Finished {
            parts: self.parts.clone(),
        }
    }
    fn invoice_request(&mut self, index: usize) -> PayerEffect {
        self.state = State::PayRequest(index);
        if let Some(BoostRetryPayment::LightningAddress { name, host, .. }) = &self.payments[index]
        {
            PayerEffect::Fetch {
                url: address::pay_request_url(name, host),
            }
        } else {
            self.finish()
        }
    }
    fn advance(&mut self) -> PayerEffect {
        while let Some(&index) = self.pending.get(self.cursor) {
            self.cursor += 1;
            match self.payments[index].clone() {
                Some(BoostRetryPayment::Keysend {
                    pubkey,
                    amount_msat,
                    tlv_records,
                }) => self.items.push(Item {
                    index,
                    payment: WalletPayment::Keysend {
                        pubkey,
                        amount_msat,
                        tlv_records,
                    },
                    path: BoostPaymentPath::Keysend,
                    fallback: false,
                }),
                Some(BoostRetryPayment::LightningAddress {
                    name,
                    host,
                    tlv_records,
                    ..
                }) => {
                    if !self.fallback && tlv_records.is_some_and(|r| !r.is_empty()) {
                        self.state = State::Keysend(index);
                        return PayerEffect::Fetch {
                            url: address::keysend_url(&name, &host),
                        };
                    }
                    return self.invoice_request(index);
                }
                None => (),
            }
        }
        if self.items.is_empty() {
            self.finish()
        } else {
            self.state = State::Wallet;
            PayerEffect::Pay {
                payments: self.items.iter().map(|i| i.payment.clone()).collect(),
            }
        }
    }
    fn wallet_answer(&mut self, input: PayerInput) -> PayerEffect {
        let failed = matches!(input, PayerInput::WalletFailed);
        let outcomes = if let PayerInput::WalletAnswered { outcomes } = input {
            outcomes
        } else {
            Vec::new()
        };
        let mut pending = Vec::new();
        for (position, item) in std::mem::take(&mut self.items).into_iter().enumerate() {
            let outcome = outcomes.get(position).cloned().unwrap_or(if failed {
                WalletOutcome::NotSent
            } else {
                WalletOutcome::InvalidResponse
            });
            if item.fallback
                && matches!(
                    outcome,
                    WalletOutcome::WalletError { .. } | WalletOutcome::Unsupported
                )
            {
                pending.push(item.index);
            } else {
                self.record(item.index, &outcome, item.path);
            }
        }
        self.pending = pending;
        self.cursor = 0;
        self.fallback = true;
        self.advance()
    }
    /// Applies the result of the open operation.
    pub fn step(&mut self, input: PayerInput) -> PayerEffect {
        match (self.state, input) {
            (
                State::Keysend(index),
                input @ (PayerInput::Fetched { .. } | PayerInput::FetchFailed),
            ) => {
                if let PayerInput::Fetched { status: 200, body } = input
                    && let Ok(target) = address::decode_keysend(&body)
                    && let Some(BoostRetryPayment::LightningAddress {
                        amount_msat,
                        tlv_records: Some(mut records),
                        ..
                    }) = self.payments[index].clone()
                {
                    records.extend(target.records);
                    self.items.push(Item {
                        index,
                        payment: WalletPayment::Keysend {
                            pubkey: target.pubkey,
                            amount_msat,
                            tlv_records: records,
                        },
                        path: BoostPaymentPath::Keysend,
                        fallback: true,
                    });
                    return self.advance();
                }
                self.invoice_request(index)
            }
            (
                State::PayRequest(index),
                input @ (PayerInput::Fetched { .. } | PayerInput::FetchFailed),
            ) => {
                if let PayerInput::Fetched { status: 200, body } = input
                    && let Ok(request) = address::decode_pay_request(&body)
                    && let Some(BoostRetryPayment::LightningAddress {
                        amount_msat,
                        comment,
                        payer_name,
                        ..
                    }) = &self.payments[index]
                    && let Ok(url) = address::callback_url(
                        &request,
                        *amount_msat,
                        comment,
                        payer_name.as_deref(),
                    )
                {
                    self.state = State::Invoice(index);
                    return PayerEffect::Fetch { url };
                }
                self.address_failed(index);
                self.advance()
            }
            (
                State::Invoice(index),
                input @ (PayerInput::Fetched { .. } | PayerInput::FetchFailed),
            ) => {
                if let PayerInput::Fetched { status: 200, body } = input
                    && let Some(BoostRetryPayment::LightningAddress { amount_msat, .. }) =
                        &self.payments[index]
                    && let Ok(invoice) = address::decode_invoice(&body, *amount_msat)
                {
                    self.items.push(Item {
                        index,
                        payment: WalletPayment::Invoice { invoice },
                        path: BoostPaymentPath::Invoice,
                        fallback: false,
                    });
                } else {
                    self.address_failed(index);
                }
                self.advance()
            }
            (
                State::Wallet,
                input @ (PayerInput::WalletAnswered { .. } | PayerInput::WalletFailed),
            ) => self.wallet_answer(input),
            _ => self.finish(),
        }
    }
}
/// Gives the counts from the part results.
#[must_use]
pub fn summary(parts: &[BoostPartResult]) -> BoostResult {
    let mut result = BoostResult::default();
    for part in parts {
        result.total_parts = result.total_parts.saturating_add(1);
        match part.result {
            BoostPaymentResult::Confirmed => {
                result.paid_msat = result.paid_msat.saturating_add(part.msat);
                result.paid_parts = result.paid_parts.saturating_add(1);
            }
            BoostPaymentResult::Unknown => {
                result.unknown_msat = result.unknown_msat.saturating_add(part.msat);
                result.unknown_parts = result.unknown_parts.saturating_add(1);
            }
            BoostPaymentResult::Failed => (),
        }
    }
    result
}

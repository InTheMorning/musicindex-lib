//! The NWC subject: the crate `musicindex-nwc` (musicindex ADR 0123 R-NWC-2).
//!
//! The message functions parse the URI again. The session object keeps the protocol state.
//! The secret stays in the URI (ADR 0123). Each type copies a crate type, because UniFFI
//! cannot export a type of a different crate. Each function calls the crate, so the rules have one copy.

use musicindex_language::Language;
use musicindex_nwc::{
    self as nwc, Cipher, Connection, MessageError, Response, TestFailure, TlvRecord, UriError,
    WalletInfo, WalletRequest,
};

/// A parsed NWC URI.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct NwcConnection {
    /// The wallet key: 64 lowercase hexadecimal characters.
    pub wallet_public_key: String,
    /// The relays, in the sequence of the URI.
    pub relays: Vec<String>,
    /// The Lightning address of the URI, if it has one.
    pub lud16: Option<String>,
    /// The canonical URI for storage. It holds the secret.
    pub uri: String,
}

/// The cipher of the content of a request and its response.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum NwcCipher {
    /// `nip44_v2`.
    Nip44V2,
    /// `nip04`.
    Nip04,
}

/// The methods and the cipher of a wallet, from its information event.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct NwcWalletInfo {
    /// The methods that the wallet lists.
    pub methods: Vec<String>,
    /// The cipher that the client uses.
    pub cipher: NwcCipher,
}

/// One TLV record of a keysend payment.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct NwcTlvRecord {
    /// The type of the record.
    pub tlv_type: u64,
    /// The value as hexadecimal text.
    pub value: String,
}

/// One request to the wallet.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum NwcRequest {
    /// `get_info`.
    GetInfo,
    /// `pay_invoice`.
    PayInvoice {
        /// The BOLT 11 invoice.
        invoice: String,
    },
    /// `pay_keysend`.
    PayKeysend {
        /// The amount in millisatoshis.
        amount_msat: u64,
        /// The node key of the receiver.
        pubkey: String,
        /// The TLV records, in their sequence.
        tlv_records: Vec<NwcTlvRecord>,
    },
}

/// A signed request event.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct NwcRequestEvent {
    /// The event id. The response refers to it.
    pub event_id: String,
    /// The event as JSON, for the relay message `["EVENT", event]`.
    pub event_json: String,
}

/// What a relay event means for one request.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum NwcResponse {
    /// The event is not the response. The app continues to wait.
    NotForRequest,
    /// The wallet sent a `result` object. For a payment, the payment is paid.
    Success {
        /// The `alias` of a `get_info` result.
        alias: Option<String>,
        /// The methods of a `get_info` result, else the methods of the wallet information.
        methods: Vec<String>,
    },
    /// The wallet sent an `error` object.
    WalletError {
        /// The `code`, or an empty text.
        code: String,
        /// The `message`, or an empty text.
        message: String,
    },
    /// The content is not a valid NIP-47 response.
    InvalidResponse,
}

/// An error of the NWC functions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Error)]
pub enum NwcError {
    /// The URI does not have the scheme `nostr+walletconnect`.
    Scheme,
    /// The wallet key of the URI is not 64 hexadecimal characters.
    PublicKey,
    /// The URI has no relay, or a relay is not a `wss` URL with a host.
    Relay,
    /// The secret of the URI is not correct.
    Secret,
    /// The wallet information event is not valid or not from the wallet key.
    InvalidEvent,
    /// The wallet lists no cipher that the client can use.
    UnsupportedEncryption,
    /// The wallet does not list the method of the payment.
    Unsupported,
    /// The content could not be encrypted.
    Encrypt,
}

impl std::fmt::Display for NwcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for NwcError {}

impl From<UriError> for NwcError {
    fn from(error: UriError) -> Self {
        match error {
            UriError::Scheme => Self::Scheme,
            UriError::PublicKey => Self::PublicKey,
            UriError::Relay => Self::Relay,
            UriError::Secret => Self::Secret,
        }
    }
}

impl From<MessageError> for NwcError {
    fn from(error: MessageError) -> Self {
        match error {
            MessageError::InvalidEvent => Self::InvalidEvent,
            MessageError::UnsupportedEncryption => Self::UnsupportedEncryption,
            MessageError::Unsupported => Self::Unsupported,
            MessageError::Encrypt => Self::Encrypt,
        }
    }
}

impl From<Cipher> for NwcCipher {
    fn from(cipher: Cipher) -> Self {
        match cipher {
            Cipher::Nip44V2 => Self::Nip44V2,
            Cipher::Nip04 => Self::Nip04,
        }
    }
}

impl From<NwcWalletInfo> for WalletInfo {
    fn from(info: NwcWalletInfo) -> Self {
        Self {
            methods: info.methods,
            cipher: match info.cipher {
                NwcCipher::Nip44V2 => Cipher::Nip44V2,
                NwcCipher::Nip04 => Cipher::Nip04,
            },
        }
    }
}

impl From<NwcRequest> for WalletRequest {
    fn from(request: NwcRequest) -> Self {
        match request {
            NwcRequest::GetInfo => Self::GetInfo,
            NwcRequest::PayInvoice { invoice } => Self::PayInvoice { invoice },
            NwcRequest::PayKeysend {
                amount_msat,
                pubkey,
                tlv_records,
            } => Self::PayKeysend {
                amount_msat,
                pubkey,
                tlv_records: tlv_records
                    .into_iter()
                    .map(|record| TlvRecord {
                        tlv_type: record.tlv_type,
                        value: record.value,
                    })
                    .collect(),
            },
        }
    }
}

/// Parses an NWC URI (ADR 0123 R-NWC-2 item 1)
///
/// # Errors
/// Returns the part of the URI that is not correct: `Scheme`, `PublicKey`, `Relay` or `Secret`.
#[uniffi::export]
pub fn parse_nwc_uri(uri: &str) -> Result<NwcConnection, NwcError> {
    let connection = Connection::parse(uri)?;
    Ok(NwcConnection {
        wallet_public_key: connection.wallet_public_key().to_owned(),
        relays: connection.relays().to_vec(),
        lud16: connection.lud16().map(String::from),
        uri: connection.uri().to_owned(),
    })
}

/// Reads the wallet information event of kind 13194 (ADR 0123 R-NWC-2 item 2)
///
/// # Errors
/// Returns a URI error, `InvalidEvent` or `UnsupportedEncryption`.
#[uniffi::export]
pub fn nwc_wallet_info(uri: &str, event_json: &str) -> Result<NwcWalletInfo, NwcError> {
    let info = nwc::wallet_info(&Connection::parse(uri)?, event_json)?;
    Ok(NwcWalletInfo {
        methods: info.methods,
        cipher: info.cipher.into(),
    })
}

/// Makes the signed request event of kind 23194 (ADR 0123 R-NWC-2 item 3)
///
/// `created_at` is the time of the event in seconds since 1970.
///
/// # Errors
/// Returns a URI error, `Unsupported` or `Encrypt`.
#[uniffi::export]
pub fn nwc_request_event(
    uri: &str,
    info: NwcWalletInfo,
    request: NwcRequest,
    created_at: u64,
) -> Result<NwcRequestEvent, NwcError> {
    let event = nwc::request_event(
        &Connection::parse(uri)?,
        &info.into(),
        &request.into(),
        created_at,
    )?;
    Ok(NwcRequestEvent {
        event_id: event.event_id,
        event_json: event.event_json,
    })
}

/// Reads a relay event for one request (ADR 0123 R-NWC-2 item 4)
///
/// # Errors
/// Returns a URI error.
#[uniffi::export]
pub fn nwc_response(
    uri: &str,
    info: NwcWalletInfo,
    request_event_id: &str,
    event_json: &str,
) -> Result<NwcResponse, NwcError> {
    let response = nwc::response(
        &Connection::parse(uri)?,
        &info.into(),
        request_event_id,
        event_json,
    );
    Ok(match response {
        Response::NotForRequest => NwcResponse::NotForRequest,
        Response::Success { alias, methods } => NwcResponse::Success { alias, methods },
        Response::WalletError { code, message } => NwcResponse::WalletError { code, message },
        Response::InvalidResponse => NwcResponse::InvalidResponse,
    })
}

/// The values that the Wallet section shows for a connected wallet. It does not hold the secret.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct NwcWalletSummary {
    /// The host of the first relay. An IPv6 host keeps its brackets.
    pub relay_host: String,
    /// The first 8 characters of the wallet key.
    pub wallet_key_prefix: String,
    /// The Lightning address of the URI, if it has one.
    pub lud16: Option<String>,
}

/// A failure of the connection test.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum NwcTestFailure {
    /// The relay sent no wallet information event.
    NoInfoEvent,
    /// The wallet lists no cipher that the client can use.
    UnsupportedEncryption,
    /// The relay did not accept the request event.
    RelayRejected,
    /// The wallet sent an `error` object.
    WalletError {
        /// The `code` of the error.
        code: String,
    },
    /// The response is not a valid NIP-47 response.
    InvalidResponse,
    /// The wallet did not answer in the time limit.
    Timeout,
    /// Each other error, for example no connection to the relay.
    RelayConnection,
}

impl From<NwcTestFailure> for TestFailure {
    fn from(failure: NwcTestFailure) -> Self {
        match failure {
            NwcTestFailure::NoInfoEvent => Self::NoInfoEvent,
            NwcTestFailure::UnsupportedEncryption => Self::UnsupportedEncryption,
            NwcTestFailure::RelayRejected => Self::RelayRejected,
            NwcTestFailure::WalletError { code } => Self::WalletError { code },
            NwcTestFailure::InvalidResponse => Self::InvalidResponse,
            NwcTestFailure::Timeout => Self::Timeout,
            NwcTestFailure::RelayConnection => Self::RelayConnection,
        }
    }
}

/// Gives the wallet summary of a URI (Rainbrook ADR 0007 §Settings)
///
/// # Errors
/// Returns the part of the URI that is not correct.
#[uniffi::export]
pub fn nwc_wallet_summary(uri: &str) -> Result<NwcWalletSummary, NwcError> {
    let summary = nwc::wallet_summary(&Connection::parse(uri)?);
    Ok(NwcWalletSummary {
        relay_host: summary.relay_host,
        wallet_key_prefix: summary.wallet_key_prefix,
        lud16: summary.lud16,
    })
}

/// Gives the text of an error for the user.
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn nwc_error_text(error: NwcError, language: String) -> String {
    let language = Language::from_tag(&language);
    let message = match error {
        NwcError::Scheme => return UriError::Scheme.text(language),
        NwcError::PublicKey => return UriError::PublicKey.text(language),
        NwcError::Relay => return UriError::Relay.text(language),
        NwcError::Secret => return UriError::Secret.text(language),
        NwcError::InvalidEvent => MessageError::InvalidEvent,
        NwcError::UnsupportedEncryption => MessageError::UnsupportedEncryption,
        NwcError::Unsupported => MessageError::Unsupported,
        NwcError::Encrypt => MessageError::Encrypt,
    };
    message.text(language)
}

/// Gives the text of a failure of the connection test.
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn nwc_test_failure_text(failure: NwcTestFailure, language: String) -> String {
    TestFailure::from(failure).text(Language::from_tag(&language))
}

/// Gives the text of a correct connection test.
#[uniffi::export]
#[must_use]
#[allow(
    clippy::needless_pass_by_value,
    reason = "UniFFI gives each argument that is not a text by value"
)]
pub fn nwc_connected_text(alias: Option<String>, method_count: u32, language: String) -> String {
    nwc::connected_text(
        alias.as_deref(),
        method_count as usize,
        Language::from_tag(&language),
    )
}

/// Gives the keysend warning, or `None` when the methods contain `pay_keysend`.
#[uniffi::export]
#[must_use]
#[allow(
    clippy::needless_pass_by_value,
    reason = "UniFFI gives each argument that is not a text by value"
)]
pub fn nwc_keysend_warning(methods: Vec<String>, language: String) -> Option<String> {
    nwc::keysend_warning(&methods, Language::from_tag(&language))
}

/// Gives the text of a scanned text that is not a wallet connection.
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn nwc_not_a_wallet_connection_text(language: String) -> String {
    nwc::not_a_wallet_connection_text(Language::from_tag(&language))
}

/// Gives the text when the app cannot read, save or remove the stored connection.
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn nwc_storage_failure_text(language: String) -> String {
    nwc::storage_failure_text(Language::from_tag(&language))
}

/// The result of the request event operation
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum NwcRequestResult {
    Success { event: NwcRequestEvent },
    Failure { error: NwcError },
}

/// One input from the app
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum NwcSessionInput {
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
        result: NwcRequestResult,
        now_ms: u64,
    },
}

/// The connection test result
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum NwcTestResult {
    Success {
        alias: Option<String>,
        methods: Vec<String>,
        cipher: NwcCipher,
    },
    Failure {
        failure: NwcTestFailure,
    },
}

/// The outcome of one payment
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum NwcPaymentOutcome {
    Paid,
    Unsupported,
    WalletError { code: String, message: String },
    Timeout,
    InvalidResponse,
    NotSent,
}

/// The results of the payment session
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum NwcPaymentsResult {
    Success { outcomes: Vec<NwcPaymentOutcome> },
    Failure { failure: NwcTestFailure },
}

/// One operation that the app executes in sequence
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum NwcSessionEffect {
    Open {
        relay: String,
    },
    Send {
        text: String,
    },
    MakeRequest {
        number: u64,
        request: NwcRequest,
        info: NwcWalletInfo,
    },
    WakeAt {
        at_ms: u64,
    },
    Close,
    TestFinished {
        result: NwcTestResult,
    },
    PaymentsFinished {
        result: NwcPaymentsResult,
    },
}

impl From<NwcSessionInput> for nwc::SessionInput {
    fn from(input: NwcSessionInput) -> Self {
        match input {
            NwcSessionInput::Start { now_ms } => Self::Start { now_ms },
            NwcSessionInput::Opened { now_ms } => Self::Opened { now_ms },
            NwcSessionInput::Received { text, now_ms } => Self::Received { text, now_ms },
            NwcSessionInput::ConnectionFailed { now_ms } => Self::ConnectionFailed { now_ms },
            NwcSessionInput::Wake { now_ms } => Self::Wake { now_ms },
            NwcSessionInput::RequestMade {
                number,
                result,
                now_ms,
            } => Self::RequestMade {
                number,
                now_ms,
                result: match result {
                    NwcRequestResult::Success { event } => Ok(nwc::RequestEvent {
                        event_id: event.event_id,
                        event_json: event.event_json,
                    }),
                    NwcRequestResult::Failure { error } => Err(match error {
                        NwcError::Unsupported => MessageError::Unsupported,
                        NwcError::UnsupportedEncryption => MessageError::UnsupportedEncryption,
                        NwcError::InvalidEvent => MessageError::InvalidEvent,
                        NwcError::Scheme
                        | NwcError::PublicKey
                        | NwcError::Relay
                        | NwcError::Secret
                        | NwcError::Encrypt => MessageError::Encrypt,
                    }),
                },
            },
        }
    }
}
impl From<WalletInfo> for NwcWalletInfo {
    fn from(info: WalletInfo) -> Self {
        Self {
            methods: info.methods,
            cipher: info.cipher.into(),
        }
    }
}
impl From<WalletRequest> for NwcRequest {
    fn from(request: WalletRequest) -> Self {
        match request {
            WalletRequest::GetInfo => Self::GetInfo,
            WalletRequest::PayInvoice { invoice } => Self::PayInvoice { invoice },
            WalletRequest::PayKeysend {
                amount_msat,
                pubkey,
                tlv_records,
            } => Self::PayKeysend {
                amount_msat,
                pubkey,
                tlv_records: tlv_records
                    .into_iter()
                    .map(|r| NwcTlvRecord {
                        tlv_type: r.tlv_type,
                        value: r.value,
                    })
                    .collect(),
            },
        }
    }
}

impl From<nwc::TestFailure> for NwcTestFailure {
    fn from(value: nwc::TestFailure) -> Self {
        match value {
            nwc::TestFailure::NoInfoEvent => Self::NoInfoEvent,
            nwc::TestFailure::UnsupportedEncryption => Self::UnsupportedEncryption,
            nwc::TestFailure::RelayRejected => Self::RelayRejected,
            nwc::TestFailure::WalletError { code } => Self::WalletError { code },
            nwc::TestFailure::InvalidResponse => Self::InvalidResponse,
            nwc::TestFailure::Timeout => Self::Timeout,
            nwc::TestFailure::RelayConnection => Self::RelayConnection,
        }
    }
}

impl From<nwc::PaymentOutcome> for NwcPaymentOutcome {
    fn from(value: nwc::PaymentOutcome) -> Self {
        match value {
            nwc::PaymentOutcome::Paid => Self::Paid,
            nwc::PaymentOutcome::Unsupported => Self::Unsupported,
            nwc::PaymentOutcome::WalletError { code, message } => {
                Self::WalletError { code, message }
            }
            nwc::PaymentOutcome::Timeout => Self::Timeout,
            nwc::PaymentOutcome::InvalidResponse => Self::InvalidResponse,
            nwc::PaymentOutcome::NotSent => Self::NotSent,
        }
    }
}

impl From<nwc::TestResult> for NwcTestResult {
    fn from(value: nwc::TestResult) -> Self {
        match value {
            nwc::TestResult::Success {
                alias,
                methods,
                cipher,
            } => Self::Success {
                alias,
                methods,
                cipher: cipher.into(),
            },
            nwc::TestResult::Failure { failure } => Self::Failure {
                failure: failure.into(),
            },
        }
    }
}

impl From<nwc::PaymentsResult> for NwcPaymentsResult {
    fn from(value: nwc::PaymentsResult) -> Self {
        match value {
            nwc::PaymentsResult::Success { outcomes } => Self::Success {
                outcomes: outcomes.into_iter().map(Into::into).collect(),
            },
            nwc::PaymentsResult::Failure { failure } => Self::Failure {
                failure: failure.into(),
            },
        }
    }
}

impl From<nwc::SessionEffect> for NwcSessionEffect {
    fn from(value: nwc::SessionEffect) -> Self {
        match value {
            nwc::SessionEffect::Open { relay } => Self::Open { relay },
            nwc::SessionEffect::Send { text } => Self::Send { text },
            nwc::SessionEffect::MakeRequest {
                number,
                request,
                info,
            } => Self::MakeRequest {
                number,
                request: request.into(),
                info: info.into(),
            },
            nwc::SessionEffect::WakeAt { at_ms } => Self::WakeAt { at_ms },
            nwc::SessionEffect::Close => Self::Close,
            nwc::SessionEffect::TestFinished { result } => Self::TestFinished {
                result: result.into(),
            },
            nwc::SessionEffect::PaymentsFinished { result } => Self::PaymentsFinished {
                result: result.into(),
            },
        }
    }
}

/// An NWC session protected by the shared binding lock
#[derive(Debug, uniffi::Object)]
pub struct NwcSession {
    inner: std::sync::Mutex<nwc::Session>,
}

#[uniffi::export]
impl NwcSession {
    /// Makes a connection test session
    ///
    /// # Errors
    /// Returns the URI error when the URI cannot be parsed.
    #[uniffi::constructor]
    pub fn test(uri: &str) -> Result<Self, NwcError> {
        Ok(Self {
            inner: std::sync::Mutex::new(nwc::Session::test(uri)?),
        })
    }

    /// Makes a payment session
    ///
    /// # Errors
    /// Returns the URI error when the URI cannot be parsed.
    #[uniffi::constructor]
    pub fn pay(uri: &str, payments: Vec<NwcRequest>) -> Result<Self, NwcError> {
        Ok(Self {
            inner: std::sync::Mutex::new(nwc::Session::pay(
                uri,
                payments.into_iter().map(Into::into).collect(),
            )?),
        })
    }

    /// Applies one input and gives the app operations
    pub fn step(&self, input: NwcSessionInput) -> Vec<NwcSessionEffect> {
        crate::lock(&self.inner)
            .step(input.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }
}

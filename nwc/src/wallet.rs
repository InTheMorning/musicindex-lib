//! The wallet information, the request event and the response event (Rainbrook ADR 0012).

use std::fmt;

use nostr::event::{Event, EventBuilder, FinalizeEvent, Kind, Tag};
use nostr::key::Keys;
use nostr::nips::nip47::{
    KeysendTLVRecord, Nip47Ciphers, PayInvoiceRequest, PayKeysendRequest, Request,
};
use nostr::types::Timestamp;
use serde_json::{Map, Value};

use crate::uri::Connection;

/// The cipher of the content of a request and its response.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cipher {
    /// NIP-44 version 2. The request has the tag `["encryption", "nip44_v2"]`.
    Nip44V2,
    /// NIP-04.
    Nip04,
}

impl Cipher {
    fn ciphers(self) -> Nip47Ciphers {
        match self {
            Self::Nip44V2 => Nip47Ciphers::NIP44V2,
            Self::Nip04 => Nip47Ciphers::NIP04,
        }
    }
}

/// The methods and the cipher of a wallet, from its information event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalletInfo {
    /// The methods that the wallet lists, in its sequence.
    pub methods: Vec<String>,
    /// The cipher that the client uses.
    pub cipher: Cipher,
}

/// An error of an NWC message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageError {
    /// The event is not JSON of a valid event of kind 13194 from the wallet key.
    InvalidEvent,
    /// The wallet lists no cipher that the client can use.
    UnsupportedEncryption,
    /// The wallet does not list the method of the payment. The crate made no event.
    Unsupported,
    /// The content could not be encrypted, for example because it is too long.
    Encrypt,
}

impl fmt::Display for MessageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::InvalidEvent => "the wallet information event is not valid",
            Self::UnsupportedEncryption => "the wallet lists no cipher that the client can use",
            Self::Unsupported => "the wallet does not list the method of the payment",
            Self::Encrypt => "the content could not be encrypted",
        };
        f.write_str(text)
    }
}

impl std::error::Error for MessageError {}

/// One TLV record of a keysend payment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TlvRecord {
    /// The type of the record.
    pub tlv_type: u64,
    /// The value as hexadecimal text.
    pub value: String,
}

/// One request to the wallet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WalletRequest {
    /// `get_info`. The crate makes it also when the wallet does not list it.
    GetInfo,
    /// `pay_invoice` with a BOLT 11 invoice.
    PayInvoice {
        /// The invoice.
        invoice: String,
    },
    /// `pay_keysend`. With no TLV records, the content has no `tlv_records` key.
    PayKeysend {
        /// The amount in millisatoshis.
        amount_msat: u64,
        /// The node key of the receiver.
        pubkey: String,
        /// The TLV records, in their sequence.
        tlv_records: Vec<TlvRecord>,
    },
}

impl WalletRequest {
    fn method(&self) -> &'static str {
        match self {
            Self::GetInfo => "get_info",
            Self::PayInvoice { .. } => "pay_invoice",
            Self::PayKeysend { .. } => "pay_keysend",
        }
    }

    /// The plain content of the request. The keys are in alphabetical sequence.
    #[must_use]
    pub fn content(&self) -> String {
        let request = match self {
            Self::GetInfo => Request::get_info(),
            Self::PayInvoice { invoice } => {
                Request::pay_invoice(PayInvoiceRequest::new(invoice.clone()))
            }
            Self::PayKeysend {
                amount_msat,
                pubkey,
                tlv_records,
            } => Request::pay_keysend(PayKeysendRequest {
                id: None,
                amount: *amount_msat,
                pubkey: pubkey.clone(),
                preimage: None,
                tlv_records: tlv_records
                    .iter()
                    .map(|record| KeysendTLVRecord {
                        tlv_type: record.tlv_type,
                        value: record.value.clone(),
                    })
                    .collect(),
            }),
        };
        request.as_json()
    }
}

/// A signed request event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestEvent {
    /// The event id: 64 lowercase hexadecimal characters.
    pub event_id: String,
    /// The event as JSON, for the relay message `["EVENT", event]`.
    pub event_json: String,
}

/// What a relay event means for one request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Response {
    /// The event is not the response: it is not valid, it is not from the wallet key, it has a
    /// different kind, or it does not refer to the request. The app continues to wait.
    NotForRequest,
    /// The wallet sent a `result` object. For a payment, the payment is paid.
    Success {
        /// The `alias` of a `get_info` result.
        alias: Option<String>,
        /// The `methods` of a `get_info` result, else the methods of the wallet information.
        methods: Vec<String>,
    },
    /// The wallet sent an `error` object. A missing field is an empty text.
    WalletError {
        /// The `code`.
        code: String,
        /// The `message`.
        message: String,
    },
    /// The content does not decrypt, is not a JSON object, or has no `result` object and no
    /// `error` object.
    InvalidResponse,
}

/// Reads a signed event and checks its kind and its author.
fn wallet_event(connection: &Connection, event_json: &str, kind: Kind) -> Option<Event> {
    Event::from_json(event_json).ok().filter(|event| {
        event.kind == kind && event.pubkey == *connection.wallet_key() && event.verify().is_ok()
    })
}

/// Reads the wallet information event (kind 13194)
///
/// The methods are the content, split at each space. The client uses `nip44_v2` when the
/// wallet lists it, else `nip04`. An event with no `encryption` tag lists only `nip04`.
///
/// # Errors
///
/// Returns [`MessageError::InvalidEvent`] for an event that is not valid or not from the
/// wallet key, and [`MessageError::UnsupportedEncryption`] when the wallet lists no cipher
/// that the client can use.
pub fn wallet_info(connection: &Connection, event_json: &str) -> Result<WalletInfo, MessageError> {
    let event = wallet_event(connection, event_json, Kind::WalletConnectInfo)
        .ok_or(MessageError::InvalidEvent)?;
    let methods = event
        .content
        .split(' ')
        .filter(|method| !method.is_empty())
        .map(String::from)
        .collect();
    let listed: Vec<&str> = match event
        .tags
        .iter()
        .map(Tag::as_slice)
        .find(|tag| tag.first().is_some_and(|name| name == "encryption"))
    {
        Some([_, names, ..]) => names.split(' ').collect(),
        _ => vec!["nip04"],
    };
    let cipher = if listed.contains(&"nip44_v2") {
        Cipher::Nip44V2
    } else if listed.contains(&"nip04") {
        Cipher::Nip04
    } else {
        return Err(MessageError::UnsupportedEncryption);
    };
    Ok(WalletInfo { methods, cipher })
}

/// Makes the signed request event (kind 23194)
///
/// `created_at` is the time of the event in seconds since 1970. The app gives it, because the
/// crate reads no clock.
///
/// # Errors
///
/// Returns [`MessageError::Unsupported`] for a payment with a method that the wallet does not
/// list, and [`MessageError::Encrypt`] when the content could not be encrypted.
pub fn request_event(
    connection: &Connection,
    info: &WalletInfo,
    request: &WalletRequest,
    created_at: u64,
) -> Result<RequestEvent, MessageError> {
    if *request != WalletRequest::GetInfo
        && !info.methods.iter().any(|method| method == request.method())
    {
        return Err(MessageError::Unsupported);
    }
    let ciphers = info.cipher.ciphers();
    let content = ciphers
        .encrypt(
            connection.secret(),
            connection.wallet_key(),
            &request.content(),
        )
        .map_err(|_| MessageError::Encrypt)?;
    let mut builder = EventBuilder::new(Kind::WalletConnectRequest, content)
        .tag(Tag::public_key(*connection.wallet_key()))
        .custom_created_at(Timestamp::from_secs(created_at));
    if info.cipher == Cipher::Nip44V2 {
        builder =
            builder.tag(Tag::parse(["encryption", "nip44_v2"]).map_err(|_| MessageError::Encrypt)?);
    }
    let keys = Keys::new(connection.secret().clone());
    let event = builder.finalize(&keys).map_err(|_| MessageError::Encrypt)?;
    Ok(RequestEvent {
        event_id: event.id.to_hex(),
        event_json: event.as_json(),
    })
}

fn text(fields: &Map<String, Value>, name: &str) -> String {
    fields
        .get(name)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// Reads a relay event for the request `request_event_id`
///
/// The event must be a valid event of kind 23195 from the wallet key, with an `e` tag that
/// names the request. Else the result is [`Response::NotForRequest`].
#[must_use]
pub fn response(
    connection: &Connection,
    info: &WalletInfo,
    request_event_id: &str,
    event_json: &str,
) -> Response {
    let Some(event) = wallet_event(connection, event_json, Kind::WalletConnectResponse) else {
        return Response::NotForRequest;
    };
    let refers = event.tags.iter().any(
        |tag| matches!(tag.as_slice(), [name, id, ..] if name == "e" && id == request_event_id),
    );
    if !refers {
        return Response::NotForRequest;
    }
    let Ok(plain) =
        info.cipher
            .ciphers()
            .decrypt(connection.secret(), connection.wallet_key(), &event.content)
    else {
        return Response::InvalidResponse;
    };
    let Ok(Value::Object(object)) = serde_json::from_str::<Value>(&plain) else {
        return Response::InvalidResponse;
    };
    if let Some(Value::Object(error)) = object.get("error") {
        return Response::WalletError {
            code: text(error, "code"),
            message: text(error, "message"),
        };
    }
    let Some(Value::Object(result)) = object.get("result") else {
        return Response::InvalidResponse;
    };
    let methods = result
        .get("methods")
        .and_then(Value::as_array)
        .and_then(|list| {
            list.iter()
                .map(|m| m.as_str().map(String::from))
                .collect::<Option<Vec<_>>>()
        })
        .unwrap_or_else(|| info.methods.clone());
    Response::Success {
        alias: result
            .get("alias")
            .and_then(Value::as_str)
            .map(String::from),
        methods,
    }
}

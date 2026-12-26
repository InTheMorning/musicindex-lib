//! Lightning address steps without requests (Rainbrook ADR 0023).
use super::{
    bolt11,
    record::{BoostSender, BoostTlvRecord, DEFAULT_APP_NAME, hex, nonblank, trimmed},
};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use unicode_segmentation::UnicodeSegmentation;
use url::Url;

const COMMON: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~')
    .remove(b'!')
    .remove(b'$')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')')
    .remove(b'*')
    .remove(b',');
const HOST: &AsciiSet = &COMMON.remove(b'&').remove(b'+').remove(b';').remove(b'=');
const PATH: &AsciiSet = &COMMON
    .remove(b'&')
    .remove(b'+')
    .remove(b'=')
    .remove(b'@')
    .remove(b'/');
const QUERY: &AsciiSet = &COMMON
    .remove(b';')
    .remove(b':')
    .remove(b'@')
    .remove(b'/')
    .remove(b'?');

/// An error from a lightning address step.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "error", rename_all = "snake_case")]
pub enum LightningAddressError {
    InvalidResponse,
    NotPayRequest,
    InsecureCallback,
    AmountOutOfRange,
    InvoiceAmountMismatch,
    NotKeysend,
    ServiceError { reason: String },
}
impl std::fmt::Display for LightningAddressError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for LightningAddressError {}

/// The callback and limits of an LNURL pay request.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PayRequest {
    pub callback: String,
    pub min_sendable: i64,
    pub max_sendable: i64,
    pub comment_allowed: u32,
    pub accepts_payer_name: bool,
}

/// The key and custom records of a keysend answer.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct KeysendTarget {
    pub pubkey: String,
    pub records: Vec<BoostTlvRecord>,
}

fn object(body: &[u8]) -> Result<Map<String, Value>, LightningAddressError> {
    let Value::Object(object) =
        serde_json::from_slice(body).map_err(|_| LightningAddressError::InvalidResponse)?
    else {
        return Err(LightningAddressError::InvalidResponse);
    };
    if object.get("status").and_then(Value::as_str) == Some("ERROR") {
        return Err(LightningAddressError::ServiceError {
            reason: object
                .get("reason")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
        });
    }
    Ok(object)
}

fn integer(value: &Value) -> Option<i64> {
    if let Some(value) = value.as_i64() {
        return Some(value);
    }
    if !value.is_f64() {
        return None;
    }
    let value = value.as_f64()?;
    // The maximum is exclusive because f64 cannot hold i64::MAX accurately.
    if value.fract() != 0.0
        || !(-9_223_372_036_854_775_808.0..9_223_372_036_854_775_808.0).contains(&value)
    {
        return None;
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the range and fraction checks precede the cast"
    )]
    Some(value as i64)
}

/// Reads a keysend answer.
/// # Errors
/// Gives a service error, an incorrect tag error, or an invalid response error.
pub fn decode_keysend(body: &[u8]) -> Result<KeysendTarget, LightningAddressError> {
    let object = object(body)?;
    if object.get("tag").and_then(Value::as_str) != Some("keysend") {
        return Err(LightningAddressError::NotKeysend);
    }
    let pubkey = object
        .get("pubkey")
        .and_then(Value::as_str)
        .filter(|key| key.len() == 66 && key.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or(LightningAddressError::InvalidResponse)?;
    let records = object
        .get("customData")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let key = entry.get("customKey")?.as_str()?;
            if key.is_empty() || !key.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            Some(BoostTlvRecord {
                tlv_type: key.parse().ok()?,
                value: hex(entry.get("customValue")?.as_str()?),
            })
        })
        .collect();
    Ok(KeysendTarget {
        pubkey: pubkey.to_ascii_lowercase(),
        records,
    })
}

fn secure_callback(callback: &str) -> bool {
    // The callback needs an authority. The URL parser also accepts a text such as https:cb.
    callback
        .get(..8)
        .is_some_and(|s| s.eq_ignore_ascii_case("https://"))
        && Url::parse(callback).is_ok_and(|url| {
            url.scheme() == "https" && url.host_str().is_some_and(|host| !host.is_empty())
        })
}

/// Reads an LNURL pay request.
/// # Errors
/// Gives an error for a service error, an incorrect tag, an insecure callback, or invalid fields.
pub fn decode_pay_request(body: &[u8]) -> Result<PayRequest, LightningAddressError> {
    let object = object(body)?;
    if object.get("tag").and_then(Value::as_str) != Some("payRequest") {
        return Err(LightningAddressError::NotPayRequest);
    }
    let callback = object
        .get("callback")
        .and_then(Value::as_str)
        .ok_or(LightningAddressError::InvalidResponse)?;
    if !secure_callback(callback) {
        return Err(LightningAddressError::InsecureCallback);
    }
    let min_sendable = object
        .get("minSendable")
        .and_then(integer)
        .ok_or(LightningAddressError::InvalidResponse)?;
    let max_sendable = object
        .get("maxSendable")
        .and_then(integer)
        .ok_or(LightningAddressError::InvalidResponse)?;
    if min_sendable <= 0 || max_sendable < min_sendable {
        return Err(LightningAddressError::InvalidResponse);
    }
    let comment_allowed = match object.get("commentAllowed") {
        None => 0,
        Some(raw) => integer(raw)
            .and_then(|v| u32::try_from(v).ok())
            .ok_or(LightningAddressError::InvalidResponse)?,
    };
    let accepts_payer_name = object
        .get("payerData")
        .and_then(Value::as_object)
        .and_then(|v| v.get("name"))
        .is_some_and(Value::is_object);
    Ok(PayRequest {
        callback: callback.to_owned(),
        min_sendable,
        max_sendable,
        comment_allowed,
        accepts_payer_name,
    })
}

fn address_url(name: &str, host: &str, kind: &str) -> String {
    let text = format!(
        "https://{}/.well-known/{kind}/{}",
        utf8_percent_encode(host, HOST),
        utf8_percent_encode(name, PATH)
    );
    if Url::parse(&text).is_ok() {
        text
    } else {
        "https://invalid.invalid".to_owned()
    }
}

/// Gives the keysend URL of an address.
#[must_use]
pub fn keysend_url(name: &str, host: &str) -> String {
    address_url(name, host, "keysend")
}

/// Gives the LNURL pay request URL of an address.
#[must_use]
pub fn pay_request_url(name: &str, host: &str) -> String {
    address_url(name, host, "lnurlp")
}

/// Adds the amount, comment, and payer name to the callback text.
/// # Errors
/// Gives an error for an amount not in the permitted range or an insecure callback.
pub fn callback_url(
    request: &PayRequest,
    amount_msat: i64,
    comment: &str,
    payer_name: Option<&str>,
) -> Result<String, LightningAddressError> {
    if amount_msat < request.min_sendable || amount_msat > request.max_sendable {
        return Err(LightningAddressError::AmountOutOfRange);
    }
    if !secure_callback(&request.callback) {
        return Err(LightningAddressError::InsecureCallback);
    }
    let (base, fragment) = request
        .callback
        .split_once('#')
        .map_or((request.callback.as_str(), None), |(base, fragment)| {
            (base, Some(fragment))
        });
    let mut text = base.to_owned();
    text.push_str(match base.split_once('?') {
        Some((_, "")) => "",
        Some(_) => "&",
        None => "?",
    });
    text.push_str("amount=");
    text.push_str(&amount_msat.to_string());
    if request.comment_allowed > 0 {
        let comment: String = comment
            .graphemes(true)
            .take(request.comment_allowed as usize)
            .collect();
        text.push_str("&comment=");
        text.extend(utf8_percent_encode(&comment, QUERY));
    }
    if request.accepts_payer_name
        && let Some(name) = payer_name.filter(|name| !name.is_empty())
    {
        let data = serde_json::json!({"name": name}).to_string();
        text.push_str("&payerdata=");
        text.extend(utf8_percent_encode(&data, QUERY));
    }
    if let Some(fragment) = fragment {
        text.push('#');
        text.push_str(fragment);
    }
    Ok(text)
}

/// Gives the sender message without the white space at its start and its end, or a comment with the app name.
#[must_use]
pub fn comment(sender: &BoostSender) -> String {
    sender.message.as_deref().and_then(trimmed).map_or_else(
        || {
            format!(
                "Boost from {}",
                nonblank(&sender.app_name).unwrap_or(DEFAULT_APP_NAME)
            )
        },
        str::to_owned,
    )
}

/// Reads an invoice and checks its amount.
/// # Errors
/// Gives a service error, an invalid response error, or an invoice amount mismatch.
pub fn decode_invoice(body: &[u8], amount_msat: i64) -> Result<String, LightningAddressError> {
    let object = object(body)?;
    let invoice = object
        .get("pr")
        .and_then(Value::as_str)
        .ok_or(LightningAddressError::InvalidResponse)?;
    if bolt11::amount_msat(invoice) != Some(amount_msat) {
        return Err(LightningAddressError::InvoiceAmountMismatch);
    }
    Ok(invoice.to_owned())
}

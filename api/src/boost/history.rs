//! Boost history and stored bytes (Rainbrook ADR 0047 and ADR 0048 items 57 and 58).
use super::{
    payer::{
        BoostFailure, BoostPartKind, BoostPartResult, BoostPaymentPath, BoostPaymentResult,
        BoostRetryPayment,
    },
    record::BoostTlvRecord,
    status_text::sats,
    stored::{optional, stored_integer, stored_unsigned, text, uuid_text},
};
use musicindex_language::{Language, Message, Value as TextValue};
use serde::Serialize;
use serde_json::{Map, Value};

/// The source of a boost.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BoostEntryKind {
    Auto,
    Manual,
}
/// The result of a history entry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BoostEntryResult {
    Confirmed,
    PartlyFailed,
    Failed,
    NotKnownYet,
}
/// One history entry with the id and date supplied by the app.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoostHistoryEntry {
    pub id: String,
    pub date_seconds: i64,
    pub kind: BoostEntryKind,
    pub title: String,
    pub artist: Option<String>,
    pub amount_sats: i64,
    pub message: Option<String>,
    pub parts: Vec<BoostPartResult>,
}
impl BoostHistoryEntry {
    /// Gives the result. Failed parts take precedence.
    #[must_use]
    pub fn result(&self) -> BoostEntryResult {
        let failed = self
            .parts
            .iter()
            .filter(|p| p.result == BoostPaymentResult::Failed)
            .count();
        if failed > 0 {
            if failed == self.parts.len() {
                BoostEntryResult::Failed
            } else {
                BoostEntryResult::PartlyFailed
            }
        } else if self
            .parts
            .iter()
            .any(|p| p.result == BoostPaymentResult::Unknown)
        {
            BoostEntryResult::NotKnownYet
        } else {
            BoostEntryResult::Confirmed
        }
    }
    /// Gives the sum of the full sats of confirmed parts.
    #[must_use]
    pub fn confirmed_sats(&self) -> i64 {
        self.parts
            .iter()
            .filter(|p| p.result == BoostPaymentResult::Confirmed)
            .fold(0_i64, |sum, p| sum.saturating_add(sats(p.msat)))
    }
    /// Gives true when a part can be sent again.
    #[must_use]
    pub fn has_retryable_parts(&self) -> bool {
        self.parts.iter().any(BoostPartResult::is_retryable)
    }
    /// Gives the number of retryable parts.
    #[must_use]
    pub fn retryable_count(&self) -> i64 {
        i64::try_from(self.parts.iter().filter(|p| p.is_retryable()).count()).unwrap_or(i64::MAX)
    }
    /// Gives the sum of the full sats of retryable parts.
    #[must_use]
    pub fn retryable_sats(&self) -> i64 {
        self.parts
            .iter()
            .filter(|p| p.is_retryable())
            .fold(0_i64, |sum, p| sum.saturating_add(sats(p.msat)))
    }
    /// Gives the same entry with new parts.
    #[must_use]
    pub fn replacing_parts(&self, parts: Vec<BoostPartResult>) -> Self {
        Self {
            parts,
            ..self.clone()
        }
    }
}
/// The maximum number of stored boosts.
pub const CAPACITY: usize = 200;
/// The last 200 boosts, newest first.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BoostHistory {
    entries: Vec<BoostHistoryEntry>,
}
impl BoostHistory {
    /// Keeps the first 200 entries.
    #[must_use]
    pub fn new(mut entries: Vec<BoostHistoryEntry>) -> Self {
        entries.truncate(CAPACITY);
        Self { entries }
    }
    /// Joins the entries of this session and the entries of the file.
    ///
    /// A boost can end before the app reads the file. The session entries are first, in their sequence. The file
    /// entries follow, without an entry that has the id of a session entry. The history keeps the first 200 entries.
    #[must_use]
    pub fn merge(session: Vec<BoostHistoryEntry>, loaded: Vec<BoostHistoryEntry>) -> Self {
        let known: std::collections::HashSet<_> = session.iter().map(|e| e.id.clone()).collect();
        let mut entries = session;
        entries.extend(loaded.into_iter().filter(|e| !known.contains(&e.id)));
        Self::new(entries)
    }
    /// Inserts the entry first and keeps the first 200 entries.
    pub fn add(&mut self, entry: BoostHistoryEntry) {
        self.entries.insert(0, entry);
        self.entries.truncate(CAPACITY);
    }
    /// Replaces the first entry with the same id at its position.
    pub fn update(&mut self, entry: BoostHistoryEntry) {
        if let Some(old) = self.entries.iter_mut().find(|e| e.id == entry.id) {
            *old = entry;
        }
    }
    /// Gives the entries in their stored sequence.
    #[must_use]
    pub fn entries(&self) -> &[BoostHistoryEntry] {
        &self.entries
    }
}
/// The accepted history and the need to write it again.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct StoredHistory {
    pub history: BoostHistory,
    pub rewrite: bool,
}

fn case<'a>(
    value: &'a Value,
    names: &[&'static str],
) -> Option<(&'static str, &'a Map<String, Value>)> {
    let object = value.as_object()?;
    let mut known = names
        .iter()
        .filter_map(|name| object.get(*name).map(|v| (*name, v)));
    let (name, value) = known.next()?;
    if known.next().is_some() {
        return None;
    }
    Some((name, value.as_object()?))
}
fn read_failure(v: &Value) -> Option<BoostFailure> {
    let (name, v) = case(
        v,
        &[
            "walletError",
            "unsupported",
            "invalidResponse",
            "notSent",
            "lightningAddress",
        ],
    )?;
    Some(match name {
        "walletError" => BoostFailure::WalletError {
            code: text(v, "code")?.into(),
            message: text(v, "message")?.into(),
        },
        "unsupported" => BoostFailure::Unsupported,
        "invalidResponse" => BoostFailure::InvalidResponse,
        "notSent" => BoostFailure::NotSent,
        _ => BoostFailure::LightningAddress,
    })
}
fn read_records(v: &Value) -> Option<Vec<BoostTlvRecord>> {
    v.as_array()?
        .iter()
        .map(|v| {
            let v = v.as_object()?;
            Some(BoostTlvRecord {
                tlv_type: stored_unsigned(v.get("type")?)?,
                value: text(v, "value")?.into(),
            })
        })
        .collect()
}
fn read_retry(v: &Value) -> Option<BoostRetryPayment> {
    let (name, v) = case(v, &["keysend", "lightningAddress"])?;
    let amount_msat = stored_integer(v.get("amountMsat")?)?;
    Some(if name == "keysend" {
        BoostRetryPayment::Keysend {
            pubkey: text(v, "pubkey")?.into(),
            amount_msat,
            tlv_records: read_records(v.get("tlvRecords")?)?,
        }
    } else {
        BoostRetryPayment::LightningAddress {
            name: text(v, "name")?.into(),
            host: text(v, "host")?.into(),
            amount_msat,
            comment: text(v, "comment")?.into(),
            tlv_records: optional(v, "tlvRecords", read_records)?,
            payer_name: optional(v, "payerName", |v| v.as_str().map(str::to_owned))?,
        }
    })
}
fn read_part(v: &Value) -> Option<BoostPartResult> {
    let v = v.as_object()?;
    let msat = match optional(v, "msat", stored_integer)? {
        Some(n) => n,
        None => stored_integer(v.get("sats")?)?.checked_mul(1000)?,
    };
    Some(BoostPartResult::new(
        optional(v, "name", |v| v.as_str().map(str::to_owned))?,
        match text(v, "kind")? {
            "keysend" => BoostPartKind::Keysend,
            "lightningAddress" => BoostPartKind::LightningAddress,
            _ => return None,
        },
        msat,
        match text(v, "result")? {
            "confirmed" => BoostPaymentResult::Confirmed,
            "failed" => BoostPaymentResult::Failed,
            "unknown" => BoostPaymentResult::Unknown,
            _ => return None,
        },
        optional(v, "failure", read_failure)?,
        optional(v, "retry", read_retry)?,
        optional(v, "attempts", stored_integer)?.unwrap_or(1),
        optional(v, "path", |v| match v.as_str()? {
            "keysend" => Some(BoostPaymentPath::Keysend),
            "invoice" => Some(BoostPaymentPath::Invoice),
            _ => None,
        })?,
    ))
}
fn read_entry(v: &Value) -> Option<BoostHistoryEntry> {
    let v = v.as_object()?;
    Some(BoostHistoryEntry {
        id: uuid_text(text(v, "id")?)?,
        date_seconds: read_date(text(v, "date")?)?,
        kind: match text(v, "kind")? {
            "auto" => BoostEntryKind::Auto,
            "manual" => BoostEntryKind::Manual,
            _ => return None,
        },
        title: text(v, "title")?.into(),
        artist: optional(v, "artist", |v| v.as_str().map(str::to_owned))?,
        amount_sats: stored_integer(v.get("amountSats")?)?,
        message: optional(v, "message", |v| v.as_str().map(str::to_owned))?,
        parts: v
            .get("parts")?
            .as_array()?
            .iter()
            .map(read_part)
            .collect::<Option<_>>()?,
    })
}
/// Reads the iPhone JSON form and drops only entries that do not decode.
#[must_use]
pub fn read_history(bytes: &[u8]) -> StoredHistory {
    let Ok(Value::Array(elements)) = serde_json::from_slice(bytes) else {
        return StoredHistory::default();
    };
    let history = BoostHistory::new(elements.iter().filter_map(read_entry).collect());
    StoredHistory {
        rewrite: history.entries.len() != elements.len(),
        history,
    }
}

fn leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}
fn month_days(year: i64, month: i64) -> i64 {
    match month {
        2 => {
            if leap(year) {
                29
            } else {
                28
            }
        }
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
fn year_days(year: i64) -> i64 {
    let y = year - 1;
    365 * y + y / 4 - y / 100 + y / 400
}
fn read_date(text: &str) -> Option<i64> {
    let bytes = text.as_bytes();
    if bytes.len() < 20
        || !text.is_ascii()
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes[10] != b'T'
        || bytes[13] != b':'
        || bytes[16] != b':'
    {
        return None;
    }
    let number = |a: usize, z: usize| {
        let slice = bytes.get(a..z)?;
        if !slice.iter().all(u8::is_ascii_digit) {
            return None;
        }
        text[a..z].parse::<i64>().ok()
    };
    let (year, month, day, hour, min, sec) = (
        number(0, 4)?,
        number(5, 7)?,
        number(8, 10)?,
        number(11, 13)?,
        number(14, 16)?,
        number(17, 19)?,
    );
    if !(1..=9999).contains(&year)
        || !(1..=12).contains(&month)
        || !(1..=month_days(year, month)).contains(&day)
        || hour > 23
        || min > 59
        || sec > 59
    {
        return None;
    }
    let mut index = 19;
    if bytes[index] == b'.' {
        index += 1;
        let start = index;
        while bytes.get(index).is_some_and(u8::is_ascii_digit) {
            index += 1;
        }
        if index == start {
            return None;
        }
    }
    let zone = bytes.get(index..)?;
    let offset = match zone {
        [b'Z' | b'z'] => 0,
        [sign @ (b'+' | b'-'), _, _, b':', _, _] | [sign @ (b'+' | b'-'), _, _, _, _] => {
            let hours = number(index + 1, index + 3)?;
            let start = if zone.len() == 6 {
                index + 4
            } else {
                index + 3
            };
            let minutes = number(start, start + 2)?;
            if hours > 23 || minutes > 59 {
                return None;
            }
            (hours * 3600 + minutes * 60) * if *sign == b'+' { 1 } else { -1 }
        }
        _ => return None,
    };
    let days = year_days(year) - year_days(1970)
        + (1..month).map(|month| month_days(year, month)).sum::<i64>()
        + day
        - 1;
    Some(days * 86400 + hour * 3600 + min * 60 + sec - offset)
}
fn write_date(seconds: i64) -> Option<String> {
    if !(-62_135_596_800..=253_402_300_799).contains(&seconds) {
        return None;
    }
    let mut days = seconds.div_euclid(86400) + year_days(1970);
    let mut y = 1;
    while days >= if leap(y) { 366 } else { 365 } {
        days -= if leap(y) { 366 } else { 365 };
        y += 1;
    }
    let mut m = 1;
    while days >= month_days(y, m) {
        days -= month_days(y, m);
        m += 1;
    }
    let time = seconds.rem_euclid(86400);
    Some(format!(
        "{y:04}-{m:02}-{:02}T{:02}:{:02}:{:02}Z",
        days + 1,
        time / 3600,
        time / 60 % 60,
        time % 60
    ))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StoredEntry<'a> {
    id: String,
    date: String,
    kind: &'static str,
    title: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    artist: Option<&'a str>,
    amount_sats: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<&'a str>,
    parts: Vec<StoredPart<'a>>,
}
#[derive(Serialize)]
struct StoredPart<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<&'a str>,
    kind: &'static str,
    msat: i64,
    result: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    failure: Option<StoredFailure<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    retry: Option<StoredRetry<'a>>,
    attempts: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<&'static str>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
enum StoredFailure<'a> {
    WalletError { code: &'a str, message: &'a str },
    Unsupported {},
    InvalidResponse {},
    NotSent {},
    LightningAddress {},
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
enum StoredRetry<'a> {
    Keysend {
        pubkey: &'a str,
        #[serde(rename = "amountMsat")]
        amount_msat: i64,
        #[serde(rename = "tlvRecords")]
        tlv_records: Vec<StoredRecord<'a>>,
    },
    LightningAddress {
        name: &'a str,
        host: &'a str,
        #[serde(rename = "amountMsat")]
        amount_msat: i64,
        comment: &'a str,
        #[serde(rename = "tlvRecords", skip_serializing_if = "Option::is_none")]
        tlv_records: Option<Vec<StoredRecord<'a>>>,
        #[serde(rename = "payerName", skip_serializing_if = "Option::is_none")]
        payer_name: Option<&'a str>,
    },
}
#[derive(Serialize)]
struct StoredRecord<'a> {
    #[serde(rename = "type")]
    tlv_type: u64,
    value: &'a str,
}
fn stored_records(records: &[BoostTlvRecord]) -> Vec<StoredRecord<'_>> {
    records
        .iter()
        .map(|r| StoredRecord {
            tlv_type: r.tlv_type,
            value: &r.value,
        })
        .collect()
}
impl<'a> From<&'a BoostPartResult> for StoredPart<'a> {
    fn from(p: &'a BoostPartResult) -> Self {
        Self {
            name: p.name.as_deref(),
            kind: match p.kind {
                BoostPartKind::Keysend => "keysend",
                BoostPartKind::LightningAddress => "lightningAddress",
            },
            msat: p.msat,
            result: match p.result {
                BoostPaymentResult::Confirmed => "confirmed",
                BoostPaymentResult::Failed => "failed",
                BoostPaymentResult::Unknown => "unknown",
            },
            failure: p.failure.as_ref().map(|f| match f {
                BoostFailure::WalletError { code, message } => {
                    StoredFailure::WalletError { code, message }
                }
                BoostFailure::Unsupported => StoredFailure::Unsupported {},
                BoostFailure::InvalidResponse => StoredFailure::InvalidResponse {},
                BoostFailure::NotSent => StoredFailure::NotSent {},
                BoostFailure::LightningAddress => StoredFailure::LightningAddress {},
            }),
            retry: p.retry.as_ref().map(|r| match r {
                BoostRetryPayment::Keysend {
                    pubkey,
                    amount_msat,
                    tlv_records,
                } => StoredRetry::Keysend {
                    pubkey,
                    amount_msat: *amount_msat,
                    tlv_records: stored_records(tlv_records),
                },
                BoostRetryPayment::LightningAddress {
                    name,
                    host,
                    amount_msat,
                    comment,
                    tlv_records,
                    payer_name,
                } => StoredRetry::LightningAddress {
                    name,
                    host,
                    amount_msat: *amount_msat,
                    comment,
                    tlv_records: tlv_records.as_deref().map(stored_records),
                    payer_name: payer_name.as_deref(),
                },
            }),
            attempts: p.attempts,
            path: p.path.map(|p| match p {
                BoostPaymentPath::Keysend => "keysend",
                BoostPaymentPath::Invoice => "invoice",
            }),
        }
    }
}
/// Writes the iPhone JSON form, or gives None for an invalid id or date.
#[must_use]
pub fn write_history(history: &BoostHistory) -> Option<Vec<u8>> {
    let stored = history
        .entries
        .iter()
        .map(|e| {
            Some(StoredEntry {
                id: uuid_text(&e.id)?,
                date: write_date(e.date_seconds)?,
                kind: match e.kind {
                    BoostEntryKind::Auto => "auto",
                    BoostEntryKind::Manual => "manual",
                },
                title: &e.title,
                artist: e.artist.as_deref(),
                amount_sats: e.amount_sats,
                message: e.message.as_deref(),
                parts: e.parts.iter().map(StoredPart::from).collect(),
            })
        })
        .collect::<Option<Vec<_>>>()?;
    serde_json::to_vec(&stored).ok()
}
/// Gives the words of the entry result.
#[must_use]
pub fn result_words(entry: &BoostHistoryEntry, language: Language) -> String {
    let total = TextValue::Count(i64::try_from(entry.parts.len()).unwrap_or(i64::MAX));
    let (message, result) = match entry.result() {
        BoostEntryResult::Failed | BoostEntryResult::PartlyFailed => {
            (Message::BoostHistoryFailed, BoostPaymentResult::Failed)
        }
        BoostEntryResult::NotKnownYet => {
            (Message::BoostHistoryUnknown, BoostPaymentResult::Unknown)
        }
        BoostEntryResult::Confirmed => {
            return language.text(Message::BoostHistoryConfirmed, &[("total", total)]);
        }
    };
    let count = entry
        .parts
        .iter()
        .filter(|part| part.result == result)
        .count();
    language.text(
        message,
        &[
            (
                "count",
                TextValue::Count(i64::try_from(count).unwrap_or(i64::MAX)),
            ),
            ("total", total),
        ],
    )
}
/// Gives the mark and words of the entry result.
#[must_use]
pub fn result_line(entry: &BoostHistoryEntry, language: Language) -> String {
    language.text(
        Message::BoostHistoryResultLine,
        &[
            ("mark", TextValue::Text(entry_mark(entry.result()))),
            ("result", TextValue::Text(&result_words(entry, language))),
        ],
    )
}
/// Gives the mark of the entry result.
#[must_use]
pub fn entry_mark(result: BoostEntryResult) -> &'static str {
    match result {
        BoostEntryResult::Confirmed => "✓",
        BoostEntryResult::Failed | BoostEntryResult::PartlyFailed => "✕",
        BoostEntryResult::NotKnownYet => "?",
    }
}
/// Gives the sats that the daily limit records for a retry (Rainbrook ADR 0047 §The limits).
///
/// Each pair of an old part and its new part counts when the old part failed and the
/// new part is confirmed or unknown. The millisats of each new part that counts are
/// rounded to the next full sat separately. A negative amount counts as zero. When the
/// two lists have different lengths, the parts after the shorter list do not count.
///
/// # Examples
/// ```
/// use musicindex_api::boost::history::retry_spent_sats;
/// assert_eq!(retry_spent_sats(&[], &[]), 0);
/// ```
#[must_use]
pub fn retry_spent_sats(old: &[BoostPartResult], new: &[BoostPartResult]) -> i64 {
    old.iter()
        .zip(new)
        .filter(|(o, n)| {
            o.result == BoostPaymentResult::Failed && n.result != BoostPaymentResult::Failed
        })
        .fold(0_i64, |sum, (_, n)| {
            let msat = u64::try_from(n.msat).unwrap_or(0);
            // A u64 divided by 1000 always fits i64.
            sum.saturating_add(i64::try_from(msat.div_ceil(1000)).unwrap_or(i64::MAX))
        })
}
/// Gives the mark of the part result.
#[must_use]
pub fn part_mark(result: BoostPaymentResult) -> &'static str {
    match result {
        BoostPaymentResult::Confirmed => "✓",
        BoostPaymentResult::Failed => "✕",
        BoostPaymentResult::Unknown => "?",
    }
}
/// Gives the label of the part result.
#[must_use]
pub fn part_label(result: BoostPaymentResult, language: Language) -> String {
    let message = match result {
        BoostPaymentResult::Confirmed => Message::BoostHistoryPartConfirmed,
        BoostPaymentResult::Failed => Message::BoostHistoryPartFailed,
        BoostPaymentResult::Unknown => Message::BoostHistoryPartUnknown,
    };
    language.text(message, &[])
}
/// Gives the path text of a payment part.
#[must_use]
pub fn path_text(part: &BoostPartResult, language: Language) -> String {
    let message = match (part.kind, part.path) {
        (BoostPartKind::Keysend, _) => Message::BoostHistoryPathKeysend,
        (BoostPartKind::LightningAddress, None) => Message::BoostHistoryPathAddress,
        (BoostPartKind::LightningAddress, Some(BoostPaymentPath::Keysend)) => {
            Message::BoostHistoryPathAddressKeysend
        }
        (BoostPartKind::LightningAddress, Some(BoostPaymentPath::Invoice)) => {
            Message::BoostHistoryPathAddressInvoice
        }
    };
    language.text(message, &[])
}
/// Gives the failure reason text of a part.
#[must_use]
pub fn reason_text(part: &BoostPartResult, language: Language) -> Option<String> {
    let message = match part.failure.as_ref()? {
        BoostFailure::WalletError { code, .. } if code == "INSUFFICIENT_BALANCE" => {
            Message::BoostHistoryWalletBalance
        }
        BoostFailure::WalletError { code, .. } if code == "QUOTA_EXCEEDED" => {
            Message::BoostHistoryWalletBudget
        }
        BoostFailure::WalletError { code, message } => {
            return Some(language.text(
                Message::BoostHistoryWalletError,
                &[
                    ("code", TextValue::Text(code)),
                    ("message", TextValue::Text(message)),
                ],
            ));
        }
        BoostFailure::Unsupported => Message::BoostHistoryUnsupported,
        BoostFailure::InvalidResponse => Message::BoostHistoryInvalidResponse,
        BoostFailure::NotSent => Message::BoostHistoryNotSent,
        BoostFailure::LightningAddress => Message::BoostHistoryAddressFailed,
    };
    Some(language.text(message, &[]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(part: BoostPartResult) -> BoostHistoryEntry {
        BoostHistoryEntry {
            id: "00000000-0000-0000-0000-000000000001".into(),
            date_seconds: 0,
            kind: BoostEntryKind::Auto,
            title: "Track".into(),
            artist: None,
            amount_sats: 100,
            message: None,
            parts: vec![part; 1001],
        }
    }

    #[test]
    fn wallet_error_texts_use_french_messages_and_fallback() {
        let failed = |code: &str| {
            BoostPartResult::new(
                None,
                BoostPartKind::Keysend,
                1000,
                BoostPaymentResult::Failed,
                Some(BoostFailure::WalletError {
                    code: code.into(),
                    message: "detail".into(),
                }),
                None,
                1,
                None,
            )
        };
        assert_eq!(
            reason_text(&failed("INSUFFICIENT_BALANCE"), Language::Fr).as_deref(),
            Some(
                "Le solde du portefeuille est insuffisant pour ce paiement et sa réserve de frais."
            )
        );
        assert_eq!(
            reason_text(&failed("QUOTA_EXCEEDED"), Language::Fr).as_deref(),
            Some("Ce paiement dépasse le budget de la connexion au portefeuille.")
        );
        assert_eq!(
            reason_text(&failed("OTHER"), Language::Fr).as_deref(),
            Some("Erreur du portefeuille OTHER : detail")
        );
    }

    #[test]
    fn sums_saturate() {
        let confirmed = BoostPartResult::new(
            None,
            BoostPartKind::Keysend,
            i64::MAX,
            BoostPaymentResult::Confirmed,
            None,
            None,
            1,
            None,
        );
        assert_eq!(entry(confirmed).confirmed_sats(), i64::MAX);
        let failed = BoostPartResult::new(
            None,
            BoostPartKind::Keysend,
            i64::MAX,
            BoostPaymentResult::Failed,
            Some(BoostFailure::NotSent),
            Some(BoostRetryPayment::Keysend {
                pubkey: "02".into(),
                amount_msat: 70_000,
                tlv_records: Vec::new(),
            }),
            1,
            None,
        );
        assert_eq!(entry(failed).retryable_sats(), i64::MAX);
    }

    #[test]
    fn merge_keeps_200_entries() {
        let with_id = |n: usize| BoostHistoryEntry {
            id: format!("{n:08X}-ABCD-0000-0000-000000000001"),
            parts: Vec::new(),
            ..entry(BoostPartResult::new(
                None,
                BoostPartKind::Keysend,
                1000,
                BoostPaymentResult::Confirmed,
                None,
                None,
                1,
                None,
            ))
        };
        let session = vec![with_id(1), with_id(2)];
        let loaded: Vec<_> = std::iter::once(with_id(2))
            .chain((100..299).map(with_id))
            .collect();
        let merged = BoostHistory::merge(session, loaded);
        let ids: Vec<_> = merged.entries().iter().map(|e| e.id.clone()).collect();
        let expected: Vec<_> = [1, 2]
            .into_iter()
            .chain(100..298)
            .map(|n| with_id(n).id)
            .collect();
        assert_eq!(ids, expected);
    }
}

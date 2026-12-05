//! The WebAssembly binding of the musicindex-lib crates (musicindex ADR 0117
//! R-CORE-3 item 2). A web player calls it through the JavaScript code that
//! wasm-bindgen generates.
//!
//! Each function takes and gives plain JavaScript values. A payment has the
//! form of a case of `value/cases/amounts.json`. The binding only changes the
//! types between JavaScript and the crate of the subject, so each rule has one
//! copy (R-CORE-1).
//!
//! `tests/value_cases.test.mjs` and `tests/search_cases.test.mjs` run the case
//! files through the generated code (R-CORE-5 item 2).

use musicindex_search::examples;
use musicindex_search::plan::PlanOptions;
use musicindex_value::amount::{self, AmountError, Entry, Payment, SongBlock};
use musicindex_value::parse_share;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[derive(Deserialize)]
struct EntryInput {
    share: String,
    fee: bool,
}

#[derive(Deserialize)]
struct SongInput {
    remote_percentage: Option<f64>,
    entries: Vec<EntryInput>,
}

#[derive(Deserialize)]
struct PaymentInput {
    amount_msat: u64,
    app_percents: Vec<f64>,
    episode: Vec<EntryInput>,
    songs: Vec<SongInput>,
}

#[derive(Serialize)]
struct PartsOutput {
    app: Vec<u64>,
    episode: Vec<u64>,
    songs: Vec<Vec<u64>>,
}

fn entries(entries: Vec<EntryInput>) -> Vec<Entry> {
    entries
        .into_iter()
        .map(|entry| Entry {
            share: parse_share(&entry.share),
            fee: entry.fee,
        })
        .collect()
}

/// The word of an error, as the case file gives it.
fn error_code(error: AmountError) -> &'static str {
    match error {
        AmountError::AppPercent => "app_percent",
        AmountError::RemotePercentage => "remote_percentage",
    }
}

/// A JavaScript `Error` with the message `message` and the property `code`.
fn js_error(message: &str, code: &str) -> JsValue {
    let error = js_sys::Error::new(message);
    // Reflect::set fails only on a frozen object, and a new Error is not frozen.
    let _ = js_sys::Reflect::set(&error, &"code".into(), &code.into());
    error.into()
}

/// `value` as a JavaScript value. `None` becomes `null`, as in the case file.
fn to_js<T: Serialize>(value: &T) -> Result<JsValue, JsValue> {
    let serializer = serde_wasm_bindgen::Serializer::new().serialize_missing_as_null(true);
    value
        .serialize(&serializer)
        .map_err(|error| js_error(&error.to_string(), "output"))
}

/// The part of each recipient entry of `payment`, in millisats (musicindex ADR
/// 0114). `payment` is an object with `amount_msat`, `app_percents`,
/// `episode` and `songs`. Each share is the text of a `split` attribute. The
/// result is an object with `app`, `episode` and `songs`.
///
/// # Errors
///
/// A JavaScript `Error`. Its `code` is `app_percent` or `remote_percentage`
/// when the crate cannot divide the payment, and `input` when `payment` does
/// not have the correct form.
#[wasm_bindgen(js_name = splitAmount)]
pub fn split_amount(payment: JsValue) -> Result<JsValue, JsValue> {
    let input: PaymentInput = serde_wasm_bindgen::from_value(payment)
        .map_err(|error| js_error(&error.to_string(), "input"))?;
    let payment = Payment {
        amount_msat: input.amount_msat,
        app_percents: input.app_percents,
        episode: entries(input.episode),
        songs: input
            .songs
            .into_iter()
            .map(|song| SongBlock {
                remote_percentage: song.remote_percentage,
                entries: entries(song.entries),
            })
            .collect(),
    };
    let parts = amount::split_amount(&payment)
        .map_err(|error| js_error(&error.to_string(), error_code(error)))?;
    let output = PartsOutput {
        app: parts.app,
        episode: parts.episode,
        songs: parts.songs,
    };
    to_js(&output)
}

/// The percentage of each recipient of one value block, from the text of each
/// `split` attribute (musicindex ADR 0075 R-VALUE-5). The result has `null`
/// for a share that is not valid, or for each item of a block with a share
/// total of 0.
///
/// # Errors
///
/// A JavaScript `Error` with the `code` `output` when the result cannot become
/// a JavaScript value.
#[wasm_bindgen]
pub fn percentages(shares: Vec<String>) -> Result<JsValue, JsValue> {
    let shares: Vec<Option<f64>> = shares.into_iter().map(|text| parse_share(&text)).collect();
    to_js(&musicindex_value::percentages(&shares))
}

/// The part `msat` rounded down to a full sat, for a payment method with no
/// millisats (musicindex ADR 0114 R-AMOUNT-1 item 3). `msat` and the result
/// are numbers, as in `splitAmount`.
///
/// # Errors
///
/// A JavaScript `Error` with the `code` `input` when `msat` is not a whole
/// number from 0 to `Number.MAX_SAFE_INTEGER`.
#[wasm_bindgen(js_name = wholeSats)]
pub fn whole_sats(msat: JsValue) -> Result<JsValue, JsValue> {
    let msat: u64 = serde_wasm_bindgen::from_value(msat)
        .map_err(|error| js_error(&error.to_string(), "input"))?;
    to_js(&amount::whole_sats(msat))
}

/// The plan options of a search, as the case file gives them. A missing value
/// is `false`.
#[derive(Deserialize, Default)]
#[serde(default)]
struct PlanOptionsInput {
    send_exclusions_only: bool,
    search_medium: bool,
    search_role_filter: bool,
}

/// The example queries that an app shows with the plan options `options`, in
/// the order of the list (musicindex ADR 0118 R-QUERY-21). `options` is an
/// object with `send_exclusions_only`, `search_medium` and `search_role_filter`, as in
/// the `example_cases` of `search/cases/query-text-cases.json`. `undefined` and
/// a missing property are `false`.
///
/// # Errors
///
/// A JavaScript `Error` with the `code` `input` when `options` does not have the
/// correct form.
#[wasm_bindgen(js_name = exampleQueries)]
pub fn example_queries(options: JsValue) -> Result<Vec<String>, JsValue> {
    let input: PlanOptionsInput = if options.is_undefined() || options.is_null() {
        PlanOptionsInput::default()
    } else {
        serde_wasm_bindgen::from_value(options)
            .map_err(|error| js_error(&error.to_string(), "input"))?
    };
    let options = PlanOptions {
        send_exclusions_only: input.send_exclusions_only,
        search_medium: input.search_medium,
        search_role_filter: input.search_role_filter,
    };
    Ok(examples::example_queries(options)
        .into_iter()
        .map(String::from)
        .collect())
}

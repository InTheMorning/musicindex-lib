# Task 036: The Boost Payer

Owner: Rainbrook ADR 0047 §The payment, §The retry, §The failure reason and §The history, and Rainbrook ADR 0023
§A lightning address part. Musicindex ADR 0117, revised on 2026-12-11 (musicindex `fd482ba`), puts the logic for
the two phone apps in musicindex-lib. Musicindex ADR 0121 applies: R-IO-1 (the crate makes no request and has no
clock), R-IO-2 (the crate gives a step function) and R-IO-3 (no input that the app, a server or a wallet can give
makes a panic).

Source: the task L5 of the orchestrator session of 2026-12-12, for the Android plan
`docs/plans/parity-step-6-payments-plan.md` at rainbrook-android `3c7dbaf`. The iPhone source is
`~/build/xcode/rainbrook/Rainbrook/Core/BoostPayer.swift`, with the part result types of `Core/BoostHistory.swift`
(lines 1 to 175). The iPhone test is `~/build/xcode/rainbrook/Tests/RainbrookCoreTests/BoostPayerTests.swift` (30
tests). The iPhone revision examined is `e9f4d11`.

Status: the code, the tests and the bindings are complete.

## Goal

The payer pays the parts of one boost, and it sends the retryable parts of a boost again. On the iPhone it is an
actor that makes the HTTPS requests and calls the wallet. In the crate it is a step function: the crate gives the
next operation, the app does it and gives the result back.

The crate gives:

1. The part result types: the result of a payment, the failure reason, the retry data, the payment path and the part
   result, with the rules of their initializer.
2. The payer step function for a new boost and for a retry.
3. The counts of a boost result from its part results.

The app does each HTTPS request, runs the NWC session of task L2 for each wallet call, and records the spending in
its limit store. The crate does not record the spending (ADR 0047 §The limits).

## Plan boundary with L6

The plan puts "the entry form, the failure kinds and the retry payment" in L6 (the history). The payer cannot give
a result without these types, so this task gives the part result types. L6 keeps the history entry, the capacity of
200, the history file form and the history texts. The JSON form of the part result in the history file is L6. This
task gives no `Serialize` form that an app stores.

## Files

- Read: the three iPhone files above, `~/build/xcode/rainbrook/Rainbrook/Core/NWCPayment.swift` (lines 25 to 80),
  `api/src/boost/lightning_address.rs`, `api/src/boost/record.rs`, `api/src/boost/plan.rs` (lines 1 to 50),
  `api/src/boost/status_text.rs` (lines 1 to 45), `api/src/boost/mod.rs`, `ffi/src/boost.rs`, `ffi/src/nwc.rs`
  (lines 50 to 75, 440 to 470, 560 to 590 and 660 to 680), `nwc/src/session.rs` (lines 1 to 110) and
  `api/tests/boost_cases.rs`.
- Change: `api/src/boost/payer.rs` (new), `api/src/boost/mod.rs`, `api/cases/boost/payer-cases.json` (new),
  `api/tests/boost_cases.rs`, `ffi/src/boost.rs`, `ffi/tests/swift/boost/main.swift`,
  `ffi/tests/kotlin/boost/BoostCases.kt` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Boost part | reuse | api/src/boost/plan.rs | `BoostPart` gives the destination and the millisats of each part. |
| Boost record | reuse | api/src/boost/record.rs | `boost_tlv_records` gives the TLV records of each part. `BoostSender` and `BoostContext` are the inputs. |
| Lightning address steps | reuse | api/src/boost/lightning_address.rs | `keysend_url`, `decode_keysend`, `pay_request_url`, `decode_pay_request`, `callback_url`, `decode_invoice` and `comment` give each LNURL step of task 034. |
| Result counts | reuse | api/src/boost/status_text.rs | `BoostResult` holds the paid and unknown millisats and the part counts. The payer gives this type. |
| Grapheme cut | reuse | api/Cargo.toml | The crate `unicode-segmentation` cuts a wallet error message to 200 characters, as the iPhone `String.prefix`. |
| Wallet request and outcome | reuse | ffi/src/nwc.rs | The binding gives each wallet call as `Vec<NwcRequest>` for `NwcSession::pay`, and takes `NwcPaymentOutcome`. The API crate has no dependency on `musicindex-nwc`, so the API crate has its own two small types, and the binding maps them. |
| Step function form | reuse | nwc/src/session.rs | The NWC session gives the form: an input enum, an effect enum and a type that keeps the state. |
| Case runners | extend | api/tests/boost_cases.rs | The Rust test and the Swift and Kotlin boost runners read one more case file. |
| Payer | new | api/src/boost/payer.rs | Searched `api/src/`, `ffi/src/`, `nwc/src/` and `value/src/` for `payer`, `retry`, `BoostPartResult`, `BoostFailure` and `fallback`: only `boost_retry_text` exists. |
| Case file | new | api/cases/boost/payer-cases.json | Searched `api/cases/boost/`: no case gives a payment sequence. The file follows the form of `record-cases.json`. |

## Design

### The part result types

In `api/src/boost/payer.rs`, as `BoostHistory.swift` lines 1 to 175:

- `BoostPaymentResult`: `Confirmed`, `Failed` or `Unknown`. From a wallet outcome: `Paid` gives `Confirmed`,
  `Timeout` gives `Unknown`, and each other outcome gives `Failed`.
- `BoostFailure`: `WalletError { code, message }`, `Unsupported`, `InvalidResponse`, `NotSent` or
  `LightningAddress`. From a wallet outcome: `Paid` and `Timeout` give no failure. A wallet error keeps the first 200
  characters of its message, where a character is an extended grapheme cluster. `WalletError`, `NotSent` and
  `LightningAddress` are retryable. The other two are not retryable.
- `BoostRetryPayment`: `Keysend { pubkey, amount_msat, tlv_records }` or `LightningAddress { name, host,
  amount_msat, comment, tlv_records: Option<Vec<BoostTlvRecord>>, payer_name: Option<String> }`.
- `BoostPaymentPath`: `Keysend` or `Invoice`.
- `BoostPartKind`: `Keysend` or `LightningAddress`.
- `BoostPartResult` with `name: Option<String>`, `kind`, `msat: i64`, `result`, `failure: Option<BoostFailure>`,
  `retry: Option<BoostRetryPayment>`, `attempts: i64` and `path: Option<BoostPaymentPath>`. The constructor
  `BoostPartResult::new` applies the iPhone rules: a result that is not `Failed` keeps no failure; a part with no
  retryable failure keeps no retry data; a `Keysend` kind always gets the path `Keysend`. `is_retryable` is `true`
  when the result is `Failed` and the retry data is present.

### The wallet types of the API crate

- `WalletPayment`: `Keysend { pubkey, amount_msat: i64, tlv_records: Vec<BoostTlvRecord> }` or
  `Invoice { invoice }`.
- `WalletOutcome`: `Paid`, `Unsupported`, `WalletError { code, message }`, `Timeout`, `InvalidResponse` or
  `NotSent`. These are the six outcomes of `nwc::PaymentOutcome`.

### The step function

```rust
pub enum PayerInput {
    Fetched { status: u16, body: Vec<u8> },
    FetchFailed,
    WalletAnswered { outcomes: Vec<WalletOutcome> },
    WalletFailed,
}

pub enum PayerEffect {
    Fetch { url: String },
    Pay { payments: Vec<WalletPayment> },
    Finished { parts: Vec<BoostPartResult> },
}

pub struct BoostPayer { /* the state */ }

impl BoostPayer {
    pub fn pay(parts: &[BoostPart], payload: &LiveValuePayload, total_sats: i64,
               sender: &BoostSender, context: &BoostContext) -> (Self, PayerEffect);
    pub fn retry(parts: Vec<BoostPartResult>) -> (Self, PayerEffect);
    pub fn step(&mut self, input: PayerInput) -> PayerEffect;
}
```

- The payer gives one effect at a time. The app does it and calls `step` with its result. `Finished` is the last
  effect.
- `FetchFailed` is a request that did not give an answer. `WalletFailed` is a wallet call that sent no payment:
  the NWC session gave `PaymentsResult::Failure`.
- An input that does not match the open effect, or an input after `Finished`, gives `Finished` with the parts as
  they are at that time. A part with no attempt then gets `Failed` with `NotSent`. It does not make a panic.

### The sequence

This is the sequence of `BoostPayer.send` of the iPhone. The case file examines the sequence of the requests and of
the wallet calls.

1. `pay` makes one retry payment for each part. A node part gives `Keysend` with the records of
   `boost_tlv_records`. A lightning address part gives `LightningAddress` with the same records, the comment of
   `lightning_address::comment(sender)` and the payer name `sender.sender_name`.
2. `retry` takes the retry data of each retryable part. Each other part is not sent and stays unchanged.
3. For each sent part, in the part sequence:
   - `Keysend`: a wallet item with the path `Keysend`.
   - `LightningAddress` with records that are present and not empty: `Fetch` of `keysend_url`. Status 200 and a
     body that `decode_keysend` accepts give a wallet keysend item, with the part records and then the records of
     the answer. The item keeps the invoice data for the fallback. Else the part goes to the invoice steps.
   - `LightningAddress` with no records or empty records: the invoice steps.
   - The invoice steps: `Fetch` of `pay_request_url`, status 200 and `decode_pay_request`, then `callback_url` with
     the amount, the comment and the payer name, then `Fetch` of the callback, status 200 and `decode_invoice` with
     the amount. A success gives a wallet invoice item with the path `Invoice`. A failure of a step gives `Failed`
     with `LightningAddress` and the path `Invoice`, and the wallet does not get the part.
4. `Pay` with all the wallet items in one call. No item gives no call.
5. The outcomes go to the items in sequence. A missing outcome is `InvalidResponse`. An outcome after the last item
   is ignored. `WalletFailed` gives `NotSent` for each item.
6. A lightning address keysend item with the outcome `WalletError` or `Unsupported` goes to the invoice steps
   again, in the item sequence. Each other outcome gives the attempt of the item. A paid, unknown or invalid result
   never gets an invoice, so a part is never paid two times.
7. `Pay` with the fallback invoices in a second call, as in steps 4 and 5.
8. `Finished` with one part result for each part, in the part sequence. A new boost gives `attempts` 1. A retried
   part gives its `attempts` plus 1. The name is the destination name, and the kind comes from the destination.

### The counts

`summary(parts: &[BoostPartResult]) -> BoostResult`: the paid millisats and the count of the `Confirmed` parts, the
unknown millisats and the count of the `Unknown` parts, and the count of all the parts.

### Orchestrator choices, 2026-12-12

1. L5 owns the part result types: `BoostPaymentResult`, `BoostFailure`, `BoostRetryPayment`, `BoostPaymentPath`
   and `BoostPartResult`. L6 keeps the history entry, the capacity, the file form and the texts. The plan row of L6
   is in rainbrook-android, so this repository does not change it.
2. The API crate keeps its own `WalletPayment` and `WalletOutcome`. The binding maps them to and from the NWC
   types. The API crate has no dependency on `musicindex-nwc`.

## Binding

In `ffi/src/boost.rs`:

- Each part result type as a `uniffi::Enum` or a `uniffi::Record`, with the names of the crate types. The records of
  `BoostRetryPayment` are `Vec<NwcTlvRecord>`, with the `From` conversion of task 034.
- `BoostPayer` as a `uniffi::Object` with a `Mutex` of the state, as `DailySongRecord` of the binding.
  Constructors: `BoostPayer::pay(parts, payload, total_sats, sender, context)` and `BoostPayer::retry(parts)`.
  Methods: `start() -> BoostPayerEffect` gives the first effect, and `step(input: BoostPayerInput) ->
  BoostPayerEffect`.
- `BoostPayerEffect::Pay` gives `payments: Vec<NwcRequest>`, so that the app gives the list to `NwcSession::pay`
  with no change. A keysend amount below 0 gives 0.
- `BoostPayerInput::WalletAnswered` takes `outcomes: Vec<NwcPaymentOutcome>`.
- `boost_result_summary(parts) -> BoostResult`.

## Case file plan

New file `api/cases/boost/payer-cases.json`, in the form of `record-cases.json`. Each case has `name`, `owner`,
`source` and `steps`. A step is one of:

- `{ "op": "pay", "parts": [...], "payload": {...}, "total_sats": n, "sender": {...}, "context": {...} }`, or
  `{ "op": "retry", "parts": [...] }` with the part results of an earlier step or of the case.
- The case gives `responses`, a map from a URL to `{ "status": n, "body": "..." }`, and `wallet`, a list with one
  item for each wallet call: a list of outcomes or the text `"fails"`.

The runner drives the payer: a `Fetch` of a URL in `responses` gives `Fetched`, and another URL gives
`FetchFailed`. A `Pay` takes the next item of `wallet`. The expected value has `requests` (each URL in sequence),
`calls` (each wallet call with its payments) and `parts` (the part results of `Finished`), and `summary`.

The cases:

1. Each iPhone test of `BoostPayerTests.swift` (30 tests) as one case, with the iPhone test name as `source`.
2. A wallet answer with fewer outcomes than items, and with more outcomes than items.
3. A wallet error message of 201 characters of `é`, and one with a family emoji at character 200.
4. A retry of a part list with no retryable part: no request and no wallet call.
5. An input that does not match the open effect, and an input after `Finished`.
6. A keysend part with a negative amount in the binding: the `NwcRequest` amount is 0.

## Acceptance criteria

Mechanical. The test or the runner that proves each criterion is in brackets.

1. Each step gives the exact `requests`, `calls`, `parts` and `summary` of each case of `payer-cases.json`
   [`api/tests/boost_cases.rs`, and the Swift and Kotlin boost runners].
2. Each of the 30 iPhone tests has a case with its test name as `source` [a count in `api/tests/boost_cases.rs` of
   the cases whose `source` names `BoostPayerTests`].
3. No input of the cases makes a panic [the same tests, with the inputs of items 2, 3 and 5].
4. The API crate has no new dependency [`cargo tree -p musicindex-api -e normal` shows no new crate, and no
   `musicindex-nwc`].
5. The commit gate passes: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace`, `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`.

Visual: none. The task has no screen.

## AGENTS.md

Add the payer to the list of the boost rules of the crate, with the owners ADR 0047 and ADR 0023. Say that the app
does each request and each wallet call and records the spending, and that L6 gives the history file. Do not add
history.

## Rules For The Delegate

- Read `/home/citizen/.agents/skills/asd-ste100/SKILL.md`. Write each doc comment and each new line of `AGENTS.md`
  in Simplified Technical English.
- Do not commit. Leave the change in the working tree. The main session reads the diff, runs the gate and commits.
- Put each scratch file in `target/` of this repository, not in `/tmp`. Delete each scratch file at the end.
- Do not change a file outside the list in "Files", except `Cargo.lock` if a build changes it. Do not change
  another repository. Do not touch the folder `.claude/`.
- Run: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p
  musicindex-api`, `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`. Report the result of each command.
- If a rule of this file is not clear, stop and report. Do not make an architecture choice.

## Correction After The Review Of 2026-12-12

The Astra review found one defect. `pay` copied the sender name into the payer name of the retry data and the
invoice request without a check. A blank sender name went into `payerdata`. The iPhone `BoostSender` stores a blank
sender name as nil, so the iPhone sends no payer data in this condition.

Operator choice: the main session applies `record::nonblank` to the sender name in `pay`. The case "blank sender
name sends no payer data" in `api/cases/boost/payer-cases.json` proves the correction. It fails without the
correction. The case file has 50 cases.

The AGENTS.md text does not name L6. AGENTS.md describes only the current state.

# Task 034: The Lightning Address And LNURL Steps

Owner: Rainbrook ADR 0023 §A lightning address part and §The LNURL invoice, and Rainbrook ADR 0047 §The payment.
Musicindex ADR 0117, revised on 2026-12-11 (musicindex `fd482ba`), puts the logic for the two phone apps in
musicindex-lib. Musicindex ADR 0121 R-IO-1 applies: the crate makes no request. R-IO-3 applies: no input that the
app or a server can give makes a panic.

Source: the task L4 of the orchestrator session of 2026-12-12, for the Android plan
`docs/plans/parity-step-6-payments-plan.md` at rainbrook-android `3c7dbaf`. The iPhone sources are
`~/build/xcode/rainbrook/Rainbrook/Core/LightningAddress.swift` and `Core/Bolt11.swift`. The iPhone tests are
`~/build/xcode/rainbrook/Tests/RainbrookCoreTests/LightningAddressTests.swift` and `Bolt11Tests.swift`.

Status: the code, the tests and the bindings are complete.

## Goal

A lightning address is a payment address in the form `name@host` (LUD-16). LNURL-pay is the protocol that gives an
invoice for such an address (LUD-06). These are established Lightning terms. The crate gives each step of a
lightning address part, with no request:

1. The keysend URL `https://{host}/.well-known/keysend/{name}`, and the read of its answer.
2. The LNURL-pay URL `https://{host}/.well-known/lnurlp/{name}`, and the read of its `payRequest` answer.
3. The callback URL with the amount, the comment and the payer name.
4. The read of the invoice answer, with the check of the BOLT11 amount.
5. The comment text of a boost.

The app makes each HTTPS request and gives the body to the crate. The sequence of the steps, the status check and
the change from keysend to the invoice belong to L5 (the payer). L4 gives only the steps.

## Files

- Read: the four iPhone files above, `~/build/xcode/rainbrook/docs/adr/0023-boost-metadata-for-each-recipient.md`,
  `~/build/xcode/rainbrook/Rainbrook/Core/BoostPayer.swift` (lines 100 to 130 and 270 to 300),
  `api/src/boost/record.rs`, `api/src/boost/mod.rs`, `ffi/src/boost.rs`, `ffi/src/nwc.rs` (lines 1 to 60, for the
  error form and `NwcTlvRecord`) and `api/tests/boost_cases.rs`.
- Change: `api/src/boost/lightning_address.rs` (new), `api/src/boost/bolt11.rs` (new), `api/src/boost/record.rs`
  (only to share `nonblank` and `hex` in the crate), `api/src/boost/mod.rs`,
  `api/cases/boost/lightning-address-cases.json` (new), `api/tests/boost_cases.rs`, `ffi/src/boost.rs`,
  `ffi/tests/swift/boost/main.swift`, `ffi/tests/kotlin/boost/BoostCases.kt` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Sender texts | reuse | api/src/boost/record.rs | `BoostSender` and its white space rule give the message, the sender name and the app name. The comment and the payer name use them. |
| Hex of a TLV value | extend | api/src/boost/record.rs | `hex` becomes `pub(crate)`. The keysend answer uses it for each `customValue`. |
| TLV record | reuse | api/src/boost/record.rs | `BoostTlvRecord` holds each record of the keysend answer. The binding gives `NwcTlvRecord`, as in task 033. |
| URL parser | reuse | api/Cargo.toml | The crate `url` is a dependency now. It examines the callback and the made URLs. |
| Percent encoding | reuse | api/Cargo.toml | The crate `percent-encoding` is a dependency now. Its `AsciiSet` gives the three encode sets of the design. |
| Grapheme cut | reuse | api/Cargo.toml | The crate `unicode-segmentation` is a dependency now. It cuts the comment to `commentAllowed` characters as the iPhone `String.prefix` does. |
| JSON reader | reuse | api/Cargo.toml | `serde_json` reads each answer body. |
| Lightning address steps | new | api/src/boost/lightning_address.rs | Searched `api/src/`, `ffi/src/`, `value/src/`, `nwc/src/` and `relay-client/src/` for `lnurl`, `well-known`, `payRequest`, `keysend` and `callback`: no LNURL code. `value/src/lib.rs` only shortens an address for display. |
| BOLT11 amount | new | api/src/boost/bolt11.rs | Searched the same folders and `Cargo.lock` for `bolt11` and `lightning-invoice`: no BOLT11 code. The iPhone reads only the amount, so the crate does the same with no new dependency. |
| Case file | new | api/cases/boost/lightning-address-cases.json | Searched `api/cases/boost/`: no case gives an LNURL step. The file follows the form of `record-cases.json`. |

## Design

### Failures

`LightningAddressError`, as `LightningAddress.Failure` of the iPhone: `InvalidResponse`, `NotPayRequest`,
`InsecureCallback`, `AmountOutOfRange`, `InvoiceAmountMismatch`, `NotKeysend` and `ServiceError { reason }`.

### The read of an answer body

Each read starts with the same steps, as `decodeObject` of the iPhone:

1. The body is bytes. A body that is not a JSON object gives `InvalidResponse`. This includes a body that is not
   UTF-8, an HTML page, a JSON array and a JSON number.
2. An object with `status` equal to the text `"ERROR"` gives `ServiceError` with the text of `reason`. With no
   `reason` text, the reason is empty. This step comes before each other check.

An integer field (`minSendable`, `maxSendable` and `commentAllowed`) is a JSON number with no fraction in the `i64`
range. `1000`, `1000.0` and `1e3` are each 1000. A boolean, a text, `1000.5` and a number out of the `i64` range are
not integers. This is `integer` of the iPhone. A number with a fraction part or an exponent is read as an `f64` and
then changed to an integer. Thus `9007199254740993.0` gives 9007199254740992. `JSONSerialization` of the iPhone
gives the same result.

### The keysend answer

`decode_keysend(body) -> Result<KeysendTarget, LightningAddressError>`:

- `tag` must be the text `"keysend"`, else `NotKeysend`.
- `pubkey` must be a text of 66 bytes, each a hexadecimal digit in either case, else `InvalidResponse`. The target
  holds the key in lowercase.
- Each item of the list `customData` that is an object, with a `customKey` of only ASCII digits that fits `u64`, and
  a `customValue` text, gives one `BoostTlvRecord` with the hex of the UTF-8 of the value. The records keep the list
  sequence. The read skips each other item, with no error. Thus `"+5"`, `"-0"` and `" 1"` give no record here. This
  rule is not the rule of the boost record of task 033, and the iPhone has the same two rules.

### The pay request

`decode_pay_request(body) -> Result<PayRequest, LightningAddressError>`:

- `tag` must be the text `"payRequest"`, else `NotPayRequest`.
- `callback` must be a text, else `InvalidResponse`.
- The callback must parse as a URL with the scheme `https` in either case and a host that is not empty, else
  `InsecureCallback`. The crate examines it with `url::Url::parse`. The crate keeps the callback text as the server
  gives it.
- `minSendable` and `maxSendable` must be integers above 0, with the minimum not above the maximum, else
  `InvalidResponse`.
- `commentAllowed` is 0 when it is absent. When it is present, it must be an integer that is 0 or more and that fits
  `u32`, else `InvalidResponse`.
- `accepts_payer_name` is `true` when `payerData` is an object and its `name` is an object (LUD-18).

### The URLs of the address

`keysend_url(name, host)` and `pay_request_url(name, host)` give the URL text:

- The host is percent-encoded with the set `urlHostAllowed` of Foundation. The name is percent-encoded with the set
  `urlPathAllowed`. Each byte of a character that is not ASCII becomes `%XX` in uppercase.
- `urlHostAllowed` keeps the ASCII letters and digits and `-._~!$&'()*+,;=`.
- `urlPathAllowed` keeps the ASCII letters and digits and `-._~!$&'()*+,=@/`.
- The three sets of this file come from a test of swift-corelibs-foundation with `swiftc` on Linux on 2026-12-12.
  Each ASCII character was encoded with each set. The sets of Foundation on iOS were not examined. If they are
  different, the case file is the reference.
- When `url::Url::parse` cannot read the result, the function gives `https://invalid.invalid`, as the iPhone. A
  request to that reserved host cannot pay.

### The callback URL

`callback_url(request, amount_msat, comment, payer_name) -> Result<String, LightningAddressError>`:

- An amount below `minSendable` or above `maxSendable` gives `AmountOutOfRange`.
- The URL is the callback text with these query items added in this sequence:
  1. `amount` with the amount in millisats.
  2. `comment` when `commentAllowed` is above 0. The comment is cut to `commentAllowed` grapheme clusters, as
     `String.prefix` of the iPhone.
  3. `payerdata` when `accepts_payer_name` is `true` and the payer name is `Some` and not empty. The value is the
     JSON text `{"name":"<name>"}` from `serde_json`, with `/` not escaped.
- The existing query and the fragment of the callback stay as the server gives them. The new items go after the
  existing query, with `&`, and before the fragment. A callback with no query gets `?`. A callback with an empty
  query after its first `?` gets no `&`. Correction after the review of 2026-12-12: the plan said "ends with `?`".
  That rule gave `cb?token=x?amount=1000`, with no `&`. The callback `cb?token=x?` now gives
  `cb?token=x?&amount=1000`.
- A query value is percent-encoded. The set keeps the ASCII letters and digits and `-._~!$'()*,;:@/?`. Foundation
  keeps the same set and also `+`. Each other
  byte becomes `%XX` in uppercase. Thus `&`, `=`, `#`, `+`, a space and each character that is not ASCII are encoded.
  Foundation gives the same text, with one difference: Foundation keeps `+` (orchestrator choice 1).

The crate builds the text itself and does not use the serializer of `url::Url`, because that serializer changes the
text. For example, it changes the case of the host.

### The comment and the payer name

- `comment(sender) -> String`: the message after the rule of task 033, else `"Boost from "` and the app name after
  that rule. This is `comment(for:)` of the iPhone.
- The payer name is the sender name after the rule of task 033. L5 gives it to `callback_url`.

### The invoice

`decode_invoice(body, amount_msat) -> Result<String, LightningAddressError>`:

- `pr` must be a text, else `InvalidResponse`.
- The BOLT11 amount of `pr` must be equal to `amount_msat`, else `InvoiceAmountMismatch`. An invoice with no amount
  or an amount that is not valid also gives `InvoiceAmountMismatch`.

### The BOLT11 amount

`bolt11::amount_msat(invoice) -> Option<i64>`, as `Bolt11.amountMsat` of the iPhone. The function does not examine
the signature or the checksum.

1. The text in lowercase must start with `ln` and must contain `1`. The prefix is the text between `ln` and the
   last `1`.
2. The prefix must start with a network name. The names in this sequence are `bcrt`, `bc`, `tbs`, `tb` and `sb`.
   The first name that matches applies.
3. The rest is the amount. A last letter `m`, `u`, `n` or `p` is the multiplier.
4. The amount must be ASCII digits with no leading zero, and must fit `i64`.
5. Millisats: no multiplier gives times 100000000000, `m` times 100000000, `u` times 100000 and `n` times 100. `p`
   gives the value divided by 10, and only when the value is a multiple of 10. An overflow gives `None`.

### Orchestrator choices, 2026-12-12

1. The `+` in a query value: the crate encodes `+` as `%2B`. A comment `C++` arrives as `C++`. The iPhone text
   changes for a comment with `+` when the iPhone takes the crate function. The orchestrator calls that change a
   correction. The case file has a case with `C++` and a case with a space: a space gives `%20`, and `+` gives
   `%2B`.
2. The place: the modules `api/src/boost/lightning_address.rs` and `api/src/boost/bolt11.rs` in the API crate. The
   API crate makes no request, so each app can use it. A move to a different crate is possible later, if a user
   that is not a boost occurs.

## Binding

In `ffi/src/boost.rs`:

- `LightningAddressError` is a `uniffi::Error` with the seven failures. `ServiceError` has the field `reason`.
- `LightningAddressPayRequest` is a `uniffi::Record` with `callback: String`, `min_sendable: i64`,
  `max_sendable: i64`, `comment_allowed: u32` and `accepts_payer_name: bool`.
- `LightningAddressKeysendTarget` is a `uniffi::Record` with `pubkey: String` and `records: Vec<NwcTlvRecord>`.
- Functions: `lightning_address_keysend_url(name, host) -> String`,
  `lightning_address_pay_request_url(name, host) -> String`,
  `lightning_address_decode_keysend(body: Vec<u8>) -> Result<LightningAddressKeysendTarget, LightningAddressError>`,
  `lightning_address_decode_pay_request(body: Vec<u8>) -> Result<LightningAddressPayRequest, LightningAddressError>`,
  `lightning_address_callback_url(request, amount_msat: i64, comment: String, payer_name: Option<String>) ->
  Result<String, LightningAddressError>`,
  `lightning_address_decode_invoice(body: Vec<u8>, amount_msat: i64) -> Result<String, LightningAddressError>`,
  `lightning_address_comment(sender: BoostSender) -> String` and `bolt11_amount_msat(invoice: String) ->
  Option<i64>`.
- Use the existing `BoostSender` and `NwcTlvRecord` of the binding. Do not write a second copy.

## Case file plan

New file `api/cases/boost/lightning-address-cases.json`, in the form of `record-cases.json`. Each case has `name`,
`owner`, `source` and `steps`. Each step has an `event` with an `op` and an `expected` value. A body is a text in
the case file, and the runner gives its UTF-8 bytes. A failure is `{ "error": "<snake_case name>" }`, with
`"reason"` for `service_error`. A TLV type is decimal text, as in task 033.

The ops are `keysend_url`, `pay_request_url`, `decode_keysend`, `decode_pay_request`, `callback_url`,
`decode_invoice`, `comment` and `bolt11_amount`. `callback_url` takes the `payRequest` body, so a case runs
`decode_pay_request` first.

The Rust test in `api/tests/boost_cases.rs` and the Swift and Kotlin boost runners read the file. Each runner
compares each URL and each text as exact text.

The cases:

1. Each iPhone test of `LightningAddressTests.swift` (40 tests) and `Bolt11Tests.swift` (13 tests) as one case,
   with the iPhone test name as `source` and the same input and result.
2. The URLs: a name with a space, `/`, `?`, `#` and `é`; a host with `é`; the fallback to `https://invalid.invalid`.
3. The callback: an existing query with `%20` and `+`, which stays the same; a fragment, which comes after the new
   items; a callback that ends with `?`; a host in uppercase, which stays the same.
4. The query encoding: a comment with `& = + # ; / ? : @ ! $ ' ( ) * , [ ] { } " | \ ^ ` < > ~ é` and a space. The
   expected text has `%2B` for `+` (orchestrator choice 1). Also a comment `C++`, which gives `C%2B%2B`, and a
   comment `a b`, which gives `a%20b`.
5. The comment cut: a comment with a flag emoji and a family emoji with joiners, cut in a cluster count that keeps
   each emoji whole.
6. `payerdata` with a name that holds `/` and `"`.
7. The integer rule: `1e3` and `1000.0` are accepted; `1000.5`, `true`, `"1000"`, a negative value and
   `9223372036854775808` give `InvalidResponse`. A `commentAllowed` of `-1` gives `InvalidResponse`.
   Correction after the review of 2026-12-12: each runner compares two integers as exact integers, not as `f64`.
   A BOLT11 amount of 9007199254740993 msat proves this.
8. The service error: `status` `"ERROR"` with no `reason` gives an empty reason. `status` `"ERROR"` with a wrong
   `tag` gives `ServiceError`, not `NotPayRequest`.
9. The keysend answer: a key in uppercase becomes lowercase; a key of 66 characters with a character that is not
   ASCII gives `InvalidResponse`, and a key of 65 `a` characters and `é` (67 bytes) also gives `InvalidResponse`;
   `customData` items with the keys `"+5"`, `"-0"`, `" 1"` and
   `"18446744073709551616"`, an item with a number as `customValue`, and an item that is not an object are skipped.
   The other records keep their sequence.
10. A body that is not UTF-8, and a JSON array, each give `InvalidResponse`.
11. BOLT11: `p` with a value that is a multiple of 10 and one that is not; an amount with a leading zero; `lnbcrt`
    with an amount; an amount that overflows after the multiplier.

## Acceptance criteria

Mechanical. The test or the runner that proves each criterion is in brackets.

1. Each step gives the exact result of each case of `lightning-address-cases.json` [`api/tests/boost_cases.rs`,
   and the Swift and Kotlin boost runners].
2. Each of the 53 iPhone tests has a case with its test name as `source` [a count in `api/tests/boost_cases.rs`
   of the cases whose `source` names `LightningAddressTests` or `Bolt11Tests`].
3. No body and no text of the cases makes a panic [the same tests, with the bodies of item 10 and the overflow of
   item 11].
4. The API crate has no new dependency [`cargo tree -p musicindex-api -e normal` shows no new crate, and no
   `reqwest`, `hyper` or `ureq`].
5. The commit gate passes: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace`, `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`.

Visual: none. The task has no screen.

## AGENTS.md

Add the lightning address steps and the BOLT11 amount to the list of the boost rules of the crate, with the owner
ADR 0023. Say that the app makes each request and that L5 gives the sequence. Do not add history.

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

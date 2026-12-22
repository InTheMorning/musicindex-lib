# Task 033: The Boost Record Of Each Keysend Part

Owner: Rainbrook ADR 0023 §The boost record and Rainbrook ADR 0047 §The payment. Musicindex ADR 0117, revised on
2026-12-11 (musicindex `fd482ba`), puts the logic for the two phone apps in musicindex-lib. Musicindex ADR 0121
R-IO-3 applies: no input that the app can give makes a panic.

Source: the task L3 of the orchestrator session of 2026-12-12, for the Android plan
`docs/plans/parity-step-6-payments-plan.md` at rainbrook-android `3c7dbaf`. The iPhone source is
`~/build/xcode/rainbrook/Rainbrook/Core/BoostRecord.swift`.

Status: the code, the tests and the bindings are complete.

## Goal

The crate makes the TLV records of one keysend part of a boost. A TLV record is a type number and a value that a
keysend payment carries to the recipient node. This is an established Lightning term. The records are:

1. The boost record, type 7629169 (bLIP-10). Its value is a JSON object in UTF-8, as lowercase hexadecimal text.
2. The custom record of the destination, when the destination has one.

The app gives the part, the payload, the boost amount, the sender texts and the boost context. The app keeps only
the UUID source and the settings store. The split and the decision stay in `api/src/boost/plan.rs`.

## Files

- Read: `~/build/xcode/rainbrook/Rainbrook/Core/BoostRecord.swift`,
  `~/build/xcode/rainbrook/docs/adr/0023-boost-metadata-for-each-recipient.md`, `api/src/boost/plan.rs`,
  `api/src/boost/mod.rs`, `relay-client/src/live_value.rs` (lines 20 to 65), `ffi/src/boost.rs`,
  `ffi/src/nwc.rs` (lines 40 to 50) and `api/tests/boost_cases.rs`.
- Change: `api/src/boost/record.rs` (new), `api/src/boost/mod.rs`, `api/cases/boost/record-cases.json` (new),
  `api/tests/boost_cases.rs`, `ffi/src/boost.rs`, `ffi/tests/swift/boost/main.swift`,
  `ffi/tests/kotlin/boost/BoostCases.kt` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Boost part | reuse | api/src/boost/plan.rs | `BoostPart` gives the destination and the paid millisats of each part. |
| Value payload | reuse | relay-client/src/live_value.rs | `LiveValuePayload` gives the title, the guids and the podcast name. `LiveValueDestination` gives the name and the custom record. |
| TLV record of the binding | reuse | ffi/src/nwc.rs | `NwcTlvRecord` is the record that `NwcRequest::PayKeysend` takes. The binding returns it, so the app passes the records to the NWC request with no change. |
| JSON writer | reuse | api/Cargo.toml | `serde_json` is a dependency of the crate now. Its `Map` keeps the keys in byte order while the feature `preserve_order` is off. |
| Boost record module | new | api/src/boost/record.rs | Searched `api/src/boost/`, `ffi/src/`, `nwc/src/`, `value/src/` and `relay-client/src/` for `7629169`, `tlv`, `BoostRecord` and `app_name`: no boost record. `nwc/src/wallet.rs` has only the TLV record type of the request. |
| Boost record case file | new | api/cases/boost/record-cases.json | Searched `api/cases/boost/`: no case gives a TLV record. The file follows the form of `split-cases.json`, and `api/tests/boost_cases.rs` reads it by its subject name. |

## Design

### The sender texts

`BoostSender` has `message: Option<String>`, `sender_name: Option<String>` and `app_name: String`. The crate
applies this rule to the texts that the app gives from its settings:

- A message or a sender name that is `None`, empty or only white space becomes `None`. Other text stays as the app
  gives it, with no trim.
- An app name that is empty or only white space becomes `DEFAULT_APP_NAME`, which is `"Rainbrook"`.
- White space is the set `CharacterSet.whitespacesAndNewlines` of the iPhone. That set is the Unicode
  `White_Space` property and U+200B (ZERO WIDTH SPACE). Thus `str::trim` alone is not sufficient. Correction after
  the review of 2026-12-12: the first text of this file said that the two sets are the same.

The task L7 (the boost settings) uses `DEFAULT_APP_NAME` from this module. L7 does not make a second copy.

### The boost context

`BoostContext` has `action: BoostAction`, `uuid: String` and `station_name: Option<String>`.

- `BoostAction` is `Boost` (a manual boost) or `Auto` (an auto-boost). The JSON text is `"boost"` or `"auto"`.
- The app makes one UUID for each boost, with the platform UUID source. Each part of the boost and each retry of
  the boost use the same UUID (ADR 0023). The crate writes the UUID in lowercase ASCII. The crate does not examine
  the form of the UUID.

### The JSON object

`boost_record_json(part, payload, total_sats, sender, context) -> String` gives the object with these keys:

| Key | Value | When |
| --- | --- | --- |
| `action` | `"boost"` or `"auto"` | Always |
| `uuid` | The context UUID in lowercase | Always |
| `app_name` | The sender app name after the rule | Always |
| `value_msat_total` | `total_sats` times 1000, as an integer | Always |
| `value_msat` | `part.msat`, as an integer | Always |
| `episode` | `payload.title` | Always |
| `event_guid` | `payload.event_guid` | Always |
| `block_guid` | `payload.block_guid` | Always |
| `name` | `part.destination.name` | When it is `Some`, also when it is empty |
| `podcast` | `payload.podcast_name`, else `context.station_name` | When the selected text is `Some` and not empty |
| `guid` | `payload.feed_guid` | When it is `Some` |
| `episode_guid` | `payload.item_guid` | When it is `Some` |
| `message` | The sender message after the rule | When it is `Some` |
| `sender_name` | The sender name after the rule | When it is `Some` |

- `podcast` takes `podcast_name` when it is `Some`, also when it is empty. An empty `podcast_name` thus gives no
  `podcast` key, and the station name does not apply. This is the iPhone rule
  (`payload.podcastName ?? context.stationName`).
- The keys are in byte order. The object has no white space between the items.
- `value_msat_total` uses a saturating multiplication, so a very large `total_sats` gives `i64::MAX` and no panic.
  The iPhone traps on an overflow. The decision of `plan.rs` gives no part for such an amount, so the two apps
  see no difference.

### The TLV records

`boost_tlv_records(part, payload, total_sats, sender, context) -> Vec<BoostTlvRecord>` gives:

1. `BoostTlvRecord { tlv_type: 7629169, value }`, where `value` is the lowercase hexadecimal text of the UTF-8
   bytes of `boost_record_json`.
2. Then a custom record when `part.destination.custom_key` parses as the iPhone `UInt64(String)` reads it, and
   `part.destination.custom_value` is `Some`. That parse is `str::parse::<u64>`, which permits a `+` sign. It also
   permits a `-` sign before a value of only zeros, for example `"-0"`, which gives the type 0. Correction after the
   review of 2026-12-12. Its value is the lowercase hexadecimal text of the UTF-8 bytes of the
   custom value. An empty custom value gives a record with an empty value, as on the iPhone.

`BoostTlvRecord` is a crate type with `tlv_type: u64` and `value: String`. The crate `musicindex-api` does not take
the crate `musicindex-nwc` as a dependency, because that adds `nostr` to the API crate. The binding changes each
`BoostTlvRecord` to an `NwcTlvRecord`.

`RECORD_TYPE` is a public constant with the value 7629169.

### Orchestrator choices, 2026-12-12

1. The escape of `/`: no escape. The crate writes `/` as `serde_json` writes it. The JSON value is the same as on
   the iPhone, and each recipient reads JSON. The record bytes of the iPhone change when the iPhone takes the crate
   function. The orchestrator accepts that change. No test expects the old bytes of the iPhone. The case file is
   the reference.
2. The UUID: the crate takes the UUID as text and writes it in lowercase ASCII. The crate does not examine the form
   of the UUID, and the crate has no error path for it.

## Binding

In `ffi/src/boost.rs`:

- `BoostAction` is a `uniffi::Enum` with `Boost` and `Auto`.
- `BoostSender` is a `uniffi::Record` with `message: Option<String>`, `sender_name: Option<String>` and
  `app_name: String`. The app gives the texts from its settings with no change. The crate applies the rule.
- `BoostContext` is a `uniffi::Record` with `action`, `uuid` and `station_name`.
- `boost_record_json(part: BoostPart, payload: RelayValuePayload, total_sats: i64, sender: BoostSender, context:
  BoostContext) -> String`.
- `boost_tlv_records(` the same arguments `) -> Vec<NwcTlvRecord>`.
- `boost_default_app_name() -> String` gives `DEFAULT_APP_NAME`.

Each function changes the binding types to the crate types with the existing conversions of `ffi/src/boost.rs`
and `ffi/src/relay.rs`. Do not write a second conversion.

## Case file plan

New file `api/cases/boost/record-cases.json`, in the form of `split-cases.json`. Each case has `name`, `owner`,
`source` and `steps`. A step has an `event` with `op: "record"` and these items: `part` (a destination and `msat`),
`payload`, `total_sats`, `sender` (the three texts as the app gives them) and `context`. The `expected` value has
`json` (the exact JSON text) and `tlv_records` (a list of `{ "tlv_type", "value" }`).

The Rust test in `api/tests/boost_cases.rs` and the Swift and Kotlin boost runners read the file. Each runner
compares the JSON text and each TLV record as exact text.

The cases (each one cites `BoostRecord.swift` or ADR 0023 as the source):

1. A manual boost with each key: `name`, `podcast` from `podcast_name`, `guid`, `episode_guid`, `message` and
   `sender_name`. The JSON text and the hexadecimal value of the 7629169 record.
2. An auto-boost with no optional key: the destination name, the guids, the podcast name, the station name, the
   message and the sender name are all absent.
3. `podcast` from `station_name` when `podcast_name` is `None`.
4. An empty `podcast_name` with a station name: no `podcast` key.
5. An empty destination `name`: the key `name` with an empty text.
6. The sender rule: a message and a sender name of only white space are absent. An app name of only white space
   gives `"Rainbrook"`. A message with white space at its ends stays as given.
7. A UUID in uppercase is written in lowercase.
8. A custom record: the key `"696969"` and the value `"abc"` give a second record of type 696969 with the value
   `616263`.
9. No custom record: a key that is not a number (`"podcast"`), a negative key (`"-1"`), an empty key, and a key
   with no value. Each gives only the 7629169 record.
10. An empty custom value: a second record with an empty value.
11. Text that is not ASCII in the title and the message (for example `"Café ☕"`): the JSON has the UTF-8 text with
    no `\u` escape, and the hexadecimal value has its UTF-8 bytes.
12. A text with `/` and `"` in the title: the JSON escapes `"` as `\"`. The JSON writes `/` with no escape (orchestrator choice 1).
13. Two parts of one boost: the same UUID and the same `value_msat_total`, each with its own `value_msat` and
    `name`.
14. `boost_default_app_name` gives `"Rainbrook"`.

A case can use the `split` payload form of `split-cases.json` for its payload and its destination. The cases do
not use a destination kind that the split does not pay, because the record does not examine the kind.

## Acceptance criteria

Mechanical. The test or the runner that proves each criterion is in brackets.

1. `boost_record_json` gives the exact JSON text of each case of `record-cases.json` [`api/tests/boost_cases.rs`,
   and the Swift and Kotlin boost runners].
2. `boost_tlv_records` gives the exact records of each case, in their sequence [the same tests].
3. `boost_default_app_name` gives `"Rainbrook"` [case 14 in each test].
4. No input of the cases makes a panic, and `value_msat_total` saturates [a Rust unit test in
   `api/src/boost/record.rs` with `total_sats` of `i64::MAX`].
5. The API crate has no new dependency [`cargo tree -p musicindex-api -e normal` shows no `musicindex-nwc` and no
   `nostr`].
6. The commit gate passes: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace`, `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`.

Visual: none. The task has no screen.

## AGENTS.md

Add the boost record to the list of the boost rules of the crate, with its owner ADR 0023. Do not add history.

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

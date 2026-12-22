# Task 039: The Boost History

Owner: Rainbrook ADR 0047 §The history, §The failure reason and §The retry, and Rainbrook ADR 0048 items 57 and 58.
Musicindex ADR 0117, revised on 2026-12-11 (musicindex `fd482ba`), puts the logic for the two phone apps in
musicindex-lib. Musicindex ADR 0121 applies: R-IO-1 (the crate reads no file and has no clock) and R-IO-3 (no
stored bytes make a panic).

Source: the task L6 of the orchestrator session of 2026-12-13. Rainbrook moves to the boost types of the crate now.
It needs the history form of the crate, so that it does not write a temporary `Codable` copy. The iPhone source is
`~/build/xcode/rainbrook/Rainbrook/Core/BoostHistory.swift` (the types `BoostEntryResult`, `BoostHistoryEntry`,
`BoostHistory` and `BoostHistoryText`, and the `Codable` form of `BoostPartResult`). The iPhone test is
`~/build/xcode/rainbrook/Tests/RainbrookCoreTests/BoostHistoryTests.swift`. The iPhone revision examined is
`e9f4d11`.

Status: the code, the tests and the bindings are complete.

## Goal

The app keeps the last 200 boosts in one history file. The crate gives the history entry and the list rules. It also gives
the read and the write of the file bytes in the iPhone JSON form, and the history texts. Thus the two apps read the same
bytes, and the iPhone can use the crate for its history file.

The app keeps the file, the folder and the atomic write. The app gives the entry id and the date. The crate opens no
file, makes no random value and reads no clock.

The part result types are in `api/src/boost/payer.rs` (api task 036). This task does not change them. It adds their
stored JSON form.

## Files

- Read: the two iPhone files above, `~/build/xcode/rainbrook/Rainbrook/Core/NWCPayment.swift` (the type
  `TLVRecord`), `api/src/boost/payer.rs`, `api/src/boost/overrides.rs`, `api/src/boost/status_text.rs`,
  `api/src/boost/record.rs` (the type `BoostTlvRecord`), `api/src/boost/mod.rs`, `api/cases/boost/payer-cases.json`,
  `api/cases/boost/override-cases.json`, `ffi/src/boost.rs` (lines 225 to 260 and 1630 to 1960) and
  `api/tests/boost_cases.rs`.
- Change: `api/src/boost/history.rs` (new), `api/src/boost/stored.rs` (new), `api/src/boost/overrides.rs`,
  `api/src/boost/mod.rs`, `api/cases/boost/history-cases.json` (new), `api/tests/boost_cases.rs`,
  `ffi/src/boost.rs`, `ffi/tests/swift/boost/main.swift`, `ffi/tests/kotlin/boost/BoostCases.kt` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Part result types | reuse | api/src/boost/payer.rs | `BoostPartResult`, `BoostPartKind`, `BoostPaymentResult`, `BoostFailure`, `BoostRetryPayment` and `BoostPaymentPath` exist. `BoostPartResult::new` applies the part rules. The read uses it. |
| Stored JSON helpers | extend | api/src/boost/overrides.rs | `station_uuid` and `stored_integer` read a Swift `UUID` and a Swift `Int64`. They move to `api/src/boost/stored.rs` as `pub(super)` functions, and the history read uses them. A `u64` read is added beside `stored_integer`. |
| Stored JSON form | reuse | api/src/boost/overrides.rs | `read_overrides` and `write_overrides` give the form: bytes in, a value for invalid bytes, bytes out, and `None` for a value that Swift does not encode. |
| JSON parser | reuse | api/Cargo.toml | The crate `serde_json` reads the bytes as a `serde_json::Value`. |
| TLV record | reuse | api/src/boost/record.rs | `BoostTlvRecord` holds the type and the hexadecimal value. |
| Count noun | reuse | api/src/boost/status_text.rs | `noun` gives the singular for a count of 1. |
| Part binding | extend | ffi/src/boost.rs | The binding has the part result types. The history records and functions are added. |
| Case runners | extend | api/tests/boost_cases.rs | The Rust test and the Swift and Kotlin boost runners read the new case file. |

## Design

### The entry

In `api/src/boost/history.rs`:

```rust
pub enum BoostEntryKind { Auto, Manual }
pub enum BoostEntryResult { Confirmed, PartlyFailed, Failed, NotKnownYet }
pub struct BoostHistoryEntry {
    pub id: String,           // a UUID text in upper case, from the app
    pub date_seconds: i64,    // Unix seconds, from the app
    pub kind: BoostEntryKind,
    pub title: String,
    pub artist: Option<String>,
    pub amount_sats: i64,
    pub message: Option<String>,
    pub parts: Vec<BoostPartResult>,
}
```

The methods of the entry are the iPhone properties, with the same rules:

1. `result()`. If one or more parts failed, the result is `Failed` when all parts failed, and `PartlyFailed` when
   not. If no part failed and one or more parts have the result unknown, the result is `NotKnownYet`. Else the
   result is `Confirmed`. An entry with no parts is `Confirmed`, as on the iPhone.
2. `confirmed_sats()`: the sum of the full sats of the confirmed parts. The full sats of a part is
   `status_text::sats(msat)`, as the iPhone `sats` property.
3. `has_retryable_parts()`: true when one or more parts are retryable.
4. `retryable_sats()`: the sum of the full sats of the retryable parts.
5. `replacing_parts(parts)`: the same entry with new parts.

A sum uses saturating addition. Thus no input makes a panic.

### The history

`pub struct BoostHistory { entries: Vec<BoostHistoryEntry> }`, newest first, with
`pub const CAPACITY: usize = 200`.

1. `BoostHistory::new(entries)` keeps the first 200 entries.
2. `add(entry)` puts the entry first, then keeps the first 200 entries.
3. `update(entry)` replaces the entry with the same id, at its position. If no entry has that id, the history does
   not change.
4. `entries()` gives the list.

### The iPhone JSON form

The iPhone encodes the history with `JSONEncoder` and the date strategy `.iso8601`. The bytes are one JSON array of
entries. Swift writes an optional value only when it is present. An example of one entry:

```json
{"id":"00000000-0000-0000-0000-000000000001","date":"2026-12-13T10:00:00Z","kind":"auto","title":"Song",
 "artist":"Artist","amountSats":100,"message":"Hi","parts":[
 {"name":"Host","kind":"keysend","msat":90000,"result":"failed","failure":{"walletError":{"code":"E","message":"m"}},
  "retry":{"keysend":{"pubkey":"02ab","amountMsat":90000,"tlvRecords":[{"type":7629169,"value":"7b7d"}]}},
  "attempts":1,"path":"keysend"},
 {"kind":"lightningAddress","msat":10000,"result":"confirmed","attempts":1,"path":"invoice"}]}
```

The JSON keys of each type, in the sequence of the write:

| Type | Keys |
| --- | --- |
| Entry | `id`, `date`, `kind`, `title`, `artist`?, `amountSats`, `message`?, `parts` |
| Part | `name`?, `kind`, `msat`, `result`, `failure`?, `retry`?, `attempts`, `path`? |
| Failure | one of `walletError` (`code`, `message`), `unsupported`, `invalidResponse`, `notSent`, `lightningAddress` |
| Retry | one of `keysend` (`pubkey`, `amountMsat`, `tlvRecords`) and `lightningAddress` (`name`, `host`, `amountMsat`, `comment`, `tlvRecords`?, `payerName`?) |
| TLV record | `type`, `value` |

A key with `?` is optional. A failure case with no values is an empty object, for example `{"unsupported":{}}`.
The text values are:

- entry `kind`: `auto` and `manual`.
- part `kind`: `keysend` and `lightningAddress`.
- `result`: `confirmed`, `failed` and `unknown`.
- `path`: `keysend` and `invoice`.

### The read

`pub fn read_history(bytes: &[u8]) -> StoredHistory`, with
`pub struct StoredHistory { pub history: BoostHistory, pub rewrite: bool }`.

The iPhone decodes the full file as one value. If one entry does not decode, the iPhone gives an empty history. The
read does not do this. It uses the model of `read_overrides`.

Orchestrator choice (2026-12-13): the history is the record of the payments of the user. One bad entry must not
delete it. The read drops only the entry that does not decode, and keeps the other entries.

1. If the bytes are not one JSON array, the result is an empty history, and `rewrite` is false.
2. The read decodes each element alone. An element that does not decode is dropped. The other elements stay, in
   their sequence.
3. The result is `BoostHistory::new` of the entries. Thus it keeps the first 200 entries.
4. `rewrite` is true when the result has fewer entries than the array has elements. The app then writes the
   history again.

An element decodes when each of these rules is true. Each rule is the rule of the Swift `JSONDecoder` for the
`Codable` form of the iPhone types. The main session examined rules 4, 7, 8 and 9 with the Swift 6.4.3 compiler of
this machine.

1. The entry, the part, the retry data, the TLV record and each case object are JSON objects. Keys that are not in
   the table have no effect.
2. A key without `?` is present. A key with `?` can be missing or `null`. Both give `None`.
3. A text value is a JSON string. It can be empty.
4. A string value of the list above matches exactly. `"Auto"` does not decode.
5. `id` is a UUID text, with the rule of `station_uuid`. The read gives it in upper case.
6. `amountSats`, `msat`, `amountMsat`, `attempts` and the legacy `sats` are read with `stored_integer`. A TLV `type`
   is read with the new `u64` read: a JSON number with a whole value in the range of `u64`.
7. The failure object and the retry object have exactly one known key. Unknown keys have no effect. An empty
   object, an object with two known keys, and `null` in place of the object of the case do not decode. A case with
   no values has an object as its value. Its keys have no effect.
8. In a part, a missing `attempts` gives 1. A missing `msat` gives `sats` × 1000. If `msat` and `sats` are missing,
   the part does not decode. If `sats` × 1000 is out of the range of `i64`, the part does not decode. (The iPhone
   stops with an overflow trap for this value. The read gives no panic, R-IO-3.)
9. The read makes each part with `BoostPartResult::new`. Thus a failure of a part that did not fail goes away. The
   retry data of a part that is not retryable goes away. A keysend part gets the path keysend.
10. `date` is a date text. See "The date" below.

The read does not cut a wallet error message. The iPhone cuts it when it makes the part, not when it reads it.

### The date

The crate gives the date as Unix seconds. The write gives the text `YYYY-MM-DDTHH:MM:SSZ` in UTC, as the iPhone
encoder gives for a whole second.

The read accepts the internet date and time form of RFC 3339:

1. `YYYY-MM-DD`, then `T`, then `HH:MM:SS`.
2. An optional fraction: `.` and one or more digits. The read drops the fraction. The result is the earlier whole
   second. The iPhone encoder also gives the earlier whole second.
3. Then `Z`, `z`, `+HH:MM`, `-HH:MM`, `+HHMM` or `-HHMM`. The read applies the offset.
4. The year is 0001 to 9999. The month, the day, the hour (0 to 23), the minute and the second (0 to 59) are valid
   for the calendar. A leap year has February 29.

Each other text does not decode.

Orchestrator choice (2026-12-13): the read accepts the forms of items 1 to 3, and does not accept an invalid
calendar date.

The main session examined the Swift decoder on Linux. It accepts a fraction, `z` and the two offset
forms. It also accepts `2026-02-30` and `24:00:00` and moves them to the next valid date. The iPhone uses the
Foundation of Apple, which this machine does not have. No app writes an invalid calendar date. An entry with a date
that the read does not accept is dropped, as each other entry that does not decode.

### The write

`pub fn write_history(history: &BoostHistory) -> Option<Vec<u8>>`.

1. The bytes are one JSON array with one object for each entry, in the sequence of the history. Each object has
   the form and the key sequence above. The write gives no key for a `None` value.
2. An id is written in upper case.
3. If an id is not a UUID text, the result is `None`. The iPhone `UUID` type cannot hold this id.
4. If a date is not in the years 0001 to 9999, the result is `None`.
5. The write gives the `msat` key, not the `sats` key.

The write uses private `serde` types for the stored form, as `write_overrides`.

### Panic

No byte input makes a panic (R-IO-3). A JSON text with a depth more than the limit of `serde_json` gives an empty
history.

### The texts

In `api/src/boost/history.rs`:

| Function | Text |
| --- | --- |
| `result_words(entry)` | Failed or partly failed: `"{failed} of {total} {payment} failed"`. Not known yet: `"{unknown} of {total} {payment} not known yet"`. Confirmed with 1 part: `"Payment confirmed"`. Confirmed with other counts: `"All {total} payments confirmed"`. |
| `result_line(entry)` | The entry mark, a space and the result words. |
| `entry_mark(result)` | `Confirmed`: `"✓"`. `PartlyFailed` and `Failed`: `"✕"`. `NotKnownYet`: `"?"`. |
| `part_mark(result)` | `Confirmed`: `"✓"`. `Failed`: `"✕"`. `Unknown`: `"?"`. |
| `part_label(result)` | `"Confirmed"`, `"Failed"` and `"Not known yet"`. |
| `path_text(part)` | A lightning address part: `"Keysend"` or `"Invoice"`, or `None` with no path. A keysend part: `None`. |
| `reason_text(part)` | `"Wallet error {code}: {message}"`, `"The wallet does not support this payment."`, `"The wallet answer was not valid."`, `"The payment was not sent."` and `"The lightning address request failed."`. `None` with no failure. |

`{payment}` is `noun(total, "payment", "payments")`. Thus an entry with 1 part gives "1 of 1 payment failed". The
iPhone gives the same text from Rainbrook `36aee80`. The iPhone test at `e9f4d11` expects "1 of 1 payments failed".
The case of that test uses the singular and needs no note.

"All {total} payments confirmed" has a count of 2 or more, except for an entry with no parts. That entry gives
"All 0 payments confirmed", as on the iPhone.

## Binding

In `ffi/src/boost.rs`:

- `uniffi::Enum` `BoostEntryKind` and `BoostEntryResult`, and a `uniffi::Record` `BoostHistoryEntry` with the fields
  of the entry. The parts use the existing record `BoostPartResult`.
- `boost_history_capacity() -> u32`.
- `boost_history_add(entries, entry) -> Vec<BoostHistoryEntry>` and
  `boost_history_update(entries, entry) -> Vec<BoostHistoryEntry>`.
- a `uniffi::Record` `BoostStoredHistory { entries: Vec<BoostHistoryEntry>, rewrite: bool }`.
- `boost_read_history(bytes: Vec<u8>) -> BoostStoredHistory` and
  `boost_write_history(entries: Vec<BoostHistoryEntry>) -> Option<Vec<u8>>`. The write applies `BoostHistory::new`
  first.
- `boost_entry_result`, `boost_entry_confirmed_sats`, `boost_entry_has_retryable_parts` and
  `boost_entry_retryable_sats`, each with an entry.
- `boost_history_result_words`, `boost_history_result_line`, `boost_history_entry_mark`,
  `boost_history_part_mark`, `boost_history_part_label`, `boost_history_path_text` and
  `boost_history_reason_text`.

The history goes through functions, as the override list. The binding does not make an object for it.

## Case file plan

`api/cases/boost/history-cases.json`, in the form of `override-cases.json`, with these operations:

- `read_history` with `body` or `body_hex`. The expected value is `{ "entries": [...], "rewrite": b }`, with each
  entry in the case form.
- `write_history` with `entries`. The expected value is `{ "body": "..." }` with the exact bytes as text, or
  `null`. With `"roundtrip": true`, the runner reads the written bytes, and the expected value also has `"read"`.
- `add` and `update` with `entries` and `entry`. The expected value is the list of ids.
- `entry` with an entry. The expected value is `result`, `confirmed_sats`, `has_retryable_parts`,
  `retryable_sats`, `result_words` and `result_line`.
- `part_texts` with a part. The expected value is `mark`, `label`, `path` and `reason`.
- `marks`. The expected value gives the mark of each entry result.

The cases:

1. One case for each iPhone test of `BoostHistoryTests.swift` that tests the entry, the history, the file form or
   the texts. The case has the iPhone test name as `source`. The file store tests become read and write cases:
   `testLoadOfAMissingFileIsEmpty` is a read of empty bytes. `testAFileWithBadJSONLoadsAsEmpty` is a read of bad
   JSON. `testFileStoreUpdateWritesTheUpdatedEntry` and `testANewStoreOnTheSameFileLoadsTheEntryAfterAdd` are
   `add` or `update` steps with a write round trip.

   The tests of the outcome maps (`testPaidGivesConfirmed` to
   `testAWalletErrorMessageOf250CharactersKeeps200`) and the part rules with no JSON are api task 036.
   `testPartWithoutMsatUsesSatsAsTheLegacyAmount` reads JSON and gets a case here. The case file names them
   in a note and has no case for them.
2. The history files of the iPhone tests `testTheHistoryFileOfADR0013DecodesWithOneAttempt` and
   `testTheHistoryFileOfADR0016WithALightningAddressPartAndItsRetryDataDecodesWithNoPath`, with their exact JSON.
3. The exact bytes of a write of the example entry above, and the read of these bytes.
4. 201 `add` steps: 200 entries, and the first entry is gone. A read of 201 entries gives the first 200.
5. Each rule of the read:
   - an id in lower case, and an id that is not a UUID.
   - a missing key of each type, a `null` optional key, and an unknown key.
   - `"Auto"`, a failure object with two known keys, and an empty failure object.
   - `msat` missing with `sats`, `msat` and `sats` missing, and `sats` with an overflow of × 1000.
   - `attempts` missing, and the amounts `100.0` and `1.5`.
   - a TLV `type` of `18446744073709551615` and of `-1`.
   - a failure on a confirmed part, and a retry on a part with the failure `invalidResponse`.
   - a keysend part with the path `invoice`.
6. The drop of an entry and the flag `rewrite`:
   - One bad entry between two good entries: the two good entries, and `rewrite` is true.
   - An entry with a date that the read does not accept: the same.
   - A read of 201 good entries: 200 entries, and `rewrite` is true.
   - A read of good entries only: `rewrite` is false.
7. Bytes that are not an array: `not json`, `{}`, `null`, an empty text and invalid UTF-8. Each gives an empty
   history. An array nested 200 levels deep gives an empty history and no panic.
8. The dates: `Z`, `z`, `+01:00`, `+0100`, a fraction, the earlier second of a negative fraction date
   (`1969-12-31T23:59:59.5Z` gives -1), `0001-01-01T00:00:00Z`, `2024-02-29`. These do not decode: `2026-02-30`,
   `24:00:00`, `10:00:60`, a space in place of `T`, and no zone. The write of the dates -62135596800 and
   253402300799 and of a date outside them.
9. The texts: each row of the text table, with 1 part and with more parts, and the note on "1 of 1 payment".

## Acceptance criteria

Mechanical. The test or the runner that proves each criterion is in brackets.

1. Each step gives the exact expected value of each case of `history-cases.json` [`api/tests/boost_cases.rs`, and
   the Swift and Kotlin boost runners].
2. Each iPhone test of item 1 of the case plan has a case with its test name as `source`.
   [`api/tests/boost_cases.rs` counts the cases with `BoostHistoryTests` in `source`. The count is the number of
   the tests of item 1.]
3. The two iPhone history files of item 2 read to the same entries as on the iPhone [cases of item 2].
4. The override cases pass without a change after the move of the helpers [`api/tests/boost_cases.rs` and the
   runners].
5. No input of the cases makes a panic [the same tests, with the inputs of items 5, 6, 7 and 8 of the case plan].
6. The API crate has no new dependency [`cargo tree -p musicindex-api -e normal` shows no new crate].
7. The commit gate passes: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace`, `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`.

Visual: none. The task has no screen.

## AGENTS.md

In the paragraph of the module `boost`, add the history entry, the capacity of 200 and the history texts. Also add
the read and the write of the history file in the iPhone JSON form. The owners are ADR 0047 §The history and ADR
0048 items 57 and 58. Name no plan step.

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

## Result Of The Review Of 2026-12-13

The Astra review found two differences. The main session examined each with the Swift 6.4.3 compiler of this
machine.

1. Swift reads a whole number in float form above 2^53 exactly, for example `9007199254740993.0`. The read goes
   through `f64` and gives `9007199254740992`. The read of `stored_integer` for the override list has the same
   limit.
2. A number out of the range of `f64`, for example `1e400`, stops the JSON parse of `serde_json`. The read then gives
   an empty history, and not the other entries. Swift also rejects the full file for this number.

Main session choice: the two inputs are out of scope. Both apps write each number as a JSON integer in the range of
`i64` or `u64`. An exact read needs the feature `arbitrary_precision` of `serde_json` for the full crate. The
orchestrator can change this choice.

## Additions Of 2026-12-13

Orchestrator choice (2026-12-13): Rainbrook found two rules that the two apps keep in their own code. The lib gives
them.

1. `BoostHistoryEntry::retryable_count()` gives the number of parts with the result "failed" and retry data. The
   bindings are `boost_part_is_retryable(part)` and `boost_entry_retryable_count(entry)`. The case
   `retryable-parts-and-count` covers them. An unknown part with retry data is not retryable.
2. `BoostHistory::merge(session, loaded)` puts the entries of this session first, in their sequence. The file
   entries follow, without an entry that has the id of a session entry. The history keeps the first 200 entries.
   The binding is `boost_history_merge(session, loaded)`. The case `merge-puts-session-entries-first` and the unit
   test `merge_keeps_200_entries` cover it.
3. The doc comment of `boost_read_history` states the rule for a file that the app cannot read. The app does not
   write over it. It moves the file to `<name>.unreadable-<seconds>` first. Bytes that are not a JSON array give
   no entry and `rewrite` false.

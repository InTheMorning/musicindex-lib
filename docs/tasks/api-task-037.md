# Task 037: The Stored Form Of The Override List

Owner: Rainbrook ADR 0047 §Overrides items 2 and 10, and Rainbrook ADR 0048 item 29. Musicindex ADR 0117, revised on
2026-12-11 (musicindex `fd482ba`), puts the logic for the two phone apps in musicindex-lib. Musicindex ADR 0121
applies: R-IO-1 (the crate reads no file and has no clock) and R-IO-3 (no stored bytes make a panic).

Source: the task L9 of the orchestrator session of 2026-12-12. Android slice 4 part 2 waits for this task. The
iPhone source is `~/build/xcode/rainbrook/Rainbrook/Core/BoostOverride.swift` (the type `StoredBoostOverride` and the
property `all`). The iPhone test is `~/build/xcode/rainbrook/Tests/RainbrookCoreTests/BoostOverrideTests.swift` (3
tests). The iPhone revision examined is `e9f4d11`.

Status: the code, the tests and the bindings are complete.

## Goal

The app stores the override list as JSON bytes. The iPhone keeps the bytes in `UserDefaults` with the key
`rainbrook.autoBoost.overrides`. The crate gives the read and the write of these bytes in the iPhone JSON form. Thus
the two apps read the same bytes, and the iPhone can use the crate for its stored list.

The crate gives:

1. A read of the stored bytes. It gives the valid overrides and a flag that tells the app to write the list again.
2. A write of an override list to the stored bytes.

The app keeps the bytes and the key. The crate does not open a file or a store.

## Targets

The read and the write use the targets of `BoostOverrideTarget` at this time: a release and a station.

Orchestrator choice (2026-12-13, from the Rainbrook session): ADR 0047 §Overrides item 2 and ADR 0048 item 29 name
four targets (a release, an episode, a show and a station). The episode and the show come with the episode song
route, which has no code at this time. Android slice 4 part 2 does not need them. This task uses the release and the
station. When the episode route gets code, the episode and the show go into `BoostOverrideTarget` first. Then the
stored form gets a JSON form for each.

## Files

- Read: the two iPhone files above, `api/src/boost/overrides.rs`, `api/src/boost/song_record.rs`,
  `api/src/boost/mod.rs`, `api/cases/boost/override-cases.json`, `ffi/src/boost.rs` (lines 190 to 330 and 935 to
  990) and `api/tests/boost_cases.rs` (lines 250 to 285).
- Change: `api/src/boost/overrides.rs`, `api/cases/boost/override-cases.json`, `api/tests/boost_cases.rs`,
  `ffi/src/boost.rs`, `ffi/tests/swift/boost/main.swift`, `ffi/tests/kotlin/boost/BoostCases.kt` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Override types and rules | extend | api/src/boost/overrides.rs | `BoostOverride`, `BoostOverrideTarget`, `BoostOverrideChoice`, `AMOUNT_RANGE` and `valid_overrides` exist. The read and the write go in the same module. |
| Stored JSON form | reuse | api/src/boost/song_record.rs | `DailySongRecord::read` and `write` give the form: bytes in, an empty value for invalid bytes, and bytes out. |
| JSON parser | reuse | api/Cargo.toml | The crate `serde_json` reads each element as a `serde_json::Value`. |
| Override binding | extend | ffi/src/boost.rs | The binding has the override records and the functions `boost_override_amount` and `boost_set_override`. Two functions and one record are added. |
| Case file | extend | api/cases/boost/override-cases.json | The file has the override cases. Two operations are added. |
| Case runners | extend | api/tests/boost_cases.rs | The Rust test and the Swift and Kotlin boost runners read the two new operations. |

## Design

### The iPhone JSON form

The iPhone encodes `StoredBoostOverride` with the Swift `Codable` form of an enum with associated values. The bytes
are one JSON array. Each element is one object:

```json
{"target":{"release":{"feedGuid":"feed"}},"name":"Release","choice":{"amount":{"_0":100}}}
{"target":{"station":{"id":"00000000-0000-0000-0000-000000000001"}},"name":"Station","choice":{"never":{}}}
```

The station `id` is a Swift `UUID`. Swift writes it with `uuidString`, in upper case.

### The read

`pub fn read_overrides(bytes: &[u8]) -> StoredOverrides`, with
`pub struct StoredOverrides { pub overrides: Vec<BoostOverride>, pub rewrite: bool }`.

1. If the bytes are not one JSON array, the result is an empty list, and `rewrite` is false. The iPhone `all`
   gives `[]` and does not write in this condition.
2. The read decodes each element alone. An element that does not decode is dropped. The other elements stay, in
   their sequence.
3. Then `valid_overrides` drops each amount out of `AMOUNT_RANGE`.
4. `rewrite` is true when the result has fewer overrides than the array has elements. The iPhone then writes the
   cleaned list (ADR 0048 item 29: a stored artist override goes on the first read).

An element decodes when each of these rules is true. Each rule is the rule of the Swift `JSONDecoder` for the
synthesized `Codable` form:

1. The element is a JSON object. It has the keys `target`, `name` and `choice`. Other keys have no effect.
2. `name` is a JSON string. The text can be empty.
3. `target` is an object with exactly one key of `release` and `station`. Other keys have no effect. Thus
   `{"artistName":{...}}` does not decode, and an object with `release` and `station` does not decode.
4. `release` is an object with the key `feedGuid`, a JSON string. The text can be empty. It gives
   `BoostOverrideTarget::Release { feed_guid }`.
5. `station` is an object with the key `id`, a JSON string in the form of Swift `UUID(uuidString:)`: 36 characters,
   the groups of 8, 4, 4, 4 and 12 hexadecimal digits with a hyphen between them, in upper or lower case. It gives
   `BoostOverrideTarget::Station { id }` with the id in upper case, as Swift `uuidString`.
6. `choice` is an object with exactly one key of `amount` and `never`. Other keys have no effect.
7. `amount` is an object with the key `_0`, a JSON number with a whole value in the range of `i64`. The forms `100`,
   `100.0` and `1e2` give 100. A number with a fraction, a string or a number out of the range does not decode. It
   gives `BoostOverrideChoice::Amount { sats }`.
8. `never` is an object. Its keys have no effect. `null` and other values do not decode. It gives
   `BoostOverrideChoice::Never`.

The read keeps two overrides with the same target. `set_override` and `override_amount` use the first one.

### The write

`pub fn write_overrides(overrides: &[BoostOverride]) -> Option<Vec<u8>>`.

1. The bytes are one JSON array with one object for each override, in the sequence of the list, in the form above.
   The keys of each object are in the sequence `target`, `name`, `choice`.
2. A station id is written in upper case.
3. If a station id is not in the form of rule 5 of the read, the result is `None`. The iPhone encoder throws for
   this id, and `set` gives false and writes nothing.
4. The write does not apply `valid_overrides`. It writes each override that it gets, as the iPhone encoder does.

The write uses private `serde` types for the stored form. The existing `Serialize` form of `BoostOverride` stays,
because the case files use it.

The byte form of the write can be different from the bytes of the Swift `JSONEncoder`, for example in the escape of
`/`. The contract is the read: each app reads the bytes of the other app.

### Panic

No byte input makes a panic (R-IO-3). A JSON text with a depth more than the limit of `serde_json` gives an empty
list and `rewrite` false.

## Binding

In `ffi/src/boost.rs`:

- A `uniffi::Record` `BoostStoredOverrides { overrides: Vec<BoostOverride>, rewrite: bool }`.
- `#[uniffi::export] fn boost_read_overrides(bytes: Vec<u8>) -> BoostStoredOverrides`.
- `#[uniffi::export] fn boost_write_overrides(overrides: Vec<BoostOverride>) -> Option<Vec<u8>>`.

The override list goes through functions, as with `boost_set_override`. The binding does not make an object for it.

## Case file plan

Add two operations to `api/cases/boost/override-cases.json`:

- `{ "op": "read_overrides", "body": "..." }` or `{ "op": "read_overrides", "body_hex": "..." }`. The expected value
  is `{ "overrides": [...], "rewrite": b }`, with each override in the existing case form.
- `{ "op": "write_overrides", "overrides": [...] }`. The expected value is `{ "body": "..." }` with the exact bytes
  as text, or `null`.
- A step can give `"roundtrip": true` on `write_overrides`. The runner then reads the written bytes, and the expected
  value also has `"read": { "overrides": [...], "rewrite": b }`.

The cases:

1. Each of the 3 iPhone tests of `BoostOverrideTests.swift` as one case, with the iPhone test name as `source`.
   `testSetRemovalValidationPersistenceAndPosition` uses `set_override` steps and a `write_overrides` round trip for
   each stored list.
2. The exact bytes of a write of a release amount and a station Never, and the read of these bytes.
3. A station id in lower case: the read gives upper case. A write of a lower case id gives upper case.
4. A station id that is not a UUID: the read drops it and `rewrite` is true. The write gives `null`.
5. Bytes that are not an array: `not json`, `{}`, `5`, `null`, an empty text and invalid UTF-8 (`body_hex`
   `ff fe`). Each gives an empty list and `rewrite` false. An empty array gives an empty list and `rewrite` false.
6. Elements that are not an object: a number, a text, `null` and an array. Each is dropped, and `rewrite` is true.
7. Each rule of the element decode:
   - a missing key, and a value of the wrong JSON type;
   - a target with two known keys, and a target with a known key and an unknown key;
   - an empty `feedGuid`, an empty name, and an element with an extra key;
   - `_0` as `1.5`, as `"100"` and as `9223372036854775808`;
   - `never` as `null` and as `{"x":1}`.
8. The amounts 0, 1, 100000 and 100001: the read keeps 1 and 100000.
9. Two overrides with the same target: the read keeps both, in sequence.
10. An array nested 200 levels deep: an empty list, `rewrite` false, no panic.

## Acceptance criteria

Mechanical. The test or the runner that proves each criterion is in brackets.

1. Each step gives the exact expected value of each case of `override-cases.json` [`api/tests/boost_cases.rs`, and
   the Swift and Kotlin boost runners].
2. Each of the 3 iPhone tests has a case with its test name as `source`. [`api/tests/boost_cases.rs` counts the
   cases with `BoostOverrideTests` in `source` and a `read_overrides` or `write_overrides` step.]
3. The JSON of the iPhone tests decodes to the same overrides as on the iPhone [cases of item 1 of the case plan].
4. No input of the cases makes a panic [the same tests, with the inputs of items 5, 6, 7 and 10 of the case plan].
5. The API crate has no new dependency [`cargo tree -p musicindex-api -e normal` shows no new crate].
6. The commit gate passes: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace`, `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`.

Visual: none. The task has no screen.

## AGENTS.md

In the paragraph of the module `boost`, add the read and the write of the stored override list in the iPhone JSON
form, with the owners ADR 0047 §Overrides and ADR 0048 item 29. Name no plan step.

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

## Correction After The Review Of 2026-12-13

The Astra review found four differences from the Swift read. The main session examined each with the Swift 6.4.3
compiler of this machine. Each difference is real.

1. Swift reads `100.0`, `1e2` and `1.5e1` as an `Int64`. These forms are JSON of RFC 8259, and a JSON writer can
   give them. The main session changed the read and rule 7. The case "amount_number_forms" has the Swift results.
2. Swift `UUID(uuidString:)` accepts a NUL character after the 36 characters.
3. Swift `JSONSerialization` accepts a UTF-8 byte order mark, UTF-16 and UTF-32.
4. Swift `JSONSerialization` accepts a comma after the last element of an array.

Operator choice: the read follows Swift for each text that is JSON of RFC 8259 in UTF-8. Items 2, 3 and 4 are not
in that set, and no app writes them. The read does not accept them.

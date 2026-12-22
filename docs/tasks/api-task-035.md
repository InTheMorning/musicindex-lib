# Task 035: The Boost Settings And The Field Edit Results

Owner: Rainbrook ADR 0047 §Settings and §The minimum play time, and Rainbrook ADR 0048 items 17 and 18. Rainbrook
ADR 0039 owns the daily limit range. Musicindex ADR 0117, revised on 2026-12-11 (musicindex `fd482ba`), puts the
logic for the two phone apps in musicindex-lib. Musicindex ADR 0121 R-IO-1 applies: the crate has no store and no
clock. R-IO-3 applies: no text that the app gives makes a panic.

Source: the task L7 of the orchestrator session of 2026-12-12, for the Android plan
`docs/plans/parity-step-6-payments-plan.md` at rainbrook-android `3c7dbaf`. The orchestrator put L7 before L5, L8
and L6 on 2026-12-12, because Android slice 4 needs only L7. The iPhone sources are
`~/build/xcode/rainbrook/Rainbrook/Core/BoostSettings.swift` and `Core/FieldEdit.swift`. The iPhone tests are
`~/build/xcode/rainbrook/Tests/RainbrookCoreTests/BoostSettingsTests.swift` and `FieldEditTests.swift`. The
iPhone revision examined is `e9f4d11`.

Status: the code, the tests and the bindings are complete.

## Goal

The crate gives each rule of the boost settings that the iPhone keeps in Swift now:

1. The edit result of each text field and each number field (ADR 0048 item 18): the value to store, or the error
   text and no value.
2. The read of an amount and of a minimum play time from field text.
3. The value of a stored setting: a stored value that is not correct gives the default.
4. The cut of a message and of a name to the maximum length before the app stores it.
5. The app name of a boost from the stored app name.
6. The defaults and the lengths of the settings.

The app keeps the store, the store keys and the screens. The store keys are a platform part, so the crate does not
give them.

## Files

- Read: the four iPhone files above, `~/build/xcode/rainbrook/docs/adr/0048-the-tabs-settings-pages-player-and-boost-sheet.md`
  (items 16 to 18), `~/build/xcode/rainbrook/Rainbrook/BoostsSettingsView.swift` (lines 90 to 125),
  `AutoBoostSettingsView.swift` (lines 105 to 115), `DailyLimitPicker.swift` (lines 75 to 85), `BoostSheet.swift`
  (lines 125 to 150), `api/src/boost/record.rs`, `api/src/boost/limit.rs`, `api/src/boost/overrides.rs`,
  `api/src/boost/mod.rs`, `ffi/src/boost.rs` and `api/tests/boost_cases.rs`.
- Change: `api/src/boost/settings.rs` (new), `api/src/boost/record.rs` (only to share `is_space` in the crate),
  `api/src/boost/mod.rs`, `api/cases/boost/settings-cases.json` (new), `api/tests/boost_cases.rs`,
  `ffi/src/boost.rs`, `ffi/tests/swift/boost/main.swift`, `ffi/tests/kotlin/boost/BoostCases.kt` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| White space set | extend | api/src/boost/record.rs | `is_space` is the iPhone `whitespacesAndNewlines` set (Unicode `White_Space` and U+200B). It becomes `pub(crate)`. The number read and the app name use it. |
| Default app name | reuse | api/src/boost/record.rs | `DEFAULT_APP_NAME` is `"Rainbrook"`. The app name rule and the constants use it. |
| Amount range | reuse | api/src/boost/overrides.rs | `AMOUNT_RANGE` is `1..=100_000`. The amount read uses it. The binding keeps `boost_amount_range` for the range. |
| Daily limit range | reuse | api/src/boost/limit.rs | `CUSTOM_RANGE` is `1..=1_000_000`. The daily limit edit uses it. The binding keeps `daily_limit_constants` for the range and `stored_daily_sats` for the stored value. |
| Grapheme count | reuse | api/Cargo.toml | The crate `unicode-segmentation` is a dependency now. It counts and cuts text in characters as the iPhone `String.count` and `String.prefix` do. |
| Case runners | extend | api/tests/boost_cases.rs | The Rust test and the Swift and Kotlin boost runners read one more case file. |
| Settings rules | new | api/src/boost/settings.rs | Searched `api/src/`, `ffi/src/` and `value/src/` for `min_play`, `minimum_play`, `max_message`, `max_name`, `FieldEdit`, `parse_amount` and `default_amount`: only `AMOUNT_RANGE` and the limit constants exist. |
| Sats grouping | new | api/src/boost/settings.rs | Searched `api/src/`, `ffi/src/` and `value/src/` for `grouped`, `thousands`, `en_US` and `1,000`: no function groups digits. `status_text.rs` writes sats with no grouping. |
| Case file | new | api/cases/boost/settings-cases.json | Searched `api/cases/boost/`: no case gives a settings rule. The file follows the form of `record-cases.json`. |

## Design

### The constants

In `api/src/boost/settings.rs`:

- `DEFAULT_AMOUNT_SATS: i64 = 100`.
- `MAX_MESSAGE_LENGTH: usize = 200` and `MAX_NAME_LENGTH: usize = 64`, in characters.
- `MINIMUM_PLAY_SECONDS_RANGE: RangeInclusive<i64> = 0..=600` and `DEFAULT_MINIMUM_PLAY_SECONDS: i64 = 60`. The
  value 0 turns off the check.
- The switch defaults: auto-boost on is `false`, stations and live items is `true`, once for each song each day is
  `true`, and episodes without songs is `false`.

The default of the live block types comes from `RelayBlockSelection` of the binding now. This task does not change
it.

A character is an extended grapheme cluster of `unicode-segmentation`, with `graphemes(true)`.

### The number read

`parse_amount(text: &str) -> Option<i64>` and `parse_minimum_play_seconds(text: &str) -> Option<i64>`:

1. Remove the characters of `is_space` at the start and at the end.
2. Read the rest with `str::parse::<i64>` of the Rust standard library. It reads the same text as the iPhone
   `Int(String)`: an optional `+` or `-`, then ASCII digits, with no overflow. A failure gives `None`.
3. A value out of `AMOUNT_RANGE` or `MINIMUM_PLAY_SECONDS_RANGE` gives `None`.

Thus `" 250 "` gives 250, `"+5"` gives 5, `"-0"` gives 0 for the play time, and `""`, `"1.5"`, `"1,000"`,
`"1_000"` and `"٣"` give `None`. The daily limit read uses the same steps with `limit::CUSTOM_RANGE`.

### The edit results

`FieldEdit<T>` is `Valid(T)` or `Invalid(String)`.

| Function | Valid | Invalid text |
| --- | --- | --- |
| `edit_amount(text, stored: i64)` | `parse_amount` gives a value | `Enter 1 to 100,000 sats. The amount stays {stored} sats.` |
| `edit_minimum_play_seconds(text, stored: i64)` | `parse_minimum_play_seconds` gives a value | `Enter 0 to 600 seconds. The time stays {stored} seconds.` |
| `edit_daily_limit(text, stored: i64)` | the read gives a value in `limit::CUSTOM_RANGE` | `Enter 1 to 1,000,000 sats. The limit stays {stored} sats.` |
| `edit_message(text)` | the text has 200 characters or fewer | `Use a maximum of 200 characters.` |
| `edit_sender_name(text)` | the text has 64 characters or fewer | `Use a maximum of 64 characters.` |
| `edit_app_name(text)` | the same as `edit_sender_name` | the same as `edit_sender_name` |

- `{stored}` is the stored value with a comma between each group of three digits, as the iPhone `en_US` number
  format: 1000 gives `1,000`, and 100 gives `100`. A negative value gets `-` before the digits: -1000 gives
  `-1,000`. The app gives the stored value from the rules below, so a negative value does not occur in the app.
- The range numbers in the text come from the range constants with the same grouping. The text is the same as the
  iPhone text.
- A valid text result is the text as the app gives it. The edit does not trim and does not cut. `"  My app  "`
  stays `"  My app  "`.

### The stored values

- `stored_amount_sats(stored: Option<i64>) -> i64`: a value in `AMOUNT_RANGE` stays. `None` and each other value
  give `DEFAULT_AMOUNT_SATS`.
- `stored_minimum_play_seconds(stored: Option<i64>) -> i64`: a value in `MINIMUM_PLAY_SECONDS_RANGE` stays. `None`
  and each other value give `DEFAULT_MINIMUM_PLAY_SECONDS`.
- The app gives `None` when the store has no value or when the stored value is not an integer.

### The cut before the store

- `cut_message(text) -> String` gives the first 200 characters.
- `cut_name(text) -> String` gives the first 64 characters. The sender name and the app name use it.

### The app name

- `stored_app_name(stored: Option<&str>) -> String`: `None` gives `DEFAULT_APP_NAME`. A text stays as it is, also
  an empty text. This is the text that the **App name** field shows (ADR 0048 item 17).
- `app_name(stored: Option<&str>) -> String`: the result of `stored_app_name`, with the characters of `is_space`
  removed at the start and at the end. An empty result gives `DEFAULT_APP_NAME`. This is the app name that the app
  puts in `BoostSender`.

### Orchestrator choices, 2026-12-12

1. The error texts group the stored value with a comma between each group of three digits, as the iPhone `en_US`
   format does: `1,000`.
2. A character is an extended grapheme cluster of `unicode-segmentation`, as for the comment cut of task 034.

## Binding

In `ffi/src/boost.rs`:

- `BoostNumberEdit` is a `uniffi::Enum` with `Valid { value: i64 }` and `Invalid { text: String }`.
- `BoostTextEdit` is a `uniffi::Enum` with `Valid { value: String }` and `Invalid { text: String }`.
- `BoostSettingsConstants` is a `uniffi::Record` with `default_amount_sats: i64`, `max_message_length: u32`,
  `max_name_length: u32`, `default_app_name: String`, `minimum_play_seconds_minimum: i64`,
  `minimum_play_seconds_maximum: i64`, `default_minimum_play_seconds: i64`, `default_enabled: bool`,
  `default_stations_and_live_items: bool`, `default_once_per_song_each_day: bool` and
  `default_episodes_without_songs: bool`. The amount range stays in `boost_amount_range`, and the daily limit range
  stays in `daily_limit_constants`. Do not write a second copy of a range.
- Functions: `boost_settings_constants() -> BoostSettingsConstants`, `boost_parse_amount(text) -> Option<i64>`,
  `boost_parse_minimum_play_seconds(text) -> Option<i64>`, `boost_edit_amount(text, stored: i64) ->
  BoostNumberEdit`, `boost_edit_minimum_play_seconds(text, stored: i64) -> BoostNumberEdit`,
  `boost_edit_daily_limit(text, stored: i64) -> BoostNumberEdit`, `boost_edit_message(text) -> BoostTextEdit`,
  `boost_edit_sender_name(text) -> BoostTextEdit`, `boost_edit_app_name(text) -> BoostTextEdit`,
  `boost_stored_amount_sats(stored: Option<i64>) -> i64`, `boost_stored_minimum_play_seconds(stored: Option<i64>)
  -> i64`, `boost_cut_message(text) -> String`, `boost_cut_name(text) -> String`,
  `boost_stored_app_name(stored: Option<String>) -> String` and `boost_app_name(stored: Option<String>) -> String`.
- `boost_default_app_name` stays. It gives the same text as `default_app_name` of the constants.

## Case file plan

New file `api/cases/boost/settings-cases.json`, in the form of `record-cases.json`. Each case has `name`, `owner`,
`source` and `steps`. Each step has an `event` with an `op` and an `expected` value. An edit result is
`{ "valid": <value> }` or `{ "invalid": "<text>" }`. A `null` is `None`.

The ops are `constants`, `parse_amount`, `parse_minimum_play_seconds`, `edit_amount`, `edit_minimum_play_seconds`,
`edit_daily_limit`, `edit_message`, `edit_sender_name`, `edit_app_name`, `stored_amount_sats`,
`stored_minimum_play_seconds`, `cut_message`, `cut_name`, `stored_app_name` and `app_name`.

The Rust test in `api/tests/boost_cases.rs` and the Swift and Kotlin boost runners read the file. Each runner
compares each text as exact text and each integer as an exact integer.

The cases:

1. Each iPhone test of `FieldEditTests.swift` (6 tests) as one case, with the iPhone test name as `source`. The
   store test becomes steps of `stored_app_name` and `app_name`.
2. Each iPhone test of `BoostSettingsTests.swift` that tests a rule of this task as one case, with the iPhone test
   name as `source`: the defaults, the stored amount and play time out of range, the cut of 250 and 70 characters,
   the app name default and white space, and the two parse tests. A test that only proves the store keeps a value
   has no case. The case file names each such test in a case with `"op": "constants"` or in the task report.
3. The number read: `" 250 "`, `"+5"`, `"-0"`, `"007"`, `"​42​"`, `"1,000"`, `"1_000"`, `"0x10"`,
   `"٣"`, `"9223372036854775808"` and `""`.
4. The grouping: a stored value of 100, 1000, 100000 and 1000000 in the error texts.
5. The length: 200 and 201 characters of `é`; 64 and 65 characters of a flag emoji; a family emoji with joiners
   counts as one character.
6. The app name: `None`, `""`, `"  "`, `"​"`, `"  My app  "` and a name of 70 characters through `cut_name`.
7. The stored values: `None`, 0, 1, 100000, 100001 and -1 for the amount; `None`, -1, 0, 600 and 601 for the play
   time.

## Acceptance criteria

Mechanical. The test or the runner that proves each criterion is in brackets.

1. Each step gives the exact result of each case of `settings-cases.json` [`api/tests/boost_cases.rs`, and the
   Swift and Kotlin boost runners].
2. Each of the 6 tests of `FieldEditTests.swift` has a case with its test name as `source` [a count in
   `api/tests/boost_cases.rs` of the cases whose `source` names `FieldEditTests`].
3. No text of the cases makes a panic [the same tests, with the overflow text of item 3].
4. The API crate has no new dependency [`cargo tree -p musicindex-api -e normal` shows no new crate].
5. The commit gate passes: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace`, `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`.

Visual: none. The task has no screen.

## AGENTS.md

Add the boost settings rules to the list of the boost rules of the crate, with the owners ADR 0047 and ADR 0048
item 18. Say that the app keeps the store and the store keys. Do not add history.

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

## Correction Of 2026-12-13: The Singular For 1

Operator choice (orchestrator request of 2026-12-13): a boost text gives "1 sat" and "1 second" for a count of 1.
It gives "sats" and "seconds" for each other count. "Only 1 sat of the daily limit remains" uses the singular verb.
"The result of 1 payment is not known" also uses the singular. The iPhone test expects "1 payments". That
expectation is a defect, and the lib case is the reference (orchestrator choice of 2026-12-13). The helper
`status_text::noun` gives the word.

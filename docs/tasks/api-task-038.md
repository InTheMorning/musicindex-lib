# Task 038: The Boost Sheet Routes, Routing Fee And Texts

Owner: Rainbrook ADR 0048 items 53, 55, 56 and 58, and Rainbrook ADR 0047 §Manual boost and §The routing fee item 2.
Musicindex ADR 0082 R-ROUTES-1 to R-ROUTES-5 owns the value routes. Musicindex ADR 0076 R-ADDRESS-2 owns the short
address. Musicindex ADR 0114 R-AMOUNT-7 owns the fee estimate of the paid shares. Musicindex ADR 0117, revised on
2026-12-11 (musicindex `fd482ba`), puts the logic for the two phone apps in musicindex-lib. Musicindex ADR 0121
R-IO-3 applies: no input makes a panic.

Source: the task L8 of the orchestrator session of 2026-12-12, for the Android plan
`docs/plans/parity-step-6-payments-plan.md` (Android slice 5). The iPhone sources are
`~/build/xcode/rainbrook/Rainbrook/Core/BoostRoutes.swift`, `Core/BoostRoutingFee.swift` and
`Core/BoostSheetText.swift`. The iPhone tests are `BoostRoutesTests.swift` (9 tests), `BoostRoutingFeeTests.swift`
(2 tests) and `BoostSheetTextTests.swift` (6 tests) in `~/build/xcode/rainbrook/Tests/RainbrookCoreTests/`. The
iPhone revision examined is `e9f4d11`.

Status: done on 2026-12-13.

## Goal

The boost sheet shows the value routes of a boost, the routing fee estimate and a set of fixed texts. The crate
gives:

1. The routes model: the rows with their texts, the two groups **Recipients** and **Fees**, the bar segments, the
   names line and the accessibility name.
2. The routing fee estimate of the paid parts, and the manual boost preview (the shares and the fee estimate of one
   amount).
3. The boost sheet texts.

The app draws the sheet. Musicindex ADR 0082 owns the look.

## Files

- Read: the six iPhone files above, `api/src/boost/plan.rs` (lines 1 to 160), `api/src/boost/settings.rs` (lines 60
  to 100), `api/src/boost/status_text.rs` (lines 40 to 50), `api/src/boost/record.rs` (lines 40 to 60),
  `value/src/lib.rs` (the function `short_address`), `api/src/boost/mod.rs`, `ffi/src/boost.rs` (lines 140 to 200,
  470 to 500 and 840 to 870) and `api/tests/boost_cases.rs`.
- Change: `api/src/boost/number.rs` (new), `api/src/boost/routes.rs` (new), `api/src/boost/sheet.rs` (new),
  `api/src/boost/settings.rs`, `api/src/boost/mod.rs`, `api/cases/boost/routes-cases.json` (new),
  `api/cases/boost/sheet-cases.json` (new), `api/tests/boost_cases.rs`, `ffi/src/boost.rs`,
  `ffi/tests/swift/boost/main.swift`, `ffi/tests/kotlin/boost/BoostCases.kt` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Shares and parts | reuse | api/src/boost/plan.rs | `boost_shares`, `BoostShare`, `BoostPart` and `ManualBoostTarget` exist. The preview calls `boost_shares`. |
| Short address | reuse | value/src/lib.rs | `musicindex_value::short_address` gives the short node address of R-ADDRESS-2. |
| Blank text test | reuse | api/src/boost/record.rs | `nonblank` gives the Foundation rule of `whitespacesAndNewlines`. |
| Singular word | reuse | api/src/boost/status_text.rs | `noun` gives "sat" or "sats" and "payment" or "payments". |
| Number text | extend | api/src/boost/settings.rs | `grouped` gives the en_US group form of an integer. It moves to `number.rs`, and `number.rs` adds the decimal form. `settings.rs` uses it from there. |
| Case runners | extend | api/tests/boost_cases.rs | The Rust test and the Swift and Kotlin boost runners read two more case files. |
| Routes model | new | api/src/boost/routes.rs | Searched `api/src/`, `ffi/src/` and `value/src/` for `routes`, `segment`, `names_line` and `Recipients`: none exists. |
| Sheet texts and fee | new | api/src/boost/sheet.rs | Searched `api/src/` and `ffi/src/` for `routing_fee`, `estimate`, `preview` and `Send `: none exists. |
| Case files | new | api/cases/boost/routes-cases.json | Searched `api/cases/boost/`: no case gives routes or sheet texts. The two files follow the form of `status-text-cases.json`. |

## Design

### The number text

The iPhone formats with `Double.formatted(.number.precision(.fractionLength(...)))` in the locale of the phone. The
crate uses the en_US form, as in task 035 (orchestrator choice of 2026-12-12). A comma is between groups of three
digits, and a full stop is before the fraction.

`pub(crate) fn decimal(value: f64, minimum: usize, maximum: usize) -> String` gives the Swift text. The main session
examined these rules with the Swift 6.4.3 compiler of this machine:

1. The rounding uses the shortest decimal text of the `f64` (the Rust `{}` form of the value), not the binary value.
   It rounds half to even at `maximum` digits. Thus 12.25 gives "12.2", 12.35 gives "12.4", 0.05 gives "0.0", 0.15
   gives "0.2", 1.255 gives "1.26", 1.005 gives "1" and 2.675 gives "2.68".
2. The fraction keeps at least `minimum` digits. It drops trailing zeros above `minimum`. With no fraction digit,
   there is no full stop.
3. A negative value, and the negative zero, keep the sign "-": -0.04 with 1 digit gives "-0.0", and -0.0 with 0 to 2
   digits gives "-0".
4. NaN gives "NaN". Infinity gives "∞", and the negative infinity gives "-∞".
5. A large value gives all its digits: 1e20 with 0 to 2 digits gives "100,000,000,000,000,000,000".

There are three forms:

- The percentage: 1 digit and the text " %" ("33.3 %").
- The shares: 0 to 2 digits ("1.25").
- The sats of a row: the millisats divided by 1000, with 0 to 3 digits ("42.75", "0.001", "1,234.567").

### The routes

`pub struct BoostRoutes { pub segments: Vec<RouteSegment>, pub accessibility_name: String, pub names_line: String,
pub groups: Vec<RouteGroup> }`, made by `BoostRoutes::new(shares: &[BoostShare])`. Each rule follows the iPhone
`BoostRoutes.init` line by line, with the same `f64` operations in the same sequence:

1. A row (`RouteRow`) has the share, the name, the full address, the short address, the type text and the shares
   text. It also has `fee`, `fraction` (percent / 100), the percentage text, the sats text and the fee text. The fee
   text is "33.3 % of the total" for a fee row, else none.
2. A node gives its key as the full address, `short_address` of the key, and "Lightning node". A lightning address
   gives `name@host` as the full and the short address, and "Lightning address".
3. The name is the supplied name. A missing name, or a name that is blank by `nonblank`, gives the full address.
4. The shares text is "Shares: X of Y", with the split and the sum of the splits in the shares form.
5. The groups are **Recipients** (the rows that are not a fee) and **Fees**, with the empty texts "No recipients."
   and "No fees.". In each group, the rows are in the sequence of the split, the largest first. Equal splits keep
   their initial sequence.
6. The segments, the names line and the accessibility name use the rows with a percent above 0. They are in the
   sequence of the percent, the largest first, with equal values in their initial sequence. The rows that are not a fee come
   before the fee rows.
7. The named rows: the crate names the rows in the sequence of the percent. It stops at 20 named rows, or when the
   rest is at or below 10 and the row is below 5. If one row only is not named, each row is named.
8. Each named row is one segment. The other rows make one segment "Other", with `is_other` true. A segment has `fee`
   true when it is not "Other" and its first row is a fee row. Its fraction is the sum of the fractions of its rows.
9. The accessibility name joins "name percentage" for each row of rule 6, with " fee" after a fee row, with " · ".
10. The names line has the three largest named rows, in the sequence of rule 6, with the name before the first "@".
   If rows remain, it adds "N more P", with the sum of their percent in the percentage form. It joins with " · ".
11. A NaN split or percent is after each number, also after the negative infinity. Thus the sort has a total
    sequence and cannot panic (R-IO-3). The iPhone comparison is not a strict weak sequence for NaN.

    Main session choice (2026-12-13), after the Astra review of 2026-12-13. The review gave one P3 finding, and
    the unit test in `routes.rs` covers its correction.

### The routing fee and the preview

1. `pub fn routing_fee_sats(parts: &[BoostPart]) -> i64`: for each part above 0 msat, 1000 msat plus the part
   divided by 1,000,000, rounded down. The total in sats is rounded up. A sum that is more than `i64::MAX` stays at
   `i64::MAX` (R-IO-3). The iPhone traps there.
2. `pub struct ManualBoostPreview { pub shares: Vec<BoostShare>, pub routing_fee_sats: i64 }`, from
   `ManualBoostPreview::new(amount_sats, destinations)`. The shares are `boost_shares`. The fee is
   `routing_fee_sats` of the shares above 0 msat. An empty preview has no share and a fee of 0.

### The texts

Each text uses `noun` for a count of 1 (orchestrator choice of 2026-12-13: the lib case is the reference, and an
iPhone text with "1 sats" is a defect). The integers have no group comma, as the Swift interpolation of an `Int`.

1. `send_button(amount_sats)`: "Send 42 sats", "Send 1 sat", "Send 100000 sats".
2. `routing_fee_estimate(preview)`: "Routing fees are extra: about F sats for N payments.", where N is the count of
   shares above 0 msat. For F = 1: "about 1 sat". For N = 1: "for 1 payment".
3. `payments_footer(target, amount_sats)`: "The split of NAME for 42 sats.". A station track gives its album when the
   album is present and not empty, else its title. An on-demand target gives its title.
4. `auto_boost_settings_value(enabled, amount_sats)`: "On, 42 sats" or "Off".
5. `override_title(target)`: "For this release" or "For this station".
6. `override_value(choice)`: "42 sats", "Never", or "Default" for no choice.
7. `AUTO_BOOST_FOOTER`: "The amount, the daily limit and the minimum play time are in Auto-boost settings."
8. `HISTORY_FOOTER`: "The app keeps the last 200 boosts. A tap on a boost shows each payment."
9. `amount_range_text()`: "Enter 1 to 100,000 sats.". The sheet shows it when the amount text gives no amount. The
   function makes the text from `AMOUNT_RANGE`, with the group comma of `grouped`. The iPhone has the same text
   in `Rainbrook/BoostSheet.swift` line 127.

   Orchestrator choice (2026-12-13): the lib gives this text, so that the
   two apps do not keep a copy.
10. `status_text::count_text(count, singular, plural)`: the count with the group comma of `grouped`, a space and
   `noun` of the count. Thus "1 sat", "5,000 sats", "1 second" and "2 payments". The binding is
   `boost_count_text`. The case `count-text` of `sheet-cases.json` covers it.

   Orchestrator choice (2026-12-13): the two apps use this function for each count text. Android shows "5000
   sats" with no group comma, and the iPhone `CountText.swift` is a copy of `noun` with no group comma. Both apps
   delete their copies.
11. `sats_label(msat)`: the sats of the millisats with 0 to 3 decimals (the sats form of "The number text"), a space
   and "sat" for exactly 1000 msat, else "sats". Thus "1 sat", "42.75 sats" and "5,000 sats". The binding is
   `boost_sats_label`. The case `sats-label` of `sheet-cases.json` covers it. The route row uses the same number
   text.

   Orchestrator choice (2026-12-13): the two apps use this function for the sats of a route row and of a history
   part. The iPhone has two copies: `BoostSheetSections.swift` line 158 and `BoostHistoryView.swift` line 117.
12. `BoostResult::spent_sats`: the confirmed millisats plus the unknown millisats, rounded to the next full sat. A
   negative amount counts as zero. Rainbrook ADR 0047 §The limits owns this rule. The binding is
   `boost_spent_sats`. The case `spent-sats` of `status-text-cases.json` covers it.

   Orchestrator choice (2026-12-13): the two apps record this amount in the daily limit. The iPhone copy is in
   `BoostModel.pay`, line 594.
13. `history::retry_spent_sats(old, new)`: the sats of a retry. A pair of an old part and its new part counts when
   the old part failed and the new part is confirmed or unknown. Each part that counts rounds to the next full sat
   separately. A negative amount counts as zero. The parts after the shorter list do not count.

   Rainbrook ADR 0047 §The limits owns this rule. The binding is `boost_retry_spent_sats`. The case `retry-spent-sats` of
   `history-cases.json` covers it.

   Orchestrator choice (2026-12-13): the two apps record this amount for a retry, and no app copies the rounding.
   The iPhone copy is in `BoostModel.swift`, line 721.

## Binding

In `ffi/src/boost.rs`:

- `uniffi::Record` types `BoostRoutes`, `BoostRouteRow`, `BoostRouteSegment` and `BoostRouteGroup`. Each computed
  value of the iPhone (`fee`, `fraction`, the texts) is a field. The row keeps its `BoostShare`.
- `boost_routes(shares) -> BoostRoutes`.
- `boost_routing_fee_sats(parts) -> i64`.
- The record `ManualBoostPreview` and `boost_manual_preview(amount_sats, destinations) -> ManualBoostPreview`.
- One function for each text: `boost_send_button`, `boost_routing_fee_estimate`, `boost_payments_footer`,
  `boost_auto_boost_settings_value`, `boost_override_title`, `boost_override_value`, `boost_auto_boost_footer`,
  `boost_history_footer` and `boost_amount_range_text`.

## Case file plan

Two new files in the form of `status-text-cases.json`. Each case has `name`, `owner`, `source` and `steps`.

`routes-cases.json`:

1. Each of the 9 iPhone tests of `BoostRoutesTests.swift` as one case, with the iPhone test name as `source`. A step
   gives `shares` and expects the full model: each group, each segment and each row with all its fields.
2. The rounding examples of "The number text" rule 1, in the percentage, the shares and the sats form.
3. A share with a NaN percent, an infinite percent and a split of 1e20: the texts of rules 4 and 5, and no panic.
4. A name of spaces and a name of U+00A0: the full address is the name.

`sheet-cases.json`:

1. Each of the 2 iPhone tests of `BoostRoutingFeeTests.swift` and the 6 of `BoostSheetTextTests.swift` as one case.
   `testEstimateCountsOnlyPaidShares` expects "about 1 sat for 1 payment" and has a `note`: the iPhone expectation
   "1 sats" is a defect, and the lib case is the reference.
2. A part of `i64::MAX` msat and two such parts: no panic, and the fee of rule 1.
3. The singular of each text with a count: `send_button(1)`, `payments_footer` for 1 sat,
   `auto_boost_settings_value(true, 1)` and `override_value` of 1 sat.
4. `amount_range_text()` gives "Enter 1 to 100,000 sats.".

## Acceptance criteria

Mechanical. The test or the runner that proves each criterion is in brackets.

1. Each step gives the exact expected value of each case of `routes-cases.json` and `sheet-cases.json`
   [`api/tests/boost_cases.rs`, and the Swift and Kotlin boost runners].
2. Each of the 17 iPhone tests has a case with its test name as `source`. [`api/tests/boost_cases.rs` counts the
   cases with `BoostRoutesTests`, `BoostRoutingFeeTests` or `BoostSheetTextTests` in `source`.]
3. The settings error texts do not change after `grouped` moves [the settings cases].
4. No input of the cases makes a panic [the same tests, with the inputs of routes item 3 and sheet item 2].
5. The API crate has no new dependency [`cargo tree -p musicindex-api -e normal` shows no new crate].
6. The commit gate passes: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace`, `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`.

Visual: none. The task has no screen. Musicindex ADR 0082 owns the look, and the app draws it.

## AGENTS.md

In the paragraph of the module `boost`, add the routes model, the routing fee estimate, the manual boost preview and
the sheet texts, with the owners Rainbrook ADR 0048 and musicindex ADR 0082. Say that the number texts use the en_US
form. Name no plan step.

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

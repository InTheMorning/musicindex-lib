# Task 040: The Value Read Of An On-Demand Track

Owner: Rainbrook ADR 0047 §The value of an on-demand item (items 1, 4 and 5). A local key does not go into an HTTP request.
Rainbrook ADR 0045 item 7 and musicindex ADR 0124 R-PRIVATE-3 item 4 own this rule. Rainbrook ADR 0036 owns
the payable destination and the payload (`payable_destination` and `on_demand_payload` of musicindex-relay-client).
Musicindex ADR 0117, revised on 2026-12-11 (musicindex `fd482ba`), puts the logic for the two phone apps in
musicindex-lib. Musicindex ADR 0121 applies: R-IO-1 (no file, no clock and no random value in the crate) and R-IO-3
(no input makes a panic).

Source: the task L10 of the orchestrator session of 2026-12-13, for the Android plan
`docs/plans/parity-step-6-payments-plan.md` (Android slice 4 part 4). The iPhone source is
`~/build/xcode/rainbrook/Rainbrook/Core/MusicIndexAPI.swift`: `MusicIndexRoute.trackValue` (lines 23 to 61),
`TrackResponse` (lines 183 to 211), `TrackResponse.valuePlay` (lines 213 to 228) and `PaymentRouteRow` (lines 347 to
370). The iPhone tests are `TrackValuePlayTests.swift` (3 tests) and two tests of `MusicIndexAPITests.swift`:
`testTrackValueRouteAndLiveFixture`, and the `trackValue` part of `testPrivateKeysNeverReachHTTP`. The fixture is
`Tests/RainbrookCoreTests/Vectors/musicindex/track-payment-routes.json`. The iPhone revision examined is `8488adc`.

Status: done on 2026-12-13.

## Goal

When the listener plays a track of an album or a playlist, the app reads the value recipients of that track from
musicindex. The heart and the boost decision use the result. Now the iPhone makes the URL and decodes the answer in
Swift, and Android has no code for it. The crate gives:

1. The request URL, or no URL for a local key.
2. The decode of the answer into the track play and its payload. `has_value` is true when the payload is present.

The app keeps the HTTP call, the 429 pause and the play identifier. The app makes the play identifier (a UUID),
because the crate makes no random value (R-IO-1).

## Files

- Read: the iPhone files above, `api/src/url.rs`, `api/src/feed_page.rs` (lines 470 to 500),
  `api/src/generated.rs` (`TrackResponse` near line 2010 and `RouteResponse` near line 1649),
  `relay-client/src/live_value.rs` (`payable_destination` near line 87 and `on_demand_payload` near line 279),
  `api/src/boost/heart.rs` (lines 30 to 90), `api/src/boost/plan.rs` (`decide_on_demand` near line 203),
  `api/src/boost/history.rs` (the JSON read helpers near line 133), `api/src/boost/stored.rs`,
  `api/src/boost/mod.rs`, `ffi/src/relay.rs` (lines 110 to 240 and 790 to 865), `ffi/src/boost.rs` (the first 20
  lines) and `api/tests/boost_cases.rs`.
- Change: `api/src/boost/track_value.rs` (new), `api/src/boost/mod.rs`, `api/cases/boost/track-value-cases.json`
  (new), `api/tests/boost_cases.rs`, `ffi/src/boost.rs`, `ffi/tests/swift/boost/main.swift`,
  `ffi/tests/kotlin/boost/BoostCases.kt` and `AGENTS.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Request URL | reuse | api/src/url.rs | `url` and `track_path` give the path and the query with the RFC 3986 rule of the Swift `pathComponent`. `is_private_key` gives the local key test. |
| Payable destination | reuse | relay-client/src/live_value.rs | `payable_destination` validates one route. The iPhone calls it through the binding. |
| On-demand payload | reuse | relay-client/src/live_value.rs | `on_demand_payload` makes the payload from the play. It gives none for no destination. |
| Binding play and payload | reuse | ffi/src/relay.rs | `RelayTrackPlay`, `RelayValueDestination` and `RelayValuePayload` exist with their conversions. |
| JSON field read | extend | api/src/boost/history.rs | The history read has the helpers `text` and `optional` for the Swift `decode` and `decodeIfPresent` rules. If the new module needs them, move them to `api/src/boost/stored.rs` and use them from there. Do not copy them. |
| Case runners | extend | api/tests/boost_cases.rs | The Rust test and the Swift and Kotlin boost runners read one more case file. |
| Track answer decode | new | api/src/boost/track_value.rs | Searched `api/src/`, `relay-client/src/`, `fetch/src/` and `ffi/src/` for `payment_routes`, `PaymentRoute`, `RouteResponse` and `include=`. `generated::RouteResponse` requires an integer `split` and a `fee`, and `generated::TrackResponse` requires fields that this read does not use. The Swift decoder accepts a split that is not a number as no split, and an absent fee. Thus the generated types give a different result. |
| Case file | new | api/cases/boost/track-value-cases.json | Searched `api/cases/` and `relay-client/cases/`: no case has a `payment_routes` answer. `live-value-cases.json` has on-demand routes in the relay form, not in the API answer form. |

## Design

### The URL

`pub fn track_value_url(base: &str, feed_guid: &str, track_guid: &str) -> Option<String>`:

1. If `is_private_key` is true for one of the two keys, the result is none (ADR 0045 item 7). The app then has no
   value for the play, as the iPhone error `privateItem` gives.
2. Else the result is `url(base, &track_path(feed_guid, track_guid), &[("include", "payment_routes".into())])`.
   Example: base `https://api.musicindex.org` gives
   `https://api.musicindex.org/v1/feeds/feed/tracks/track?include=payment_routes`.

### The decode

`pub fn read_track_value(bytes: &[u8], play_id: &str) -> Option<TrackValue>`. None is the iPhone error `decode`. The
app then has no value for the play, as the iPhone does after a failed read.

`pub struct TrackValue { pub title: String, pub feed_guid: String, pub item_guid: String, pub feed_title:
Option<String>, pub play_id: String, pub destinations: Vec<LiveValueDestination>, pub payload:
Option<LiveValuePayload> }`, with `pub fn has_value(&self) -> bool` (the payload is present).

The read follows the Swift `JSONDecoder` rules of `MusicIndexObject<TrackResponse>` for each field that it reads:

1. The bytes are a JSON object with the key `data`, and `data` is an object. Else none. Unknown keys have no effect.
2. `track_guid`, `feed_guid` and `title` are strings. If one is absent, null or not a string, the result is none.
3. `feed_title` is absent, null or a string. Another type gives none. The play keeps the text as it is. The payload
   drops an empty feed title (`on_demand_payload`).
4. `payment_routes` is absent, null or an array. Another type gives none. Absent and null give no destination.
5. Each route is an object. `route_type` and `address` are strings. If one route does not decode, the full result
   is none, as the Swift array decode.
6. `recipient_name`, `custom_key` and `custom_value` are absent, null or a string. Another type gives none.
7. `split` is the Swift `try? decode(Double.self)`: a JSON number gives its `f64` value, and each other value (absent,
   null, a string, a bool) gives no split. `payable_destination` then drops the route.
8. `fee` is absent, null or a bool. Another type gives none. Absent and null give false (`route.fee == true`).
9. Each route goes through `payable_destination(route_type, address, recipient_name, split, fee, custom_key,
   custom_value)`. A route that is not payable is dropped. The sequence of the routes stays.
10. `payload` is `on_demand_payload(title, feed_guid, track_guid, feed_title, play_id, destinations)`.

Main session choice (2026-12-13): the read does not read the other fields of `TrackResponse` (`pub_date`,
`duration_secs`, the image fields, `language`, the enclosure fields, `track_number`, `explicit`, `description` and
`release_artist`). In Swift, a wrong type in one of these fields gives the error `decode`. In the crate, it has no
effect, because the value read does not use these fields. The orchestrator can change this choice.

## Binding

In `ffi/src/boost.rs`:

- `boost_track_value_url(base: String, feed_guid: String, track_guid: String) -> Option<String>`.
- The record `BoostTrackValue { play: RelayTrackPlay, payload: Option<RelayValuePayload>, has_value: bool }`.
- `boost_read_track_value(bytes: Vec<u8>, play_id: String) -> Option<BoostTrackValue>`.

The doc comment of `boost_read_track_value` says: the app gives `has_value` to the heart and `payload` to the boost
decision of the play. Before the read ends, the heart gets no value (`None`).

## Case file plan

`api/cases/boost/track-value-cases.json`, in the form of `status-text-cases.json`. Each case has `name`, `owner`,
`source` and `steps`. A step with the op `read` gives `bytes` as a JSON text and `play_id`. It expects none or the full
value. The full value has each field of the play, each destination with all its fields, and the full payload. A
step with the op `url` gives `base`, `feed_guid` and `track_guid`, and expects the URL or none.

1. Each of the 3 iPhone tests of `TrackValuePlayTests.swift` as one case, with the iPhone test name as `source`. The
   case of `testFixtureTrackGivesEachFieldOfThePlay` has the full text of `track-payment-routes.json`.
2. `testTrackValueRouteAndLiveFixture`: the URL of feed `feed` and track `track`, and the route fields of the fixture.
3. `testPrivateKeysNeverReachHTTP`: a `private:` feed key and a `private:` track key give no URL. A key that only
   contains `private:` after its first character gives a URL.
4. A key with a space, `/`, `?` and `é`: each is `%XX` in the path.
5. The decode rules 1 to 8: one step for each "gives none" rule. A split as a string, as null and as a bool gives no
   destination for that route. A route with `fee` absent gives `fee` false. A split of `1e2` gives 100.
6. A track with no payable route gives no payload and `has_value` false. An empty `feed_title` stays in the play and
   is absent in the payload.
7. Input that is not JSON, an empty input, `[]` and `{"data":[]}` give none, with no panic.

## Acceptance criteria

Mechanical. The test or the runner that proves each criterion is in brackets.

1. Each step gives the exact expected value of each case of `track-value-cases.json` [`api/tests/boost_cases.rs`, and
   the Swift and Kotlin boost runners].
2. Each of the 5 iPhone tests has a case with its test name as `source`. [`api/tests/boost_cases.rs` counts the
   cases with `TrackValuePlayTests` (3) or `MusicIndexAPITests` (2) in `source`.]
3. No input of the cases makes a panic [the same tests, with the inputs of case item 7].
4. The read does not decode `payment_routes` a second time: the module uses `payable_destination` and
   `on_demand_payload` of musicindex-relay-client [the final review of the diff].
5. The API crate has no new dependency [`cargo tree -p musicindex-api -e normal` shows no new crate].
6. The commit gate passes: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace`, `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`.

Visual: none. The task has no screen.

## AGENTS.md

In the paragraph of the module `boost`, add one sentence. The sentence says that the module gives the URL and the
decode of the value read of an on-demand track (Rainbrook ADR 0047 §The value of an on-demand item). Name no plan step.

## Rules For The Delegate

- Read `/home/citizen/.agents/skills/asd-ste100/SKILL.md`. Write each doc comment and each new line of `AGENTS.md`
  in Simplified Technical English.
- Do not commit. Leave the change in the working tree. The main session reads the diff, runs the gate and commits.
- Put each scratch file in `target/` of this repository, not in `/tmp`. Delete each scratch file at the end.
- Do not change a file outside the list in "Files", except `Cargo.lock` if a build changes it, and
  `api/src/boost/stored.rs` and `api/src/boost/history.rs` for the move of the JSON helpers. Do not change another
  repository. Do not touch the folder `.claude/`.
- Run each command with `set -o pipefail`, and do not pipe a gate command into `tail` without it:
  `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
  `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh`. Report the result of each command.
- If a rule of this file is not clear, stop and report. Do not make an architecture choice.

## Result Of The Review Of 2026-12-13

The Astra review found three differences from Swift. The main session examined each with the Swift 6.4.3 compiler
of this machine. Swift gives a different result for each of the three inputs.

1. A UTF-8 byte order mark before the JSON text: Swift reads the answer. The crate now removes the mark before the
   read. The unit test `reads_bytes_after_a_byte_order_mark` covers it.
2. A route with a duplicate key, for example two `address` keys: Swift keeps the first value, and `serde_json` keeps
   the last value.
3. A split out of the range of `f64`, for example `1e400`: Swift gives no split for that route and keeps the other
   routes. `serde_json` stops the read, and the result is none.

Main session choice: items 2 and 3 are out of scope. Stophammer writes the answer with `serde_json`, which writes no
duplicate key and no number out of the range of `f64`. The orchestrator can change this choice.

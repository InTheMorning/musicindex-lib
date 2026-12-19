# Relay Task 007: A Document Read Result And The Backoff Through The Binding

Owner: musicindex ADR 0150 R-LIVEORDER-1 items 4 and 5, and the orchestrator addition of 2026-12-19 (`Ended`)
(`~/build/musicindex/docs/adr/0150-a-client-tries-each-media-source-and-each-live-value-in-order.md`, the revision
of 2026-12-19 in the working tree of that repository). The form of the code is musicindex ADR 0121: no network
call, no clock and no panic. The backoff values are Rainbrook ADR 0008 and Rainbrook ADR 0032 item 6.

Source: a message from the orchestrator session on 2026-12-19.

Status: done.

## Goal

The crate decides what a document read gives, and how long the app waits before the next read. The app does not
write the 404 rule or the backoff values again. A relay stop and a document with no event change the live value at
once. The end that completes the set of values starts a wait. A failed read counts as one failure.

## Rules For The Delegate

- Read `/home/citizen/.agents/skills/asd-ste100/SKILL.md` and write each doc comment and each case text in STE.
- Do not commit. Leave the change in the working tree.
- Change only the files in "Files". Do not change `AGENTS.md`, `feed/`, `api/` or the feed runners.
- Use `CARGO_BUILD_JOBS=4` for each cargo, Swift and Kotlin build. Do not set `CARGO_TARGET_DIR`. Build one thing
  at a time.
- Put temporary files in `$TMPDIR` and delete them at the end. `/tmp` is a RAM disk. Use `target/` for build output.
- If a step below is not possible as written, stop that step and report it. Do not select a different design.

## Files

- Read: the ADR above, `relay-client/src/live_item.rs`, `relay-client/src/event_stream.rs`, `ffi/src/relay.rs`,
  `relay-client/tests/relay_cases.rs`, `relay-client/cases/live-item-cases.json`.
- Change: `relay-client/src/live_item.rs`, `relay-client/src/event_stream.rs`, `ffi/src/relay.rs`,
  `relay-client/tests/relay_cases.rs`, `relay-client/cases/live-item-cases.json`, `ffi/tests/swift/relay/main.swift`
  and `ffi/tests/kotlin/relay/RelayCases.kt`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Document read | extend | relay-client/src/live_item.rs | `resolve_live_item_document` holds the 404 rule. The new read result moves the rule there, and the old function uses it. |
| Backoff values | extend | relay-client/src/event_stream.rs | `BACKOFF_SECONDS` stays the only list. A function gives one value from it. |
| Live value order | extend | relay-client/src/live_item.rs | `LiveValueRotation`, `LiveValueInput` and `LiveValueChange` get the `Ended` input and the wait. |
| Relay binding | extend | ffi/src/relay.rs | The binding exports the new result, the function and the new inputs. |
| Relay cases | extend | relay-client/cases/live-item-cases.json | The current sections `resolves` and `rotations` get the new cases. |

## Design

### 1. The document read result (`relay-client/src/live_item.rs`)

1. Add `pub enum LiveDocumentResult { Event(LiveItemEvent), NoEvent, Failed }`.
2. Add `pub fn read_live_document(status: u16, body: &[u8], document_url: &str) -> LiveDocumentResult`:
   - Status 404 with the JSON body field `"error": "event_not_found"` gives `NoEvent`.
   - Status 200 with a document that `parse_live_item_document` reads and `live_item_event` gives an event from
     gives `Event`.
   - Each other result gives `Failed`. This includes a 200 with a body that the crate cannot read.
3. `resolve_live_item_document` calls `read_live_document`. `Event` gives the event, `NoEvent` gives `None`, and
   `Failed` gives `fallback`. Do not keep a second copy of the 404 rule. The current cases of the section
   `resolves` keep their expected values.

### 2. The backoff (`relay-client/src/event_stream.rs`)

1. Add `pub fn backoff_seconds(attempt: u32) -> u32`. It gives `BACKOFF_SECONDS[attempt]`, and the last value for
   each attempt after the last index. Attempt 0 is the first retry. Use `.get()` and `.last()`, with no index that
   can panic.
2. Each place in the crate that reads `BACKOFF_SECONDS` by index uses the function, if the result stays the same.

### 3. The live value order

Main session choice: one input `Ended` for the two causes, as the orchestrator asked on 2026-12-19. The apps found
the gap ("Gap C" in Rainbrook).

1. `LiveValueInput` gets the value `Ended`. The app gives it for a document read that gave `NoEvent`, and for a relay
   stop with `NotFound` (404) or `NotReserved` (409).
2. `LiveValueRotation` gets a count of the `Ended` inputs after the last `Connected`. `Connected` sets this count to
   0.
3. `LiveValueRotation::step` with `Ended` moves to the next value at once and sets the failure count to 0. With one
   value, the index stays 0 and `changed` is false. With no values, nothing changes.
4. `LiveValueChange` gets `wait_seconds: u32`. It is the time that the app waits before it connects to the new
   current value:
   - It is 0 while the `Ended` count after the last `Connected` is less than the number of values.
   - From that count, it is `backoff_seconds(count - value_count)`: 1, 2, 4, 8, 16, then 30 seconds (Rainbrook ADR
     0032 item 6). Thus the end that completes the set waits, and the app does not read the first value again with
     no wait.
   - Orchestrator correction of 2026-12-19: Rainbrook for Android uses the same rule.
   - Each other input gives 0.
5. `ConnectionFailed` keeps its current rule. A `Failed` document read is one `ConnectionFailed`. Write this in the
   doc comment of `LiveDocumentResult::Failed`.
6. Add a function that gives `Some(LiveValueInput::Ended)` for `EventStreamStopReason::NotFound` and `NotReserved`,
   and `None` for `Requested`.

### 4. Binding (`ffi/src/relay.rs`)

1. A binding enum `LiveDocumentResult` with `Event { event }`, `NoEvent` and `Failed`, with the current binding
   event type.
2. The binding functions `read_live_document(status, body, document_url)` and `backoff_seconds(attempt)`.
3. The binding `LiveValueInput` gets `Ended`, and the binding `LiveValueChange` gets `wait_seconds`. The binding
   exports the function of section 3 step 6.

### 5. Cases (`relay-client/cases/live-item-cases.json`)

1. A new section `reads`: a 404 with `event_not_found` gives `noEvent`. A 404 with a different body gives `failed`.
   A 500 gives `failed`. A 200 with a good document gives `event`. A 200 with a bad body gives `failed`.
2. A new section `backoffs`: attempts 0, 1, 5, 6 and 100 give 1, 2, 30, 30 and 30.
3. The section `rotations` gets a `waitSeconds` value for each step, and these cases. Each step of section 3 has
   one case or more:
   - Three values: `ended` moves to 1 at once with wait 0.
   - Two `connectionFailed`, then `ended`, moves to 1. The next two `connectionFailed` do not move.
   - Three values: `ended` four times gives the index 1, 2, 0 and 1, with wait 0, 0, 1 and 2.
   - Three values: `ended` four times, then `connected`, then `ended` gives wait 0 again.
   - One value: `ended` three times keeps 0 with `changed` false, with wait 1, 2 and 4.
   - No values: `ended` gives `None`.
4. A new section `stops`: `notFound` and `notReserved` give `ended`, and `requested` gives nothing.
5. The Rust, Swift and Kotlin runners read the new sections and the new inputs.

## Acceptance criteria

Mechanical:

1. The cases of section 5 exist, and the Rust, Swift and Kotlin runners pass them.
2. `relay-client/src/live_item.rs` has one 404 `event_not_found` test, in `read_live_document`.
3. `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and
   `cargo test --workspace` pass.
4. `bash ffi/tests/swift/run.sh` and `bash ffi/tests/kotlin/run.sh` pass.

Visual: none.

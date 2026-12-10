# Task 016: Read The Tracks Of A Feed Page In Groups

Owner: musicindex ADR 0125 R-API-1, R-API-3 and R-VIEW-3, and stophammer ADR 0127 for the route. The request is
from the orchestrator session on 2026-12-10, in
`musicindex-research/research_notes/performance/batch-track-read-lib-brief.md` (c773bab).

`FeedPage` sends one request for each different track, one after the other. A playlist of 2,086 items took 35 s.

## Goal

A release page and a public playlist page read their tracks in groups of 100 through `POST /v1/track-batch`, when
the node has the capability `track_batch`. Without the capability, the requests stay the same as before.

## Files

- Read: `AGENTS.md`, `api/src/feed_page.rs`, `api/src/request.rs`, `api/src/node_options.rs`,
  `api-codegen/src/lib.rs`, `ffi/src/api.rs`, `ffi/src/library.rs`, `api/src/library/mod.rs` and the runners below.
- Change: `api/openapi/openapi.json`, `api-codegen/src/lib.rs`, `api/src/generated.rs` (generated),
  `api/src/request.rs`, `api/src/node_options.rs`, `api/src/feed_page.rs`, `api/src/library/mod.rs`,
  `ffi/src/api.rs`, `ffi/src/library.rs`, `api/cases/feed-page-cases.json`, `api/cases/node-options-cases.json`,
  `api/tests/common/mod.rs`, `api/tests/feed_page_cases.rs`, `api/tests/node_options_cases.rs`,
  `ffi/tests/swift/api/main.swift`, `ffi/tests/swift/library/main.swift`, `ffi/tests/kotlin/api/ApiCases.kt` and
  `ffi/tests/kotlin/library/LibraryCases.kt`.
- A different file that does not compile after the new field of `Send` can change for that reason only.
- The main session changes `AGENTS.md` and this file. Do not change a file in a different repository.
- Do not commit. Write prose and comments with `/home/citizen/.agents/skills/asd-ste100/SKILL.md`.

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Feed page model | extend | api/src/feed_page.rs | It owns the sequence of the track requests. |
| Request state and 429 pause | extend | api/src/request.rs | It owns `ListEffect`, the pause and the request IDs. |
| Node options | extend | api/src/node_options.rs | It reads the other capabilities. |
| Type generator | extend | api-codegen/src/lib.rs | It names the inline response types. It reads only GET operations now. |
| Feed page cases | extend | api/cases/feed-page-cases.json | It holds the events and the expected effects. |
| Node options cases | extend | api/cases/node-options-cases.json | It holds one case for each capability. |
| UniFFI binding | extend | ffi/src/api.rs | It holds the binding forms of `ListEffect`, `NodeOptions` and `FeedPageEvent`. |

## Design

### Types

1. `api/openapi/openapi.json` is the text of `docs/openapi.json` at stophammer
   `34ab2e3`. Get it with `git -C ~/build/stophammer show 34ab2e3:docs/openapi.json`. `STOPHAMMER_REVISION` gets the
   full hash. `INLINE_RESPONSES` names the method of each operation, and it gets
   `POST /v1/track-batch` as `TrackBatchPage`. Run `cargo run -p musicindex-api-codegen`.
2. `ListEffect::Send` gets the field `body: Option<String>`. With `None`, the app sends `GET url`. With a text, the app
   sends `POST url` with that text and `Content-Type: application/json`. The binding has the same field.
3. `LibraryEffect::Send` does not change. The Library models send only GET requests. `route_effects` ignores the body
   field with a comment that gives this reason.
4. `NodeOptions` gets `track_batch: bool`, from `track_batch` in `capabilities`. The binding has the same field.
   `ffi/src/api.rs` gets `From<NodeOptions> for api::NodeOptions`, and `ffi/src/library.rs` uses it.
5. `FeedPageEvent::NodeOptions { options: NodeOptions }` gives the node options to the model, as
   `LibraryEvent::NodeOptions` does. `FeedPage::new` does not change. Before the event, the model has the default
   options, with no groups. The options stay after `Closed` and for each subsequent `Open`.
   The event changes only subsequent requests. An open request continues, and its answer is read in the form of the
   request that was sent.

### Requests

6. The model uses a group when the options have `track_batch`, the page has no selected track, and the page has no
   refused group (item 10). A group has the next 100 keys that have no answer, or fewer at the end. The keys are the
   different pairs in feed sequence, as now. The body is the generated `TrackBatchRequest`. The URL has no query,
   because the single request has no `include`.
7. `Requests::send` gets the body through one shared function. Do not make a copy of `send`.

### Answers To A Group

8. Status 200: entry `n` of `data` is the answer for pair `n` of the group. A null `track` gives the "not indexed"
   row. `superseded_by` has no effect. If the count or a pair is different from the request, the body is not readable
   (item 11).
9. Status 429: the pause of `Requests`, then the same group.
10. Another 4xx status: the page uses the single route for each track with no answer, until a different page opens.
11. A different status, no connection, or a body that is not readable: the page state is `Failed` with
    `UNAVAILABLE_TEXT`. The rows with no answer stay pending. The loaded rows stay.
    `FeedPageEvent::Open` for the same page sends the same group again.
12. A single request with status 404 gives a row without a track, and then the next track follows. Each other
    failure, with the exception of 429, follows the rule of item 11 for that track. [Api task 018](api-task-018.md)
    changed this item. Before that task, each failure gave a row without a track.

## Acceptance Criteria

Mechanical:

1. L1: a Rust test opens a playlist with 250 different tracks and `track_batch`. The model sends 3 track requests,
   with 100, 100 and 50 pairs in feed sequence. The rows of a group are not pending after its answer.
2. L2: no existing case in `api/cases/feed-page-cases.json` changes its events, effects or views. The same 250 tracks
   without `track_batch` give 250 GET requests with no body.
3. L3: the two final views of the 250 tracks are equal.
4. L4: a case gives a group with one null `track`. Its row is "not indexed", and the other rows are correct.
5. L5: a case gives 429 to a group, then a wake effect, then the clock, then the same group.
6. L6: cases give 503, no connection, a body that is not JSON, a short `data` list and a wrong pair. Each one gives
   the state "failed" and pending rows. `Open` sends the same group. A Rust test fails the second group of the 250
   tracks, and the first 100 rows stay loaded.
7. L7: cases give 400 and 404 to a group. Single requests follow for the tracks with no answer.
8. L8: a case closes the page during a group, and the late answer has no effect. A Rust test pauses the app during
   the first group of the 250 tracks. Its answer gives no request, and "app resumed" sends the second group.
9. A case with one selected track and `track_batch` sends the single request.
10. A case gives the node options event while a single request is open. The answer is read as a single answer, and the
    remaining tracks go in a group.
11. The node options cases compare `track_batch` in Rust, Swift and Kotlin. One case has the capability.
12. L9: the Rust tests, `ffi/tests/swift/run.sh` and `ffi/tests/kotlin/run.sh` compare the method and the body.
    A case effect has the key `body` only for a POST request, with the body as a JSON object. The gate of
    `project-baseline` passes in `api/`, `api-codegen/` and `ffi/`.

Visual: none.

## Checks

- In `api/`, `api-codegen/` and `ffi/`: `cargo fmt -- --check`, `cargo clippy --all-targets -q -- -D warnings` and
  `cargo test -q`.
- `cargo build --workspace --all-targets`, `bash ffi/tests/swift/run.sh` and `bash ffi/tests/kotlin/run.sh`.

## Result

ChatGPT Sol wrote the change, and ChatGPT Astra reviewed it with no correctness defect. The main session read the
diff, used the `page!` macro for the batch page and gave the group limit a name.

Two tests are in Rust only: the 250 tracks, and the app pause between two groups. A case file with these rows is too
large. The case file has the other conditions for the three languages.

Main session choices, open for the operator:

1. The node options come as an event, not in `FeedPage::new`. Thus a page that opens before the capabilities answer
   can use groups later.
2. After a refused group, the page uses single requests until a different page opens.
3. An answer with a wrong count or pair is a failed request, and it does not change a row.

# Live Push Task 003: The Registration Steps

Owner: musicindex ADR 0172 R-PUSH-2 item 6, R-PUSH-4 items 3, 4 and 7, R-PUSH-5, R-PUSH-7 items 13 and 14, R-PUSH-9 and
R-PUSH-10. The contract is R-PUSH-10. Do not add a field, a route or a status to it.

## Goal

One step function makes, confirms, renews and deletes the registration of the phone. The app sends each request, keeps
the stored text in its secure store, and gives each event. The crate has no network call and no timer.

## Files to read

- `/home/citizen/.agents/skills/asd-ste100/SKILL.md` for each comment and text
- `/home/citizen/build/musicindex/docs/adr/0172-a-node-service-sends-the-live-now-push.md`, the full record
- `api/src/push.rs`, `api/src/paging.rs`, `api/src/request.rs`, `feed/src` (the use of `sha2`), `nwc/src/uri.rs` (the
  `Debug` form that hides a secret)
- `ffi/src/push.rs`, `ffi/src/station.rs` and the runners for `push-cases.json`

## Base components

| Component | Status | Location | Reason |
| --- | --- | --- | --- |
| Notified feeds | reuse | api/src/push.rs | `PushView.notified_feeds` has the sequence for the limit. |
| `Retry-After` | reuse | api/src/paging.rs | `retry_after_secs`. |
| Hash | reuse | feed/Cargo.toml | `sha2` is in the lock file. Add it to `api/Cargo.toml` with the same version. |
| Registration steps | new | api/src/push_registration.rs | Searched `api/src/request.rs`. `Requests` pages one GET list and has no method, no bearer header and no stored state. |

## API

```rust
pub enum PushPlatform { Apple { bundle_id: String }, Android }

pub enum DeviceAddress {
    Apns { token: String, sandbox: bool },
    WebPush { endpoint: String, p256dh: String, auth: String },
}

pub struct PushTarget {
    /// `Services.push`.
    pub base: Option<String>,
    pub address: Option<DeviceAddress>,
    /// The GUIDs of `PushView.notified_feeds`, in sequence.
    pub feed_guids: Vec<String>,
    /// `PushView.feeds_known`.
    pub feeds_known: bool,
}

pub enum PushRegistrationEvent {
    /// The app opened. It permits one more try of each request that failed.
    Start { now_ms: u64, unix_secs: i64 },
    Target { target: PushTarget, now_ms: u64, unix_secs: i64 },
    /// The code message of `push_message`.
    Code { id: String, code: String, now_ms: u64, unix_secs: i64 },
    Response { request: u64, status: u16, retry_after: Option<String>, body: Vec<u8>, now_ms: u64, unix_secs: i64 },
    NetworkFailed { request: u64, now_ms: u64, unix_secs: i64 },
    Clock { now_ms: u64, unix_secs: i64 },
}

pub enum PushMethod { Get, Post, Put, Delete }

pub enum PushRegistrationEffect {
    /// With a body, set `Content-Type: application/json`. With a bearer, set `Authorization: Bearer`. Follow no redirect.
    Send { request: u64, method: PushMethod, url: String, body: Option<String>, bearer: Option<String> },
    WakeAt { at_ms: u64 },
    /// Writes the text in the Keychain or with a Keystore key, not in a backup. `None` removes it.
    Save { json: Option<String> },
}

pub enum PushRegistrationState { Off, NeedsAddress, Waiting, On, Failed }

pub struct PushRegistrationView {
    /// The value for `PushInputs.node_has_push`.
    pub node_has_push: bool,
    /// The key for the UnifiedPush library.
    pub vapid_key: Option<String>,
    pub state: PushRegistrationState,
    pub max_feeds: Option<u32>,
    /// The number of notified feeds above the limit. The app tells the person when it is not zero.
    pub left_out: u32,
}

impl PushRegistration {
    pub fn new(platform: PushPlatform) -> Self;
    pub fn read(platform: PushPlatform, json: &str) -> Result<Self, PushReadError>;
    pub fn update(&mut self, event: PushRegistrationEvent) -> Vec<PushRegistrationEffect>;
    pub fn view(&self) -> PushRegistrationView;
}

pub enum PushMessage {
    Code { id: String, code: String },
    Live { feed_guid: String, live_item_guid: Option<String>, feed_title: String, live_item_title: String },
}
pub fn push_message(bytes: &[u8]) -> Option<PushMessage>;
```

`push_message` reads the Web Push text or the full APNs payload as JSON. It ignores unknown fields, and it gives `None` for an
unknown type, a missing field or invalid JSON. Only `live_item_guid` can be absent or null.
The two titles can be empty texts, and the function gives them as they are.

## Stored text

The JSON keeps only these values:

- the key answer: base, `vapid_key`, `max_feeds`, `apns_topic` and the read time in Unix seconds
- the registration: base, ID, secret, `waits_for_code`, the digest of the last accepted body, and the Unix time of the
  last good request
- the digest of a refused body, with its base
- the delete requests that wait: base, ID, secret and the Unix time of the first try

A digest is the SHA-256 of the address and the sorted GUIDs that the body has. The stored text has no GUID and no device
address. `Debug` of each type hides the secret, the bearer, the code, the device address and the stored text.
`Save` comes before each `Send` of the same step, and only when the text changes. When nothing is left to keep, it is `None`.

## Rules

General:

1. No request starts before the first `Start` and the first `Target`. A maximum of one request is open. A response with an unknown
   request number does nothing. A response always applies to the base and the registration of its request, also when the
   target changed during the request.
2. The effective base is `base`. On `Apple`, it is `None` when the key answer has no `apns_topic` or a different one.
3. The body has the first `max_feeds` GUIDs of the target, with no duplicate. The crate leaves out an empty GUID and a
   private key (`is_private_key`), as one more protection.
4. After a 429, no request starts before `Retry-After` ends. One `WakeAt` gives that time. Then the crate sends the request
   for the target of that time.
5. After no answer or a status that no rule names, that request waits for the next `Start`. `Start` removes the 429 wait
   only when its time ended. A change of the target does not cause a new try of a failed request. A failed registration
   request does not stop a delete request, and a failed delete does not stop a registration request.

   A failed `PUT` also removes the stored digest, because the node can have the new list. Thus the next `Start` sends the
   present list, also when it is the earlier one. A failed `POST` or `PUT` does not stop `confirm`.

Key:

6. The crate reads the key before a `POST` or a `PUT` when it has no key answer for the base, or when the answer is more
   than one day old. On `Apple`, it also reads the key when the base is set and no feed is notified, because
   the app must know if it shows the bells. On `Android`, it reads the key only when the target has a feed. With a feed and no
   address, it reads a key that is more than one day old again, because the address needs the present key. A key answer
   with a missing `vapid_key` or a `max_feeds` below 1 is a failure. A failed read keeps the earlier answer of the same
   base, and the crate then uses that answer.
7. `node_has_push`: on `Android`, `true` when the base is set. On `Apple`, `true` when the effective base is set and the key
   answer of that base is known.

Registration:

8. With an effective base, an address, a feed and no registration, the crate sends the `POST`. After 201, it stores the ID and the
   secret with `waits_for_code`.
9. With a registration at the effective base and at least one feed, the crate sends the `PUT` in each of these conditions:
   - the digest is different from the last accepted digest
   - the last good request is more than 7 days old
   - a `Start` occurs while the registration waits for a code
   With no address, it sends no `POST` and no `PUT`.
10. A 200 answer of the `PUT` sets `waits_for_code` from `confirm`. A 201, 200 or 204 answer sets the time of the last good
    request. A 201 or 200 answer sets the digest from the body of the request. An answer that the crate cannot read is a
    failure as in item 5.
11. The crate keeps a code only when a `POST` or a `PUT` is open or the registration waits for a code. It keeps a maximum of
    4 codes, and drops the oldest first. When the registration waits for a code, no request is open and a
    kept code has its ID, the crate sends `confirm` with the newest code of that ID. It ignores the other codes.
    `{"confirm":false}` and a 204 of `confirm` drop the codes. The stored text never has a code.
12. A 404 for `PUT` or `confirm` removes the registration, and the crate then sends a `POST`.
    A 409 for `confirm` drops the code and each older code, and the crate sends the `PUT` again.
    A 422 for `POST` or `PUT` makes the key answer old, so the crate reads the key again and then sends the shorter list.
    When this key read fails, the earlier answer does not permit a `POST` or a `PUT`, although item 6 permits it in other
    conditions. The registration request then waits for the next `Start`, and that `Start` reads the key first.
    The earlier answer stays for `node_has_push` and `vapid_key`. The stored text does not keep this condition. Thus a
    restart can send the body one more time and get the 422 again.
    When the new key answer does not make the list of the refused body shorter, the crate sends no repeat. The registration
    request then also waits for the next `Start`. A changed target does not end that wait.
    That `Start` sends the request for the present target with no key read, because the node can permit the list by then.
    After one `Start`, each of these three repeats occurs a maximum of 3 times. After that, the request waits for the next `Start`.
13. A 400 or a 413 for `POST` or `PUT` stores the digest as refused. The crate does not send the same body to the same base again. A
    different digest is permitted. A 400 or a 413 for `confirm` drops the code and each older
    code, and is a failure as in item 5.

Delete:

14. The registration moves to the delete requests when the effective base is different from its base, or when no feed is notified
    and `feeds_known` is `true`. With no feed and `feeds_known` `false`, the registration stays and no request starts for it.
    The move occurs at the event, also when a request is open. The delete request waits.
    When the key of the base is not known on `Apple`, a registration at that base stays.
15. A delete request goes before the key, the `POST` and the `PUT`. Thus the crate deletes at the old node first and then registers at
    the new node. When that delete fails, the registration continues.
16. A 2xx, a 404 or a 410 for the delete removes it from the list. A 429 waits as in item 4. Each other result keeps it for the next
    `Start`. The crate drops a delete request 90 days after its first try.
17. When the last feed goes away while a `POST` is open, the 201 answer stores the registration, and the crate then deletes it.

State of the view: `Off` with no effective base or no feed. `NeedsAddress` with a feed and no address, when the key is known.
`On` when a confirmed registration at the base exists, also when a renewal failed. `Failed` when the registration does not
exist or is not confirmed and its request waits for the next `Start` or is refused. `Waiting` in each other condition.
`left_out` is 0 when the limit is not known.

## Binding

`ffi/src/push.rs` gives the same types, the object `PushRegistration` and the function `push_message`. A binding changes only
types. Its `Debug` forms hide the same values.

## Cases

`api/cases/push-registration-cases.json`, a new file. The Rust test and the Swift and Kotlin runners run each case. A case has the
platform, an optional stored text, and steps. Each step has an event, the exact effects in sequence and an optional view.
Compare a body and a stored text as JSON values. Cover each rule, and at least these conditions:

- first registration on each platform, with the code before and after the 201 answer, and with a code for a different ID
- an APNs topic that is absent, different and equal
- a feed change before the confirmation, during a `POST` and during a `PUT`
- a renewal after 7 days and no renewal at exactly 7 days
- a new device address, with the code, and with a restart before the code
- each status of R-PUSH-10 item 8 for each request, and the limit of 3 repeats
- a list above `max_feeds`, the 422 answer with a lower limit, the 422 answer with the same limit,
  and the 422 answer with a key read that fails
- the last feed goes away, with `feeds_known` `true` and `false`, and during a `POST`
- a change of the node, with a good and with a failed delete, and a response of the old node after the change
- a delete that fails, a restart, the next try, and the end after 90 days
- a private GUID in the target
- a Rust test that no `Debug` text has a secret, a code, a token, an endpoint or a stored text
- `push_message`: each form, an APNs payload with `aps`, an unknown type, an absent `live_item_guid`, an empty
  `live_item_title`, an empty `feed_title`, and the two titles empty
- a 503 answer to the `POST` and to the `PUT`, and the next try after `Start`

The main session compared these rules with R-PUSH-10 and selected these readings:

- "Sends the request again" after a 429 means the same action for the present target. When the target has a different node,
  the wait of the old node also stops each request to the new node until its end.
- "At its next start" means the event `Start`. A changed target does not start a failed request before that event.
- "Sends a shorter list" after a 422 applies only when the new limit permits it.

Do the full task. Do not stop because of a gap or a possible conflict in the rules. Where a rule of this file is clear, obey
it. For a gap, use the behavior that sends the fewest requests and keeps the most state. At the end of the report, give a list
of each gap and each possible conflict, with the selected behavior. The main session examines that list.

## Checks

All criteria are mechanical. Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and
`cargo test -p musicindex-api -p musicindex-ffi`, with `CARGO_BUILD_JOBS=4`. Do not run the Swift and Kotlin scripts. The
main session runs them.

- Do not commit. Do not change `docs/tasks/`, `.claude/`, `AGENTS.md` or a different repository.
- Put temporary files of more than 100 MB in `target/`.
- Do not change the text of a present case. If a third-party notices test fails because of the lock file, run its update command.

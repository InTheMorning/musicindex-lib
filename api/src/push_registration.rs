//! Gives the steps for live push registration (musicindex ADR 0172 R-PUSH-10).
//!
//! The app sends the requests, supplies the clock, and keeps the saved text in secure storage.

pub use crate::push::PushReadError;
use crate::{paging::retry_after_secs, push::valid_guid};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt,
};

const DAY: i64 = 86_400;
const MAX_REPEATS: u8 = 3;
const KEY_PATH: &str = "/v1/push/key";
const REGISTRATIONS_PATH: &str = "/v1/push/registrations";

/// The platform of the app.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PushPlatform {
    Apple { bundle_id: String },
    Android,
}

/// The address of the phone.
#[derive(Clone, Eq, PartialEq)]
pub enum DeviceAddress {
    Apns {
        token: String,
        sandbox: bool,
    },
    WebPush {
        endpoint: String,
        p256dh: String,
        auth: String,
    },
}

/// The current node, device address and notified feeds.
#[derive(Clone, Eq, PartialEq)]
pub struct PushTarget {
    /// The value of `Services.push`.
    pub base: Option<String>,
    pub address: Option<DeviceAddress>,
    /// The GUIDs of `PushView.notified_feeds`, in sequence.
    pub feed_guids: Vec<String>,
    /// The value of `PushView.feeds_known`.
    pub feeds_known: bool,
}

/// An event from the app.
#[derive(Clone, Eq, PartialEq)]
pub enum PushRegistrationEvent {
    /// Applies the supplied target before it permits a retry.
    ///
    /// With `None`, the view uses the last target.
    /// The model waits for a target before it sends HTTP requests or queues a delete.
    Start {
        target: Option<PushTarget>,
        now_ms: u64,
        unix_secs: i64,
    },
    Target {
        target: PushTarget,
        now_ms: u64,
        unix_secs: i64,
    },
    /// The code message from `push_message`.
    Code {
        id: String,
        code: String,
        now_ms: u64,
        unix_secs: i64,
    },
    Response {
        request: u64,
        status: u16,
        retry_after: Option<String>,
        body: Vec<u8>,
        now_ms: u64,
        unix_secs: i64,
    },
    NetworkFailed {
        request: u64,
        now_ms: u64,
        unix_secs: i64,
    },
    Clock {
        now_ms: u64,
        unix_secs: i64,
    },
}

impl PushRegistrationEvent {
    fn times(&self) -> (u64, i64) {
        match *self {
            Self::Start {
                now_ms, unix_secs, ..
            }
            | Self::Target {
                now_ms, unix_secs, ..
            }
            | Self::Code {
                now_ms, unix_secs, ..
            }
            | Self::Response {
                now_ms, unix_secs, ..
            }
            | Self::NetworkFailed {
                now_ms, unix_secs, ..
            }
            | Self::Clock { now_ms, unix_secs } => (now_ms, unix_secs),
        }
    }
}

/// The HTTP method of a registration request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PushMethod {
    Get,
    Post,
    Put,
    Delete,
}

/// A step for the app.
#[derive(Clone, Eq, PartialEq)]
pub enum PushRegistrationEffect {
    /// Set `Content-Type: application/json` for a body.
    /// Set `Authorization: Bearer <token>` when the effect gives a token.
    /// Disable redirects.
    Send {
        request: u64,
        method: PushMethod,
        url: String,
        body: Option<String>,
        bearer: Option<String>,
    },
    /// Give a clock event at or after this time.
    WakeAt { at_ms: u64 },
    /// Keep the text in the Keychain or with a Keystore key. Keep the text out of backups.
    /// Remove the text when the value is `None`.
    Save { json: Option<String> },
}

/// The state of the registration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PushRegistrationState {
    Off,
    NeedsAddress,
    Waiting,
    On,
    Failed,
}

/// The registration state for the app.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PushRegistrationView {
    /// The value for `PushInputs.node_has_push`.
    pub node_has_push: bool,
    /// The key for the `UnifiedPush` library.
    pub vapid_key: Option<String>,
    pub state: PushRegistrationState,
    pub max_feeds: Option<u32>,
    /// The number of notified feeds above the limit.
    /// The app tells the person when this value is more than zero.
    pub left_out: u32,
}

/// A message from the push service.
#[derive(Clone, Eq, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PushMessage {
    Code {
        id: String,
        code: String,
    },
    Live {
        feed_guid: String,
        live_item_guid: Option<String>,
        feed_title: String,
        live_item_title: String,
    },
}

/// Reads the JSON of a Web Push message or an APNs payload.
#[must_use]
pub fn push_message(bytes: &[u8]) -> Option<PushMessage> {
    serde_json::from_slice(bytes).ok()
}

#[derive(Default, Eq, PartialEq, Serialize, Deserialize)]
struct Stored {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    key: Option<SavedKey>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    registration: Option<Registration>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    refused: Option<Refused>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    deletes: Vec<PendingDelete>,
}

impl Stored {
    fn json(&self) -> Option<String> {
        (self != &Self::default()).then(|| json(self))
    }
}

#[derive(Eq, PartialEq, Serialize, Deserialize)]
struct SavedKey {
    base: String,
    #[serde(flatten)]
    key: KeyAnswer,
    read_at: i64,
}

#[derive(Eq, PartialEq, Serialize, Deserialize)]
struct KeyAnswer {
    vapid_key: String,
    max_feeds: u32,
    apns_topic: Option<String>,
}

impl KeyAnswer {
    fn valid(&self) -> bool {
        !self.vapid_key.is_empty() && self.max_feeds > 0
    }
}

#[derive(Clone, Eq, Hash, PartialEq, Serialize, Deserialize)]
struct Credentials {
    base: String,
    id: String,
    secret: String,
}

impl Credentials {
    fn valid(&self) -> bool {
        let valid_text = |text: &str| {
            !text.is_empty()
                && text
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        };
        valid_text(&self.id) && valid_text(&self.secret)
    }
}

#[derive(Eq, PartialEq, Serialize, Deserialize)]
struct Registration {
    #[serde(flatten)]
    credentials: Credentials,
    waits_for_code: bool,
    digest: String,
    last_good: i64,
}

#[derive(Eq, PartialEq, Serialize, Deserialize)]
struct Refused {
    base: String,
    digest: String,
}

#[derive(Eq, PartialEq, Serialize, Deserialize)]
struct PendingDelete {
    #[serde(flatten)]
    credentials: Credentials,
    first_try: Option<i64>,
}

#[derive(Default)]
struct BaseWork {
    key_failed: bool,
    registration_failed: bool,
    confirm_failed: bool,
    put_reason: Option<PutReason>,
    refused_count: Option<usize>,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum PutReason {
    Start,
    Conflict,
    ShorterList,
}

#[derive(Default)]
struct Repeats {
    missing: u8,
    conflict: u8,
    limit: u8,
}

fn can_repeat(count: &mut u8) -> bool {
    if *count >= MAX_REPEATS {
        return false;
    }
    *count += 1;
    true
}

struct AddressedBody {
    digest: String,
    count: usize,
}

enum Action {
    Key,
    Post(AddressedBody),
    Put(Credentials, AddressedBody),
    Confirm(Credentials, String),
    Delete(Credentials),
}

struct InFlight {
    request: u64,
    base: String,
    action: Action,
}

struct Code {
    id: String,
    code: String,
}

/// The registration steps for one phone.
pub struct PushRegistration {
    platform: PushPlatform,
    started: bool,
    target_current: bool,
    target: Option<PushTarget>,
    stored: Stored,
    next_request: u64,
    in_flight: Option<InFlight>,
    paused_until: Option<u64>,
    codes: VecDeque<Code>,
    work: HashMap<String, BaseWork>,
    failed_deletes: HashSet<Credentials>,
    earlier_refusals: HashMap<String, HashSet<String>>,
    repeats: Repeats,
}

impl PushRegistration {
    /// Makes a registration model with no saved state.
    #[must_use]
    pub fn new(platform: PushPlatform) -> Self {
        Self {
            platform,
            started: false,
            target_current: false,
            target: None,
            stored: Stored::default(),
            next_request: 1,
            in_flight: None,
            paused_until: None,
            codes: VecDeque::new(),
            work: HashMap::new(),
            failed_deletes: HashSet::new(),
            earlier_refusals: HashMap::new(),
            repeats: Repeats::default(),
        }
    }

    /// Reads the registration model from secure storage.
    ///
    /// # Errors
    /// Returns an error if the stored text is unreadable or invalid.
    pub fn read(platform: PushPlatform, json: &str) -> Result<Self, PushReadError> {
        let stored: Stored = serde_json::from_str(json).map_err(|_| PushReadError)?;
        if stored.key.as_ref().is_some_and(|key| !key.key.valid())
            || stored
                .registration
                .as_ref()
                .is_some_and(|r| !r.credentials.valid())
            || stored.deletes.iter().any(|d| !d.credentials.valid())
        {
            return Err(PushReadError);
        }
        Ok(Self {
            stored,
            ..Self::new(platform)
        })
    }

    /// Applies one event and gives the actions in sequence.
    pub fn update(&mut self, event: PushRegistrationEvent) -> Vec<PushRegistrationEffect> {
        use PushRegistrationEvent as Event;

        if let Event::Response { request, .. } | Event::NetworkFailed { request, .. } = &event
            && self
                .in_flight
                .as_ref()
                .is_none_or(|flight| flight.request != *request)
        {
            return Vec::new();
        }

        let (now_ms, unix_secs) = event.times();
        let before = self.stored.json();
        let mut effects = Vec::new();
        match event {
            Event::Start { target, .. } => {
                if let Some(target) = target {
                    self.set_target(target);
                } else {
                    self.target_current = false;
                }
                self.start();
            }
            Event::Target { target, .. } => self.set_target(target),
            Event::Code { id, code, .. } => self.keep_code(id, code),
            Event::Response {
                status,
                retry_after,
                body,
                ..
            } => {
                if let Some(flight) = self.in_flight.take() {
                    if status == 429 {
                        let delay = retry_after_secs(retry_after.as_deref()).saturating_mul(1000);
                        let at_ms = now_ms.saturating_add(delay);
                        self.paused_until = Some(at_ms);
                        effects.push(PushRegistrationEffect::WakeAt { at_ms });
                        self.clear_unmatched_codes();
                    } else {
                        self.response(flight, status, &body, unix_secs);
                    }
                }
            }
            Event::NetworkFailed { .. } => {
                if let Some(flight) = self.in_flight.take() {
                    self.fail_action(flight.base, flight.action);
                }
            }
            Event::Clock { .. } => {}
        }

        if self.started {
            self.expire_deletes(unix_secs);
        }
        if self.started && self.target_current {
            // An open request does not delay this step, because a later target can hide the reason for the delete.
            self.queue_delete();
            if self.in_flight.is_none() {
                self.advance(now_ms, unix_secs, &mut effects);
            }
        }
        let after = self.stored.json();
        if before != after {
            effects.insert(0, PushRegistrationEffect::Save { json: after });
        }
        effects
    }

    /// Gives the current registration view.
    #[must_use]
    pub fn view(&self) -> PushRegistrationView {
        use PushRegistrationState as State;
        let mut view = PushRegistrationView {
            node_has_push: false,
            vapid_key: None,
            state: State::Off,
            max_feeds: None,
            left_out: 0,
        };
        let Some(target) = &self.target else {
            return view;
        };
        let Some(base) = self.effective_base(target) else {
            return view;
        };
        view.node_has_push = true;
        let key = self.key(base);
        if let Some(key) = key {
            view.vapid_key = Some(key.key.vapid_key.clone());
            view.max_feeds = Some(key.key.max_feeds);
            let count = u32::try_from(target.feed_guids.len()).unwrap_or(u32::MAX);
            view.left_out = count.saturating_sub(key.key.max_feeds);
        }
        view.state = if target.feed_guids.is_empty() {
            State::Off
        } else if target.address.is_none() && key.is_some() {
            State::NeedsAddress
        } else if self.registration(base).is_some_and(|r| !r.waits_for_code) {
            State::On
        } else if self
            .work
            .get(base)
            .is_some_and(|work| work.registration_failed || (work.key_failed && key.is_none()))
            || self.target_refused(target, base, key)
        {
            State::Failed
        } else {
            State::Waiting
        };
        view
    }

    fn key(&self, base: &str) -> Option<&SavedKey> {
        self.stored.key.as_ref().filter(|key| key.base == base)
    }

    fn effective_base<'a>(&self, target: &'a PushTarget) -> Option<&'a str> {
        let base = target.base.as_deref()?;
        match &self.platform {
            PushPlatform::Android => Some(base),
            PushPlatform::Apple { bundle_id } => self
                .key(base)
                .filter(|key| key.key.apns_topic.as_ref() == Some(bundle_id))
                .map(|_| base),
        }
    }

    fn registration(&self, base: &str) -> Option<&Registration> {
        self.stored
            .registration
            .as_ref()
            .filter(|r| r.credentials.base == base)
    }

    fn set_target(&mut self, mut target: PushTarget) {
        let mut seen = HashSet::new();
        target
            .feed_guids
            .retain(|guid| valid_guid(guid) && seen.insert(guid.clone()));
        self.target = Some(target);
        self.target_current = true;
    }

    fn start(&mut self) {
        self.started = true;
        self.failed_deletes.clear();
        self.repeats = Repeats::default();
        for work in self.work.values_mut() {
            work.key_failed = false;
            work.registration_failed = false;
            work.confirm_failed = false;
        }
        if let Some(r) = self
            .stored
            .registration
            .as_ref()
            .filter(|r| r.waits_for_code)
        {
            self.work
                .entry(r.credentials.base.clone())
                .or_default()
                .put_reason
                .get_or_insert(PutReason::Start);
        }
    }

    fn keep_code(&mut self, id: String, code: String) {
        let post_open = self
            .in_flight
            .as_ref()
            .is_some_and(|flight| matches!(flight.action, Action::Post(_)));
        let put_open = self
            .in_flight
            .as_ref()
            .is_some_and(|flight| matches!(&flight.action, Action::Put(c, _) if c.id == id));
        let waiting = self
            .stored
            .registration
            .as_ref()
            .is_some_and(|r| r.waits_for_code && r.credentials.id == id);
        if post_open || put_open || waiting {
            if self.codes.len() == 4 {
                self.codes.pop_front();
            }
            self.codes.push_back(Code { id, code });
        }
    }

    fn queue_delete(&mut self) {
        let (Some(target), Some(r)) = (&self.target, &self.stored.registration) else {
            return;
        };
        let base = &r.credentials.base;
        let unknown_apple_key = matches!(self.platform, PushPlatform::Apple { .. })
            && target.base.as_ref() == Some(base)
            && self.key(base).is_none();
        let base_changed = self.effective_base(target) != Some(base);
        if !unknown_apple_key
            && (base_changed || (target.feed_guids.is_empty() && target.feeds_known))
            && let Some(r) = self.stored.registration.take()
        {
            self.codes.clear();
            self.stored.deletes.push(PendingDelete {
                credentials: r.credentials,
                first_try: None,
            });
        }
    }

    fn expire_deletes(&mut self, unix_secs: i64) {
        self.stored.deletes.retain(|delete| {
            let expired = delete
                .first_try
                .is_some_and(|first| unix_secs.saturating_sub(first) >= 90 * DAY);
            if expired {
                self.failed_deletes.remove(&delete.credentials);
            }
            !expired
        });
    }

    fn advance(&mut self, now_ms: u64, unix_secs: i64, effects: &mut Vec<PushRegistrationEffect>) {
        if self.paused_until.is_some_and(|until| now_ms < until) {
            return;
        }
        self.paused_until = None;
        if let Some(delete) = self
            .stored
            .deletes
            .iter_mut()
            .find(|d| !self.failed_deletes.contains(&d.credentials))
        {
            delete.first_try.get_or_insert(unix_secs);
            let credentials = delete.credentials.clone();
            self.send(
                credentials.base.clone(),
                Action::Delete(credentials),
                None,
                effects,
            );
        } else if let Some((base, action, body)) = self.plan(unix_secs) {
            self.send(base, action, body, effects);
        }
    }

    fn plan(&self, unix_secs: i64) -> Option<(String, Action, Option<String>)> {
        let target = self.target.as_ref()?;
        let base = target.base.as_deref()?;
        let key = self.key(base);
        let work = self.work.get(base);
        let has_feeds = !target.feed_guids.is_empty();
        let registration_failed = work.is_some_and(|work| work.registration_failed);

        let limit_refresh = work.is_some_and(|work| work.refused_count.is_some())
            && has_feeds
            && target.address.is_some()
            && !registration_failed;
        if limit_refresh {
            return Some((base.to_owned(), Action::Key, None));
        }

        if has_feeds
            && !work.is_some_and(|work| work.confirm_failed)
            && !work.is_some_and(|work| work.put_reason == Some(PutReason::Conflict))
            && self.effective_base(target).is_some()
            && let Some(r) = self.registration(base).filter(|r| r.waits_for_code)
            && let Some(code) = self
                .codes
                .iter()
                .rev()
                .find(|code| code.id == r.credentials.id)
        {
            return Some((
                base.to_owned(),
                Action::Confirm(r.credentials.clone(), code.code.clone()),
                Some(json(&serde_json::json!({"code": code.code}))),
            ));
        }

        let write = key.and_then(|key| self.plan_write(target, base, key, unix_secs));
        let apple = matches!(self.platform, PushPlatform::Apple { .. });
        let read_key = (apple || has_feeds)
            && (key.is_none()
                || (key.is_some_and(|key| unix_secs.saturating_sub(key.read_at) > DAY)
                    && (write.is_some()
                        || (has_feeds && target.address.is_none())
                        || (apple && (!has_feeds || self.effective_base(target).is_none())))));
        if read_key && !work.is_some_and(|work| work.key_failed) {
            return Some((base.to_owned(), Action::Key, None));
        }
        self.effective_base(target)?;
        write.map(|(action, body)| (base.to_owned(), action, Some(body)))
    }

    fn plan_write(
        &self,
        target: &PushTarget,
        base: &str,
        key: &SavedKey,
        unix_secs: i64,
    ) -> Option<(Action, String)> {
        if target.feed_guids.is_empty()
            || self
                .work
                .get(base)
                .is_some_and(|work| work.registration_failed)
        {
            return None;
        }
        let address = target.address.as_ref()?;
        let feed_guids = limited_feeds(target, key);
        let body_digest = digest(address, feed_guids);
        if self.is_refused(base, &body_digest) {
            return None;
        }
        let body = AddressedBody {
            digest: body_digest,
            count: feed_guids.len(),
        };
        let action = if let Some(r) = self.registration(base) {
            let force = self
                .work
                .get(base)
                .is_some_and(|work| work.put_reason.is_some());
            if !force && r.digest == body.digest && unix_secs.saturating_sub(r.last_good) <= 7 * DAY
            {
                return None;
            }
            Action::Put(r.credentials.clone(), body)
        } else {
            Action::Post(body)
        };
        Some((action, json(&registration_body(address, feed_guids))))
    }

    fn is_refused(&self, base: &str, body_digest: &str) -> bool {
        self.stored
            .refused
            .as_ref()
            .is_some_and(|r| r.base == base && r.digest == body_digest)
            || self
                .earlier_refusals
                .get(base)
                .is_some_and(|digests| digests.contains(body_digest))
    }

    fn target_refused(&self, target: &PushTarget, base: &str, key: Option<&SavedKey>) -> bool {
        (self.stored.refused.as_ref().is_some_and(|r| r.base == base)
            || self.earlier_refusals.contains_key(base))
            && key
                .zip(target.address.as_ref())
                .is_some_and(|(key, address)| {
                    self.is_refused(base, &digest(address, limited_feeds(target, key)))
                })
    }

    fn send(
        &mut self,
        base: String,
        action: Action,
        body: Option<String>,
        effects: &mut Vec<PushRegistrationEffect>,
    ) {
        let (method, path, credentials) = match &action {
            Action::Key => (PushMethod::Get, KEY_PATH.to_owned(), None),
            Action::Post(_) => (PushMethod::Post, REGISTRATIONS_PATH.to_owned(), None),
            Action::Put(c, _) => (
                PushMethod::Put,
                format!("{REGISTRATIONS_PATH}/{}", c.id),
                Some(c),
            ),
            Action::Confirm(c, _) => (
                PushMethod::Post,
                format!("{REGISTRATIONS_PATH}/{}/confirm", c.id),
                Some(c),
            ),
            Action::Delete(c) => (
                PushMethod::Delete,
                format!("{REGISTRATIONS_PATH}/{}", c.id),
                Some(c),
            ),
        };
        let request = self.next_request;
        self.next_request = request.saturating_add(1);
        effects.push(PushRegistrationEffect::Send {
            request,
            method,
            url: format!("{}{path}", base.trim_end_matches('/')),
            body,
            bearer: credentials.map(|c| c.secret.clone()),
        });
        self.in_flight = Some(InFlight {
            request,
            base,
            action,
        });
    }

    fn response(&mut self, flight: InFlight, status: u16, body: &[u8], unix_secs: i64) {
        let InFlight { base, action, .. } = flight;
        match (action, status) {
            (Action::Key, 200) => {
                if let Ok(key) = serde_json::from_slice::<KeyAnswer>(body)
                    && key.valid()
                {
                    self.key_response(base, key, unix_secs);
                } else {
                    self.key_failed(base);
                }
            }
            (Action::Post(sent), 201) => self.post_response(base, sent, body, unix_secs),
            (Action::Put(credentials, sent), 200) => {
                self.put_response(credentials, sent, body, unix_secs);
            }
            (Action::Confirm(credentials, _), 204) => {
                if let Some(r) = self
                    .stored
                    .registration
                    .as_mut()
                    .filter(|r| r.credentials == credentials)
                {
                    r.last_good = unix_secs;
                    r.waits_for_code = false;
                }
                let work = self.work.entry(base).or_default();
                if work.put_reason == Some(PutReason::Start) {
                    work.put_reason = None;
                }
                self.codes.clear();
            }
            (Action::Put(credentials, _) | Action::Confirm(credentials, _), 404) => {
                self.stored
                    .registration
                    .take_if(|r| r.credentials == credentials);
                self.codes.clear();
                let work = self.work.entry(base).or_default();
                work.put_reason = None;
                work.registration_failed = !can_repeat(&mut self.repeats.missing);
            }
            (Action::Confirm(_, code), 409) => {
                self.drop_codes_to(&code);
                let work = self.work.entry(base).or_default();
                work.put_reason = Some(PutReason::Conflict);
                work.registration_failed = !can_repeat(&mut self.repeats.conflict);
            }
            (Action::Post(sent) | Action::Put(_, sent), 422) => {
                self.clear_unmatched_codes();
                let work = self.work.entry(base).or_default();
                work.put_reason.get_or_insert(PutReason::ShorterList);
                work.refused_count = Some(sent.count);
                work.registration_failed = !can_repeat(&mut self.repeats.limit);
            }
            (Action::Post(sent) | Action::Put(_, sent), 400 | 413) => {
                self.clear_unmatched_codes();
                if let Some(previous) = self.stored.refused.replace(Refused {
                    base,
                    digest: sent.digest,
                }) {
                    self.earlier_refusals
                        .entry(previous.base)
                        .or_default()
                        .insert(previous.digest);
                }
            }
            (Action::Confirm(c, code), 400 | 413) => {
                self.drop_codes_to(&code);
                self.fail_action(base, Action::Confirm(c, code));
            }
            (Action::Delete(c), 200..=299 | 404 | 410) => {
                self.stored.deletes.retain(|d| d.credentials != c);
            }
            (action, _) => self.fail_action(base, action),
        }
    }

    fn key_response(&mut self, base: String, key: KeyAnswer, unix_secs: i64) {
        let work = self.work.entry(base.clone()).or_default();
        // With no lower limit, the next `Start` sends the request again. The node can permit the list by then.
        if let Some(count) = work.refused_count.take()
            && key.max_feeds as usize >= count
        {
            work.registration_failed = true;
        }
        self.stored.key = Some(SavedKey {
            base,
            key,
            read_at: unix_secs,
        });
    }

    fn key_failed(&mut self, base: String) {
        let work = self.work.entry(base).or_default();
        work.key_failed = true;
        work.registration_failed |= work.refused_count.is_some();
    }

    fn post_response(&mut self, base: String, sent: AddressedBody, body: &[u8], unix_secs: i64) {
        #[derive(Deserialize)]
        struct Answer {
            id: String,
            secret: String,
        }

        let credentials = serde_json::from_slice::<Answer>(body)
            .ok()
            .map(|answer| Credentials {
                base: base.clone(),
                id: answer.id,
                secret: answer.secret,
            })
            .filter(Credentials::valid);
        if let Some(credentials) = credentials {
            let work = self.work.entry(base).or_default();
            work.put_reason = None;
            self.stored.registration = Some(Registration {
                credentials,
                waits_for_code: true,
                digest: sent.digest,
                last_good: unix_secs,
            });
            self.clear_unmatched_codes();
        } else {
            self.fail_action(base, Action::Post(sent));
        }
    }

    fn put_response(
        &mut self,
        credentials: Credentials,
        sent: AddressedBody,
        body: &[u8],
        unix_secs: i64,
    ) {
        #[derive(Deserialize)]
        struct Answer {
            confirm: bool,
        }

        if let Ok(answer) = serde_json::from_slice::<Answer>(body) {
            let work = self.work.entry(credentials.base.clone()).or_default();
            work.put_reason = None;
            if let Some(r) = self
                .stored
                .registration
                .as_mut()
                .filter(|r| r.credentials == credentials)
            {
                r.waits_for_code = answer.confirm;
                r.digest = sent.digest;
                r.last_good = unix_secs;
            }
            self.clear_unmatched_codes();
        } else {
            self.fail_action(credentials.base.clone(), Action::Put(credentials, sent));
        }
    }

    /// Drops the refused code and the older codes. A newer code stays.
    fn drop_codes_to(&mut self, refused: &str) {
        if let Some(last) = self.codes.iter().rposition(|code| code.code == refused) {
            self.codes.drain(..=last);
        }
    }

    fn clear_unmatched_codes(&mut self) {
        let waiting = self
            .stored
            .registration
            .as_ref()
            .filter(|r| r.waits_for_code);
        self.codes
            .retain(|code| waiting.is_some_and(|r| r.credentials.id == code.id));
    }

    fn fail_action(&mut self, base: String, action: Action) {
        match action {
            Action::Key => self.key_failed(base),
            Action::Delete(credentials) => {
                if self
                    .stored
                    .deletes
                    .iter()
                    .any(|delete| delete.credentials == credentials)
                {
                    self.failed_deletes.insert(credentials);
                }
            }
            Action::Post(_) | Action::Put(..) | Action::Confirm(..) => {
                // The node can have the list of a failed `PUT`. With no digest, the next `Start` sends the present list.
                if let Action::Put(credentials, _) = &action
                    && let Some(r) = self
                        .stored
                        .registration
                        .as_mut()
                        .filter(|r| r.credentials == *credentials)
                {
                    r.digest.clear();
                }
                self.clear_unmatched_codes();
                let work = self.work.entry(base).or_default();
                work.registration_failed = true;
                work.confirm_failed |= matches!(action, Action::Confirm(..));
            }
        }
    }
}

fn limited_feeds<'a>(target: &'a PushTarget, key: &SavedKey) -> &'a [String] {
    &target.feed_guids[..target.feed_guids.len().min(key.key.max_feeds as usize)]
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum WireAddress<'a> {
    Apns {
        token: &'a str,
        environment: &'static str,
    },
    WebPush {
        endpoint: &'a str,
        p256dh: &'a str,
        auth: &'a str,
    },
}

#[derive(Serialize)]
struct Body<'a> {
    address: WireAddress<'a>,
    feed_guids: &'a [String],
}

fn registration_body<'a>(address: &'a DeviceAddress, feed_guids: &'a [String]) -> Body<'a> {
    let address = match address {
        DeviceAddress::Apns { token, sandbox } => WireAddress::Apns {
            token,
            environment: if *sandbox { "sandbox" } else { "production" },
        },
        DeviceAddress::WebPush {
            endpoint,
            p256dh,
            auth,
        } => WireAddress::WebPush {
            endpoint,
            p256dh,
            auth,
        },
    };
    Body {
        address,
        feed_guids,
    }
}

fn digest(address: &DeviceAddress, feed_guids: &[String]) -> String {
    let mut sorted = feed_guids.to_vec();
    sorted.sort_unstable();
    format!(
        "{:x}",
        Sha256::digest(json(&registration_body(address, &sorted)))
    )
}

fn json(value: &impl Serialize) -> String {
    serde_json::to_string(value).expect("Push registration fields always serialize.")
}

macro_rules! private_debug {
    ($($type:ty),+ $(,)?) => {$(
        impl fmt::Debug for $type {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.debug_struct(stringify!($type)).finish_non_exhaustive()
            }
        }
    )+};
}

private_debug!(
    DeviceAddress,
    PushTarget,
    PushRegistrationEvent,
    PushRegistrationEffect,
    PushMessage,
    PushRegistration,
);

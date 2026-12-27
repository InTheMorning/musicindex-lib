//! Push bindings. The API crate owns the rules (musicindex ADR 0172 R-PUSH-7).

use crate::library::LibraryPushFeed;
use crate::station::{MediumGroup, StationRow};
use musicindex_api::push as api;
use musicindex_api::push_registration as registration;
use musicindex_language::Language;
use std::sync::Mutex;

/// The binding of `PushFeed`
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct PushFeed {
    pub feed_guid: String,
    pub group: MediumGroup,
}

/// Gives the spoken name of the bell button
///
/// The name does not give the state. The app gives the state to the system as a selected state.
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn push_bell_label(title: String, language: String) -> String {
    api::push_bell_label(&title, Language::from_tag(&language))
}

/// Gives the spoken name of **Remove** in the list of the shows with the bell on
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn push_bell_remove_label(title: String, language: String) -> String {
    api::push_bell_remove_label(&title, Language::from_tag(&language))
}

/// The binding of `PushBell`
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct PushBell {
    pub feed_guid: String,
    pub group: MediumGroup,
    pub title: String,
}

impl From<api::PushBell> for PushBell {
    fn from(value: api::PushBell) -> Self {
        Self {
            feed_guid: value.feed_guid,
            group: value.group.into(),
            title: value.title,
        }
    }
}

impl From<PushFeed> for api::PushFeed {
    fn from(value: PushFeed) -> Self {
        Self {
            feed_guid: value.feed_guid,
            group: value.group.into(),
        }
    }
}

impl From<api::PushFeed> for PushFeed {
    fn from(value: api::PushFeed) -> Self {
        Self {
            feed_guid: value.feed_guid,
            group: value.group.into(),
        }
    }
}

/// Gives the feed stations in row sequence
#[uniffi::export]
pub fn push_station_feeds(rows: Vec<StationRow>) -> Vec<PushFeed> {
    let rows: Vec<_> = rows.into_iter().map(Into::into).collect();
    api::push_station_feeds(&rows)
        .into_iter()
        .map(Into::into)
        .collect()
}

/// The binding of `PushInputs`
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "The push API exposes these independent flags."
)]
pub struct PushInputs {
    pub node_has_push: bool,
    pub is_allowed: bool,
    pub show_explicit: bool,
    pub station_feeds: Vec<PushFeed>,
    pub artist_feeds: Vec<LibraryPushFeed>,
    pub artist_feeds_known: bool,
}

impl From<PushInputs> for api::PushInputs {
    fn from(value: PushInputs) -> Self {
        Self {
            node_has_push: value.node_has_push,
            is_allowed: value.is_allowed,
            show_explicit: value.show_explicit,
            station_feeds: value.station_feeds.into_iter().map(Into::into).collect(),
            artist_feeds_known: value.artist_feeds_known,
            artist_feeds: value.artist_feeds.into_iter().map(Into::into).collect(),
        }
    }
}

/// The binding of `PushEvent`
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum PushEvent {
    Inputs {
        inputs: PushInputs,
    },
    /// Before a change to on, the app asks for system permission. After a refusal, the app sends no event.
    /// A change to off needs no permission.
    SetStations {
        on: bool,
    },
    /// Before a change to on, the app asks for system permission. After a refusal, the app sends no event.
    /// A change to off needs no permission.
    SetArtists {
        on: bool,
    },
    /// Sets a bell selection that overrides the station and artist switches
    ///
    /// Before a change to on, the app asks for system permission. After a refusal, the app sends no event.
    /// A change to off needs no permission.
    SetBell {
        feed_guid: String,
        on: bool,
        group: MediumGroup,
        title: String,
    },
    /// Removes the stored bell selection for this feed. It needs no permission.
    RemoveBell {
        feed_guid: String,
    },
    /// Restores the bell selection from before the last `SetBell` with `on` as `true`
    ///
    /// The app sends this input after `UndoEnd::PutBack` with the number of a bell pill.
    UndoBell {
        feed_guid: String,
    },
}

impl From<PushEvent> for api::PushEvent {
    fn from(value: PushEvent) -> Self {
        match value {
            PushEvent::Inputs { inputs } => Self::Inputs {
                inputs: inputs.into(),
            },
            PushEvent::SetStations { on } => Self::SetStations { on },
            PushEvent::SetArtists { on } => Self::SetArtists { on },
            PushEvent::SetBell {
                feed_guid,
                on,
                group,
                title,
            } => Self::SetBell {
                feed_guid,
                on,
                group: group.into(),
                title,
            },
            PushEvent::RemoveBell { feed_guid } => Self::RemoveBell { feed_guid },
            PushEvent::UndoBell { feed_guid } => Self::UndoBell { feed_guid },
        }
    }
}

/// The binding of `PushView`
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "The push API exposes these independent flags."
)]
pub struct PushView {
    pub node_has_push: bool,
    pub stations_on: bool,
    /// The app gives this value to `LibraryEvent::PushArtists`.
    pub artists_on: bool,
    pub notified_feeds: Vec<PushFeed>,
    pub feeds_known: bool,
    /// The shows with the bell on.
    ///
    /// For **Remove**, send `PushEvent::RemoveBell` with the feed GUID of the row.
    /// The station and artist switches then control the show again.
    pub bells: Vec<PushBell>,
}

impl From<api::PushView> for PushView {
    fn from(value: api::PushView) -> Self {
        Self {
            node_has_push: value.node_has_push,
            stations_on: value.stations_on,
            artists_on: value.artists_on,
            notified_feeds: value.notified_feeds.into_iter().map(Into::into).collect(),
            feeds_known: value.feeds_known,
            bells: value.bells.into_iter().map(Into::into).collect(),
        }
    }
}

/// An unreadable file of push choices
#[derive(Debug, uniffi::Error)]
pub enum PushReadError {
    Invalid,
}

impl std::fmt::Display for PushReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        api::PushReadError.fmt(f)
    }
}

impl std::error::Error for PushReadError {}

/// The binding of the push choices
#[derive(Debug, Default, uniffi::Object)]
pub struct PushChoices {
    choices: Mutex<api::PushChoices>,
}

#[uniffi::export]
impl PushChoices {
    /// Makes a model with the two switches off and no bell choices
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads the stored choices
    ///
    /// # Errors
    /// Returns an error if the stored choices are unreadable.
    #[uniffi::constructor]
    pub fn read(json: &str) -> Result<Self, PushReadError> {
        Ok(Self {
            choices: Mutex::new(api::PushChoices::read(json).map_err(|_| PushReadError::Invalid)?),
        })
    }

    /// Gives the stored choices as JSON
    #[must_use]
    pub fn to_json(&self) -> String {
        crate::lock(&self.choices).to_json()
    }

    /// Applies an event and gives `true` if the app must store the choices
    pub fn update(&self, event: PushEvent) -> bool {
        crate::lock(&self.choices).update(event.into())
    }

    /// Gives the switches, notified feeds and shows with the bell on
    #[must_use]
    pub fn view(&self) -> PushView {
        crate::lock(&self.choices).view().into()
    }

    /// Gives the bell state, or no value when the row has no bell
    #[must_use]
    pub fn bell(&self, feed_guid: &str) -> Option<bool> {
        crate::lock(&self.choices).bell(feed_guid)
    }

    /// Gives the group from the station, artist feed or bell selection, in that sequence
    #[must_use]
    pub fn group(&self, feed_guid: &str) -> Option<MediumGroup> {
        crate::lock(&self.choices).group(feed_guid).map(Into::into)
    }
}

/// The binding of the app platform.
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum PushPlatform {
    Apple { bundle_id: String },
    Android,
}

impl From<PushPlatform> for registration::PushPlatform {
    fn from(value: PushPlatform) -> Self {
        match value {
            PushPlatform::Apple { bundle_id } => Self::Apple { bundle_id },
            PushPlatform::Android => Self::Android,
        }
    }
}

/// The binding of the device address.
#[derive(Clone, Eq, PartialEq, uniffi::Enum)]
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

impl From<DeviceAddress> for registration::DeviceAddress {
    fn from(value: DeviceAddress) -> Self {
        match value {
            DeviceAddress::Apns { token, sandbox } => Self::Apns { token, sandbox },
            DeviceAddress::WebPush {
                endpoint,
                p256dh,
                auth,
            } => Self::WebPush {
                endpoint,
                p256dh,
                auth,
            },
        }
    }
}

/// The binding of the registration target.
#[derive(Clone, Eq, PartialEq, uniffi::Record)]
pub struct PushTarget {
    pub base: Option<String>,
    pub address: Option<DeviceAddress>,
    pub feed_guids: Vec<String>,
    pub feeds_known: bool,
}

impl From<PushTarget> for registration::PushTarget {
    fn from(value: PushTarget) -> Self {
        Self {
            base: value.base,
            address: value.address.map(Into::into),
            feed_guids: value.feed_guids,
            feeds_known: value.feeds_known,
        }
    }
}

/// The binding of an event from the app.
#[derive(Clone, Eq, PartialEq, uniffi::Enum)]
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

impl From<PushRegistrationEvent> for registration::PushRegistrationEvent {
    fn from(value: PushRegistrationEvent) -> Self {
        use PushRegistrationEvent as Event;
        match value {
            Event::Start {
                target,
                now_ms,
                unix_secs,
            } => Self::Start {
                target: target.map(Into::into),
                now_ms,
                unix_secs,
            },
            Event::Target {
                target,
                now_ms,
                unix_secs,
            } => Self::Target {
                target: target.into(),
                now_ms,
                unix_secs,
            },
            Event::Code {
                id,
                code,
                now_ms,
                unix_secs,
            } => Self::Code {
                id,
                code,
                now_ms,
                unix_secs,
            },
            Event::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
                unix_secs,
            } => Self::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
                unix_secs,
            },
            Event::NetworkFailed {
                request,
                now_ms,
                unix_secs,
            } => Self::NetworkFailed {
                request,
                now_ms,
                unix_secs,
            },
            Event::Clock { now_ms, unix_secs } => Self::Clock { now_ms, unix_secs },
        }
    }
}

/// The binding of the HTTP method.
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum PushMethod {
    Get,
    Post,
    Put,
    Delete,
}

impl From<registration::PushMethod> for PushMethod {
    fn from(value: registration::PushMethod) -> Self {
        use registration::PushMethod as Method;
        match value {
            Method::Get => Self::Get,
            Method::Post => Self::Post,
            Method::Put => Self::Put,
            Method::Delete => Self::Delete,
        }
    }
}

/// The binding of a step for the app.
#[derive(Clone, Eq, PartialEq, uniffi::Enum)]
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
    WakeAt {
        at_ms: u64,
    },
    /// Keep the text in the Keychain or with a Keystore key. Keep the text out of backups.
    /// Remove the text when the value is `None`.
    Save {
        json: Option<String>,
    },
}

impl From<registration::PushRegistrationEffect> for PushRegistrationEffect {
    fn from(value: registration::PushRegistrationEffect) -> Self {
        use registration::PushRegistrationEffect as Effect;
        match value {
            Effect::Send {
                request,
                method,
                url,
                body,
                bearer,
            } => Self::Send {
                request,
                method: method.into(),
                url,
                body,
                bearer,
            },
            Effect::WakeAt { at_ms } => Self::WakeAt { at_ms },
            Effect::Save { json } => Self::Save { json },
        }
    }
}

/// The binding of the registration state.
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum PushRegistrationState {
    Off,
    NeedsAddress,
    Waiting,
    On,
    Failed,
}

impl From<registration::PushRegistrationState> for PushRegistrationState {
    fn from(value: registration::PushRegistrationState) -> Self {
        use registration::PushRegistrationState as State;
        match value {
            State::Off => Self::Off,
            State::NeedsAddress => Self::NeedsAddress,
            State::Waiting => Self::Waiting,
            State::On => Self::On,
            State::Failed => Self::Failed,
        }
    }
}

/// The binding of the registration view.
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct PushRegistrationView {
    pub node_has_push: bool,
    pub vapid_key: Option<String>,
    pub state: PushRegistrationState,
    pub max_feeds: Option<u32>,
    pub left_out: u32,
}

impl From<registration::PushRegistrationView> for PushRegistrationView {
    fn from(value: registration::PushRegistrationView) -> Self {
        Self {
            node_has_push: value.node_has_push,
            vapid_key: value.vapid_key,
            state: value.state.into(),
            max_feeds: value.max_feeds,
            left_out: value.left_out,
        }
    }
}

/// The binding of the registration steps.
#[derive(uniffi::Object)]
pub struct PushRegistration {
    model: Mutex<registration::PushRegistration>,
}

#[uniffi::export]
impl PushRegistration {
    /// Makes a registration model with no saved state.
    #[uniffi::constructor]
    #[must_use]
    pub fn new(platform: PushPlatform) -> Self {
        Self {
            model: Mutex::new(registration::PushRegistration::new(platform.into())),
        }
    }

    /// Reads the registration model from secure storage.
    ///
    /// # Errors
    /// Returns an error if the stored text is unreadable or invalid.
    #[uniffi::constructor]
    pub fn read(platform: PushPlatform, json: &str) -> Result<Self, PushReadError> {
        let model = registration::PushRegistration::read(platform.into(), json)
            .map_err(|_| PushReadError::Invalid)?;
        Ok(Self {
            model: Mutex::new(model),
        })
    }

    /// Applies one event and gives the actions in sequence.
    pub fn update(&self, event: PushRegistrationEvent) -> Vec<PushRegistrationEffect> {
        crate::lock(&self.model)
            .update(event.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    /// Gives the current registration view.
    #[must_use]
    pub fn view(&self) -> PushRegistrationView {
        crate::lock(&self.model).view().into()
    }
}

/// The binding of a message from the push service.
#[derive(Clone, Eq, PartialEq, uniffi::Enum)]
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

impl From<registration::PushMessage> for PushMessage {
    fn from(value: registration::PushMessage) -> Self {
        match value {
            registration::PushMessage::Code { id, code } => Self::Code { id, code },
            registration::PushMessage::Live {
                feed_guid,
                live_item_guid,
                feed_title,
                live_item_title,
            } => Self::Live {
                feed_guid,
                live_item_guid,
                feed_title,
                live_item_title,
            },
        }
    }
}

/// Reads the JSON of a Web Push message or an APNs payload.
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values.")]
pub fn push_message(bytes: Vec<u8>) -> Option<PushMessage> {
    registration::push_message(&bytes).map(Into::into)
}

macro_rules! private_debug {
    ($($type:ty),+ $(,)?) => {$(
        impl std::fmt::Debug for $type {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_hides_registration_values() {
        let address = DeviceAddress::WebPush {
            endpoint: "private-endpoint".to_owned(),
            p256dh: "private-public-key".to_owned(),
            auth: "private-auth".to_owned(),
        };
        let input = PushRegistrationEvent::Target {
            target: PushTarget {
                base: None,
                address: Some(address.clone()),
                feed_guids: Vec::new(),
                feeds_known: true,
            },
            now_ms: 0,
            unix_secs: 0,
        };
        let send = PushRegistrationEffect::Send {
            request: 1,
            method: PushMethod::Post,
            url: String::new(),
            body: Some("private-body".to_owned()),
            bearer: Some("private-bearer".to_owned()),
        };
        let save = PushRegistrationEffect::Save {
            json: Some("private-stored-text".to_owned()),
        };
        let message = push_message(br#"{"type":"code","id":"id","code":"private-code"}"#.to_vec());
        let output = format!("{address:?} {input:?} {send:?} {save:?} {message:?}");
        assert!(!output.contains("private-"));
    }
}

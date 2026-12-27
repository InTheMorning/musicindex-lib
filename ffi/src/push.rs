//! Push bindings. The API crate owns the rules (musicindex ADR 0172 R-PUSH-7).

use crate::library::LibraryPushFeed;
use crate::station::{MediumGroup, StationRow};
use musicindex_api::push as api;
use std::sync::Mutex;

/// The binding of `PushFeed`
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct PushFeed {
    pub feed_guid: String,
    pub group: MediumGroup,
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
    /// The app asks for system permission first. After a refusal, the app sends no event.
    SetStations {
        on: bool,
    },
    /// The app asks for system permission first. After a refusal, the app sends no event.
    SetArtists {
        on: bool,
    },
    /// The app asks for system permission first. After a refusal, the app sends no event.
    SetBell {
        feed_guid: String,
        on: bool,
        group: MediumGroup,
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
            } => Self::SetBell {
                feed_guid,
                on,
                group: group.into(),
            },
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
}

impl From<api::PushView> for PushView {
    fn from(value: api::PushView) -> Self {
        Self {
            node_has_push: value.node_has_push,
            stations_on: value.stations_on,
            artists_on: value.artists_on,
            notified_feeds: value.notified_feeds.into_iter().map(Into::into).collect(),
            feeds_known: value.feeds_known,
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

    /// Gives the state of the switches and the notified feeds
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

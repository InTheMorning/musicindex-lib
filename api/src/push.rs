//! The bells and switches of the live push (musicindex ADR 0172 R-PUSH-7).

use crate::library::LibraryPushFeed;
use crate::station::{MediumGroup, StationKind, StationRow};
use crate::url::is_private_key;
use musicindex_language::{Language, Message, Value};
use musicindex_search::name_order::sort_key;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

/// One feed and its medium group
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PushFeed {
    pub feed_guid: String,
    pub group: MediumGroup,
}

/// A show with its bell on
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PushBell {
    pub feed_guid: String,
    pub group: MediumGroup,
    pub title: String,
}

/// Gives the feed stations in row sequence
#[must_use]
pub fn push_station_feeds(rows: &[StationRow]) -> Vec<PushFeed> {
    rows.iter()
        .filter_map(|row| match &row.kind {
            StationKind::Feed { group, feed_guid } => Some(PushFeed {
                feed_guid: feed_guid.clone(),
                group: *group,
            }),
            StationKind::Typed => None,
        })
        .collect()
}

/// Gives the spoken name of the bell button
///
/// The name does not give the state. The app gives the state to the system as a selected state.
#[must_use]
pub fn push_bell_label(title: &str, language: Language) -> String {
    language.text(Message::PushBellLabel, &[("title", Value::Text(title))])
}

/// Gives the spoken name of **Remove** in the list of the shows with the bell on
#[must_use]
pub fn push_bell_remove_label(title: &str, language: Language) -> String {
    language.text(
        Message::PushBellRemoveLabel,
        &[("title", Value::Text(title))],
    )
}

/// The data that the other models and the phone give
#[derive(Clone, Debug, Default, Eq, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "The push API exposes these independent flags."
)]
pub struct PushInputs {
    /// The node has a push sender (`Services.push`).
    pub node_has_push: bool,
    /// The system permission for notifications is on.
    pub is_allowed: bool,
    pub show_explicit: bool,
    /// `push_station_feeds` from the station rows.
    pub station_feeds: Vec<PushFeed>,
    /// `LibraryView.artist_push_feeds`.
    pub artist_feeds: Vec<LibraryPushFeed>,
    /// `LibraryView.artist_push_feeds_known`.
    pub artist_feeds_known: bool,
}

/// An input to the push choices
#[derive(Clone, Debug, Eq, PartialEq)]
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
    /// The app sends this input after [`UndoEnd::PutBack`](crate::UndoEnd::PutBack) with the number of a bell pill.
    UndoBell {
        feed_guid: String,
    },
}

/// The state of the switches and the feeds for the push sender
#[derive(Clone, Debug, Eq, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "The push API exposes these independent flags."
)]
pub struct PushView {
    pub node_has_push: bool,
    pub stations_on: bool,
    /// The app gives this value to `LibraryEvent::PushArtists`.
    pub artists_on: bool,
    /// One entry for each feed of the push sender.
    pub notified_feeds: Vec<PushFeed>,
    /// The list is ready for registration.
    /// This value is `false` while `PushInputs.node_has_push` is `false`.
    pub feeds_known: bool,
    /// The shows with the bell on.
    ///
    /// For **Remove**, send `PushEvent::RemoveBell` with the feed GUID of the row.
    /// The station and artist switches then control the show again.
    pub bells: Vec<PushBell>,
}

/// The stored push choices are unreadable
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PushReadError;

impl std::fmt::Display for PushReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("The stored push choices are unreadable.")
    }
}

impl std::error::Error for PushReadError {}

#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
struct BellChoice {
    on: bool,
    group: MediumGroup,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    title: String,
}

#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(default)]
struct Choices {
    stations: bool,
    artists: bool,
    bells: BTreeMap<String, BellChoice>,
}

#[derive(Debug)]
struct BellUndo {
    feed_guid: String,
    previous: Option<BellChoice>,
}

/// The stored choices and current inputs
#[derive(Debug, Default)]
pub struct PushChoices {
    choices: Choices,
    bell_undo: Option<BellUndo>,
    inputs: PushInputs,
    has_inputs: bool,
}

impl PushChoices {
    /// Makes a model with the two switches off and no bell choices
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads the stored choices
    ///
    /// # Errors
    /// Returns an error if the stored choices are unreadable.
    pub fn read(json: &str) -> Result<Self, PushReadError> {
        let value: serde_json::Value = serde_json::from_str(json).map_err(|_| PushReadError)?;
        if !value.is_object() {
            return Err(PushReadError);
        }
        let mut choices: Choices = serde_json::from_value(value).map_err(|_| PushReadError)?;
        choices.bells.retain(|guid, _| valid_guid(guid));
        Ok(Self {
            choices,
            ..Self::default()
        })
    }

    /// Gives the stored choices as JSON
    ///
    /// # Panics
    /// Panics if serialization of these JSON fields fails.
    #[must_use]
    pub fn to_json(&self) -> String {
        serde_json::to_string(&self.choices).expect("Push choices always serialize")
    }

    /// Applies an event and gives `true` if the app must store the choices
    pub fn update(&mut self, event: PushEvent) -> bool {
        match event {
            PushEvent::Inputs { inputs } => {
                self.inputs = inputs;
                self.has_inputs = true;
                false
            }
            PushEvent::SetStations { on } => {
                std::mem::replace(&mut self.choices.stations, on) != on
            }
            PushEvent::SetArtists { on } => std::mem::replace(&mut self.choices.artists, on) != on,
            PushEvent::SetBell {
                feed_guid,
                on,
                group,
                title,
            } if valid_guid(&feed_guid) => {
                let choice = BellChoice { on, group, title };
                let changed = self.choices.bells.get(&feed_guid) != Some(&choice);
                if on {
                    let previous = self.choices.bells.insert(feed_guid.clone(), choice);
                    self.bell_undo = Some(BellUndo {
                        feed_guid,
                        previous,
                    });
                } else if changed {
                    self.choices.bells.insert(feed_guid, choice);
                }
                changed
            }
            PushEvent::SetBell { .. } => false,
            PushEvent::RemoveBell { feed_guid } => {
                self.bell_undo.take_if(|undo| undo.feed_guid == feed_guid);
                self.choices.bells.remove(&feed_guid).is_some()
            }
            PushEvent::UndoBell { feed_guid } => {
                let Some(undo) = self.bell_undo.take_if(|undo| undo.feed_guid == feed_guid) else {
                    return false;
                };
                let changed = self.choices.bells.get(&feed_guid) != undo.previous.as_ref();
                if changed {
                    if let Some(previous) = undo.previous {
                        self.choices.bells.insert(feed_guid, previous);
                    } else {
                        self.choices.bells.remove(&feed_guid);
                    }
                }
                changed
            }
        }
    }

    /// Gives the switches, notified feeds and shows with the bell on
    #[must_use]
    pub fn view(&self) -> PushView {
        let enabled = self.inputs.node_has_push && self.inputs.is_allowed;
        let stations_on = enabled && self.choices.stations;
        let artists_on = enabled && self.choices.artists;
        PushView {
            node_has_push: self.inputs.node_has_push,
            stations_on,
            artists_on,
            feeds_known: self.has_inputs
                && self.inputs.node_has_push
                && (!artists_on || self.inputs.artist_feeds_known),
            notified_feeds: if enabled {
                let mut seen = HashSet::new();
                self.notified_feeds(stations_on, artists_on)
                    .filter(|guid| seen.insert(*guid))
                    .filter_map(|guid| {
                        self.group(guid).map(|group| PushFeed {
                            feed_guid: guid.to_owned(),
                            group,
                        })
                    })
                    .collect()
            } else {
                Vec::new()
            },
            bells: self.bells(),
        }
    }

    fn bells(&self) -> Vec<PushBell> {
        let mut bells: Vec<_> = self
            .choices
            .bells
            .iter()
            .filter(|(_, bell)| bell.on)
            .map(|(guid, bell)| PushBell {
                feed_guid: guid.clone(),
                group: self.group(guid).unwrap_or(bell.group),
                title: if bell.title.trim().is_empty() {
                    guid.clone()
                } else {
                    bell.title.clone()
                },
            })
            .collect();
        // The stable sort keeps the feed GUID sequence for equal keys.
        bells.sort_by_cached_key(|bell| sort_key(&bell.title));
        bells
    }

    /// Gives the bell state, or no value when the row has no bell
    #[must_use]
    pub fn bell(&self, feed_guid: &str) -> Option<bool> {
        (self.inputs.node_has_push && valid_guid(feed_guid)).then(|| {
            self.inputs.is_allowed
                && self
                    .notified_feeds(self.choices.stations, self.choices.artists)
                    .any(|guid| guid == feed_guid)
        })
    }

    /// Gives the group from the station, artist feed or bell selection, in that sequence
    #[must_use]
    pub fn group(&self, feed_guid: &str) -> Option<MediumGroup> {
        self.station_group(feed_guid)
            .or_else(|| {
                self.inputs
                    .artist_feeds
                    .iter()
                    .find(|feed| feed.feed_guid == feed_guid)
                    .map(|feed| feed.group)
            })
            .or_else(|| self.choices.bells.get(feed_guid).map(|bell| bell.group))
    }

    fn station_group(&self, feed_guid: &str) -> Option<MediumGroup> {
        self.inputs
            .station_feeds
            .iter()
            .find(|feed| feed.feed_guid == feed_guid)
            .map(|feed| feed.group)
    }

    fn notified_feeds(&self, stations_on: bool, artists_on: bool) -> impl Iterator<Item = &str> {
        let stations = stations_on
            .then_some(&self.inputs.station_feeds)
            .into_iter()
            .flatten()
            .map(|feed| feed.feed_guid.as_str());
        let artists = artists_on
            .then_some(&self.inputs.artist_feeds)
            .into_iter()
            .flatten()
            .filter(|feed| {
                self.inputs.show_explicit
                    || feed.explicit != Some(true)
                    || self.station_group(&feed.feed_guid).is_some()
            })
            .map(|feed| feed.feed_guid.as_str());
        self.choices
            .bells
            .iter()
            .filter_map(|(guid, bell)| bell.on.then_some(guid.as_str()))
            .chain(stations)
            .chain(artists)
            .filter(|guid| {
                valid_guid(guid) && self.choices.bells.get(*guid).is_none_or(|bell| bell.on)
            })
    }
}

pub(crate) fn valid_guid(guid: &str) -> bool {
    !guid.is_empty() && !is_private_key(guid)
}

//! The value of each on-demand play from its start to its boost moment (Rainbrook ADR 0047).
//!
//! The app reads the value and makes the payment. This type keeps the result
//! of the read for each play and gives the rules that use it.
use super::{
    overrides::{BoostOverrideTarget, on_demand_target},
    plan::ManualBoostTarget,
};
use crate::play_feed::PlayFeed;
use musicindex_relay_client::live_value::LiveValuePayload;
use std::collections::{HashMap, HashSet};

/// The value of one on-demand play after its read
#[derive(Clone, Debug, PartialEq)]
pub struct PlayValue {
    /// The payload of the play, or none when the read gave no payload.
    pub payload: Option<LiveValuePayload>,
    /// The release override target of the play.
    pub release: BoostOverrideTarget,
    /// The name of the release that the override sheet shows.
    pub release_name: String,
}

#[derive(Clone, Debug, Default)]
struct OpenPlay {
    value: Option<PlayValue>,
    has_moment: bool,
}

/// The values of the on-demand plays that started and did not end
#[derive(Clone, Debug, Default)]
pub struct PlayValues {
    started: HashSet<String>,
    open: HashMap<String, OpenPlay>,
}

impl PlayValues {
    /// Makes an empty set of plays
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Starts a play and gives true only at the first start of its identity.
    ///
    /// The app reads the value of the play only when this gives true. The app
    /// calls this only when it can start the read at that time.
    pub fn start(&mut self, play_id: &str) -> bool {
        if !self.started.insert(play_id.to_owned()) {
            return false;
        }
        self.open.insert(play_id.to_owned(), OpenPlay::default());
        true
    }
    /// Keeps the result of the musicindex read of a play.
    ///
    /// The play gets the payload only when the feed read gave a result. The
    /// release name is the feed title, else the item title. This gives false
    /// when the play is not open, and then keeps nothing.
    pub fn read_feed(
        &mut self,
        play_id: &str,
        feed_guid: &str,
        item_title: &str,
        feed: Option<&PlayFeed>,
        payload: Option<LiveValuePayload>,
    ) -> bool {
        let release_name = feed
            .and_then(|f| f.title.clone())
            .unwrap_or_else(|| item_title.to_owned());
        self.keep(
            play_id,
            PlayValue {
                payload: payload.filter(|_| feed.is_some()),
                release: on_demand_target(feed_guid.to_owned()),
                release_name,
            },
        )
    }
    /// Keeps the result of the library read of a play with a private key.
    ///
    /// The release name is the release title of the library track, else the
    /// item title. This gives false when the play is not open, and then keeps
    /// nothing.
    pub fn read_library(
        &mut self,
        play_id: &str,
        feed_guid: &str,
        item_title: &str,
        release_title: Option<&str>,
        payload: Option<LiveValuePayload>,
    ) -> bool {
        self.keep(
            play_id,
            PlayValue {
                payload,
                release: on_demand_target(feed_guid.to_owned()),
                release_name: release_title.unwrap_or(item_title).to_owned(),
            },
        )
    }
    fn keep(&mut self, play_id: &str, value: PlayValue) -> bool {
        self.open
            .get_mut(play_id)
            .map(|play| play.value = Some(value))
            .is_some()
    }
    /// Gives the value of an open play after its read
    #[must_use]
    pub fn value(&self, play_id: &str) -> Option<&PlayValue> {
        self.open.get(play_id)?.value.as_ref()
    }
    /// Gives the `has_value` input of the heart and of the line.
    ///
    /// It is none while the read runs and after the play ended. Else it
    /// states if the read gave a payload.
    #[must_use]
    pub fn has_value(&self, play_id: &str) -> Option<bool> {
        self.value(play_id).map(|v| v.payload.is_some())
    }
    /// Gives the manual target of an open play.
    ///
    /// There is no target while the app reads the value, and when the
    /// payload has no payable destination (ADR 0047 §Manual boost).
    #[must_use]
    pub fn manual_target(
        &self,
        play_id: &str,
        title: &str,
        artist: Option<&str>,
    ) -> Option<ManualBoostTarget> {
        let payload = self.value(play_id)?.payload.as_ref()?;
        payload.is_payable.then(|| ManualBoostTarget::OnDemand {
            title: title.to_owned(),
            artist: artist.unwrap_or_default().to_owned(),
            payload: payload.clone(),
        })
    }
    /// Records the boost moment of a play.
    ///
    /// This gives true only at the first moment of an open play. The app
    /// decides the auto-boost only when this gives true (ADR 0047 §Auto-boost
    /// of an on-demand item item 7).
    pub fn moment(&mut self, play_id: &str) -> bool {
        self.open
            .get_mut(play_id)
            .is_some_and(|play| !std::mem::replace(&mut play.has_moment, true))
    }
    /// Ends a play and gives its value.
    ///
    /// The app calls this after the read of the play is complete. The play
    /// then has no value and no manual target, and a later start of the same
    /// identity gives false.
    pub fn end(&mut self, play_id: &str) -> Option<PlayValue> {
        self.open.remove(play_id)?.value
    }
}

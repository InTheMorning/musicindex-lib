//! Boost bindings. The crate owns each rule (musicindex ADR 0117).
use crate::api::{ListEffect, NodeOptions};
use crate::player::PlayMoment;
use crate::relay::{EpisodePart, RelayTrackDisplay, RelayValueDestination, RelayValuePayload};
use musicindex_api::boost::{
    episode_songs as episode, heart, history, limit, overrides, pairing, payer, plan, play_values,
    record, routes, settings, sheet, song_record, status_text, track_value, trigger,
};
use musicindex_language::Language;
use std::sync::{Arc, Mutex};

/// The binding value for `BoostCompleted`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BoostCompleted {
    /// The text of the completed candidate, as received.
    pub icy_text: String,
    /// The newest selected relay track.
    pub track: Option<RelayTrackDisplay>,
    /// The counted audio time in seconds.
    pub played_seconds: f64,
    /// The station scope value when the candidate started.
    pub in_scope: bool,
}
impl From<BoostCompleted> for trigger::BoostCompleted {
    fn from(v: BoostCompleted) -> Self {
        Self {
            icy_text: v.icy_text,
            track: v.track.map(Into::into),
            played_seconds: v.played_seconds,
            in_scope: v.in_scope,
        }
    }
}
impl From<trigger::BoostCompleted> for BoostCompleted {
    fn from(v: trigger::BoostCompleted) -> Self {
        Self {
            icy_text: v.icy_text,
            track: v.track.map(Into::into),
            played_seconds: v.played_seconds,
            in_scope: v.in_scope,
        }
    }
}

/// The binding value for `BoostRunning`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BoostRunning {
    /// The identifier supplied by the app or the trigger.
    pub id: String,
    /// The newest selected relay track.
    pub track: Option<RelayTrackDisplay>,
    /// The audio time when the candidate started.
    pub start_time: f64,
    /// The station scope value when the candidate started.
    pub in_scope: bool,
}
impl From<BoostRunning> for trigger::BoostRunning {
    fn from(v: BoostRunning) -> Self {
        Self {
            id: v.id,
            track: v.track.map(Into::into),
            start_time: v.start_time,
            in_scope: v.in_scope,
        }
    }
}
impl From<trigger::BoostRunning> for BoostRunning {
    fn from(v: trigger::BoostRunning) -> Self {
        Self {
            id: v.id,
            track: v.track.map(Into::into),
            start_time: v.start_time,
            in_scope: v.in_scope,
        }
    }
}

/// The binding value for `AutoBoostHeart`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct AutoBoostHeart {
    /// The heart fill from zero to one.
    pub fill: f64,
    /// The selected amount in sats.
    pub amount: Option<i64>,
    /// The auto-boost text for accessibility when one applies.
    pub accessibility_value: Option<String>,
}
impl From<AutoBoostHeart> for heart::AutoBoostHeart {
    fn from(v: AutoBoostHeart) -> Self {
        Self {
            fill: v.fill,
            amount: v.amount,
            accessibility_value: v.accessibility_value,
        }
    }
}
impl From<heart::AutoBoostHeart> for AutoBoostHeart {
    fn from(v: heart::AutoBoostHeart) -> Self {
        Self {
            fill: v.fill,
            amount: v.amount,
            accessibility_value: v.accessibility_value,
        }
    }
}

/// The binding value for `BoostResult`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BoostResult {
    /// The confirmed amount in millisats.
    pub paid_msat: i64,
    /// The amount with an unknown result in millisats.
    pub unknown_msat: i64,
    /// The number of confirmed parts.
    pub paid_parts: i64,
    /// The number of parts with an unknown result.
    pub unknown_parts: i64,
    /// The total number of attempted parts.
    pub total_parts: i64,
}
impl From<BoostResult> for status_text::BoostResult {
    fn from(v: BoostResult) -> Self {
        Self {
            paid_msat: v.paid_msat,
            unknown_msat: v.unknown_msat,
            paid_parts: v.paid_parts,
            unknown_parts: v.unknown_parts,
            total_parts: v.total_parts,
        }
    }
}
impl From<status_text::BoostResult> for BoostResult {
    fn from(v: status_text::BoostResult) -> Self {
        Self {
            paid_msat: v.paid_msat,
            unknown_msat: v.unknown_msat,
            paid_parts: v.paid_parts,
            unknown_parts: v.unknown_parts,
            total_parts: v.total_parts,
        }
    }
}

/// The binding value for `BoostPart`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BoostPart {
    /// The payable destination from the value payload.
    pub destination: RelayValueDestination,
    /// The paid amount in millisats.
    pub msat: i64,
}
impl From<BoostPart> for plan::BoostPart {
    fn from(v: BoostPart) -> Self {
        Self {
            destination: v.destination.into(),
            msat: v.msat,
        }
    }
}
impl From<plan::BoostPart> for BoostPart {
    fn from(v: plan::BoostPart) -> Self {
        Self {
            destination: v.destination.into(),
            msat: v.msat,
        }
    }
}

/// The binding value for `BoostShare`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BoostShare {
    /// The payable destination from the value payload.
    pub destination: RelayValueDestination,
    /// The percentage from the shares method.
    pub percent: f64,
    /// The paid amount in millisats.
    pub msat: i64,
}
impl From<BoostShare> for plan::BoostShare {
    fn from(v: BoostShare) -> Self {
        Self {
            destination: v.destination.into(),
            percent: v.percent,
            msat: v.msat,
        }
    }
}
impl From<plan::BoostShare> for BoostShare {
    fn from(v: plan::BoostShare) -> Self {
        Self {
            destination: v.destination.into(),
            percent: v.percent,
            msat: v.msat,
        }
    }
}

/// The binding value for `BoostOverride`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BoostOverride {
    /// The override target supplied by the app.
    pub target: BoostOverrideTarget,
    /// The target name supplied by the app.
    pub name: String,
    /// The selected override amount or Never.
    pub choice: BoostOverrideChoice,
}
impl From<BoostOverride> for overrides::BoostOverride {
    fn from(v: BoostOverride) -> Self {
        Self {
            target: v.target.into(),
            name: v.name,
            choice: v.choice.into(),
        }
    }
}
impl From<overrides::BoostOverride> for BoostOverride {
    fn from(v: overrides::BoostOverride) -> Self {
        Self {
            target: v.target.into(),
            name: v.name,
            choice: v.choice.into(),
        }
    }
}

/// The stored overrides and the need to write the list again.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BoostStoredOverrides {
    /// The accepted overrides in their stored sequence.
    pub overrides: Vec<BoostOverride>,
    /// The flag is set if the read removed an element.
    pub rewrite: bool,
}

/// Reads the stored override list through the crate.
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_read_overrides(bytes: Vec<u8>) -> BoostStoredOverrides {
    let stored = overrides::read_overrides(&bytes);
    BoostStoredOverrides {
        overrides: stored.overrides.into_iter().map(Into::into).collect(),
        rewrite: stored.rewrite,
    }
}

/// Writes the stored override list through the crate.
#[uniffi::export]
pub fn boost_write_overrides(overrides: Vec<BoostOverride>) -> Option<Vec<u8>> {
    overrides::write_overrides(&overrides.into_iter().map(Into::into).collect::<Vec<_>>())
}

/// The binding value for `SpendingLimit`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct SpendingLimit {
    /// The daily amount or no limit.
    pub daily: DailyLimit,
    /// The spent amount for the recorded day.
    pub spent_sats: i64,
    /// The local day key supplied by the app.
    pub day: String,
}
impl From<SpendingLimit> for limit::SpendingLimit {
    fn from(v: SpendingLimit) -> Self {
        Self {
            daily: v.daily.into(),
            spent_sats: v.spent_sats,
            day: v.day,
        }
    }
}
impl From<limit::SpendingLimit> for SpendingLimit {
    fn from(v: limit::SpendingLimit) -> Self {
        Self {
            daily: v.daily.into(),
            spent_sats: v.spent_sats,
            day: v.day,
        }
    }
}

/// The binding choice for `BoostOverrideTarget`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum BoostOverrideTarget {
    Release { feed_guid: String },
    Station { id: String },
}
impl From<BoostOverrideTarget> for overrides::BoostOverrideTarget {
    fn from(v: BoostOverrideTarget) -> Self {
        match v {
            BoostOverrideTarget::Release { feed_guid } => Self::Release { feed_guid },
            BoostOverrideTarget::Station { id } => Self::Station { id },
        }
    }
}
impl From<overrides::BoostOverrideTarget> for BoostOverrideTarget {
    fn from(v: overrides::BoostOverrideTarget) -> Self {
        match v {
            overrides::BoostOverrideTarget::Release { feed_guid } => Self::Release { feed_guid },
            overrides::BoostOverrideTarget::Station { id } => Self::Station { id },
        }
    }
}

/// The binding choice for `BoostOverrideChoice`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum BoostOverrideChoice {
    Amount { sats: i64 },
    Never,
}
impl From<BoostOverrideChoice> for overrides::BoostOverrideChoice {
    fn from(v: BoostOverrideChoice) -> Self {
        match v {
            BoostOverrideChoice::Amount { sats } => Self::Amount { sats },
            BoostOverrideChoice::Never => Self::Never,
        }
    }
}
impl From<overrides::BoostOverrideChoice> for BoostOverrideChoice {
    fn from(v: overrides::BoostOverrideChoice) -> Self {
        match v {
            overrides::BoostOverrideChoice::Amount { sats } => Self::Amount { sats },
            overrides::BoostOverrideChoice::Never => Self::Never,
        }
    }
}

/// The binding choice for `AutoBoostAmount`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum AutoBoostAmount {
    Amount { sats: i64 },
    NotPermitted,
    Never { target: BoostOverrideTarget },
}
impl From<AutoBoostAmount> for overrides::AutoBoostAmount {
    fn from(v: AutoBoostAmount) -> Self {
        match v {
            AutoBoostAmount::Amount { sats } => Self::Amount { sats },
            AutoBoostAmount::NotPermitted => Self::NotPermitted,
            AutoBoostAmount::Never { target } => Self::Never {
                target: target.into(),
            },
        }
    }
}
impl From<overrides::AutoBoostAmount> for AutoBoostAmount {
    fn from(v: overrides::AutoBoostAmount) -> Self {
        match v {
            overrides::AutoBoostAmount::Amount { sats } => Self::Amount { sats },
            overrides::AutoBoostAmount::NotPermitted => Self::NotPermitted,
            overrides::AutoBoostAmount::Never { target } => Self::Never {
                target: target.into(),
            },
        }
    }
}

/// The binding choice for `DailyLimit`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum DailyLimit {
    Sats { sats: i64 },
    NoLimit,
}
impl From<DailyLimit> for limit::DailyLimit {
    fn from(v: DailyLimit) -> Self {
        match v {
            DailyLimit::Sats { sats } => Self::Sats { sats },
            DailyLimit::NoLimit => Self::NoLimit,
        }
    }
}
impl From<limit::DailyLimit> for DailyLimit {
    fn from(v: limit::DailyLimit) -> Self {
        match v {
            limit::DailyLimit::Sats { sats } => Self::Sats { sats },
            limit::DailyLimit::NoLimit => Self::NoLimit,
        }
    }
}

/// The binding choice for `BoostSkipReason`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum BoostSkipReason {
    Disabled,
    OutOfScope,
    NoTrack,
    NoPayload,
    AlreadyPaid,
    SongPaidToday,
    NothingToPay,
    Never { target: BoostOverrideTarget },
    TooShort { minimum_seconds: i64 },
    OverDailyLimit { remaining_sats: i64 },
}
impl From<BoostSkipReason> for plan::BoostSkipReason {
    fn from(v: BoostSkipReason) -> Self {
        match v {
            BoostSkipReason::Disabled => Self::Disabled,
            BoostSkipReason::OutOfScope => Self::OutOfScope,
            BoostSkipReason::NoTrack => Self::NoTrack,
            BoostSkipReason::NoPayload => Self::NoPayload,
            BoostSkipReason::AlreadyPaid => Self::AlreadyPaid,
            BoostSkipReason::SongPaidToday => Self::SongPaidToday,
            BoostSkipReason::NothingToPay => Self::NothingToPay,
            BoostSkipReason::Never { target } => Self::Never {
                target: target.into(),
            },
            BoostSkipReason::TooShort { minimum_seconds } => Self::TooShort { minimum_seconds },
            BoostSkipReason::OverDailyLimit { remaining_sats } => {
                Self::OverDailyLimit { remaining_sats }
            }
        }
    }
}
impl From<plan::BoostSkipReason> for BoostSkipReason {
    fn from(v: plan::BoostSkipReason) -> Self {
        match v {
            plan::BoostSkipReason::Disabled => Self::Disabled,
            plan::BoostSkipReason::OutOfScope => Self::OutOfScope,
            plan::BoostSkipReason::NoTrack => Self::NoTrack,
            plan::BoostSkipReason::NoPayload => Self::NoPayload,
            plan::BoostSkipReason::AlreadyPaid => Self::AlreadyPaid,
            plan::BoostSkipReason::SongPaidToday => Self::SongPaidToday,
            plan::BoostSkipReason::NothingToPay => Self::NothingToPay,
            plan::BoostSkipReason::Never { target } => Self::Never {
                target: target.into(),
            },
            plan::BoostSkipReason::TooShort { minimum_seconds } => {
                Self::TooShort { minimum_seconds }
            }
            plan::BoostSkipReason::OverDailyLimit { remaining_sats } => {
                Self::OverDailyLimit { remaining_sats }
            }
        }
    }
}

/// The binding choice for `BoostDecision`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
#[expect(
    clippy::large_enum_variant,
    reason = "UniFFI copies the value to the app, so a box gives no gain"
)]
pub enum BoostDecision {
    Pay {
        payload: RelayValuePayload,
        parts: Vec<BoostPart>,
    },
    Skip {
        reason: BoostSkipReason,
    },
}
impl From<BoostDecision> for plan::BoostDecision {
    fn from(v: BoostDecision) -> Self {
        match v {
            BoostDecision::Pay { payload, parts } => Self::Pay {
                payload: payload.into(),
                parts: parts.into_iter().map(Into::into).collect(),
            },
            BoostDecision::Skip { reason } => Self::Skip(reason.into()),
        }
    }
}
impl From<plan::BoostDecision> for BoostDecision {
    fn from(v: plan::BoostDecision) -> Self {
        match v {
            plan::BoostDecision::Pay { payload, parts } => Self::Pay {
                payload: payload.into(),
                parts: parts.into_iter().map(Into::into).collect(),
            },
            plan::BoostDecision::Skip(reason) => Self::Skip {
                reason: reason.into(),
            },
        }
    }
}

/// The binding choice for `ManualBoostTarget`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum ManualBoostTarget {
    Station {
        track: RelayTrackDisplay,
    },
    OnDemand {
        title: String,
        artist: String,
        payload: RelayValuePayload,
    },
}
impl From<ManualBoostTarget> for plan::ManualBoostTarget {
    fn from(v: ManualBoostTarget) -> Self {
        match v {
            ManualBoostTarget::Station { track } => Self::Station(track.into()),
            ManualBoostTarget::OnDemand {
                title,
                artist,
                payload,
            } => Self::OnDemand {
                title,
                artist,
                payload: payload.into(),
            },
        }
    }
}
impl From<plan::ManualBoostTarget> for ManualBoostTarget {
    fn from(v: plan::ManualBoostTarget) -> Self {
        match v {
            plan::ManualBoostTarget::Station(track) => Self::Station {
                track: track.into(),
            },
            plan::ManualBoostTarget::OnDemand {
                title,
                artist,
                payload,
            } => Self::OnDemand {
                title,
                artist,
                payload: payload.into(),
            },
        }
    }
}

/// The trigger object for station candidates
#[derive(Debug, Default, uniffi::Object)]
pub struct BoostTrigger {
    inner: Mutex<trigger::BoostTrigger>,
}
#[uniffi::export]
impl BoostTrigger {
    /// Makes an empty object with the crate defaults
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Gives the scope setting for new station candidates
    #[must_use]
    pub fn stations_and_live_items(&self) -> bool {
        crate::lock(&self.inner).stations_and_live_items
    }
    /// Sets the scope for each new station candidate
    pub fn set_stations_and_live_items(&self, value: bool) {
        crate::lock(&self.inner).stations_and_live_items = value;
    }
    /// Applies one ICY text or Socket.IO song key
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI takes owned input values"
    )]
    #[must_use]
    pub fn receive_text(
        &self,
        text: String,
        track: Option<RelayTrackDisplay>,
        time: f64,
    ) -> Option<BoostCompleted> {
        crate::lock(&self.inner)
            .receive_text(&text, track.map(Into::into), time)
            .map(Into::into)
    }
    /// Applies the selected track and returns any completed chapter
    #[must_use]
    pub fn selected_track(
        &self,
        track: Option<RelayTrackDisplay>,
        time: f64,
    ) -> Option<BoostCompleted> {
        crate::lock(&self.inner)
            .selected_track(track.map(Into::into), time)
            .map(Into::into)
    }
    /// Gives the candidate that supplies the heart state
    #[must_use]
    pub fn running(&self) -> Option<BoostRunning> {
        crate::lock(&self.inner).running().map(Into::into)
    }
    /// Drops the candidate and clears the session texts
    pub fn end_session(&self) {
        crate::lock(&self.inner).end_session();
    }
}
/// The pairing object for value payloads and heard audio
#[derive(Debug, Default, uniffi::Object)]
pub struct BoostPairing {
    inner: Mutex<pairing::BoostPairing>,
}
#[uniffi::export]
impl BoostPairing {
    /// Makes an empty object with the crate defaults
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Adds a value payload with its optional audio and live times
    pub fn receive(&self, payload: RelayValuePayload, audio_at: Option<f64>, live_at: Option<f64>) {
        crate::lock(&self.inner).receive(payload.into(), audio_at, live_at);
    }
    /// Hears each waiting payload through the supplied audio time
    pub fn hear(&self, now: f64) {
        crate::lock(&self.inner).hear(now);
    }
    /// Clears the heard dead block after a seek
    pub fn position_jumped(&self) {
        crate::lock(&self.inner).position_jumped();
    }
    /// Moves waiting payloads to their live times after a pause
    pub fn position_lost(&self) {
        crate::lock(&self.inner).position_lost();
    }
    /// Gives the earliest waiting audio time
    #[must_use]
    pub fn next_audio_time(&self) -> Option<f64> {
        crate::lock(&self.inner).next_audio_time()
    }
    /// States if the newest heard payload is a dead block
    #[must_use]
    pub fn dead_block_is_heard(&self) -> bool {
        crate::lock(&self.inner).dead_block_is_heard()
    }
    /// Gives the payload while the track value remains active
    #[must_use]
    pub fn manual_payload(
        &self,
        track: RelayTrackDisplay,
        value_ended: bool,
    ) -> Option<RelayValuePayload> {
        crate::lock(&self.inner)
            .manual_payload(&track.into(), value_ended)
            .map(Into::into)
    }
    /// Gives the payload for the player lines while the track value is active.
    #[must_use]
    pub fn song_payload(
        &self,
        track: RelayTrackDisplay,
        value_ended: bool,
    ) -> Option<RelayValuePayload> {
        crate::lock(&self.inner)
            .song_payload(&track.into(), value_ended)
            .map(Into::into)
    }
    /// Removes each payload and the heard audio state
    pub fn clear(&self) {
        crate::lock(&self.inner).clear();
    }
    /// Finds the payable payload for the selected track
    #[must_use]
    pub fn payload(&self, track: RelayTrackDisplay) -> Option<RelayValuePayload> {
        crate::lock(&self.inner)
            .payload(&track.into())
            .map(Into::into)
    }
}
/// The failed heart mark object
#[derive(Debug, Default, uniffi::Object)]
pub struct AutoBoostHeartMark {
    inner: Mutex<heart::AutoBoostHeartMark>,
}
#[uniffi::export]
impl AutoBoostHeartMark {
    /// Makes an empty object with the crate defaults
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Records the result for its boosted play and current play
    pub fn record(
        &self,
        failed: bool,
        boosted_play_id: Option<String>,
        current_play_id: Option<String>,
    ) {
        crate::lock(&self.inner).record(failed, boosted_play_id, current_play_id);
    }
    /// Retains the mark for the next play and clears a later play
    pub fn play_started(&self, id: String) {
        crate::lock(&self.inner).play_started(id);
    }
    /// States if the failed result mark shows
    #[must_use]
    pub fn is_shown(&self) -> bool {
        crate::lock(&self.inner).is_shown()
    }
}
/// The binding value for `PlayValue`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BoostPlayValue {
    /// The payload of the play, or none when the read gave no payload.
    pub payload: Option<RelayValuePayload>,
    /// The release override target of the play.
    pub release: BoostOverrideTarget,
    /// The name of the release that the override sheet shows.
    pub release_name: String,
}
impl From<play_values::PlayValue> for BoostPlayValue {
    fn from(v: play_values::PlayValue) -> Self {
        Self {
            payload: v.payload.map(Into::into),
            release: v.release.into(),
            release_name: v.release_name,
        }
    }
}
/// The play values object.
///
/// The app keeps one object. The app reads the value of a play and makes the
/// payment. The object keeps the read result of each play from its start to
/// its end (Rainbrook ADR 0047 §Auto-boost of an on-demand item and §Manual
/// boost).
#[derive(Debug, Default, uniffi::Object)]
pub struct BoostPlayValues {
    inner: Mutex<play_values::PlayValues>,
}
#[uniffi::export]
impl BoostPlayValues {
    /// Makes an empty object
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Starts a play. Only the first start of an identity gives true, and
    /// the app reads the value only then. The app calls this only when it can
    /// start the read at that time.
    #[must_use]
    pub fn start(&self, play_id: &str) -> bool {
        crate::lock(&self.inner).start(play_id)
    }
    /// Keeps the musicindex read of a play. The payload stays only when the
    /// feed read gave a result. False means that the play is not open.
    #[must_use]
    pub fn read_feed(
        &self,
        play_id: &str,
        feed_guid: &str,
        item_title: &str,
        feed: Option<crate::api::PlayFeed>,
        payload: Option<RelayValuePayload>,
    ) -> bool {
        let feed = feed.map(musicindex_api::PlayFeed::from);
        crate::lock(&self.inner).read_feed(
            play_id,
            feed_guid,
            item_title,
            feed.as_ref(),
            payload.map(Into::into),
        )
    }
    /// Keeps the library read of a play with a private key. False means
    /// that the play is not open.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI takes owned input values"
    )]
    #[must_use]
    pub fn read_library(
        &self,
        play_id: &str,
        feed_guid: &str,
        item_title: &str,
        release_title: Option<String>,
        payload: Option<RelayValuePayload>,
    ) -> bool {
        crate::lock(&self.inner).read_library(
            play_id,
            feed_guid,
            item_title,
            release_title.as_deref(),
            payload.map(Into::into),
        )
    }
    /// Gives the value of an open play after its read
    #[must_use]
    pub fn value(&self, play_id: &str) -> Option<BoostPlayValue> {
        crate::lock(&self.inner)
            .value(play_id)
            .cloned()
            .map(Into::into)
    }
    /// Gives the `has_value` input of the heart and of the line. None means
    /// that the read runs or that the play is not open.
    #[must_use]
    pub fn has_value(&self, play_id: &str) -> Option<bool> {
        crate::lock(&self.inner).has_value(play_id)
    }
    /// Gives the manual target of an open play with a payable payload
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI takes owned input values"
    )]
    #[must_use]
    pub fn manual_target(
        &self,
        play_id: &str,
        title: &str,
        artist: Option<String>,
    ) -> Option<ManualBoostTarget> {
        crate::lock(&self.inner)
            .manual_target(play_id, title, artist.as_deref())
            .map(Into::into)
    }
    /// Records the boost moment. Only the first moment of an open play gives
    /// true, and the app decides the auto-boost only then.
    #[must_use]
    pub fn moment(&self, play_id: &str) -> bool {
        crate::lock(&self.inner).moment(play_id)
    }
    /// Ends a play after its read is complete, and gives its value
    pub fn end(&self, play_id: &str) -> Option<BoostPlayValue> {
        crate::lock(&self.inner).end(play_id).map(Into::into)
    }
}
/// The daily song record object
#[derive(Debug, Default, uniffi::Object)]
pub struct DailySongRecord {
    inner: Mutex<song_record::DailySongRecord>,
}
#[uniffi::export]
impl DailySongRecord {
    /// Makes an empty object with the crate defaults
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Reads Swift JSON and gives an empty record for invalid bytes
    #[uniffi::constructor]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI takes owned input values"
    )]
    #[must_use]
    pub fn read(bytes: Vec<u8>) -> Self {
        Self {
            inner: Mutex::new(song_record::DailySongRecord::read(&bytes)),
        }
    }
    /// Gives the recorded local day
    #[must_use]
    pub fn day(&self) -> Option<String> {
        crate::lock(&self.inner).day().map(str::to_owned)
    }
    /// Tests a song identity on the supplied local day
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI takes owned input values"
    )]
    #[must_use]
    pub fn contains(&self, identity: String, day: String) -> bool {
        crate::lock(&self.inner).contains(&identity, &day)
    }
    /// Adds a song identity and clears identities from an earlier day
    pub fn insert(&self, identity: String, day: String) {
        crate::lock(&self.inner).insert(identity, day);
    }
    /// Writes Swift JSON with identities in sorted sequence
    #[must_use]
    pub fn write(&self) -> Vec<u8> {
        crate::lock(&self.inner).write()
    }
}

/// The valid boost amount bounds
#[derive(Clone, Debug, uniffi::Record)]
pub struct BoostAmountRange {
    /// The minimum valid amount in sats.
    pub minimum: i64,
    /// The maximum valid amount in sats.
    pub maximum: i64,
}
/// The daily limit constants from the crate
#[derive(Clone, Debug, uniffi::Record)]
pub struct DailyLimitConstants {
    /// The minimum valid amount in sats.
    pub minimum: i64,
    /// The maximum valid amount in sats.
    pub maximum: i64,
    /// The limit for a store with no value.
    pub default_daily_limit: DailyLimit,
    /// The amount for an invalid stored amount.
    pub fallback_daily_sats: i64,
    /// The fixed daily amount choices in sats.
    pub choices: Vec<i64>,
}

/// Calls the crate rule `boost_running_played_seconds`
#[uniffi::export]
#[must_use]
pub fn boost_running_played_seconds(running: BoostRunning, time: f64) -> f64 {
    trigger::BoostRunning::from(running).played_seconds(time)
}

/// Calls the crate rule `auto_boost_heart`
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn auto_boost_heart(
    enabled: bool,
    amount: AutoBoostAmount,
    has_value: Option<bool>,
    played_seconds: f64,
    threshold_seconds: f64,
    reduce_motion: bool,
    language: String,
) -> AutoBoostHeart {
    heart::auto_boost_heart(
        enabled,
        &amount.into(),
        has_value,
        played_seconds,
        threshold_seconds,
        reduce_motion,
        Language::from_tag(&language),
    )
    .into()
}

/// Calls the crate rule `auto_boost_line_before`
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn auto_boost_line_before(
    enabled: bool,
    amount: AutoBoostAmount,
    has_value: Option<bool>,
    played_seconds: f64,
    threshold_seconds: f64,
    language: String,
) -> Option<String> {
    heart::auto_boost_line_before(
        enabled,
        &amount.into(),
        has_value,
        played_seconds,
        threshold_seconds,
        Language::from_tag(&language),
    )
}

/// Calls the crate rule `auto_boost_line_after`
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
#[must_use]
pub fn auto_boost_line_after(
    title: String,
    amount_sats: i64,
    recipients: Vec<String>,
    result: BoostResult,
    language: String,
) -> String {
    heart::auto_boost_line_after(
        &title,
        amount_sats,
        &recipients,
        &result.into(),
        Language::from_tag(&language),
    )
}

/// Calls the crate rule `boost_result_failed`
#[uniffi::export]
#[must_use]
pub fn boost_result_failed(result: BoostResult) -> bool {
    status_text::BoostResult::from(result).failed()
}

/// Calls the crate rule `BoostResult::spent_sats`
#[uniffi::export]
#[must_use]
pub fn boost_spent_sats(result: BoostResult) -> i64 {
    status_text::BoostResult::from(result).spent_sats()
}

/// Calls the crate rule `boost_status_text`
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_status_text(result: BoostResult, language: String) -> String {
    status_text::boost_status_text(&result.into(), Language::from_tag(&language))
}

/// Calls the crate rule `boost_retry_text`
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_retry_text(result: BoostResult, language: String) -> String {
    status_text::boost_retry_text(&result.into(), Language::from_tag(&language))
}

/// Calls the crate rule `boost_skip_text`
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_skip_text(reason: BoostSkipReason, language: String) -> Option<String> {
    status_text::boost_skip_text(&reason.into(), Language::from_tag(&language))
}

/// Gives the log name for a boost skip
#[uniffi::export]
#[must_use]
pub fn boost_skip_log_name(reason: BoostSkipReason) -> String {
    plan::BoostSkipReason::from(reason).log_name().to_owned()
}

/// Calls the crate rule `boost_no_wallet_text`
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_no_wallet_text(language: String) -> String {
    status_text::boost_no_wallet_text(Language::from_tag(&language))
}

/// Calls the crate rule `boost_shares`
#[uniffi::export(default(episode_part = None))]
#[must_use]
pub fn boost_shares(
    amount_sats: i64,
    destinations: Vec<RelayValueDestination>,
    episode_part: Option<EpisodePart>,
) -> Vec<BoostShare> {
    plan::boost_shares(
        amount_sats,
        &destinations.into_iter().map(Into::into).collect::<Vec<_>>(),
        episode_part.map(Into::into).as_ref(),
    )
    .into_iter()
    .map(Into::into)
    .collect()
}

/// Calls the crate rule `boost_parts`
#[uniffi::export(default(episode_part = None))]
#[must_use]
pub fn boost_parts(
    amount_sats: i64,
    destinations: Vec<RelayValueDestination>,
    episode_part: Option<EpisodePart>,
) -> Vec<BoostPart> {
    plan::boost_parts(
        amount_sats,
        &destinations.into_iter().map(Into::into).collect::<Vec<_>>(),
        episode_part.map(Into::into).as_ref(),
    )
    .into_iter()
    .map(Into::into)
    .collect()
}

/// Calls the crate rule `boost_decide`
#[uniffi::export]
#[expect(
    clippy::too_many_arguments,
    reason = "the task preserves the Swift decision arguments"
)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
#[must_use]
pub fn boost_decide(
    enabled: bool,
    amount_sats: i64,
    track: Option<RelayTrackDisplay>,
    pairing: Arc<BoostPairing>,
    paid_blocks: Vec<String>,
    limit: SpendingLimit,
    day: String,
    played_seconds: f64,
    minimum_play_seconds: i64,
    in_scope: bool,
    paid_songs: Option<Arc<DailySongRecord>>,
) -> BoostDecision {
    plan::decide(
        enabled,
        amount_sats,
        track.map(Into::into).as_ref(),
        &crate::lock(&pairing.inner),
        &paid_blocks,
        &limit.into(),
        &day,
        played_seconds,
        minimum_play_seconds,
        in_scope,
        paid_songs.map(|s| crate::lock(&s.inner).clone()).as_ref(),
    )
    .into()
}

/// Calls the crate rule `boost_decide_on_demand`
#[uniffi::export]
#[expect(
    clippy::too_many_arguments,
    reason = "the task preserves the Swift decision arguments"
)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
#[must_use]
pub fn boost_decide_on_demand(
    enabled: bool,
    amount: AutoBoostAmount,
    payload: Option<RelayValuePayload>,
    paid_blocks: Vec<String>,
    limit: SpendingLimit,
    day: String,
    moment: PlayMoment,
    minimum_play_seconds: i64,
    paid_songs: Option<Arc<DailySongRecord>>,
) -> BoostDecision {
    plan::decide_on_demand(
        enabled,
        &amount.into(),
        payload.map(Into::into).as_ref(),
        &paid_blocks,
        &limit.into(),
        &day,
        &moment.into(),
        minimum_play_seconds,
        paid_songs.map(|s| crate::lock(&s.inner).clone()).as_ref(),
    )
    .into()
}

/// Calls the crate rule `boost_decide_manual`
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
#[must_use]
pub fn boost_decide_manual(
    amount_sats: i64,
    target: Option<ManualBoostTarget>,
    pairing: Arc<BoostPairing>,
) -> BoostDecision {
    plan::decide_manual(
        amount_sats,
        target.map(Into::into).as_ref(),
        &crate::lock(&pairing.inner),
    )
    .into()
}

/// Gives `true` when an on-demand item can get an auto-boost (Rainbrook ADR 0047
/// §Where auto-boost applies). `private_medium` is the medium of the Library
/// track of a private item.
#[uniffi::export(default(is_known_song = false))]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_on_demand_permitted(
    feed_guid: &str,
    group: crate::station::MediumGroup,
    private_medium: Option<String>,
    has_songs: Option<bool>,
    episodes_without_songs: bool,
    is_known_song: bool,
) -> bool {
    overrides::on_demand_permitted(
        feed_guid,
        group.into(),
        private_medium.as_deref(),
        has_songs,
        episodes_without_songs,
        is_known_song,
    )
}

/// Calls the crate rule `boost_override_amount`
#[uniffi::export]
#[must_use]
pub fn boost_override_amount(
    overrides: Vec<BoostOverride>,
    permitted: bool,
    release: Option<BoostOverrideTarget>,
    station: Option<BoostOverrideTarget>,
    default_amount: i64,
) -> AutoBoostAmount {
    overrides::override_amount(
        &overrides.into_iter().map(Into::into).collect::<Vec<_>>(),
        permitted,
        release.map(Into::into).as_ref(),
        station.map(Into::into).as_ref(),
        default_amount,
    )
    .into()
}

/// Calls the crate rule `boost_set_override`
#[uniffi::export]
#[must_use]
pub fn boost_set_override(
    overrides: Vec<BoostOverride>,
    choice: Option<BoostOverrideChoice>,
    target: BoostOverrideTarget,
    name: String,
) -> Option<Vec<BoostOverride>> {
    overrides::set_override(
        &overrides.into_iter().map(Into::into).collect::<Vec<_>>(),
        choice.map(Into::into),
        target.into(),
        name,
    )
    .map(|v| v.into_iter().map(Into::into).collect())
}

/// Calls the crate rule `boost_valid_overrides`
#[uniffi::export]
#[must_use]
pub fn boost_valid_overrides(overrides: Vec<BoostOverride>) -> Vec<BoostOverride> {
    overrides::valid_overrides(&overrides.into_iter().map(Into::into).collect::<Vec<_>>())
        .into_iter()
        .map(Into::into)
        .collect()
}

/// Calls the crate rule `boost_on_demand_target`
#[uniffi::export]
#[must_use]
pub fn boost_on_demand_target(feed_guid: String) -> BoostOverrideTarget {
    overrides::on_demand_target(feed_guid).into()
}

/// Calls the crate rule `boost_amount_range`
#[uniffi::export]
#[must_use]
pub fn boost_amount_range() -> BoostAmountRange {
    BoostAmountRange {
        minimum: *overrides::AMOUNT_RANGE.start(),
        maximum: *overrides::AMOUNT_RANGE.end(),
    }
}

/// Calls the crate rule `spending_limit_remaining`
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
#[must_use]
pub fn spending_limit_remaining(limit: SpendingLimit, day: String) -> Option<i64> {
    limit::SpendingLimit::from(limit).remaining(&day)
}

/// Calls the crate rule `spending_limit_permits`
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
#[must_use]
pub fn spending_limit_permits(limit: SpendingLimit, amount: i64, day: String) -> bool {
    limit::SpendingLimit::from(limit).permits(amount, &day)
}

/// Calls the crate rule `spending_limit_recording`
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
#[must_use]
pub fn spending_limit_recording(limit: SpendingLimit, amount: i64, day: String) -> SpendingLimit {
    limit::SpendingLimit::from(limit)
        .recording(amount, &day)
        .into()
}

/// Calls the crate rule `spending_limit_from_stored`
///
/// Give `None` for `daily_sats` only when the store has no daily amount key.
/// When the key holds a value that is not an integer, give `Some(0)`.
#[uniffi::export]
#[must_use]
pub fn spending_limit_from_stored(
    daily_sats: Option<i64>,
    limit_off: bool,
    spent_sats: Option<i64>,
    spent_day: Option<String>,
    today: String,
) -> SpendingLimit {
    limit::spending_limit_from_stored(daily_sats, limit_off, spent_sats, spent_day, today).into()
}

/// Calls the crate rule `stored_daily_sats`
#[uniffi::export]
#[must_use]
pub fn stored_daily_sats(stored: Option<i64>) -> i64 {
    limit::stored_daily_sats(stored)
}

/// Gives the number of value payloads that `BoostPairing` keeps
///
/// The app gives it to the relay client as its replay count, so that each
/// replayed payload fits in the pairing list (Rainbrook ADR 0047 §The pairing).
#[uniffi::export]
#[must_use]
pub fn boost_pairing_capacity() -> u32 {
    u32::try_from(musicindex_api::boost::pairing::CAPACITY).unwrap_or(u32::MAX)
}

/// Calls the crate rule `daily_limit_constants`
#[uniffi::export]
#[must_use]
pub fn daily_limit_constants() -> DailyLimitConstants {
    DailyLimitConstants {
        minimum: *limit::CUSTOM_RANGE.start(),
        maximum: *limit::CUSTOM_RANGE.end(),
        default_daily_limit: limit::DEFAULT_DAILY_LIMIT.into(),
        fallback_daily_sats: limit::FALLBACK_DAILY_SATS,
        choices: limit::CHOICES.to_vec(),
    }
}

/// Calls the crate rule `day_key`
#[uniffi::export]
#[must_use]
pub fn day_key(year: i32, month: i32, day: i32) -> String {
    limit::day_key(year, month, day)
}

/// Calls the crate rule `daily_song_identity`
#[uniffi::export]
#[must_use]
pub fn daily_song_identity(payload: RelayValuePayload) -> Option<String> {
    song_record::song_identity(&payload.into())
}

impl From<record::BoostTlvRecord> for crate::nwc::NwcTlvRecord {
    fn from(v: record::BoostTlvRecord) -> Self {
        Self {
            tlv_type: v.tlv_type,
            value: v.value,
        }
    }
}

/// The boost action (`boost` or `auto`).
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Enum)]
pub enum BoostAction {
    Boost,
    Auto,
}
impl From<BoostAction> for record::BoostAction {
    fn from(value: BoostAction) -> Self {
        match value {
            BoostAction::Boost => Self::Boost,
            BoostAction::Auto => Self::Auto,
        }
    }
}
/// The sender texts supplied by the app.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BoostSender {
    pub message: Option<String>,
    pub sender_name: Option<String>,
    pub app_name: String,
    /// The version of the app.
    pub app_version: Option<String>,
}
impl From<BoostSender> for record::BoostSender {
    fn from(value: BoostSender) -> Self {
        Self {
            message: value.message,
            sender_name: value.sender_name,
            app_name: value.app_name,
            app_version: value.app_version,
        }
    }
}
/// The source of the show of a boost (musicindex ADR 0146 R-BOOSTSONG-2 item 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BoostShowSource {
    /// The live item that plays.
    LiveItem,
    /// The last show payload of the stream that plays.
    ShowPayload,
    /// The station that plays.
    Station,
    /// The episode that contains the song.
    Episode,
}
impl From<BoostShowSource> for record::BoostShowSource {
    fn from(value: BoostShowSource) -> Self {
        match value {
            BoostShowSource::LiveItem => Self::LiveItem,
            BoostShowSource::ShowPayload => Self::ShowPayload,
            BoostShowSource::Station => Self::Station,
            BoostShowSource::Episode => Self::Episode,
        }
    }
}
impl From<record::BoostShowSource> for BoostShowSource {
    fn from(value: record::BoostShowSource) -> Self {
        match value {
            record::BoostShowSource::LiveItem => Self::LiveItem,
            record::BoostShowSource::ShowPayload => Self::ShowPayload,
            record::BoostShowSource::Station => Self::Station,
            record::BoostShowSource::Episode => Self::Episode,
        }
    }
}
/// The show of a boost and its source (musicindex ADR 0146 R-BOOSTSONG-2).
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BoostShow {
    pub title: String,
    pub source: BoostShowSource,
}
impl From<BoostShow> for record::BoostShow {
    fn from(value: BoostShow) -> Self {
        Self {
            title: value.title,
            source: value.source.into(),
        }
    }
}
impl From<record::BoostShow> for BoostShow {
    fn from(value: record::BoostShow) -> Self {
        Self {
            title: value.title,
            source: value.source.into(),
        }
    }
}
/// The feed that the record names
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct BoostFeed {
    /// The feed key of the phone. A private feed has a private key.
    pub key: String,
    /// The RSS URL of the feed.
    pub url: String,
}
impl From<BoostFeed> for record::BoostFeed {
    fn from(value: BoostFeed) -> Self {
        Self {
            key: value.key,
            url: value.url,
        }
    }
}
/// The values shared by each part and retry of one boost.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BoostContext {
    pub action: BoostAction,
    pub uuid: String,
    /// The show that plays, from `boost_show` (musicindex ADR 0146 R-BOOSTSONG-2 item 5).
    pub show: Option<BoostShow>,
    /// The index feed title of the song payload, kept by its feed GUID (R-BOOSTSONG-3 item 2).
    pub song_feed_title: Option<String>,
    /// The feed that the record names. For a song, this is the feed of the song.
    pub feed: Option<BoostFeed>,
    /// The playback position in seconds. The app gives none for a live stream and for a song in an episode.
    pub position_seconds: Option<f64>,
}
impl From<BoostContext> for record::BoostContext {
    fn from(value: BoostContext) -> Self {
        Self {
            action: value.action.into(),
            uuid: value.uuid,
            show: value.show.map(Into::into),
            song_feed_title: value.song_feed_title,
            feed: value.feed.map(Into::into),
            position_seconds: value.position_seconds,
        }
    }
}
/// Gives the show of a boost: the first source with a title
/// (musicindex ADR 0146 R-BOOSTSONG-2 item 1). Give the name of a station only when it plays.
#[must_use]
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_show(
    live_item_title: Option<String>,
    show_payload_title: Option<String>,
    playing_station_name: Option<String>,
) -> Option<BoostShow> {
    record::boost_show(
        live_item_title.as_deref(),
        show_payload_title.as_deref(),
        playing_station_name.as_deref(),
    )
    .map(Into::into)
}
/// Gives the show payload title to keep after a payload arrives
/// (musicindex ADR 0146 R-BOOSTSONG-2 item 4). Remove the kept value when a different stream starts.
#[must_use]
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_kept_show_title(kept: Option<String>, payload: RelayValuePayload) -> Option<String> {
    record::kept_show_title(kept.as_deref(), &payload.into())
}
/// Gives the JSON text of one keysend boost part.
#[must_use]
#[uniffi::export]
pub fn boost_record_json(
    part: BoostPart,
    payload: RelayValuePayload,
    total_sats: i64,
    sender: BoostSender,
    context: BoostContext,
) -> String {
    record::boost_record_json(
        &part.into(),
        &payload.into(),
        total_sats,
        &sender.into(),
        &context.into(),
    )
}
/// Gives the boost record, then the custom record when one applies.
#[must_use]
#[uniffi::export]
pub fn boost_tlv_records(
    part: BoostPart,
    payload: RelayValuePayload,
    total_sats: i64,
    sender: BoostSender,
    context: BoostContext,
) -> Vec<crate::nwc::NwcTlvRecord> {
    record::boost_tlv_records(
        &part.into(),
        &payload.into(),
        total_sats,
        &sender.into(),
        &context.into(),
    )
    .into_iter()
    .map(Into::into)
    .collect()
}
/// Gives the app name when the app supplies empty text.
#[must_use]
#[uniffi::export]
pub fn boost_default_app_name() -> String {
    record::DEFAULT_APP_NAME.into()
}

/// An error from a lightning address step (Rainbrook ADR 0023).
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Error)]
pub enum LightningAddressError {
    InvalidResponse,
    NotPayRequest,
    InsecureCallback,
    AmountOutOfRange,
    InvoiceAmountMismatch,
    NotKeysend,
    ServiceError { reason: String },
}
impl std::fmt::Display for LightningAddressError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for LightningAddressError {}
impl From<musicindex_api::boost::lightning_address::LightningAddressError>
    for LightningAddressError
{
    fn from(value: musicindex_api::boost::lightning_address::LightningAddressError) -> Self {
        use musicindex_api::boost::lightning_address::LightningAddressError as E;
        match value {
            E::InvalidResponse => Self::InvalidResponse,
            E::NotPayRequest => Self::NotPayRequest,
            E::InsecureCallback => Self::InsecureCallback,
            E::AmountOutOfRange => Self::AmountOutOfRange,
            E::InvoiceAmountMismatch => Self::InvoiceAmountMismatch,
            E::NotKeysend => Self::NotKeysend,
            E::ServiceError { reason } => Self::ServiceError { reason },
        }
    }
}

/// The callback and limits of an LNURL pay request.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LightningAddressPayRequest {
    pub callback: String,
    pub min_sendable: i64,
    pub max_sendable: i64,
    pub comment_allowed: u32,
    pub accepts_payer_name: bool,
}
impl From<musicindex_api::boost::lightning_address::PayRequest> for LightningAddressPayRequest {
    fn from(value: musicindex_api::boost::lightning_address::PayRequest) -> Self {
        Self {
            callback: value.callback,
            min_sendable: value.min_sendable,
            max_sendable: value.max_sendable,
            comment_allowed: value.comment_allowed,
            accepts_payer_name: value.accepts_payer_name,
        }
    }
}
impl From<LightningAddressPayRequest> for musicindex_api::boost::lightning_address::PayRequest {
    fn from(value: LightningAddressPayRequest) -> Self {
        Self {
            callback: value.callback,
            min_sendable: value.min_sendable,
            max_sendable: value.max_sendable,
            comment_allowed: value.comment_allowed,
            accepts_payer_name: value.accepts_payer_name,
        }
    }
}

/// The key and custom records of a keysend answer.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LightningAddressKeysendTarget {
    pub pubkey: String,
    pub records: Vec<crate::nwc::NwcTlvRecord>,
}

/// Gives the keysend URL of an address.
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "the binding takes owned values"
)]
#[uniffi::export]
pub fn lightning_address_keysend_url(name: String, host: String) -> String {
    musicindex_api::boost::lightning_address::keysend_url(&name, &host)
}

/// Gives the LNURL pay request URL of an address.
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "the binding takes owned values"
)]
#[uniffi::export]
pub fn lightning_address_pay_request_url(name: String, host: String) -> String {
    musicindex_api::boost::lightning_address::pay_request_url(&name, &host)
}

/// Reads a keysend answer.
/// # Errors
/// Gives the error of the crate.
#[expect(
    clippy::needless_pass_by_value,
    reason = "the binding takes owned values"
)]
#[uniffi::export]
pub fn lightning_address_decode_keysend(
    body: Vec<u8>,
) -> Result<LightningAddressKeysendTarget, LightningAddressError> {
    musicindex_api::boost::lightning_address::decode_keysend(&body)
        .map(|v| LightningAddressKeysendTarget {
            pubkey: v.pubkey,
            records: v.records.into_iter().map(Into::into).collect(),
        })
        .map_err(Into::into)
}

/// Reads an LNURL pay request.
/// # Errors
/// Gives the error of the crate.
#[expect(
    clippy::needless_pass_by_value,
    reason = "the binding takes owned values"
)]
#[uniffi::export]
pub fn lightning_address_decode_pay_request(
    body: Vec<u8>,
) -> Result<LightningAddressPayRequest, LightningAddressError> {
    musicindex_api::boost::lightning_address::decode_pay_request(&body)
        .map(Into::into)
        .map_err(Into::into)
}

/// Adds the amount, comment, and payer name to the callback text.
/// # Errors
/// Gives the error of the crate.
#[expect(
    clippy::needless_pass_by_value,
    reason = "the binding takes owned values"
)]
#[uniffi::export]
pub fn lightning_address_callback_url(
    request: LightningAddressPayRequest,
    amount_msat: i64,
    comment: String,
    payer_name: Option<String>,
) -> Result<String, LightningAddressError> {
    musicindex_api::boost::lightning_address::callback_url(
        &request.into(),
        amount_msat,
        &comment,
        payer_name.as_deref(),
    )
    .map_err(Into::into)
}

/// Reads an invoice and checks its amount.
/// # Errors
/// Gives the error of the crate.
#[expect(
    clippy::needless_pass_by_value,
    reason = "the binding takes owned values"
)]
#[uniffi::export]
pub fn lightning_address_decode_invoice(
    body: Vec<u8>,
    amount_msat: i64,
) -> Result<String, LightningAddressError> {
    musicindex_api::boost::lightning_address::decode_invoice(&body, amount_msat).map_err(Into::into)
}

/// Gives the sender message, or a comment with the app name.
#[must_use]
#[uniffi::export]
pub fn lightning_address_comment(sender: BoostSender) -> String {
    musicindex_api::boost::lightning_address::comment(&sender.into())
}

/// Gives the BOLT11 amount without signature or checksum checks.
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "the binding takes owned values"
)]
#[uniffi::export]
pub fn bolt11_amount_msat(invoice: String) -> Option<i64> {
    musicindex_api::boost::bolt11::amount_msat(&invoice)
}

/// The boost settings defaults and text lengths.
#[expect(
    clippy::struct_excessive_bools,
    reason = "the binding gives the four switch defaults of api task 035"
)]
#[derive(Clone, Debug, uniffi::Record)]
pub struct BoostSettingsConstants {
    pub default_amount_sats: i64,
    pub max_message_length: u32,
    pub max_name_length: u32,
    pub default_app_name: String,
    pub minimum_play_seconds_minimum: i64,
    pub minimum_play_seconds_maximum: i64,
    pub default_minimum_play_seconds: i64,
    pub default_enabled: bool,
    pub default_stations_and_live_items: bool,
    pub default_once_per_song_each_day: bool,
    pub default_episodes_without_songs: bool,
}

/// Gives the boost settings constants.
#[must_use]
#[uniffi::export]
pub fn boost_settings_constants() -> BoostSettingsConstants {
    BoostSettingsConstants {
        default_amount_sats: settings::DEFAULT_AMOUNT_SATS,
        max_message_length: u32::try_from(settings::MAX_MESSAGE_LENGTH).unwrap_or(u32::MAX),
        max_name_length: u32::try_from(settings::MAX_NAME_LENGTH).unwrap_or(u32::MAX),
        default_app_name: record::DEFAULT_APP_NAME.into(),
        minimum_play_seconds_minimum: *settings::MINIMUM_PLAY_SECONDS_RANGE.start(),
        minimum_play_seconds_maximum: *settings::MINIMUM_PLAY_SECONDS_RANGE.end(),
        default_minimum_play_seconds: settings::DEFAULT_MINIMUM_PLAY_SECONDS,
        default_enabled: settings::DEFAULT_ENABLED,
        default_stations_and_live_items: settings::DEFAULT_STATIONS_AND_LIVE_ITEMS,
        default_once_per_song_each_day: settings::DEFAULT_ONCE_PER_SONG_EACH_DAY,
        default_episodes_without_songs: settings::DEFAULT_EPISODES_WITHOUT_SONGS,
    }
}

/// A valid field value or an error text.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BoostNumberEdit {
    Valid { value: i64 },
    Invalid { text: String },
}
impl From<settings::FieldEdit<i64>> for BoostNumberEdit {
    fn from(value: settings::FieldEdit<i64>) -> Self {
        match value {
            settings::FieldEdit::Valid(value) => Self::Valid { value },
            settings::FieldEdit::Invalid(text) => Self::Invalid { text },
        }
    }
}

/// A valid field value or an error text.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BoostTextEdit {
    Valid { value: String },
    Invalid { text: String },
}
impl From<settings::FieldEdit<String>> for BoostTextEdit {
    fn from(value: settings::FieldEdit<String>) -> Self {
        match value {
            settings::FieldEdit::Valid(value) => Self::Valid { value },
            settings::FieldEdit::Invalid(text) => Self::Invalid { text },
        }
    }
}

/// Calls the crate rule `parse_amount`.
#[must_use]
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_parse_amount(text: String) -> Option<i64> {
    settings::parse_amount(&text)
}

/// Calls the crate rule `parse_minimum_play_seconds`.
#[must_use]
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_parse_minimum_play_seconds(text: String) -> Option<i64> {
    settings::parse_minimum_play_seconds(&text)
}

/// Calls the crate rule `edit_amount`.
#[must_use]
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_edit_amount(text: String, stored: i64, language: String) -> BoostNumberEdit {
    settings::edit_amount(&text, stored, Language::from_tag(&language)).into()
}

/// Calls the crate rule `edit_minimum_play_seconds`.
#[must_use]
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_edit_minimum_play_seconds(
    text: String,
    stored: i64,
    language: String,
) -> BoostNumberEdit {
    settings::edit_minimum_play_seconds(&text, stored, Language::from_tag(&language)).into()
}

/// Calls the crate rule `edit_daily_limit`.
#[must_use]
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_edit_daily_limit(text: String, stored: i64, language: String) -> BoostNumberEdit {
    settings::edit_daily_limit(&text, stored, Language::from_tag(&language)).into()
}

/// Calls the crate rule `edit_message`.
#[must_use]
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_edit_message(text: String, language: String) -> BoostTextEdit {
    settings::edit_message(&text, Language::from_tag(&language)).into()
}

/// Calls the crate rule `edit_sender_name`.
#[must_use]
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_edit_sender_name(text: String, language: String) -> BoostTextEdit {
    settings::edit_sender_name(&text, Language::from_tag(&language)).into()
}

/// Calls the crate rule `stored_amount_sats`.
#[must_use]
#[uniffi::export]
pub fn boost_stored_amount_sats(stored: Option<i64>) -> i64 {
    settings::stored_amount_sats(stored)
}

/// Calls the crate rule `stored_minimum_play_seconds`.
#[must_use]
#[uniffi::export]
pub fn boost_stored_minimum_play_seconds(stored: Option<i64>) -> i64 {
    settings::stored_minimum_play_seconds(stored)
}

/// Calls the crate rule `cut_message`.
#[must_use]
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_cut_message(text: String) -> String {
    settings::cut_message(&text)
}

/// Calls the crate rule `cut_name`.
#[must_use]
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_cut_name(text: String) -> String {
    settings::cut_name(&text)
}

/// The binding value for `BoostPaymentResult`.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BoostPaymentResult {
    Confirmed,
    Failed,
    Unknown,
}
impl From<BoostPaymentResult> for payer::BoostPaymentResult {
    fn from(v: BoostPaymentResult) -> Self {
        match v {
            BoostPaymentResult::Confirmed => Self::Confirmed,
            BoostPaymentResult::Failed => Self::Failed,
            BoostPaymentResult::Unknown => Self::Unknown,
        }
    }
}
impl From<payer::BoostPaymentResult> for BoostPaymentResult {
    fn from(v: payer::BoostPaymentResult) -> Self {
        match v {
            payer::BoostPaymentResult::Confirmed => Self::Confirmed,
            payer::BoostPaymentResult::Failed => Self::Failed,
            payer::BoostPaymentResult::Unknown => Self::Unknown,
        }
    }
}

/// The binding value for `BoostFailure`.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BoostFailure {
    WalletError { code: String, message: String },
    Unsupported,
    InvalidResponse,
    NotSent,
    LightningAddress,
}
impl From<BoostFailure> for payer::BoostFailure {
    fn from(v: BoostFailure) -> Self {
        match v {
            BoostFailure::WalletError { code, message } => Self::WalletError { code, message },
            BoostFailure::Unsupported => Self::Unsupported,
            BoostFailure::InvalidResponse => Self::InvalidResponse,
            BoostFailure::NotSent => Self::NotSent,
            BoostFailure::LightningAddress => Self::LightningAddress,
        }
    }
}
impl From<payer::BoostFailure> for BoostFailure {
    fn from(v: payer::BoostFailure) -> Self {
        match v {
            payer::BoostFailure::WalletError { code, message } => {
                Self::WalletError { code, message }
            }
            payer::BoostFailure::Unsupported => Self::Unsupported,
            payer::BoostFailure::InvalidResponse => Self::InvalidResponse,
            payer::BoostFailure::NotSent => Self::NotSent,
            payer::BoostFailure::LightningAddress => Self::LightningAddress,
        }
    }
}

/// The binding value for `BoostRetryPayment`.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BoostRetryPayment {
    Keysend {
        pubkey: String,
        amount_msat: i64,
        tlv_records: Vec<crate::nwc::NwcTlvRecord>,
    },
    LightningAddress {
        name: String,
        host: String,
        amount_msat: i64,
        comment: String,
        tlv_records: Option<Vec<crate::nwc::NwcTlvRecord>>,
        payer_name: Option<String>,
    },
}
impl From<BoostRetryPayment> for payer::BoostRetryPayment {
    fn from(v: BoostRetryPayment) -> Self {
        match v {
            BoostRetryPayment::Keysend {
                pubkey,
                amount_msat,
                tlv_records,
            } => Self::Keysend {
                pubkey,
                amount_msat,
                tlv_records: tlv_records.into_iter().map(Into::into).collect(),
            },
            BoostRetryPayment::LightningAddress {
                name,
                host,
                amount_msat,
                comment,
                tlv_records,
                payer_name,
            } => Self::LightningAddress {
                name,
                host,
                amount_msat,
                comment,
                tlv_records: tlv_records.map(|v| v.into_iter().map(Into::into).collect()),
                payer_name,
            },
        }
    }
}
impl From<payer::BoostRetryPayment> for BoostRetryPayment {
    fn from(v: payer::BoostRetryPayment) -> Self {
        match v {
            payer::BoostRetryPayment::Keysend {
                pubkey,
                amount_msat,
                tlv_records,
            } => Self::Keysend {
                pubkey,
                amount_msat,
                tlv_records: tlv_records.into_iter().map(Into::into).collect(),
            },
            payer::BoostRetryPayment::LightningAddress {
                name,
                host,
                amount_msat,
                comment,
                tlv_records,
                payer_name,
            } => Self::LightningAddress {
                name,
                host,
                amount_msat,
                comment,
                tlv_records: tlv_records.map(|v| v.into_iter().map(Into::into).collect()),
                payer_name,
            },
        }
    }
}

/// The binding value for `BoostPaymentPath`.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BoostPaymentPath {
    Keysend,
    Invoice,
}
impl From<BoostPaymentPath> for payer::BoostPaymentPath {
    fn from(v: BoostPaymentPath) -> Self {
        match v {
            BoostPaymentPath::Keysend => Self::Keysend,
            BoostPaymentPath::Invoice => Self::Invoice,
        }
    }
}
impl From<payer::BoostPaymentPath> for BoostPaymentPath {
    fn from(v: payer::BoostPaymentPath) -> Self {
        match v {
            payer::BoostPaymentPath::Keysend => Self::Keysend,
            payer::BoostPaymentPath::Invoice => Self::Invoice,
        }
    }
}

/// The binding value for `BoostPartKind`.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BoostPartKind {
    Keysend,
    LightningAddress,
}
impl From<BoostPartKind> for payer::BoostPartKind {
    fn from(v: BoostPartKind) -> Self {
        match v {
            BoostPartKind::Keysend => Self::Keysend,
            BoostPartKind::LightningAddress => Self::LightningAddress,
        }
    }
}
impl From<payer::BoostPartKind> for BoostPartKind {
    fn from(v: payer::BoostPartKind) -> Self {
        match v {
            payer::BoostPartKind::Keysend => Self::Keysend,
            payer::BoostPartKind::LightningAddress => Self::LightningAddress,
        }
    }
}

/// The binding value for `BoostPayerInput`.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BoostPayerInput {
    Fetched {
        status: u16,
        body: Vec<u8>,
    },
    FetchFailed,
    WalletAnswered {
        outcomes: Vec<crate::nwc::NwcPaymentOutcome>,
    },
    WalletFailed,
}
impl From<BoostPayerInput> for payer::PayerInput {
    fn from(v: BoostPayerInput) -> Self {
        match v {
            BoostPayerInput::Fetched { status, body } => Self::Fetched { status, body },
            BoostPayerInput::FetchFailed => Self::FetchFailed,
            BoostPayerInput::WalletAnswered { outcomes } => Self::WalletAnswered {
                outcomes: outcomes.into_iter().map(Into::into).collect(),
            },
            BoostPayerInput::WalletFailed => Self::WalletFailed,
        }
    }
}

impl From<crate::nwc::NwcTlvRecord> for record::BoostTlvRecord {
    fn from(v: crate::nwc::NwcTlvRecord) -> Self {
        Self {
            tlv_type: v.tlv_type,
            value: v.value,
        }
    }
}
impl From<crate::nwc::NwcPaymentOutcome> for payer::WalletOutcome {
    fn from(v: crate::nwc::NwcPaymentOutcome) -> Self {
        use crate::nwc::NwcPaymentOutcome as O;
        match v {
            O::Paid => Self::Paid,
            O::Unsupported => Self::Unsupported,
            O::Timeout => Self::Timeout,
            O::InvalidResponse => Self::InvalidResponse,
            O::NotSent => Self::NotSent,
            O::WalletError { code, message } => Self::WalletError { code, message },
        }
    }
}
/// The result of one boost part.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct BoostPartResult {
    pub name: Option<String>,
    pub kind: BoostPartKind,
    pub msat: i64,
    pub result: BoostPaymentResult,
    pub failure: Option<BoostFailure>,
    pub retry: Option<BoostRetryPayment>,
    pub attempts: i64,
    pub path: Option<BoostPaymentPath>,
}
impl From<BoostPartResult> for payer::BoostPartResult {
    fn from(v: BoostPartResult) -> Self {
        Self::new(
            v.name,
            v.kind.into(),
            v.msat,
            v.result.into(),
            v.failure.map(Into::into),
            v.retry.map(Into::into),
            v.attempts,
            v.path.map(Into::into),
        )
    }
}
impl From<payer::BoostPartResult> for BoostPartResult {
    fn from(v: payer::BoostPartResult) -> Self {
        Self {
            name: v.name,
            kind: v.kind.into(),
            msat: v.msat,
            result: v.result.into(),
            failure: v.failure.map(Into::into),
            retry: v.retry.map(Into::into),
            attempts: v.attempts,
            path: v.path.map(Into::into),
        }
    }
}
/// One operation for the app.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BoostPayerEffect {
    Fetch {
        url: String,
    },
    Pay {
        payments: Vec<crate::nwc::NwcRequest>,
    },
    Finished {
        parts: Vec<BoostPartResult>,
    },
}
impl From<payer::PayerEffect> for BoostPayerEffect {
    fn from(v: payer::PayerEffect) -> Self {
        match v {
            payer::PayerEffect::Fetch { url } => Self::Fetch { url },
            payer::PayerEffect::Finished { parts } => Self::Finished {
                parts: parts.into_iter().map(Into::into).collect(),
            },
            payer::PayerEffect::Pay { payments } => Self::Pay {
                payments: payments
                    .into_iter()
                    .map(|p| match p {
                        payer::WalletPayment::Keysend {
                            pubkey,
                            amount_msat,
                            tlv_records,
                        } => crate::nwc::NwcRequest::PayKeysend {
                            pubkey,
                            amount_msat: u64::try_from(amount_msat).unwrap_or(0),
                            tlv_records: tlv_records.into_iter().map(Into::into).collect(),
                        },
                        payer::WalletPayment::Invoice { invoice } => {
                            crate::nwc::NwcRequest::PayInvoice { invoice }
                        }
                    })
                    .collect(),
            },
        }
    }
}
/// The payer state and its first operation.
#[derive(uniffi::Object)]
pub struct BoostPayer {
    inner: Mutex<(payer::BoostPayer, payer::PayerEffect)>,
}
#[uniffi::export]
impl BoostPayer {
    /// Makes a payer for a new boost.
    #[uniffi::constructor]
    #[must_use]
    pub fn pay(
        parts: Vec<BoostPart>,
        payload: RelayValuePayload,
        total_sats: i64,
        sender: BoostSender,
        context: BoostContext,
    ) -> Self {
        Self {
            inner: Mutex::new(payer::BoostPayer::pay(
                &parts.into_iter().map(Into::into).collect::<Vec<_>>(),
                &payload.into(),
                total_sats,
                &sender.into(),
                &context.into(),
            )),
        }
    }
    /// Makes a payer for the retryable parts.
    #[uniffi::constructor]
    #[must_use]
    pub fn retry(parts: Vec<BoostPartResult>) -> Self {
        Self {
            inner: Mutex::new(payer::BoostPayer::retry(
                parts.into_iter().map(Into::into).collect(),
            )),
        }
    }
    /// Gives the first operation.
    pub fn start(&self) -> BoostPayerEffect {
        crate::lock(&self.inner).1.clone().into()
    }
    /// Applies the result of the open operation.
    pub fn step(&self, input: BoostPayerInput) -> BoostPayerEffect {
        crate::lock(&self.inner).0.step(input.into()).into()
    }
}
/// Gives the counts from the part results.
#[uniffi::export]
#[must_use]
pub fn boost_result_summary(parts: Vec<BoostPartResult>) -> BoostResult {
    payer::summary(&parts.into_iter().map(Into::into).collect::<Vec<_>>()).into()
}

/// The binding value for `BoostEntryKind`.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BoostEntryKind {
    Auto,
    Manual,
}
impl From<BoostEntryKind> for history::BoostEntryKind {
    fn from(v: BoostEntryKind) -> Self {
        match v {
            BoostEntryKind::Auto => Self::Auto,
            BoostEntryKind::Manual => Self::Manual,
        }
    }
}
impl From<history::BoostEntryKind> for BoostEntryKind {
    fn from(v: history::BoostEntryKind) -> Self {
        match v {
            history::BoostEntryKind::Auto => Self::Auto,
            history::BoostEntryKind::Manual => Self::Manual,
        }
    }
}

/// The binding value for `BoostEntryResult`.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BoostEntryResult {
    Confirmed,
    PartlyFailed,
    Failed,
    NotKnownYet,
}
impl From<BoostEntryResult> for history::BoostEntryResult {
    fn from(v: BoostEntryResult) -> Self {
        match v {
            BoostEntryResult::Confirmed => Self::Confirmed,
            BoostEntryResult::PartlyFailed => Self::PartlyFailed,
            BoostEntryResult::Failed => Self::Failed,
            BoostEntryResult::NotKnownYet => Self::NotKnownYet,
        }
    }
}
impl From<history::BoostEntryResult> for BoostEntryResult {
    fn from(v: history::BoostEntryResult) -> Self {
        match v {
            history::BoostEntryResult::Confirmed => Self::Confirmed,
            history::BoostEntryResult::PartlyFailed => Self::PartlyFailed,
            history::BoostEntryResult::Failed => Self::Failed,
            history::BoostEntryResult::NotKnownYet => Self::NotKnownYet,
        }
    }
}

/// One history entry supplied by the app.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct BoostHistoryEntry {
    pub id: String,
    pub date_seconds: i64,
    pub kind: BoostEntryKind,
    pub title: String,
    pub artist: Option<String>,
    pub amount_sats: i64,
    pub message: Option<String>,
    pub parts: Vec<BoostPartResult>,
}
impl From<BoostHistoryEntry> for history::BoostHistoryEntry {
    fn from(v: BoostHistoryEntry) -> Self {
        Self {
            id: v.id,
            date_seconds: v.date_seconds,
            kind: v.kind.into(),
            title: v.title,
            artist: v.artist,
            amount_sats: v.amount_sats,
            message: v.message,
            parts: v.parts.into_iter().map(Into::into).collect(),
        }
    }
}
impl From<history::BoostHistoryEntry> for BoostHistoryEntry {
    fn from(v: history::BoostHistoryEntry) -> Self {
        Self {
            id: v.id,
            date_seconds: v.date_seconds,
            kind: v.kind.into(),
            title: v.title,
            artist: v.artist,
            amount_sats: v.amount_sats,
            message: v.message,
            parts: v.parts.into_iter().map(Into::into).collect(),
        }
    }
}

/// The stored history and the need to write it again.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct BoostStoredHistory {
    pub entries: Vec<BoostHistoryEntry>,
    pub rewrite: bool,
}
/// Gives the maximum number of history entries.
#[uniffi::export]
#[must_use]
pub fn boost_history_capacity() -> u32 {
    u32::try_from(history::CAPACITY).unwrap_or(u32::MAX)
}
/// Inserts an entry through the crate.
#[uniffi::export]
#[must_use]
pub fn boost_history_add(
    entries: Vec<BoostHistoryEntry>,
    entry: BoostHistoryEntry,
) -> Vec<BoostHistoryEntry> {
    let mut h = history::BoostHistory::new(entries.into_iter().map(Into::into).collect());
    h.add(entry.into());
    h.entries().iter().cloned().map(Into::into).collect()
}
/// Joins the entries of this session and the entries of the file through the crate.
#[uniffi::export]
#[must_use]
pub fn boost_history_merge(
    session: Vec<BoostHistoryEntry>,
    loaded: Vec<BoostHistoryEntry>,
) -> Vec<BoostHistoryEntry> {
    history::BoostHistory::merge(
        session.into_iter().map(Into::into).collect(),
        loaded.into_iter().map(Into::into).collect(),
    )
    .entries()
    .iter()
    .cloned()
    .map(Into::into)
    .collect()
}
/// Replaces an entry through the crate.
#[uniffi::export]
#[must_use]
pub fn boost_history_update(
    entries: Vec<BoostHistoryEntry>,
    entry: BoostHistoryEntry,
) -> Vec<BoostHistoryEntry> {
    let mut h = history::BoostHistory::new(entries.into_iter().map(Into::into).collect());
    h.update(entry.into());
    h.entries().iter().cloned().map(Into::into).collect()
}
/// Reads the stored history through the crate.
///
/// An app that cannot read the history file must not write over it. Bytes that are not a JSON array give no entry
/// and `rewrite` false. Before the app writes, it moves such a file to `<name>.unreadable-<seconds>`. If the move
/// fails, the app does not write the file.
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_read_history(bytes: Vec<u8>) -> BoostStoredHistory {
    let h = history::read_history(&bytes);
    BoostStoredHistory {
        entries: h
            .history
            .entries()
            .iter()
            .cloned()
            .map(Into::into)
            .collect(),
        rewrite: h.rewrite,
    }
}
/// Writes the stored history through the crate.
#[uniffi::export]
#[must_use]
pub fn boost_write_history(entries: Vec<BoostHistoryEntry>) -> Option<Vec<u8>> {
    history::write_history(&history::BoostHistory::new(
        entries.into_iter().map(Into::into).collect(),
    ))
}
/// Gives the entry value through the crate.
#[uniffi::export]
#[must_use]
pub fn boost_entry_result(entry: BoostHistoryEntry) -> BoostEntryResult {
    let e: history::BoostHistoryEntry = entry.into();
    e.result().into()
}
/// Gives the entry value through the crate.
#[uniffi::export]
#[must_use]
pub fn boost_entry_confirmed_sats(entry: BoostHistoryEntry) -> i64 {
    let e: history::BoostHistoryEntry = entry.into();
    e.confirmed_sats()
}
/// Gives the entry value through the crate.
#[uniffi::export]
#[must_use]
pub fn boost_entry_has_retryable_parts(entry: BoostHistoryEntry) -> bool {
    let e: history::BoostHistoryEntry = entry.into();
    e.has_retryable_parts()
}
/// Gives the number of retryable parts through the crate.
#[uniffi::export]
#[must_use]
pub fn boost_entry_retryable_count(entry: BoostHistoryEntry) -> i64 {
    let e: history::BoostHistoryEntry = entry.into();
    e.retryable_count()
}
/// Gives the sats that the daily limit records for a retry, through the crate.
#[uniffi::export]
#[must_use]
pub fn boost_retry_spent_sats(old: Vec<BoostPartResult>, new: Vec<BoostPartResult>) -> i64 {
    let old: Vec<payer::BoostPartResult> = old.into_iter().map(Into::into).collect();
    let new: Vec<payer::BoostPartResult> = new.into_iter().map(Into::into).collect();
    history::retry_spent_sats(&old, &new)
}
/// Gives true for a failed part with retry data, through the crate.
#[uniffi::export]
#[must_use]
pub fn boost_part_is_retryable(part: BoostPartResult) -> bool {
    payer::BoostPartResult::from(part).is_retryable()
}
/// Gives the entry value through the crate.
#[uniffi::export]
#[must_use]
pub fn boost_entry_retryable_sats(entry: BoostHistoryEntry) -> i64 {
    let e: history::BoostHistoryEntry = entry.into();
    e.retryable_sats()
}
/// Gives the entry value through the crate.
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_history_result_words(entry: BoostHistoryEntry, language: String) -> String {
    let e: history::BoostHistoryEntry = entry.into();
    history::result_words(&e, Language::from_tag(&language))
}
/// Gives the entry value through the crate.
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_history_result_line(entry: BoostHistoryEntry, language: String) -> String {
    let e: history::BoostHistoryEntry = entry.into();
    history::result_line(&e, Language::from_tag(&language))
}
/// Gives the result text through the crate.
#[uniffi::export]
#[must_use]
pub fn boost_history_entry_mark(result: BoostEntryResult) -> String {
    history::entry_mark(result.into()).into()
}
/// Gives the result text through the crate.
#[uniffi::export]
#[must_use]
pub fn boost_history_part_mark(result: BoostPaymentResult) -> String {
    history::part_mark(result.into()).into()
}
/// Gives the result text through the crate.
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_history_part_label(result: BoostPaymentResult, language: String) -> String {
    history::part_label(result.into(), Language::from_tag(&language))
}
/// Gives the part text through the crate.
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_history_path_text(part: BoostPartResult, language: String) -> String {
    history::path_text(&part.into(), Language::from_tag(&language))
}
/// Gives the part text through the crate.
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_history_reason_text(part: BoostPartResult, language: String) -> Option<String> {
    history::reason_text(&part.into(), Language::from_tag(&language))
}

/// The binding value for `BoostRouteRow`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BoostRouteRow {
    pub share: BoostShare,
    pub name: String,
    pub full_address: String,
    pub short_address: String,
    pub type_text: String,
    pub shares_text: String,
    pub fee: bool,
    pub fraction: f64,
    pub percentage_text: String,
    pub sats_text: String,
    pub fee_text: Option<String>,
}
impl From<routes::RouteRow> for BoostRouteRow {
    fn from(v: routes::RouteRow) -> Self {
        Self {
            share: v.share.into(),
            name: v.name,
            full_address: v.full_address,
            short_address: v.short_address,
            type_text: v.type_text,
            shares_text: v.shares_text,
            fee: v.fee,
            fraction: v.fraction,
            percentage_text: v.percentage_text,
            sats_text: v.sats_text,
            fee_text: v.fee_text,
        }
    }
}

/// The binding value for `BoostRouteSegment`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BoostRouteSegment {
    pub name: String,
    pub rows: Vec<BoostRouteRow>,
    pub is_other: bool,
    pub fraction: f64,
    pub fee: bool,
}
impl From<routes::RouteSegment> for BoostRouteSegment {
    fn from(v: routes::RouteSegment) -> Self {
        Self {
            name: v.name,
            rows: v.rows.into_iter().map(Into::into).collect(),
            is_other: v.is_other,
            fraction: v.fraction,
            fee: v.fee,
        }
    }
}

/// The binding value for `BoostRouteGroup`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BoostRouteGroup {
    pub title: String,
    pub rows: Vec<BoostRouteRow>,
    pub empty_text: String,
}
impl From<routes::RouteGroup> for BoostRouteGroup {
    fn from(v: routes::RouteGroup) -> Self {
        Self {
            title: v.title,
            rows: v.rows.into_iter().map(Into::into).collect(),
            empty_text: v.empty_text,
        }
    }
}

/// The binding value for `BoostRoutes`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BoostRoutes {
    pub segments: Vec<BoostRouteSegment>,
    pub accessibility_name: String,
    pub names_line: String,
    pub groups: Vec<BoostRouteGroup>,
}
impl From<routes::BoostRoutes> for BoostRoutes {
    fn from(v: routes::BoostRoutes) -> Self {
        Self {
            segments: v.segments.into_iter().map(Into::into).collect(),
            accessibility_name: v.accessibility_name,
            names_line: v.names_line,
            groups: v.groups.into_iter().map(Into::into).collect(),
        }
    }
}

/// The binding value for `ManualBoostPreview`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ManualBoostPreview {
    pub shares: Vec<BoostShare>,
    pub routing_fee_sats: i64,
    pub amount_sats: i64,
    pub unpaid_sats: i64,
    pub sent_sats: i64,
}
impl From<sheet::ManualBoostPreview> for ManualBoostPreview {
    fn from(v: sheet::ManualBoostPreview) -> Self {
        Self {
            shares: v.shares.into_iter().map(Into::into).collect(),
            routing_fee_sats: v.routing_fee_sats,
            amount_sats: v.amount_sats,
            unpaid_sats: v.unpaid_sats,
            sent_sats: v.sent_sats,
        }
    }
}
impl From<ManualBoostPreview> for sheet::ManualBoostPreview {
    fn from(v: ManualBoostPreview) -> Self {
        Self {
            shares: v.shares.into_iter().map(Into::into).collect(),
            routing_fee_sats: v.routing_fee_sats,
            amount_sats: v.amount_sats,
            unpaid_sats: v.unpaid_sats,
            sent_sats: v.sent_sats,
        }
    }
}

/// Calls the crate rule `boost_routes`
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_routes(shares: Vec<BoostShare>, language: String) -> BoostRoutes {
    routes::BoostRoutes::new(
        &shares.into_iter().map(Into::into).collect::<Vec<_>>(),
        Language::from_tag(&language),
    )
    .into()
}

/// Calls the crate rule `boost_routing_fee_sats`
#[uniffi::export]
#[must_use]
pub fn boost_routing_fee_sats(parts: Vec<BoostPart>) -> i64 {
    sheet::routing_fee_sats(&parts.into_iter().map(Into::into).collect::<Vec<_>>())
}

/// Calls the crate rule `boost_manual_preview`
#[uniffi::export(default(episode_part = None))]
#[must_use]
pub fn boost_manual_preview(
    amount_sats: i64,
    destinations: Vec<RelayValueDestination>,
    episode_part: Option<EpisodePart>,
) -> ManualBoostPreview {
    sheet::ManualBoostPreview::new(
        amount_sats,
        &destinations.into_iter().map(Into::into).collect::<Vec<_>>(),
        episode_part.map(Into::into).as_ref(),
    )
    .into()
}

/// Gives the Send button text for `sent_sats`.
///
/// The app shows no Send button when there is no target.
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_send_button(preview: ManualBoostPreview, language: String) -> String {
    sheet::send_button(&preview.into(), Language::from_tag(&language))
}

/// Gives the text for the unpaid sats when `unpaid_sats` is nonzero.
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_unpaid_part(preview: ManualBoostPreview, language: String) -> Option<String> {
    sheet::unpaid_part(&preview.into(), Language::from_tag(&language))
}

/// Calls the crate rule `boost_routing_fee_estimate`
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_routing_fee_estimate(preview: ManualBoostPreview, language: String) -> String {
    sheet::routing_fee_estimate(&preview.into(), Language::from_tag(&language))
}

/// Calls the crate rule `boost_payments_footer`
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_payments_footer(
    target: ManualBoostTarget,
    preview: ManualBoostPreview,
    language: String,
) -> String {
    sheet::payments_footer(
        &target.into(),
        &preview.into(),
        Language::from_tag(&language),
    )
}

/// Calls the crate rule `boost_auto_boost_settings_value`
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_auto_boost_settings_value(
    enabled: bool,
    amount_sats: i64,
    language: String,
) -> String {
    sheet::auto_boost_settings_value(enabled, amount_sats, Language::from_tag(&language))
}

/// Calls the crate rule `boost_override_title`
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_override_title(target: BoostOverrideTarget, language: String) -> String {
    sheet::override_title(&target.into(), Language::from_tag(&language))
}

/// Calls the crate rule `boost_override_value`
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_override_value(choice: Option<BoostOverrideChoice>, language: String) -> String {
    sheet::override_value(
        choice.map(Into::into).as_ref(),
        Language::from_tag(&language),
    )
}

/// Calls the crate rule `boost_auto_boost_footer`
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_auto_boost_footer(language: String) -> String {
    sheet::auto_boost_footer(Language::from_tag(&language))
}

/// Calls the crate rule `boost_history_footer`
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_history_footer(language: String) -> String {
    sheet::history_footer(Language::from_tag(&language))
}

/// Calls the crate rule `boost_amount_range_text`
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_amount_range_text(language: String) -> String {
    sheet::amount_range_text(Language::from_tag(&language))
}

/// Calls the crate rule `sats_label`: "1 sat", "42.75 sats" or "5,000 sats"
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_sats_label(msat: i64, language: String) -> String {
    sheet::sats_label(msat, Language::from_tag(&language))
}

/// The binding value for `CountUnit`
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum CountUnit {
    Sat,
    Track,
    Release,
    Artist,
}

impl From<CountUnit> for status_text::CountUnit {
    fn from(unit: CountUnit) -> Self {
        match unit {
            CountUnit::Sat => Self::Sat,
            CountUnit::Track => Self::Track,
            CountUnit::Release => Self::Release,
            CountUnit::Artist => Self::Artist,
        }
    }
}

/// Formats a count with its unit through the crate
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_count_text(count: i64, unit: CountUnit, language: String) -> String {
    status_text::count_text(count, unit.into(), Language::from_tag(&language))
}

/// The track play and its value payload.
#[derive(Clone, Debug, uniffi::Record)]
pub struct BoostTrackValue {
    pub play: crate::relay::RelayTrackPlay,
    pub payload: Option<RelayValuePayload>,
    pub has_value: bool,
    /// `true` when the episode has songs, or `None` when the answer does not state it.
    pub has_songs: Option<bool>,
    #[uniffi(default = [])]
    pub splits: Vec<EpisodeSplit>,
}

/// Gives the track value URL through the crate, in the medium group of the
/// record (musicindex ADR 0149 R-PODSEARCH-5 item 4).
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_track_value_url(
    base: String,
    feed_guid: String,
    track_guid: String,
    group: crate::station::MediumGroup,
) -> Option<String> {
    musicindex_api::boost::track_value::track_value_url(
        &base,
        &feed_guid,
        &track_guid,
        group.into(),
    )
}

/// Reads the track value through the crate.
///
/// The app gives `has_value` to the heart and `payload` to the boost decision of the play.
/// Before the read ends, the heart gets no value (`None`).
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn boost_read_track_value(bytes: Vec<u8>, play_id: String) -> Option<BoostTrackValue> {
    track_value::read_track_value(&bytes, &play_id).map(Into::into)
}

impl From<track_value::TrackValue> for BoostTrackValue {
    fn from(value: track_value::TrackValue) -> Self {
        Self {
            has_value: value.has_value(),
            has_songs: value.has_songs,
            play: crate::relay::RelayTrackPlay {
                title: value.title,
                feed_guid: value.feed_guid,
                item_guid: value.item_guid,
                feed_title: value.feed_title,
                play_id: value.play_id,
                destinations: value.destinations.into_iter().map(Into::into).collect(),
            },
            payload: value.payload.map(Into::into),
            splits: value.splits.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<BoostTrackValue> for track_value::TrackValue {
    fn from(value: BoostTrackValue) -> Self {
        Self {
            title: value.play.title,
            feed_guid: value.play.feed_guid,
            item_guid: value.play.item_guid,
            feed_title: value.play.feed_title,
            play_id: value.play.play_id,
            destinations: value
                .play
                .destinations
                .into_iter()
                .map(Into::into)
                .collect(),
            payload: value.payload.map(Into::into),
            has_songs: value.has_songs,
            splits: value.splits.into_iter().map(Into::into).collect(),
        }
    }
}

/// The formats and versions of a track.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct TrackMedia {
    pub candidates: Vec<crate::feed::MediaCandidate>,
    pub versions: Vec<crate::feed::MediaCandidate>,
}

/// Reads the source fields of a track play answer.
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes owned input values"
)]
pub fn read_track_media(bytes: Vec<u8>) -> Option<TrackMedia> {
    let media = musicindex_api::boost::track_value::read_track_media(&bytes)?;
    Some(TrackMedia {
        candidates: media.candidates.into_iter().map(Into::into).collect(),
        versions: media.versions.into_iter().map(Into::into).collect(),
    })
}

/// The recipients of an episode split
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum EpisodeSplitTarget {
    Remote {
        feed_guid: String,
        item_guid: String,
    },
    Local {
        destinations: Vec<RelayValueDestination>,
    },
}

/// One value time split of an episode
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct EpisodeSplit {
    pub start: f64,
    pub duration: Option<f64>,
    pub percentage: f64,
    pub target: EpisodeSplitTarget,
}

impl From<EpisodeSplitTarget> for track_value::EpisodeSplitTarget {
    fn from(value: EpisodeSplitTarget) -> Self {
        match value {
            EpisodeSplitTarget::Remote {
                feed_guid,
                item_guid,
            } => Self::Remote {
                feed_guid,
                item_guid,
            },
            EpisodeSplitTarget::Local { destinations } => Self::Local {
                destinations: destinations.into_iter().map(Into::into).collect(),
            },
        }
    }
}

impl From<EpisodeSplit> for track_value::EpisodeSplit {
    fn from(value: EpisodeSplit) -> Self {
        Self {
            start: value.start,
            duration: value.duration,
            percentage: value.percentage,
            target: value.target.into(),
        }
    }
}

impl From<track_value::EpisodeSplitTarget> for EpisodeSplitTarget {
    fn from(value: track_value::EpisodeSplitTarget) -> Self {
        match value {
            track_value::EpisodeSplitTarget::Remote {
                feed_guid,
                item_guid,
            } => Self::Remote {
                feed_guid,
                item_guid,
            },
            track_value::EpisodeSplitTarget::Local { destinations } => Self::Local {
                destinations: destinations.into_iter().map(Into::into).collect(),
            },
        }
    }
}

impl From<track_value::EpisodeSplit> for EpisodeSplit {
    fn from(value: track_value::EpisodeSplit) -> Self {
        Self {
            start: value.start,
            duration: value.duration,
            percentage: value.percentage,
            target: value.target.into(),
        }
    }
}

/// An input to the episode song model
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum EpisodeSongsEvent {
    NodeOptions {
        options: NodeOptions,
    },
    Open,
    Position {
        position: f64,
    },
    SheetOpened {
        position: f64,
    },
    Response {
        request: u64,
        status: u16,
        retry_after: Option<String>,
        body: Vec<u8>,
        now_ms: u64,
    },
    NetworkFailed {
        request: u64,
    },
    Clock {
        now_ms: u64,
    },
    AppResumed {
        now_ms: u64,
    },
    AppPaused,
}

impl From<EpisodeSongsEvent> for episode::EpisodeSongsEvent {
    fn from(event: EpisodeSongsEvent) -> Self {
        match event {
            EpisodeSongsEvent::NodeOptions { options } => Self::NodeOptions {
                options: options.into(),
            },
            EpisodeSongsEvent::Open => Self::Open,
            EpisodeSongsEvent::Position { position } => Self::Position { position },
            EpisodeSongsEvent::SheetOpened { position } => Self::SheetOpened { position },
            EpisodeSongsEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            } => Self::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            },
            EpisodeSongsEvent::NetworkFailed { request } => Self::NetworkFailed { request },
            EpisodeSongsEvent::Clock { now_ms } => Self::Clock { now_ms },
            EpisodeSongsEvent::AppResumed { now_ms } => Self::AppResumed { now_ms },
            EpisodeSongsEvent::AppPaused => Self::AppPaused,
        }
    }
}

/// The result of the song read
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum EpisodeSongState {
    Reading,
    Known,
    Unknown,
    Failed,
}

impl From<episode::EpisodeSongState> for EpisodeSongState {
    fn from(value: episode::EpisodeSongState) -> Self {
        match value {
            episode::EpisodeSongState::Reading => Self::Reading,
            episode::EpisodeSongState::Known => Self::Known,
            episode::EpisodeSongState::Unknown => Self::Unknown,
            episode::EpisodeSongState::Failed => Self::Failed,
        }
    }
}

/// The title, artist and image of the current known song
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct EpisodeSongDisplay {
    pub title: String,
    pub artist: Option<String>,
    pub image_url: Option<String>,
}

impl From<&episode::EpisodeSongDisplay> for EpisodeSongDisplay {
    fn from(value: &episode::EpisodeSongDisplay) -> Self {
        Self {
            title: value.title.clone(),
            artist: value.artist.clone(),
            image_url: value.image_url.clone(),
        }
    }
}

/// One remote split in the episode song list
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct EpisodeSongRow {
    pub split: u32,
    pub start: f64,
    /// `None` while the song is not read and after a failed read
    pub title: Option<String>,
    /// `true` when the title is the text "Unknown song", which has the muted
    /// color. An `Unknown` song with no recipient has its own title.
    pub is_title_unknown: bool,
    pub artist: Option<String>,
    pub image_url: Option<String>,
    pub state: EpisodeSongState,
}

impl From<episode::EpisodeSongRow> for EpisodeSongRow {
    fn from(value: episode::EpisodeSongRow) -> Self {
        Self {
            split: u32::try_from(value.split).unwrap_or(u32::MAX),
            start: value.start,
            title: value.title,
            is_title_unknown: value.is_title_unknown,
            artist: value.artist,
            image_url: value.image_url,
            state: value.state.into(),
        }
    }
}

/// The start for navigation and the end for payment
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct EpisodeSongRange {
    pub split: u32,
    pub start: f64,
    pub end: Option<f64>,
}

impl From<episode::EpisodeSongRange> for EpisodeSongRange {
    fn from(value: episode::EpisodeSongRange) -> Self {
        Self {
            split: u32::try_from(value.split).unwrap_or(u32::MAX),
            start: value.start,
            end: value.end,
        }
    }
}

impl From<EpisodeSongRange> for episode::EpisodeSongRange {
    fn from(value: EpisodeSongRange) -> Self {
        Self {
            split: value.split as usize,
            start: value.start,
            end: value.end,
        }
    }
}

/// The result of a manual boost lookup
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
#[expect(
    clippy::large_enum_variant,
    reason = "The result contains the payment data"
)]
pub enum EpisodeBoost {
    Ready {
        target: Option<ManualBoostTarget>,
        show: Option<BoostShow>,
        note: Option<String>,
    },
    Reading,
    Failed,
}

impl From<episode::EpisodeBoost> for EpisodeBoost {
    fn from(value: episode::EpisodeBoost) -> Self {
        match value {
            episode::EpisodeBoost::Ready { target, show, note } => Self::Ready {
                target: target.map(Into::into),
                show: show.map(Into::into),
                note,
            },
            episode::EpisodeBoost::Reading => Self::Reading,
            episode::EpisodeBoost::Failed => Self::Failed,
        }
    }
}

/// The result of an automatic song payment lookup
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
#[expect(
    clippy::large_enum_variant,
    reason = "The result contains the payment data"
)]
pub enum EpisodeSongPayment {
    Reading,
    Known {
        payload: RelayValuePayload,
        show: Option<BoostShow>,
    },
    Unknown,
    Failed,
}

impl From<episode::EpisodeSongPayment> for EpisodeSongPayment {
    fn from(value: episode::EpisodeSongPayment) -> Self {
        match value {
            episode::EpisodeSongPayment::Known { payload, show } => Self::Known {
                payload: payload.into(),
                show: show.map(Into::into),
            },
            episode::EpisodeSongPayment::Reading => Self::Reading,
            episode::EpisodeSongPayment::Unknown => Self::Unknown,
            episode::EpisodeSongPayment::Failed => Self::Failed,
        }
    }
}

/// The episode song model for one play
#[derive(Debug, uniffi::Object)]
pub struct EpisodeSongs {
    model: Mutex<episode::EpisodeSongs>,
}

/// Makes the song model if the feed and item keys are public
#[uniffi::export]
#[must_use]
pub fn new_episode_songs(base_url: &str, value: BoostTrackValue) -> Option<Arc<EpisodeSongs>> {
    episode::EpisodeSongs::new(base_url, value.into()).map(|model| {
        Arc::new(EpisodeSongs {
            model: Mutex::new(model),
        })
    })
}

#[uniffi::export]
impl EpisodeSongs {
    /// Applies an `EpisodeSongsEvent` and gives the effects for the app
    pub fn update(&self, event: EpisodeSongsEvent) -> Vec<ListEffect> {
        crate::lock(&self.model)
            .update(event.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    /// Gives the song to show at the position
    #[must_use]
    pub fn shown_song(&self, position: f64) -> Option<EpisodeSongDisplay> {
        crate::lock(&self.model)
            .shown_song(position)
            .map(Into::into)
    }

    /// Gives the position for the **Previous** control
    #[must_use]
    pub fn previous(&self, position: f64) -> f64 {
        crate::lock(&self.model).previous(position)
    }

    /// Gives the next song start in the episode, or `None` for the next item of
    /// the queue
    #[must_use]
    pub fn next(&self, position: f64, duration: Option<f64>) -> Option<f64> {
        crate::lock(&self.model).next(position, duration)
    }

    /// Gives the index in `songs` of the current song, or `None` before the
    /// first song
    #[must_use]
    pub fn current_index(&self, position: f64) -> Option<u32> {
        crate::lock(&self.model)
            .current_index(position)
            .map(|index| u32::try_from(index).unwrap_or(u32::MAX))
    }

    /// Gives the text of the button that opens the song list
    #[must_use]
    pub fn button_text(&self, position: f64, language: &str) -> String {
        crate::lock(&self.model).button_text(position, Language::from_tag(language))
    }

    /// Gives the position of each song mark as a part of the duration
    #[must_use]
    pub fn marks(&self, duration: Option<f64>) -> Vec<f64> {
        crate::lock(&self.model).marks(duration)
    }

    /// Gives one row for each remote split
    #[must_use]
    pub fn songs(&self, language: &str) -> Vec<EpisodeSongRow> {
        crate::lock(&self.model)
            .songs(Language::from_tag(language))
            .into_iter()
            .map(Into::into)
            .collect()
    }

    /// Gives the ranges for the play counter
    #[must_use]
    pub fn ranges(&self) -> Vec<EpisodeSongRange> {
        crate::lock(&self.model)
            .ranges()
            .iter()
            .copied()
            .map(Into::into)
            .collect()
    }

    /// Gives the automatic payment for a song visit
    #[must_use]
    pub fn song_payment(&self, split: u32, play_id: &str) -> EpisodeSongPayment {
        crate::lock(&self.model)
            .song_payment(split as usize, play_id)
            .into()
    }

    /// Gives the manual boost for the position
    #[must_use]
    pub fn boost(&self, position: f64, play_id: &str, language: &str) -> EpisodeBoost {
        crate::lock(&self.model)
            .boost(position, play_id, Language::from_tag(language))
            .into()
    }
}

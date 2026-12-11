//! Playback binding types. The crate owns the rules (musicindex ADR 0117).
use musicindex_api::player as api;
use std::sync::Mutex;

/// The app uses this `QueueItem` value
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct QueueItem {
    /// The app supplies a new identity for each Up Next copy.
    pub id: String,
    /// The app uses this feed GUID to find the feed.
    pub feed_guid: String,
    /// The app uses this track GUID to find the track.
    pub track_guid: String,
    /// The app shows this title.
    pub title: String,
    /// The app shows this artist when present.
    pub artist: Option<String>,
    /// The app loads this image when present.
    pub image_url: Option<String>,
    /// The app plays this audio URL.
    pub audio_url: String,
    /// The app uses this duration when present.
    pub duration_seconds: Option<f64>,
}

impl From<QueueItem> for api::QueueItem {
    fn from(value: QueueItem) -> Self {
        Self {
            id: value.id,
            feed_guid: value.feed_guid,
            track_guid: value.track_guid,
            title: value.title,
            artist: value.artist,
            image_url: value.image_url,
            audio_url: value.audio_url,
            duration_seconds: value.duration_seconds,
        }
    }
}
impl From<api::QueueItem> for QueueItem {
    fn from(value: api::QueueItem) -> Self {
        Self {
            id: value.id,
            feed_guid: value.feed_guid,
            track_guid: value.track_guid,
            title: value.title,
            artist: value.artist,
            image_url: value.image_url,
            audio_url: value.audio_url,
            duration_seconds: value.duration_seconds,
        }
    }
}
/// The app uses this `IndexedQueueItem` value
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct IndexedQueueItem {
    /// The app restores the item at this original index.
    pub index: u32,
    /// The app keeps the complete removed item.
    pub item: QueueItem,
}

impl From<IndexedQueueItem> for api::IndexedQueueItem {
    fn from(value: IndexedQueueItem) -> Self {
        Self {
            index: value.index,
            item: value.item.into(),
        }
    }
}
impl From<api::IndexedQueueItem> for IndexedQueueItem {
    fn from(value: api::IndexedQueueItem) -> Self {
        Self {
            index: value.index,
            item: value.item.into(),
        }
    }
}
/// The app uses this `QueueOrigin` value
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum QueueOrigin {
    /// The app plays an item from the context.
    Context,
    /// The app plays an item from Up Next.
    UpNext,
}

impl From<QueueOrigin> for api::QueueOrigin {
    fn from(value: QueueOrigin) -> Self {
        match value {
            QueueOrigin::Context => Self::Context,
            QueueOrigin::UpNext => Self::UpNext,
        }
    }
}
impl From<api::QueueOrigin> for QueueOrigin {
    fn from(value: api::QueueOrigin) -> Self {
        match value {
            api::QueueOrigin::Context => Self::Context,
            api::QueueOrigin::UpNext => Self::UpNext,
        }
    }
}
/// The app uses this `QueueEvent` value
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum QueueEvent {
    /// The app starts a context and keeps Up Next.
    StartContext {
        /// The app supplies the context items in order.
        items: Vec<QueueItem>,
        /// The app selects this context index.
        index: u32,
        /// The app supplies the context title when present.
        title: Option<String>,
    },
    /// The app puts these items first in Up Next.
    PlayNext {
        /// The app supplies items in playback order.
        items: Vec<QueueItem>,
    },
    /// The app puts these items last in Up Next.
    AddToQueue {
        /// The app supplies items in playback order.
        items: Vec<QueueItem>,
    },
    /// The app moves selected Up Next items.
    MoveUpNext {
        /// The app supplies the original indices.
        from: Vec<u32>,
        /// The app supplies the destination before removal.
        to: u32,
    },
    /// The app removes selected Up Next items and keeps the result for undo.
    RemoveUpNext {
        /// The app supplies the original indices.
        at: Vec<u32>,
    },
    /// The app removes all Up Next items and keeps the result for undo.
    ClearUpNext,
    /// The app restores a removal from its undo data.
    RestoreUpNext {
        /// The app supplies the removed items and their original indices.
        items: Vec<IndexedQueueItem>,
    },
    /// The app requests Previous for the current item.
    Previous {
        /// The app supplies the current audio position.
        position_seconds: f64,
    },
    /// The app requests Next for the current item.
    Next {
        /// The app supplies its selected end action.
        end_action: QueueEndAction,
        /// The app states whether a selected station exists.
        has_station: bool,
    },
    /// The app records the position where playback stopped.
    SetResumeSeconds {
        /// The app supplies the audio position.
        seconds: f64,
    },
}

impl From<QueueEvent> for api::QueueEvent {
    fn from(value: QueueEvent) -> Self {
        match value {
            QueueEvent::StartContext {
                items,
                index,
                title,
            } => Self::StartContext {
                items: items.into_iter().map(Into::into).collect(),
                index,
                title,
            },
            QueueEvent::PlayNext { items } => Self::PlayNext {
                items: items.into_iter().map(Into::into).collect(),
            },
            QueueEvent::AddToQueue { items } => Self::AddToQueue {
                items: items.into_iter().map(Into::into).collect(),
            },
            QueueEvent::MoveUpNext { from, to } => Self::MoveUpNext { from, to },
            QueueEvent::RemoveUpNext { at } => Self::RemoveUpNext { at },
            QueueEvent::ClearUpNext => Self::ClearUpNext,
            QueueEvent::RestoreUpNext { items } => Self::RestoreUpNext {
                items: items.into_iter().map(Into::into).collect(),
            },
            QueueEvent::Previous { position_seconds } => Self::Previous { position_seconds },
            QueueEvent::Next {
                end_action,
                has_station,
            } => Self::Next {
                end_action: end_action.into(),
                has_station,
            },
            QueueEvent::SetResumeSeconds { seconds } => Self::SetResumeSeconds { seconds },
        }
    }
}
impl From<api::QueueEvent> for QueueEvent {
    fn from(value: api::QueueEvent) -> Self {
        match value {
            api::QueueEvent::StartContext {
                items,
                index,
                title,
            } => Self::StartContext {
                items: items.into_iter().map(Into::into).collect(),
                index,
                title,
            },
            api::QueueEvent::PlayNext { items } => Self::PlayNext {
                items: items.into_iter().map(Into::into).collect(),
            },
            api::QueueEvent::AddToQueue { items } => Self::AddToQueue {
                items: items.into_iter().map(Into::into).collect(),
            },
            api::QueueEvent::MoveUpNext { from, to } => Self::MoveUpNext { from, to },
            api::QueueEvent::RemoveUpNext { at } => Self::RemoveUpNext { at },
            api::QueueEvent::ClearUpNext => Self::ClearUpNext,
            api::QueueEvent::RestoreUpNext { items } => Self::RestoreUpNext {
                items: items.into_iter().map(Into::into).collect(),
            },
            api::QueueEvent::Previous { position_seconds } => Self::Previous { position_seconds },
            api::QueueEvent::Next {
                end_action,
                has_station,
            } => Self::Next {
                end_action: end_action.into(),
                has_station,
            },
            api::QueueEvent::SetResumeSeconds { seconds } => Self::SetResumeSeconds { seconds },
        }
    }
}
/// The app uses this `QueueResult` value
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum QueueResult {
    /// The app has no playback operation.
    None,
    /// The app keeps these items for undo.
    Removed {
        /// The app receives removed items in original index order.
        items: Vec<IndexedQueueItem>,
    },
    /// The app starts this item.
    Play {
        /// The app receives the complete item to play.
        item: QueueItem,
    },
    /// The app seeks the current item to zero.
    Restart,
    /// The app starts its selected station.
    PlayStation,
    /// The app stops playback at the end of the queue.
    EndOfQueue,
}

impl From<QueueResult> for api::QueueResult {
    fn from(value: QueueResult) -> Self {
        match value {
            QueueResult::None => Self::None,
            QueueResult::Removed { items } => Self::Removed {
                items: items.into_iter().map(Into::into).collect(),
            },
            QueueResult::Play { item } => Self::Play { item: item.into() },
            QueueResult::Restart => Self::Restart,
            QueueResult::PlayStation => Self::PlayStation,
            QueueResult::EndOfQueue => Self::EndOfQueue,
        }
    }
}
impl From<api::QueueResult> for QueueResult {
    fn from(value: api::QueueResult) -> Self {
        match value {
            api::QueueResult::None => Self::None,
            api::QueueResult::Removed { items } => Self::Removed {
                items: items.into_iter().map(Into::into).collect(),
            },
            api::QueueResult::Play { item } => Self::Play { item: item.into() },
            api::QueueResult::Restart => Self::Restart,
            api::QueueResult::PlayStation => Self::PlayStation,
            api::QueueResult::EndOfQueue => Self::EndOfQueue,
        }
    }
}
/// The app uses this `QueueView` value
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct QueueView {
    /// The app shows these context items in order.
    pub context: Vec<QueueItem>,
    /// The app shows this context title when present.
    pub context_title: Option<String>,
    /// The app marks this context index when present.
    pub context_position: Option<u32>,
    /// The app shows these Up Next items in order.
    pub up_next: Vec<QueueItem>,
    /// The app shows at most 50 history items, newest first.
    pub history: Vec<QueueItem>,
    /// The app plays this item when present.
    pub current: Option<QueueItem>,
    /// The app identifies the current queue part with this value.
    pub current_origin: Option<QueueOrigin>,
    /// The app resumes playback at this audio position.
    pub resume_seconds: f64,
}

impl From<QueueView> for api::QueueView {
    fn from(value: QueueView) -> Self {
        Self {
            context: value.context.into_iter().map(Into::into).collect(),
            context_title: value.context_title,
            context_position: value.context_position,
            up_next: value.up_next.into_iter().map(Into::into).collect(),
            history: value.history.into_iter().map(Into::into).collect(),
            current: value.current.map(Into::into),
            current_origin: value.current_origin.map(Into::into),
            resume_seconds: value.resume_seconds,
        }
    }
}
impl From<api::QueueView> for QueueView {
    fn from(value: api::QueueView) -> Self {
        Self {
            context: value.context.into_iter().map(Into::into).collect(),
            context_title: value.context_title,
            context_position: value.context_position,
            up_next: value.up_next.into_iter().map(Into::into).collect(),
            history: value.history.into_iter().map(Into::into).collect(),
            current: value.current.map(Into::into),
            current_origin: value.current_origin.map(Into::into),
            resume_seconds: value.resume_seconds,
        }
    }
}
/// The app uses this `QueueEndAction` value
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum QueueEndAction {
    /// The app stops playback.
    Stop,
    /// The app plays its selected station, if one exists.
    PlayStation,
    /// The app starts the context again.
    RepeatContext,
}

impl From<QueueEndAction> for api::QueueEndAction {
    fn from(value: QueueEndAction) -> Self {
        match value {
            QueueEndAction::Stop => Self::Stop,
            QueueEndAction::PlayStation => Self::PlayStation,
            QueueEndAction::RepeatContext => Self::RepeatContext,
        }
    }
}
impl From<api::QueueEndAction> for QueueEndAction {
    fn from(value: api::QueueEndAction) -> Self {
        match value {
            api::QueueEndAction::Stop => Self::Stop,
            api::QueueEndAction::PlayStation => Self::PlayStation,
            api::QueueEndAction::RepeatContext => Self::RepeatContext,
        }
    }
}
/// The app uses this `QueueEndActionSetting` value
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct QueueEndActionSetting {
    /// The app uses this action.
    pub action: QueueEndAction,
    /// The app writes this text when present.
    pub write: Option<String>,
    /// The app removes the old Boolean key when true.
    pub remove_then_play_station: bool,
}

impl From<QueueEndActionSetting> for api::QueueEndActionSetting {
    fn from(value: QueueEndActionSetting) -> Self {
        Self {
            action: value.action.into(),
            write: value.write,
            remove_then_play_station: value.remove_then_play_station,
        }
    }
}
impl From<api::QueueEndActionSetting> for QueueEndActionSetting {
    fn from(value: api::QueueEndActionSetting) -> Self {
        Self {
            action: value.action.into(),
            write: value.write,
            remove_then_play_station: value.remove_then_play_station,
        }
    }
}
/// The app uses this `PlayMoment` value
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PlayMoment {
    /// The app supplies this play identity.
    pub play_id: String,
    /// The app supplies this queue item identity.
    pub item_id: String,
    /// The app receives the counted audio seconds.
    pub played_seconds: f64,
    /// The app receives the duration given at the start.
    pub duration_seconds: Option<f64>,
}

impl From<PlayMoment> for api::PlayMoment {
    fn from(value: PlayMoment) -> Self {
        Self {
            play_id: value.play_id,
            item_id: value.item_id,
            played_seconds: value.played_seconds,
            duration_seconds: value.duration_seconds,
        }
    }
}
impl From<api::PlayMoment> for PlayMoment {
    fn from(value: api::PlayMoment) -> Self {
        Self {
            play_id: value.play_id,
            item_id: value.item_id,
            played_seconds: value.played_seconds,
            duration_seconds: value.duration_seconds,
        }
    }
}
/// The app uses this `CurrentPlay` value
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct CurrentPlay {
    /// The app supplies this play identity at the first start.
    pub play_id: String,
    /// The app supplies this queue item identity.
    pub item_id: String,
    /// The app receives the counted audio seconds.
    pub played_seconds: f64,
    /// The app receives the duration given at the first start.
    pub duration_seconds: Option<f64>,
    /// The app receives true after the boost moment was taken.
    pub boosted: bool,
}

impl From<CurrentPlay> for api::CurrentPlay {
    fn from(value: CurrentPlay) -> Self {
        Self {
            play_id: value.play_id,
            item_id: value.item_id,
            played_seconds: value.played_seconds,
            duration_seconds: value.duration_seconds,
            boosted: value.boosted,
        }
    }
}
impl From<api::CurrentPlay> for CurrentPlay {
    fn from(value: api::CurrentPlay) -> Self {
        Self {
            play_id: value.play_id,
            item_id: value.item_id,
            played_seconds: value.played_seconds,
            duration_seconds: value.duration_seconds,
            boosted: value.boosted,
        }
    }
}
/// The app uses this `OnDemandView` value
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct OnDemandView {
    /// The app receives the current play, if one exists.
    pub current: Option<CurrentPlay>,
}

impl From<OnDemandView> for api::OnDemandView {
    fn from(value: OnDemandView) -> Self {
        Self {
            current: value.current.map(Into::into),
        }
    }
}
impl From<api::OnDemandView> for OnDemandView {
    fn from(value: api::OnDemandView) -> Self {
        Self {
            current: value.current.map(Into::into),
        }
    }
}
/// The app uses this `OnDemandEvent` value
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum OnDemandEvent {
    /// The app starts or resumes an item.
    Start {
        /// The app supplies the queue item identity.
        item_id: String,
        /// The app supplies a new play identity for a different item.
        play_id: String,
        /// The app supplies the duration when known.
        duration_seconds: Option<f64>,
        /// The app supplies the current audio position.
        position: f64,
    },
    /// The app reports a position during playback.
    Played {
        /// The app supplies the current audio position.
        position: f64,
    },
    /// The app stops counting during a pause or station wait.
    Pause,
    /// The app reports a seek without adding play time.
    Seek {
        /// The app supplies the new audio position.
        position: f64,
    },
    /// The app leaves the item and receives its play moment.
    Leave {
        /// The app states whether playback reached the end.
        ended: bool,
    },
    /// The app checks whether this play reached its boost threshold.
    TakeBoostMoment {
        /// The app supplies the minimum play setting in seconds.
        minimum_play_seconds: i64,
    },
}

impl From<OnDemandEvent> for api::OnDemandEvent {
    fn from(value: OnDemandEvent) -> Self {
        match value {
            OnDemandEvent::Start {
                item_id,
                play_id,
                duration_seconds,
                position,
            } => Self::Start {
                item_id,
                play_id,
                duration_seconds,
                position,
            },
            OnDemandEvent::Played { position } => Self::Played { position },
            OnDemandEvent::Pause => Self::Pause,
            OnDemandEvent::Seek { position } => Self::Seek { position },
            OnDemandEvent::Leave { ended } => Self::Leave { ended },
            OnDemandEvent::TakeBoostMoment {
                minimum_play_seconds,
            } => Self::TakeBoostMoment {
                minimum_play_seconds,
            },
        }
    }
}
impl From<api::OnDemandEvent> for OnDemandEvent {
    fn from(value: api::OnDemandEvent) -> Self {
        match value {
            api::OnDemandEvent::Start {
                item_id,
                play_id,
                duration_seconds,
                position,
            } => Self::Start {
                item_id,
                play_id,
                duration_seconds,
                position,
            },
            api::OnDemandEvent::Played { position } => Self::Played { position },
            api::OnDemandEvent::Pause => Self::Pause,
            api::OnDemandEvent::Seek { position } => Self::Seek { position },
            api::OnDemandEvent::Leave { ended } => Self::Leave { ended },
            api::OnDemandEvent::TakeBoostMoment {
                minimum_play_seconds,
            } => Self::TakeBoostMoment {
                minimum_play_seconds,
            },
        }
    }
}
/// The app uses this `OnDemandResult` value
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum OnDemandResult {
    /// The app has no play moment to apply.
    None,
    /// The app applies this final play moment.
    Left {
        /// The app receives the play that ended or was replaced.
        moment: PlayMoment,
    },
    /// The app can boost this play once.
    BoostMoment,
}

impl From<OnDemandResult> for api::OnDemandResult {
    fn from(value: OnDemandResult) -> Self {
        match value {
            OnDemandResult::None => Self::None,
            OnDemandResult::Left { moment } => Self::Left {
                moment: moment.into(),
            },
            OnDemandResult::BoostMoment => Self::BoostMoment,
        }
    }
}
impl From<api::OnDemandResult> for OnDemandResult {
    fn from(value: api::OnDemandResult) -> Self {
        match value {
            api::OnDemandResult::None => Self::None,
            api::OnDemandResult::Left { moment } => Self::Left {
                moment: moment.into(),
            },
            api::OnDemandResult::BoostMoment => Self::BoostMoment,
        }
    }
}
/// The app uses this `LogEntry` value
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct LogEntry {
    /// The app gives seconds from 2001-01-01T00:00:00Z, as the Swift encoder does.
    /// Android gives `System.currentTimeMillis() / 1000.0 - 978307200.0`.
    pub date: f64,
    /// The app supplies the playback event text.
    pub text: String,
}

impl From<LogEntry> for api::LogEntry {
    fn from(value: LogEntry) -> Self {
        Self {
            date: value.date,
            text: value.text,
        }
    }
}
impl From<api::LogEntry> for LogEntry {
    fn from(value: api::LogEntry) -> Self {
        Self {
            date: value.date,
            text: value.text,
        }
    }
}
/// The app uses this `LogEvent` value
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum LogEvent {
    /// The app records a playback event.
    Add {
        /// The app supplies the event time and text.
        entry: LogEntry,
    },
    /// The app removes all log entries.
    Clear,
}

impl From<LogEvent> for api::LogEvent {
    fn from(value: LogEvent) -> Self {
        match value {
            LogEvent::Add { entry } => Self::Add {
                entry: entry.into(),
            },
            LogEvent::Clear => Self::Clear,
        }
    }
}
impl From<api::LogEvent> for LogEvent {
    fn from(value: api::LogEvent) -> Self {
        match value {
            api::LogEvent::Add { entry } => Self::Add {
                entry: entry.into(),
            },
            api::LogEvent::Clear => Self::Clear,
        }
    }
}
/// The app updates this `PlaybackQueue` object and performs its output operations
#[derive(Debug, Default, uniffi::Object)]
pub struct PlaybackQueue {
    model: Mutex<api::PlaybackQueue>,
}
#[uniffi::export]
impl PlaybackQueue {
    /// Makes an empty model for the app
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Applies the event that the app supplies
    pub fn update(&self, event: QueueEvent) -> QueueResult {
        crate::lock(&self.model).update(event.into()).into()
    }
    /// Gives the complete view for the app
    #[must_use]
    pub fn view(&self) -> QueueView {
        crate::lock(&self.model).view().into()
    }
    /// Reads the file bytes that the app supplies
    #[uniffi::constructor]
    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI receives owned byte arrays"
    )]
    pub fn read(bytes: Vec<u8>) -> Self {
        Self {
            model: Mutex::new(api::PlaybackQueue::read(&bytes).unwrap_or_default()),
        }
    }
    /// Gives the JSON bytes that the app writes
    #[must_use]
    pub fn to_json(&self) -> Vec<u8> {
        crate::lock(&self.model).to_json()
    }
}
/// The app updates this `OnDemandPlays` object and performs its output operations
#[derive(Debug, Default, uniffi::Object)]
pub struct OnDemandPlays {
    model: Mutex<api::OnDemandPlays>,
}
#[uniffi::export]
impl OnDemandPlays {
    /// Makes an empty model for the app
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Applies the event that the app supplies
    pub fn update(&self, event: OnDemandEvent) -> OnDemandResult {
        crate::lock(&self.model).update(event.into()).into()
    }
    /// Gives the complete view for the app
    #[must_use]
    pub fn view(&self) -> OnDemandView {
        crate::lock(&self.model).view().into()
    }
}
/// The app updates this `PlaybackLog` object and performs its output operations
#[derive(Debug, Default, uniffi::Object)]
pub struct PlaybackLog {
    model: Mutex<api::PlaybackLog>,
}
#[uniffi::export]
impl PlaybackLog {
    /// Makes an empty model for the app
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Applies the event that the app supplies
    pub fn update(&self, event: LogEvent) {
        crate::lock(&self.model).update(event.into());
    }
    /// Gives the complete view for the app
    #[must_use]
    pub fn view(&self) -> Vec<LogEntry> {
        crate::lock(&self.model)
            .view()
            .into_iter()
            .map(Into::into)
            .collect()
    }
    /// Reads the file bytes that the app supplies
    #[uniffi::constructor]
    ///
    /// # Errors
    /// Gives the decoder detail when the log bytes cannot be read.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI receives owned byte arrays"
    )]
    pub fn read(bytes: Vec<u8>) -> Result<Self, PlaybackReadError> {
        api::PlaybackLog::read(&bytes)
            .map(|model| Self {
                model: Mutex::new(model),
            })
            .map_err(|error| PlaybackReadError::Invalid {
                detail: error.to_string(),
            })
    }
    /// Gives the JSON bytes that the app writes
    #[must_use]
    pub fn to_json(&self) -> Vec<u8> {
        crate::lock(&self.model).to_json()
    }
    /// Gives the log text that the app can share
    #[must_use]
    pub fn text(&self) -> String {
        crate::lock(&self.model).text()
    }
}
/// A log read error that the app can report
#[derive(Debug, uniffi::Error)]
pub enum PlaybackReadError {
    /// The app receives the reason that the log could not be read.
    Invalid {
        /// The app can report this decoder detail.
        detail: String,
    },
}
impl std::fmt::Display for PlaybackReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid { detail } => f.write_str(detail),
        }
    }
}
impl std::error::Error for PlaybackReadError {}

/// Gives the queue read error for the tests or the app
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI receives owned byte arrays"
)]
pub fn queue_read_error(bytes: Vec<u8>) -> Option<String> {
    api::PlaybackQueue::read(&bytes)
        .err()
        .map(|error| error.to_string())
}

/// Gives a queue item with the identity that the app supplies
#[uniffi::export]
#[must_use]
pub fn queue_item(item: crate::api::FeedPageItem, id: String) -> QueueItem {
    let item = musicindex_api::FeedPageItem {
        feed_guid: item.feed_guid,
        track_guid: item.track_guid,
        title: item.title,
        artist: item.artist,
        image_url: item.image_url,
        audio_url: item.audio_url,
        duration_secs: item.duration_secs,
    };
    api::queue_item(&item, id).into()
}
/// Gives the setting and store operations that the app applies
#[uniffi::export]
#[must_use]
pub fn queue_end_action_setting(
    stored: Option<String>,
    then_play_station: bool,
) -> QueueEndActionSetting {
    api::queue_end_action_setting(stored, then_play_station).into()
}
/// Gives the action text that the app stores
#[uniffi::export]
#[must_use]
pub fn queue_end_action_text(action: QueueEndAction) -> String {
    api::QueueEndAction::from(action).text().into()
}
/// Gives the action label that the app shows
#[uniffi::export]
#[must_use]
pub fn queue_end_action_label(action: QueueEndAction) -> String {
    api::QueueEndAction::from(action).label().into()
}
/// Gives the threshold that the app uses for a boost
#[uniffi::export]
#[must_use]
pub fn boost_threshold_seconds(duration_seconds: Option<f64>, minimum_play_seconds: i64) -> f64 {
    api::boost_threshold_seconds(duration_seconds, minimum_play_seconds)
}

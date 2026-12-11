//! Playback state without audio, files or clocks (musicindex ADR 0125).

mod end_action;
mod log;
mod on_demand;
mod queue;

pub use end_action::{
    END_ACTION_KEY, QueueEndAction, QueueEndActionSetting, THEN_PLAY_STATION_KEY,
    queue_end_action_setting,
};
pub use log::{LogEntry, LogEvent, PlaybackLog};
pub use on_demand::{
    CurrentPlay, OnDemandEvent, OnDemandPlays, OnDemandResult, OnDemandView, PlayMoment,
    boost_threshold_seconds,
};
pub use queue::{
    IndexedQueueItem, PlaybackQueue, QueueEvent, QueueItem, QueueOrigin, QueueReadError,
    QueueResult, QueueView, queue_item,
};

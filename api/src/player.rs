//! Playback state without audio, files or clocks (musicindex ADR 0125).

mod end_action;
mod limits;
pub mod lines;
mod log;
mod on_demand;
mod queue;

pub use end_action::{
    END_ACTION_KEY, QueueEndAction, QueueEndActionSetting, THEN_PLAY_STATION_KEY,
    queue_end_action_setting,
};
pub use limits::{
    CHIME_DELAY_SECONDS, CHIME_LIMIT_SECONDS, DROP_LIMIT_SECONDS, LimitsAction, LimitsEvent,
    LimitsPhase, LimitsView, PAUSE_LIMIT_SECONDS, PlaybackLimits, STALL_BUDGET_SECONDS,
    drop_limit_message, stall_budget_message,
};
pub use lines::{
    PlayerLines, PlayerLinesInput, PlayerReleaseRoute, PlayerSongFeed, player_lines,
    player_song_feed, player_song_track,
};
pub use log::{LogEntry, LogEvent, PlaybackLog};
pub use on_demand::{
    CurrentPlay, CurrentSong, OnDemandEvent, OnDemandPlays, OnDemandResult, OnDemandView,
    PlayMoment, boost_threshold_seconds,
};
pub use queue::{
    IndexedQueueItem, LastSource, LaunchShown, PlaybackQueue, QueueBatchAction, QueueBatchItem,
    QueueEvent, QueueHistory, QueueItem, QueueOrigin, QueuePage, QueueReadError, QueueResult,
    QueueRow, QueueSection, QueueSelectedRow, QueueSelection, QueueToolReason, QueueView,
    launch_shown, queue_item,
};

/// Duration text (musicindex ADR 0085 R-DATE-1).
pub mod play_time;
pub mod quality;
mod screen;
pub mod source_selection;
mod start_error;
mod transport;
pub use quality::Quality;
pub use screen::{
    PlayerScreenInput, PlayerScreenView, SeekRow, SourceName, WindowRow, no_station_status,
    player_screen, source_name, waiting_for_network_status,
};
pub use source_selection::{
    QualityEntry, SelectionItem, SelectionStart, SourceEntry, SourceGroup, SourceSelection,
    selection_start, source_selection,
};
pub use start_error::StreamStartError;
pub use transport::{
    LockCommand, MainControl, PlaybackState, PreviousNext, RESTART_THRESHOLD_SECONDS,
    SKIP_BACKWARD_SECONDS, SKIP_FORWARD_SECONDS, SeekRange, TransportSource,
};

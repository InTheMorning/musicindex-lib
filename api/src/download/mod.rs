//! Download rules from Rainbrook `530cfdb` (ADR 0044 items 25 to 33).
//!
//! The app supplies its monotonic clock, platform tasks, HTTP results and file list.
//! The app executes effects in sequence. It reports newly created tasks after the effect batch.
//! This module has no I/O, timer or runtime (musicindex ADR 0121).

mod file_name;
mod item_state;
mod model;
mod playback;
mod queue;
mod settings;
mod stored;
mod track_actions;

pub use file_name::{download_file_name, download_file_stem, download_track_guid};
pub use item_state::{
    DownloadTap, ItemColorRole, LibraryItemState, release_item_state, track_item_state,
};
pub use model::{DownloadEffect, DownloadEvent, DownloadModel, DownloadOutcome, ExistingTask};
pub use playback::{
    DOWNLOAD_WHAT_YOU_ADD_DEFAULT, DOWNLOAD_WHAT_YOU_ADD_KEY, PlaybackSource, playback_source,
};
pub use queue::{DownloadJob, DownloadJobState, DownloadQueue};
pub use settings::{
    DownloadNetwork, DownloadSettings, DownloadSettingsGroupView, DownloadSettingsView,
    DownloadTypeSettings, download_settings_view,
};
pub use stored::{read_pending_deletions, write_pending_deletions};
pub use track_actions::{
    TrackRowAction, TrackRowActions, TrackRowInput, TrackRowItem, TrackRowPlace, track_row_actions,
};

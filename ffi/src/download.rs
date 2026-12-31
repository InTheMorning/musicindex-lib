//! Download bindings (musicindex ADR 0117 R-CORE-1).
#![expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI owns the values at the binding boundary"
)]

use crate::{
    library::{LibraryAddItems, LibraryBindingError},
    station::MediumGroup,
};
use musicindex_api::download as core;
use musicindex_language::Language;
use std::sync::Mutex;

/// The binding type for `DownloadJob`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct DownloadJob {
    pub is_explicit: bool,
    /// The release identity.
    pub feed_guid: String,
    /// The job identity.
    pub track_guid: String,
    /// The source URL.
    pub audio_url: String,
    /// The media candidates in trial sequence.
    pub candidates: Vec<crate::feed::MediaCandidate>,
    /// The index of the current source across all candidates.
    pub source: u32,
    /// The Library group.
    pub group: Option<MediumGroup>,
}

impl From<DownloadJob> for core::DownloadJob {
    fn from(value: DownloadJob) -> Self {
        Self {
            feed_guid: value.feed_guid,
            track_guid: value.track_guid,
            audio_url: value.audio_url,
            candidates: value.candidates.into_iter().map(Into::into).collect(),
            source: value.source,
            group: value.group.map(Into::into),
            is_explicit: value.is_explicit,
        }
    }
}
impl From<core::DownloadJob> for DownloadJob {
    fn from(value: core::DownloadJob) -> Self {
        Self {
            feed_guid: value.feed_guid,
            track_guid: value.track_guid,
            audio_url: value.audio_url,
            candidates: value.candidates.into_iter().map(Into::into).collect(),
            source: value.source,
            group: value.group.map(Into::into),
            is_explicit: value.is_explicit,
        }
    }
}
/// The binding type for `DownloadJobState`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum DownloadJobState {
    /// The job waits for a slot.
    Queued,
    /// The job has a slot.
    Running,
    /// The job used all its tries.
    Failed,
}

impl From<DownloadJobState> for core::DownloadJobState {
    fn from(value: DownloadJobState) -> Self {
        match value {
            DownloadJobState::Queued => Self::Queued,
            DownloadJobState::Running => Self::Running,
            DownloadJobState::Failed => Self::Failed,
        }
    }
}
impl From<core::DownloadJobState> for DownloadJobState {
    fn from(value: core::DownloadJobState) -> Self {
        match value {
            core::DownloadJobState::Queued => Self::Queued,
            core::DownloadJobState::Running => Self::Running,
            core::DownloadJobState::Failed => Self::Failed,
        }
    }
}
/// The binding type for `LibraryItemState`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum LibraryItemState {
    /// The item is absent from the Library.
    NotInLibrary,
    /// The item is in the Library without a download.
    InLibrary,
    /// The item waits for a download slot.
    Queued,
    /// The item has a running download.
    Downloading { fraction: f64 },
    /// Some tracks have files.
    Partly { downloaded: u32, of: u32 },
    /// Each track has a file.
    Downloaded,
    /// A download used all its tries.
    Failed,
}

impl From<LibraryItemState> for core::LibraryItemState {
    fn from(value: LibraryItemState) -> Self {
        match value {
            LibraryItemState::NotInLibrary => Self::NotInLibrary,
            LibraryItemState::InLibrary => Self::InLibrary,
            LibraryItemState::Queued => Self::Queued,
            LibraryItemState::Downloading { fraction } => Self::Downloading { fraction },
            LibraryItemState::Partly { downloaded, of } => Self::Partly { downloaded, of },
            LibraryItemState::Downloaded => Self::Downloaded,
            LibraryItemState::Failed => Self::Failed,
        }
    }
}
impl From<core::LibraryItemState> for LibraryItemState {
    fn from(value: core::LibraryItemState) -> Self {
        match value {
            core::LibraryItemState::NotInLibrary => Self::NotInLibrary,
            core::LibraryItemState::InLibrary => Self::InLibrary,
            core::LibraryItemState::Queued => Self::Queued,
            core::LibraryItemState::Downloading { fraction } => Self::Downloading { fraction },
            core::LibraryItemState::Partly { downloaded, of } => Self::Partly { downloaded, of },
            core::LibraryItemState::Downloaded => Self::Downloaded,
            core::LibraryItemState::Failed => Self::Failed,
        }
    }
}
/// The binding type for `TrackRowPlace`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum TrackRowPlace {
    List,
    New,
    UpNext,
    Playlist,
    Player,
    Context,
    History,
}

impl From<TrackRowPlace> for core::TrackRowPlace {
    fn from(value: TrackRowPlace) -> Self {
        match value {
            TrackRowPlace::List => Self::List,
            TrackRowPlace::New => Self::New,
            TrackRowPlace::UpNext => Self::UpNext,
            TrackRowPlace::Playlist => Self::Playlist,
            TrackRowPlace::Player => Self::Player,
            TrackRowPlace::Context => Self::Context,
            TrackRowPlace::History => Self::History,
        }
    }
}

/// The binding type for `TrackRowInput`.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "The app supplies each row fact separately"
)]
pub struct TrackRowInput {
    pub play_block: Option<crate::api::PlayBlock>,
    pub place: TrackRowPlace,
    pub state: LibraryItemState,
    pub selecting: bool,
    pub playable: bool,
    pub private_feed: bool,
    pub has_guids: bool,
}

/// The binding type for `TrackRowAction`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum TrackRowAction {
    PlayNext,
    AddToQueue,
    AddToPlaylist,
    CopyRssUrl,
    AddToLibrary,
    RemoveFromLibrary,
    Download,
    RemoveDownload,
    RemoveFromPlaylist,
    RemoveFromUpNext,
    MarkHeard,
    Information,
    Report,
}

impl From<core::TrackRowAction> for TrackRowAction {
    fn from(value: core::TrackRowAction) -> Self {
        match value {
            core::TrackRowAction::PlayNext => Self::PlayNext,
            core::TrackRowAction::AddToQueue => Self::AddToQueue,
            core::TrackRowAction::AddToPlaylist => Self::AddToPlaylist,
            core::TrackRowAction::CopyRssUrl => Self::CopyRssUrl,
            core::TrackRowAction::AddToLibrary => Self::AddToLibrary,
            core::TrackRowAction::RemoveFromLibrary => Self::RemoveFromLibrary,
            core::TrackRowAction::Download => Self::Download,
            core::TrackRowAction::RemoveDownload => Self::RemoveDownload,
            core::TrackRowAction::RemoveFromPlaylist => Self::RemoveFromPlaylist,
            core::TrackRowAction::RemoveFromUpNext => Self::RemoveFromUpNext,
            core::TrackRowAction::MarkHeard => Self::MarkHeard,
            core::TrackRowAction::Information => Self::Information,
            core::TrackRowAction::Report => Self::Report,
        }
    }
}

/// The binding type for `TrackRowItem`.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct TrackRowItem {
    pub action: TrackRowAction,
    pub label: String,
    pub destructive: bool,
}

impl From<core::TrackRowItem> for TrackRowItem {
    fn from(value: core::TrackRowItem) -> Self {
        Self {
            action: value.action.into(),
            label: value.label,
            destructive: value.destructive,
        }
    }
}

/// The binding type for `TrackRowActions`.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct TrackRowActions {
    pub menu: Vec<TrackRowItem>,
    pub leading: Vec<TrackRowItem>,
    pub leading_full: Option<TrackRowAction>,
    pub trailing: Vec<TrackRowItem>,
    pub trailing_full: Option<TrackRowAction>,
}

/// Gives the menu and slide actions for one track row.
#[uniffi::export]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn track_row_actions(input: TrackRowInput, language: String) -> TrackRowActions {
    let actions = core::track_row_actions(
        &core::TrackRowInput {
            place: input.place.into(),
            state: input.state.into(),
            selecting: input.selecting,
            playable: input.playable,
            private_feed: input.private_feed,
            has_guids: input.has_guids,
            play_block: input.play_block.map(Into::into),
        },
        Language::from_tag(&language),
    );
    TrackRowActions {
        menu: actions.menu.into_iter().map(Into::into).collect(),
        leading: actions.leading.into_iter().map(Into::into).collect(),
        leading_full: actions.leading_full.map(Into::into),
        trailing: actions.trailing.into_iter().map(Into::into).collect(),
        trailing_full: actions.trailing_full.map(Into::into),
    }
}

/// The binding type for `DownloadTap`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum DownloadTap {
    /// Adds the item.
    AddToLibrary,
    /// Opens the item menu.
    More,
    /// Stops the download.
    StopDownload,
    /// Starts the download again.
    RetryDownload,
}

impl From<DownloadTap> for core::DownloadTap {
    fn from(value: DownloadTap) -> Self {
        match value {
            DownloadTap::AddToLibrary => Self::AddToLibrary,
            DownloadTap::More => Self::More,
            DownloadTap::StopDownload => Self::StopDownload,
            DownloadTap::RetryDownload => Self::RetryDownload,
        }
    }
}
impl From<core::DownloadTap> for DownloadTap {
    fn from(value: core::DownloadTap) -> Self {
        match value {
            core::DownloadTap::AddToLibrary => Self::AddToLibrary,
            core::DownloadTap::More => Self::More,
            core::DownloadTap::StopDownload => Self::StopDownload,
            core::DownloadTap::RetryDownload => Self::RetryDownload,
        }
    }
}
/// The binding type for `ItemColorRole`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum ItemColorRole {
    /// The secondary text color.
    Secondary,
    /// The accent color.
    Accent,
    /// The warning color.
    Warning,
}

impl From<ItemColorRole> for core::ItemColorRole {
    fn from(value: ItemColorRole) -> Self {
        match value {
            ItemColorRole::Secondary => Self::Secondary,
            ItemColorRole::Accent => Self::Accent,
            ItemColorRole::Warning => Self::Warning,
        }
    }
}
impl From<core::ItemColorRole> for ItemColorRole {
    fn from(value: core::ItemColorRole) -> Self {
        match value {
            core::ItemColorRole::Secondary => Self::Secondary,
            core::ItemColorRole::Accent => Self::Accent,
            core::ItemColorRole::Warning => Self::Warning,
        }
    }
}
/// The binding type for `ExistingTask`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ExistingTask {
    /// The task description, when present.
    pub track_guid: Option<String>,
    /// The platform task identity.
    pub task_id: String,
    /// The task is neither canceling nor completed.
    pub live: bool,
}

impl From<ExistingTask> for core::ExistingTask {
    fn from(value: ExistingTask) -> Self {
        Self {
            track_guid: value.track_guid,
            task_id: value.task_id,
            live: value.live,
        }
    }
}
impl From<core::ExistingTask> for ExistingTask {
    fn from(value: core::ExistingTask) -> Self {
        Self {
            track_guid: value.track_guid,
            task_id: value.task_id,
            live: value.live,
        }
    }
}
/// The binding type for `DownloadOutcome`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum DownloadOutcome {
    /// The app stored the file.
    Stored,
    /// The request or file store failed.
    Failed {
        status: Option<u16>,
        retry_after: Option<String>,
    },
}

impl From<DownloadOutcome> for core::DownloadOutcome {
    fn from(value: DownloadOutcome) -> Self {
        match value {
            DownloadOutcome::Stored => Self::Stored,
            DownloadOutcome::Failed {
                status,
                retry_after,
            } => Self::Failed {
                status,
                retry_after,
            },
        }
    }
}
impl From<core::DownloadOutcome> for DownloadOutcome {
    fn from(value: core::DownloadOutcome) -> Self {
        match value {
            core::DownloadOutcome::Stored => Self::Stored,
            core::DownloadOutcome::Failed {
                status,
                retry_after,
            } => Self::Failed {
                status,
                retry_after,
            },
        }
    }
}
/// The download settings for one type
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct DownloadTypeSettings {
    pub auto_download: bool,
    pub wifi_only: bool,
}

impl From<DownloadTypeSettings> for core::DownloadTypeSettings {
    fn from(value: DownloadTypeSettings) -> Self {
        Self {
            auto_download: value.auto_download,
            wifi_only: value.wifi_only,
        }
    }
}

impl From<core::DownloadTypeSettings> for DownloadTypeSettings {
    fn from(value: core::DownloadTypeSettings) -> Self {
        Self {
            auto_download: value.auto_download,
            wifi_only: value.wifi_only,
        }
    }
}

/// The settings for music and for podcasts
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct DownloadSettings {
    pub music: DownloadTypeSettings,
    pub podcasts: DownloadTypeSettings,
}

impl From<DownloadSettings> for core::DownloadSettings {
    fn from(value: DownloadSettings) -> Self {
        Self {
            music: value.music.into(),
            podcasts: value.podcasts.into(),
        }
    }
}

impl From<core::DownloadSettings> for DownloadSettings {
    fn from(value: core::DownloadSettings) -> Self {
        Self {
            music: value.music.into(),
            podcasts: value.podcasts.into(),
        }
    }
}

/// Gives the default download settings
#[uniffi::export]
#[must_use]
pub fn default_download_settings() -> DownloadSettings {
    core::DownloadSettings::default().into()
}

/// Gives the download settings for a group
#[uniffi::export]
#[must_use]
pub fn download_settings_for_group(
    settings: DownloadSettings,
    group: MediumGroup,
) -> DownloadTypeSettings {
    core::DownloadSettings::from(settings)
        .for_group(group.into())
        .into()
}

/// The network kind reported by the app
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum DownloadNetwork {
    None,
    Metered,
    NotMetered,
}

impl From<DownloadNetwork> for core::DownloadNetwork {
    fn from(value: DownloadNetwork) -> Self {
        match value {
            DownloadNetwork::None => Self::None,
            DownloadNetwork::Metered => Self::Metered,
            DownloadNetwork::NotMetered => Self::NotMetered,
        }
    }
}

impl From<core::DownloadNetwork> for DownloadNetwork {
    fn from(value: core::DownloadNetwork) -> Self {
        match value {
            core::DownloadNetwork::None => Self::None,
            core::DownloadNetwork::Metered => Self::Metered,
            core::DownloadNetwork::NotMetered => Self::NotMetered,
        }
    }
}

/// The texts and switch values for a download settings group
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct DownloadSettingsGroupView {
    pub heading: String,
    pub auto_download_label: String,
    pub auto_download_help: String,
    pub auto_download: bool,
    pub wifi_only_label: String,
    pub wifi_only: bool,
}

impl From<core::DownloadSettingsGroupView> for DownloadSettingsGroupView {
    fn from(value: core::DownloadSettingsGroupView) -> Self {
        Self {
            heading: value.heading,
            auto_download_label: value.auto_download_label,
            auto_download_help: value.auto_download_help,
            auto_download: value.auto_download,
            wifi_only_label: value.wifi_only_label,
            wifi_only: value.wifi_only,
        }
    }
}

/// The Library row value and its download settings groups
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct DownloadSettingsView {
    pub library_value: String,
    pub music: DownloadSettingsGroupView,
    pub podcasts: DownloadSettingsGroupView,
}

/// Gives the Library row value and the two settings groups
#[uniffi::export]
#[must_use]
pub fn download_settings_view(
    settings: DownloadSettings,
    language: String,
) -> DownloadSettingsView {
    let view = core::download_settings_view(settings.into(), Language::from_tag(&language));
    DownloadSettingsView {
        library_value: view.library_value,
        music: view.music.into(),
        podcasts: view.podcasts.into(),
    }
}

/// The binding type for `DownloadEvent`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum DownloadEvent {
    /// Set the explicit setting before Launch and after each change.
    ExplicitItems { show: bool, now_ms: u64 },
    /// Sets the download settings.
    Settings {
        settings: DownloadSettings,
        now_ms: u64,
    },
    /// Sets the current network kind.
    Network {
        network: DownloadNetwork,
        now_ms: u64,
    },
    /// Gives jobs to the system for background downloads.
    ///
    /// An app that starts in the background sends this event before `Launch`.
    AppPaused { now_ms: u64 },
    /// Applies the current network kind when the app resumes.
    AppResumed { now_ms: u64 },
    /// Gives the stored files and the audio GUIDs found at launch.
    Launch {
        queue: Option<Vec<u8>>,
        pending_deletions: Option<Vec<u8>>,
        downloaded: Vec<String>,
        podcast_guids: Vec<String>,
    },
    /// Gives the platform tasks found after a restart.
    Recovered {
        tasks: Vec<ExistingTask>,
        now_ms: u64,
    },
    /// Registers a newly created platform task after the effect batch.
    TaskStarted { track_guid: String, task_id: String },
    /// Gives the progress of the current task.
    Progress {
        track_guid: String,
        task_id: String,
        fraction: Option<f64>,
    },
    /// Gives the result of a platform task.
    Completed {
        track_guid: String,
        task_id: String,
        outcome: DownloadOutcome,
        now_ms: u64,
    },
    /// Adds eligible jobs.
    Enqueue { jobs: Vec<DownloadJob>, now_ms: u64 },
    /// Adds eligible jobs and keeps the batch for undo.
    EnqueueBatch {
        undo: u64,
        jobs: Vec<DownloadJob>,
        now_ms: u64,
    },
    /// Takes back the batch. The tracks in `keep` stay.
    UndoEnqueueBatch {
        undo: u64,
        keep: Vec<String>,
        now_ms: u64,
    },
    /// Stops queued and running jobs only.
    Stop {
        track_guids: Vec<String>,
        now_ms: u64,
    },
    /// Hides downloads and stops their running jobs.
    MarkForDeletion {
        track_guids: Vec<String>,
        now_ms: u64,
    },
    /// Shows the downloads again and makes their queued jobs available.
    Keep {
        track_guids: Vec<String>,
        now_ms: u64,
    },
    /// Deletes only the named pending downloads.
    Commit {
        track_guids: Vec<String>,
        now_ms: u64,
    },
    /// Cancels jobs and deletes their files.
    CancelAndDelete {
        track_guids: Vec<String>,
        now_ms: u64,
    },
    /// Starts eligible work after a host stop.
    Wake { now_ms: u64 },
}

impl From<DownloadEvent> for core::DownloadEvent {
    #[expect(clippy::too_many_lines, reason = "Each arm converts one event")]
    fn from(value: DownloadEvent) -> Self {
        match value {
            DownloadEvent::ExplicitItems { show, now_ms } => Self::ExplicitItems { show, now_ms },
            DownloadEvent::Settings { settings, now_ms } => Self::Settings {
                settings: settings.into(),
                now_ms,
            },
            DownloadEvent::Network { network, now_ms } => Self::Network {
                network: network.into(),
                now_ms,
            },
            DownloadEvent::AppPaused { now_ms } => Self::AppPaused { now_ms },
            DownloadEvent::AppResumed { now_ms } => Self::AppResumed { now_ms },
            DownloadEvent::Launch {
                queue,
                pending_deletions,
                downloaded,
                podcast_guids,
            } => Self::Launch {
                queue,
                pending_deletions,
                downloaded,
                podcast_guids,
            },
            DownloadEvent::Recovered { tasks, now_ms } => Self::Recovered {
                tasks: tasks.into_iter().map(Into::into).collect(),
                now_ms,
            },
            DownloadEvent::TaskStarted {
                track_guid,
                task_id,
            } => Self::TaskStarted {
                track_guid,
                task_id,
            },
            DownloadEvent::Progress {
                track_guid,
                task_id,
                fraction,
            } => Self::Progress {
                track_guid,
                task_id,
                fraction,
            },
            DownloadEvent::Completed {
                track_guid,
                task_id,
                outcome,
                now_ms,
            } => Self::Completed {
                track_guid,
                task_id,
                outcome: outcome.into(),
                now_ms,
            },
            DownloadEvent::Enqueue { jobs, now_ms } => Self::Enqueue {
                jobs: jobs.into_iter().map(Into::into).collect(),
                now_ms,
            },
            DownloadEvent::EnqueueBatch { undo, jobs, now_ms } => Self::EnqueueBatch {
                undo,
                jobs: jobs.into_iter().map(Into::into).collect(),
                now_ms,
            },
            DownloadEvent::UndoEnqueueBatch { undo, keep, now_ms } => {
                Self::UndoEnqueueBatch { undo, keep, now_ms }
            }
            DownloadEvent::Stop {
                track_guids,
                now_ms,
            } => Self::Stop {
                track_guids,
                now_ms,
            },
            DownloadEvent::MarkForDeletion {
                track_guids,
                now_ms,
            } => Self::MarkForDeletion {
                track_guids,
                now_ms,
            },
            DownloadEvent::Keep {
                track_guids,
                now_ms,
            } => Self::Keep {
                track_guids,
                now_ms,
            },
            DownloadEvent::Commit {
                track_guids,
                now_ms,
            } => Self::Commit {
                track_guids,
                now_ms,
            },
            DownloadEvent::CancelAndDelete {
                track_guids,
                now_ms,
            } => Self::CancelAndDelete {
                track_guids,
                now_ms,
            },
            DownloadEvent::Wake { now_ms } => Self::Wake { now_ms },
        }
    }
}
impl From<core::DownloadEvent> for DownloadEvent {
    #[expect(clippy::too_many_lines, reason = "Each arm converts one event")]
    fn from(value: core::DownloadEvent) -> Self {
        match value {
            core::DownloadEvent::ExplicitItems { show, now_ms } => {
                Self::ExplicitItems { show, now_ms }
            }
            core::DownloadEvent::Settings { settings, now_ms } => Self::Settings {
                settings: settings.into(),
                now_ms,
            },
            core::DownloadEvent::Network { network, now_ms } => Self::Network {
                network: network.into(),
                now_ms,
            },
            core::DownloadEvent::AppPaused { now_ms } => Self::AppPaused { now_ms },
            core::DownloadEvent::AppResumed { now_ms } => Self::AppResumed { now_ms },
            core::DownloadEvent::Launch {
                queue,
                pending_deletions,
                downloaded,
                podcast_guids,
            } => Self::Launch {
                queue,
                pending_deletions,
                downloaded,
                podcast_guids,
            },
            core::DownloadEvent::Recovered { tasks, now_ms } => Self::Recovered {
                tasks: tasks.into_iter().map(Into::into).collect(),
                now_ms,
            },
            core::DownloadEvent::TaskStarted {
                track_guid,
                task_id,
            } => Self::TaskStarted {
                track_guid,
                task_id,
            },
            core::DownloadEvent::Progress {
                track_guid,
                task_id,
                fraction,
            } => Self::Progress {
                track_guid,
                task_id,
                fraction,
            },
            core::DownloadEvent::Completed {
                track_guid,
                task_id,
                outcome,
                now_ms,
            } => Self::Completed {
                track_guid,
                task_id,
                outcome: outcome.into(),
                now_ms,
            },
            core::DownloadEvent::Enqueue { jobs, now_ms } => Self::Enqueue {
                jobs: jobs.into_iter().map(Into::into).collect(),
                now_ms,
            },
            core::DownloadEvent::EnqueueBatch { undo, jobs, now_ms } => Self::EnqueueBatch {
                undo,
                jobs: jobs.into_iter().map(Into::into).collect(),
                now_ms,
            },
            core::DownloadEvent::UndoEnqueueBatch { undo, keep, now_ms } => {
                Self::UndoEnqueueBatch { undo, keep, now_ms }
            }
            core::DownloadEvent::Stop {
                track_guids,
                now_ms,
            } => Self::Stop {
                track_guids,
                now_ms,
            },
            core::DownloadEvent::MarkForDeletion {
                track_guids,
                now_ms,
            } => Self::MarkForDeletion {
                track_guids,
                now_ms,
            },
            core::DownloadEvent::Keep {
                track_guids,
                now_ms,
            } => Self::Keep {
                track_guids,
                now_ms,
            },
            core::DownloadEvent::Commit {
                track_guids,
                now_ms,
            } => Self::Commit {
                track_guids,
                now_ms,
            },
            core::DownloadEvent::CancelAndDelete {
                track_guids,
                now_ms,
            } => Self::CancelAndDelete {
                track_guids,
                now_ms,
            },
            core::DownloadEvent::Wake { now_ms } => Self::Wake { now_ms },
        }
    }
}
/// The binding type for `DownloadEffect`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum DownloadEffect {
    /// Creates a suspended task and reports its identity after this effect batch.
    StartDownload {
        job: DownloadJob,
        needs_unmetered: bool,
    },
    /// Resumes an existing or newly registered task.
    ResumeTask { task_id: String },
    /// Cancels a platform task.
    CancelTask { task_id: String },
    /// Deletes each file with a named track GUID.
    DeleteFiles { track_guids: Vec<String> },
    /// Saves the queue bytes.
    SaveQueue { json: Vec<u8> },
    /// Saves the pending deletion bytes.
    SavePendingDeletions { json: Vec<u8> },
    /// Replaces the earlier wake with this monotonic time.
    WakeAt { at_ms: u64 },
}

impl From<DownloadEffect> for core::DownloadEffect {
    fn from(value: DownloadEffect) -> Self {
        match value {
            DownloadEffect::StartDownload {
                job,
                needs_unmetered,
            } => Self::StartDownload {
                job: job.into(),
                needs_unmetered,
            },
            DownloadEffect::ResumeTask { task_id } => Self::ResumeTask { task_id },
            DownloadEffect::CancelTask { task_id } => Self::CancelTask { task_id },
            DownloadEffect::DeleteFiles { track_guids } => Self::DeleteFiles { track_guids },
            DownloadEffect::SaveQueue { json } => Self::SaveQueue { json },
            DownloadEffect::SavePendingDeletions { json } => Self::SavePendingDeletions { json },
            DownloadEffect::WakeAt { at_ms } => Self::WakeAt { at_ms },
        }
    }
}
impl From<core::DownloadEffect> for DownloadEffect {
    fn from(value: core::DownloadEffect) -> Self {
        match value {
            core::DownloadEffect::StartDownload {
                job,
                needs_unmetered,
            } => Self::StartDownload {
                job: job.into(),
                needs_unmetered,
            },
            core::DownloadEffect::ResumeTask { task_id } => Self::ResumeTask { task_id },
            core::DownloadEffect::CancelTask { task_id } => Self::CancelTask { task_id },
            core::DownloadEffect::DeleteFiles { track_guids } => Self::DeleteFiles { track_guids },
            core::DownloadEffect::SaveQueue { json } => Self::SaveQueue { json },
            core::DownloadEffect::SavePendingDeletions { json } => {
                Self::SavePendingDeletions { json }
            }
            core::DownloadEffect::WakeAt { at_ms } => Self::WakeAt { at_ms },
        }
    }
}
/// The binding type for `PlaybackSource`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum PlaybackSource {
    /// The app shows the reason and does not start playback.
    NotPlayable { reason: crate::api::PlayBlock },
    /// The app resolves the track GUID to a local file.
    File { track_guid: String },
    /// The app tries the media candidates in sequence.
    Stream {
        candidates: Vec<crate::feed::MediaCandidate>,
    },
}

impl From<PlaybackSource> for core::PlaybackSource {
    fn from(value: PlaybackSource) -> Self {
        match value {
            PlaybackSource::NotPlayable { reason } => Self::NotPlayable {
                reason: reason.into(),
            },
            PlaybackSource::File { track_guid } => Self::File { track_guid },
            PlaybackSource::Stream { candidates } => Self::Stream {
                candidates: candidates.into_iter().map(Into::into).collect(),
            },
        }
    }
}
impl From<core::PlaybackSource> for PlaybackSource {
    fn from(value: core::PlaybackSource) -> Self {
        match value {
            core::PlaybackSource::NotPlayable { reason } => Self::NotPlayable {
                reason: reason.into(),
            },
            core::PlaybackSource::File { track_guid } => Self::File { track_guid },
            core::PlaybackSource::Stream { candidates } => Self::Stream {
                candidates: candidates.into_iter().map(Into::into).collect(),
            },
        }
    }
}
/// A download queue protected by the shared binding lock
#[derive(Debug, Default, uniffi::Object)]
pub struct DownloadQueue {
    inner: Mutex<core::DownloadQueue>,
}
#[uniffi::export]
impl DownloadQueue {
    /// Makes an empty queue
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Reads the Swift queue file
    #[uniffi::constructor]
    #[must_use]
    pub fn read(bytes: Vec<u8>) -> Self {
        Self {
            inner: Mutex::new(core::DownloadQueue::read(&bytes)),
        }
    }
    /// Writes the Swift queue file
    pub fn write(&self) -> Vec<u8> {
        crate::lock(&self.inner).write()
    }
    /// Adds jobs
    pub fn enqueue(&self, jobs: Vec<DownloadJob>) {
        crate::lock(&self.inner).enqueue(jobs.into_iter().map(Into::into).collect());
    }
    /// Starts eligible jobs
    pub fn start(&self, now_ms: u64) -> Vec<DownloadJob> {
        crate::lock(&self.inner)
            .start(now_ms)
            .into_iter()
            .map(Into::into)
            .collect()
    }
    /// Removes a finished job
    pub fn finished(&self, track_guid: String) {
        crate::lock(&self.inner).finished(&track_guid);
    }
    /// Records a failure
    pub fn failed(&self, track_guid: String, rate_limit_secs: Option<u64>, now_ms: u64) {
        crate::lock(&self.inner).failed(&track_guid, rate_limit_secs, now_ms);
    }
    /// Cancels jobs
    pub fn cancel(&self, track_guids: Vec<String>) {
        crate::lock(&self.inner).cancel(&track_guids.into_iter().collect());
    }
    /// Requeues jobs without a task
    pub fn requeue_running(&self, except: Vec<String>) {
        crate::lock(&self.inner).requeue_running(&except.into_iter().collect());
    }
    /// Gives the job state
    pub fn state(&self, track_guid: String) -> Option<DownloadJobState> {
        crate::lock(&self.inner).state(&track_guid).map(Into::into)
    }
    /// Gives the next host stop time
    pub fn next_start(&self, now_ms: u64) -> Option<u64> {
        crate::lock(&self.inner).next_start(now_ms)
    }
}
/// A track identity with its Library membership
#[derive(Clone, Debug, uniffi::Record)]
pub struct DownloadTrack {
    /// The track GUID.
    pub track_guid: String,
    /// The Library contains the track.
    pub in_library: bool,
}
/// A download model protected by the shared binding lock
#[derive(Debug, Default, uniffi::Object)]
pub struct DownloadModel {
    inner: Mutex<core::DownloadModel>,
}
#[uniffi::export]
impl DownloadModel {
    /// Makes a model that waits for recovery
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Applies an app event
    pub fn update(&self, event: DownloadEvent) -> Vec<DownloadEffect> {
        crate::lock(&self.inner)
            .update(event.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }
    /// Gives the number of track GUIDs that the batch started
    #[must_use]
    pub fn batch_count(&self, undo: u64) -> u32 {
        crate::lock(&self.inner).batch_count(undo)
    }

    /// Gives the GUIDs of downloads and jobs that show and started after the batch
    #[must_use]
    pub fn later_downloads(&self, undo: u64) -> Vec<String> {
        crate::lock(&self.inner).later_downloads(undo)
    }

    /// Gives the track state
    pub fn track_state(&self, track_guid: String, in_library: bool) -> LibraryItemState {
        crate::lock(&self.inner)
            .track_state(&track_guid, in_library)
            .into()
    }
    /// Gives the release state
    pub fn release_state(&self, in_library: bool, tracks: Vec<DownloadTrack>) -> LibraryItemState {
        crate::lock(&self.inner)
            .release_state(
                in_library,
                &tracks
                    .into_iter()
                    .map(|t| (t.track_guid, t.in_library))
                    .collect::<Vec<_>>(),
            )
            .into()
    }
    /// Gives the reason for a track that waits for Wi-Fi
    pub fn wait_reason(&self, track_guid: String, language: String) -> Option<String> {
        crate::lock(&self.inner).wait_reason(&track_guid, Language::from_tag(&language))
    }

    /// Gives the reason when each existing job of the release waits for Wi-Fi
    pub fn release_wait_reason(
        &self,
        track_guids: Vec<String>,
        language: String,
    ) -> Option<String> {
        crate::lock(&self.inner).release_wait_reason(&track_guids, Language::from_tag(&language))
    }

    /// Gives automatic download jobs for items that the person adds to the Library
    ///
    /// # Errors
    /// Returns the Library conversion error for an invalid opaque JSON field.
    pub fn auto_download_jobs(
        &self,
        items: LibraryAddItems,
    ) -> Result<Vec<DownloadJob>, LibraryBindingError> {
        let items = items.try_into()?;
        Ok(crate::lock(&self.inner)
            .auto_download_jobs(&items)
            .into_iter()
            .map(Into::into)
            .collect())
    }

    /// Checks download eligibility
    pub fn can_download(&self, track_guid: String) -> bool {
        crate::lock(&self.inner).can_download(&track_guid)
    }
    /// Checks for a visible download
    pub fn has_download(&self, track_guid: String) -> bool {
        crate::lock(&self.inner).has_download(&track_guid)
    }
    /// Checks for a playback file
    pub fn plays_from_file(&self, track_guid: String) -> bool {
        crate::lock(&self.inner).plays_from_file(&track_guid)
    }
    /// Checks file store permission
    pub fn may_store(&self, track_guid: String, task_id: String) -> bool {
        crate::lock(&self.inner).may_store(&track_guid, &task_id)
    }
}
/// Makes a job from the shared Library record
///
/// # Errors
/// Returns the Library conversion error for an invalid opaque JSON field.
#[uniffi::export]
pub fn download_job(
    track: crate::library::LibraryTrack,
) -> Result<DownloadJob, crate::library::LibraryBindingError> {
    let track: musicindex_api::library::LibraryTrack = track.try_into()?;
    Ok(core::DownloadJob::from(&track).into())
}
/// Gives the safe file stem
#[uniffi::export]
#[must_use]
pub fn download_file_stem(track_guid: String) -> String {
    core::download_file_stem(&track_guid)
}
/// Gives the file name
#[uniffi::export]
#[must_use]
pub fn download_file_name(track_guid: String, audio_url: String) -> String {
    core::download_file_name(&track_guid, &audio_url)
}
/// Reads the file GUID
#[uniffi::export]
#[must_use]
pub fn download_track_guid(file_name: String) -> Option<String> {
    core::download_track_guid(&file_name)
}
/// Gives a track item state
#[uniffi::export]
pub fn track_item_state(
    in_library: bool,
    has_file: bool,
    job: Option<DownloadJobState>,
    fraction: Option<f64>,
) -> LibraryItemState {
    core::track_item_state(in_library, has_file, job.map(Into::into), fraction).into()
}
/// Gives a release item state
#[uniffi::export]
pub fn release_item_state(in_library: bool, tracks: Vec<LibraryItemState>) -> LibraryItemState {
    core::release_item_state(
        in_library,
        &tracks.into_iter().map(Into::into).collect::<Vec<_>>(),
    )
    .into()
}
/// Gives the state word
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn library_item_word(state: LibraryItemState, language: String) -> String {
    core::LibraryItemState::from(state).word(Language::from_tag(&language))
}
/// Gives the screen reader word with the reason for a queued download
#[uniffi::export]
#[must_use]
pub fn library_item_word_with_reason(
    state: LibraryItemState,
    reason: Option<String>,
    language: String,
) -> String {
    core::LibraryItemState::from(state)
        .word_with_reason(reason.as_deref(), Language::from_tag(&language))
}
/// Gives the page word
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn library_item_page_word(state: LibraryItemState, language: String) -> String {
    core::LibraryItemState::from(state).page_word(Language::from_tag(&language))
}
/// Gives the tap action
#[uniffi::export]
#[must_use]
pub fn library_item_tap(state: LibraryItemState) -> DownloadTap {
    core::LibraryItemState::from(state).tap().into()
}
/// Gives the tap action for the player state icon
#[uniffi::export]
#[must_use]
pub fn player_item_tap(state: LibraryItemState) -> DownloadTap {
    core::LibraryItemState::from(state).player_tap().into()
}
/// Gives the color role
#[uniffi::export]
#[must_use]
pub fn library_item_color_role(state: LibraryItemState) -> ItemColorRole {
    core::LibraryItemState::from(state).color_role().into()
}
/// Reads pending deletions
#[uniffi::export]
#[must_use]
pub fn read_pending_deletions(bytes: Vec<u8>) -> Vec<String> {
    core::read_pending_deletions(&bytes).into_iter().collect()
}
/// Writes pending deletions
#[uniffi::export]
#[must_use]
pub fn write_pending_deletions(track_guids: Vec<String>) -> Vec<u8> {
    core::write_pending_deletions(&track_guids.into_iter().collect())
}
/// Checks the play block before selecting a file or stream
#[uniffi::export]
#[must_use]
pub fn playback_source(
    item: crate::player::QueueItem,
    downloaded: Vec<String>,
    show_explicit: bool,
) -> PlaybackSource {
    core::playback_source(
        &item.into(),
        &downloaded.into_iter().collect(),
        show_explicit,
    )
    .into()
}
/// Gives the setting key
#[uniffi::export]
#[must_use]
pub fn download_what_you_add_key() -> String {
    core::DOWNLOAD_WHAT_YOU_ADD_KEY.into()
}
/// Gives the setting default
#[uniffi::export]
#[must_use]
pub fn download_what_you_add_default() -> bool {
    core::DOWNLOAD_WHAT_YOU_ADD_DEFAULT
}

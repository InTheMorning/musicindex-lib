//! The download step function from Rainbrook `DownloadModel.swift` at `530cfdb`.
use super::queue::Entry;
use super::{
    DownloadJob, DownloadJobState, DownloadNetwork, DownloadQueue, DownloadSettings,
    LibraryItemState, read_pending_deletions, release_item_state, track_item_state,
    write_pending_deletions,
};
use crate::{MediumGroup, library::LibraryAddItems, paging::retry_after_secs};
use musicindex_language::{Language, Message};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// A platform task found after a restart
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExistingTask {
    /// The task description, when present.
    pub track_guid: Option<String>,
    /// The platform task identity.
    pub task_id: String,
    /// The task is neither canceling nor completed.
    pub live: bool,
}
/// A result after the platform checks and stores the HTTP response
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DownloadOutcome {
    /// The app stored the file.
    Stored,
    /// The request or file store failed.
    Failed {
        status: Option<u16>,
        retry_after: Option<String>,
    },
}
/// An input from the app to the download model
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DownloadEvent {
    /// Set the explicit setting before Launch and after each change.
    ExplicitItems {
        /// The current value of Show explicit content.
        show: bool,
        /// The current monotonic time.
        now_ms: u64,
    },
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
        /// The Library podcast track GUIDs for jobs from an earlier queue format.
        #[serde(default)]
        podcast_guids: Vec<String>,
    },
    /// Gives the platform tasks found after a restart.
    Recovered {
        tasks: Vec<ExistingTask>,
        now_ms: u64,
    },
    /// Registers a newly created platform task after the effect batch.
    /// Send it for each `StartDownload` before the next different event.
    /// A task for a job that is not running, or that has a task, gets `CancelTask`.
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
    /// Adds eligible jobs and keeps the batch for undo. The list of jobs can be empty.
    EnqueueBatch {
        undo: u64,
        jobs: Vec<DownloadJob>,
        now_ms: u64,
    },
    /// Restores the download state before this batch.
    /// Tracks in `keep` stay.
    /// Tracks also stay if the app sends them in `Enqueue` or `EnqueueBatch` after the batch.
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
/// An operation that the app executes in sequence
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DownloadEffect {
    /// Creates a suspended task and reports its identity after this effect batch.
    StartDownload {
        job: DownloadJob,
        /// The system task needs a network that is not metered.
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

#[derive(Clone, Debug)]
struct Batch {
    sequence: u64,
    count: u32,
    pending: BTreeSet<String>,
    reused: BTreeMap<String, Option<u64>>,
    failed: Vec<FailedJob>,
    queue_order: Vec<String>,
}

#[derive(Clone, Debug)]
struct FailedJob {
    index: usize,
    entry: Entry,
    sequence: Option<u64>,
}

/// The download model without a clock, network client or file store
#[derive(Clone, Debug, Default)]
pub struct DownloadModel {
    show_explicit: bool,
    settings: DownloadSettings,
    network: Option<DownloadNetwork>,
    paused: bool,
    queue: DownloadQueue,
    sequence: u64,
    job_sequences: BTreeMap<String, u64>,
    request_sequences: BTreeMap<String, u64>,
    batches: BTreeMap<u64, Batch>,
    files: BTreeSet<String>,
    pending: BTreeSet<String>,
    fractions: BTreeMap<String, f64>,
    tasks: BTreeMap<String, String>,
    blocked: BTreeSet<String>,
    canceled: BTreeSet<String>,
    allowed: BTreeMap<String, String>,
    ready: bool,
    early_results: Vec<(String, String, DownloadOutcome, u64)>,
}
impl DownloadModel {
    /// Makes a model that waits for launch and task recovery
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Applies one event and gives the platform operations
    #[expect(
        clippy::too_many_lines,
        reason = "Each arm maps one Swift model operation"
    )]
    pub fn update(&mut self, event: DownloadEvent) -> Vec<DownloadEffect> {
        let mut effects = Vec::new();
        match event {
            DownloadEvent::ExplicitItems { show, now_ms } => {
                self.show_explicit = show;
                if self.ready && self.remove_blocked_jobs(&mut effects) {
                    self.advance(now_ms, &mut effects);
                }
            }
            DownloadEvent::Settings { settings, now_ms } => {
                self.settings = settings;
                self.apply_conditions(now_ms, &mut effects);
            }
            DownloadEvent::Network { network, now_ms } => {
                self.network = Some(network);
                self.apply_conditions(now_ms, &mut effects);
            }
            DownloadEvent::AppPaused { now_ms } => {
                self.paused = true;
                self.advance(now_ms, &mut effects);
            }
            DownloadEvent::AppResumed { now_ms } => {
                self.paused = false;
                self.apply_conditions(now_ms, &mut effects);
            }
            DownloadEvent::Launch {
                queue,
                pending_deletions,
                downloaded,
                podcast_guids,
            } => {
                *self = Self {
                    show_explicit: self.show_explicit,
                    settings: self.settings,
                    network: self.network,
                    paused: self.paused,
                    ..Self::new()
                };
                self.queue = queue
                    .as_deref()
                    .map(DownloadQueue::read)
                    .unwrap_or_default();
                let podcasts: BTreeSet<_> = podcast_guids.into_iter().collect();
                for entry in &mut self.queue.entries {
                    if entry.job.group.is_none() {
                        entry.job.group = Some(if podcasts.contains(entry.job.id()) {
                            MediumGroup::Podcast
                        } else {
                            MediumGroup::Music
                        });
                    }
                }
                self.blocked = pending_deletions
                    .as_deref()
                    .map(read_pending_deletions)
                    .unwrap_or_default();
                let count = self.queue.entries.len();
                self.queue.cancel(&self.blocked);
                self.files = downloaded
                    .into_iter()
                    .filter(|g| !self.blocked.contains(g))
                    .collect();
                effects.push(DownloadEffect::DeleteFiles {
                    track_guids: self.blocked.iter().cloned().collect(),
                });
                // The queue goes first. A second launch then does not start a removed job.
                if self.queue.entries.len() != count {
                    effects.push(DownloadEffect::SaveQueue {
                        json: self.queue.write(),
                    });
                }
                effects.push(self.save_pending());
            }
            DownloadEvent::Recovered { tasks, now_ms } => {
                let blocked = self.blocked_jobs();
                for task in tasks {
                    if let Some(guid) = task.track_guid.filter(|g| {
                        task.live
                            && !blocked.contains(g)
                            && !self.pending.contains(g)
                            && !self.canceled.contains(&task.task_id)
                            && !self.tasks.contains_key(g)
                            && self.queue.state(g) == Some(DownloadJobState::Running)
                    }) {
                        self.tasks.insert(guid, task.task_id.clone());
                        effects.push(DownloadEffect::ResumeTask {
                            task_id: task.task_id,
                        });
                    } else {
                        self.canceled.insert(task.task_id.clone());
                        effects.push(DownloadEffect::CancelTask {
                            task_id: task.task_id,
                        });
                    }
                }
                for (guid, task, outcome, _) in std::mem::take(&mut self.early_results) {
                    self.completed(&guid, &task, &outcome, now_ms, true, &mut effects);
                }
                self.requeue_incompatible_jobs(&mut effects);
                self.remove_blocked_jobs(&mut effects);
                self.queue
                    .requeue_running(&self.tasks.keys().cloned().collect());
                self.ready = true;
                self.advance(now_ms, &mut effects);
                effects.retain(|effect| match effect {
                    DownloadEffect::ResumeTask { task_id } => {
                        !self.canceled.contains(task_id)
                            && self.tasks.values().any(|id| id == task_id)
                    }
                    _ => true,
                });
            }
            DownloadEvent::TaskStarted {
                track_guid,
                task_id,
            } => {
                // Swift registers each task before a different event can run.
                // A late task for a stopped or replaced job thus gets no resume.
                if self.queue.state(&track_guid) != Some(DownloadJobState::Running)
                    || self.pending.contains(&track_guid)
                    || self.canceled.contains(&task_id)
                    || self.tasks.contains_key(&track_guid)
                {
                    self.canceled.insert(task_id.clone());
                    effects.push(DownloadEffect::CancelTask { task_id });
                } else {
                    self.allowed.insert(task_id.clone(), track_guid.clone());
                    self.tasks.insert(track_guid, task_id.clone());
                    effects.push(DownloadEffect::ResumeTask { task_id });
                }
            }
            DownloadEvent::Progress {
                track_guid,
                task_id,
                fraction,
            } => {
                if self.tasks.get(&track_guid) == Some(&task_id)
                    && self.queue.state(&track_guid) == Some(DownloadJobState::Running)
                {
                    if let Some(fraction) = fraction {
                        if self.fractions.get(&track_guid).map(|v| (v * 100.0).round())
                            != Some((fraction * 100.0).round())
                        {
                            self.fractions.insert(track_guid, fraction);
                        }
                    } else {
                        self.fractions.remove(&track_guid);
                    }
                }
            }
            DownloadEvent::Completed {
                track_guid,
                task_id,
                outcome,
                now_ms,
            } => {
                if self.ready {
                    self.completed(&track_guid, &task_id, &outcome, now_ms, false, &mut effects);
                } else {
                    self.early_results
                        .push((track_guid, task_id, outcome, now_ms));
                }
            }
            DownloadEvent::Enqueue { jobs, now_ms } => {
                self.enqueue(jobs, None, now_ms, &mut effects);
            }
            DownloadEvent::EnqueueBatch { undo, jobs, now_ms } => {
                self.enqueue(jobs, Some(undo), now_ms, &mut effects);
            }
            DownloadEvent::UndoEnqueueBatch { undo, keep, now_ms } => {
                self.undo_enqueue_batch(undo, &keep, now_ms, &mut effects);
            }
            DownloadEvent::Stop {
                track_guids,
                now_ms,
            } => {
                let guids = track_guids
                    .into_iter()
                    .filter(|g| {
                        matches!(
                            self.queue.state(g),
                            Some(DownloadJobState::Queued | DownloadJobState::Running)
                        )
                    })
                    .collect();
                self.cancel_and_delete(&guids, now_ms, &mut effects);
            }
            DownloadEvent::MarkForDeletion {
                track_guids,
                now_ms,
            } => {
                self.pending.extend(track_guids);
                effects.push(self.save_pending());
                if self.hold_pending_jobs(&mut effects) {
                    self.advance(now_ms, &mut effects);
                }
            }
            DownloadEvent::Keep {
                track_guids,
                now_ms,
            } => {
                let mut available = false;
                for guid in track_guids {
                    if self.pending.remove(&guid)
                        && self.queue.state(&guid) == Some(DownloadJobState::Queued)
                    {
                        available = true;
                    }
                    for batch in self.batches.values_mut() {
                        batch.pending.remove(&guid);
                    }
                }
                effects.push(self.save_pending());
                if available {
                    self.advance(now_ms, &mut effects);
                }
            }
            DownloadEvent::Commit {
                track_guids,
                now_ms,
            } => {
                let guids: BTreeSet<_> = track_guids
                    .into_iter()
                    .filter(|g| self.pending.contains(g))
                    .collect();
                if !guids.is_empty() {
                    self.cancel_and_delete(&guids, now_ms, &mut effects);
                    self.pending.retain(|g| !guids.contains(g));
                    effects.push(self.save_pending());
                }
            }
            DownloadEvent::CancelAndDelete {
                track_guids,
                now_ms,
            } => self.cancel_and_delete(&track_guids.into_iter().collect(), now_ms, &mut effects),
            DownloadEvent::Wake { now_ms } => self.advance(now_ms, &mut effects),
        }
        effects
    }

    fn blocked_jobs(&self) -> BTreeSet<String> {
        self.queue
            .entries
            .iter()
            .filter(|entry| crate::play_block(entry.job.is_explicit, self.show_explicit).is_some())
            .map(|entry| entry.job.id().to_owned())
            .collect()
    }

    fn enqueue(
        &mut self,
        jobs: Vec<DownloadJob>,
        undo: Option<u64>,
        now_ms: u64,
        effects: &mut Vec<DownloadEffect>,
    ) {
        self.sequence += 1;
        let mut guids = BTreeSet::new();
        let mut pending = BTreeSet::new();
        let mut reused = BTreeMap::new();
        let show = self.show_explicit;
        let jobs = jobs
            .into_iter()
            .filter(|job| crate::play_block(job.is_explicit, show).is_none())
            .filter(|job| {
                let guid = job.id();
                if guids.contains(guid) {
                    return false;
                }
                let can_start = self.can_start_download(guid);
                if self.pending.remove(guid) {
                    pending.insert(guid.to_owned());
                    if !can_start {
                        reused.insert(guid.to_owned(), self.job_sequences.get(guid).copied());
                    }
                } else if !can_start {
                    self.request_sequences
                        .insert(guid.to_owned(), self.sequence);
                    return false;
                }
                guids.insert(guid.to_owned());
                can_start
            })
            .collect();
        if !pending.is_empty() {
            effects.push(self.save_pending());
        }
        if let Some(undo) = undo {
            let failed: Vec<_> = self
                .queue
                .entries
                .iter()
                .enumerate()
                .filter(|(_, entry)| {
                    entry.state == DownloadJobState::Failed
                        && guids.contains(entry.job.id())
                        && !reused.contains_key(entry.job.id())
                })
                .map(|(index, entry)| FailedJob {
                    index,
                    entry: entry.clone(),
                    sequence: self.job_sequences.get(entry.job.id()).copied(),
                })
                .collect();
            let queue_order = if failed.is_empty() {
                Vec::new()
            } else {
                self.queue
                    .entries
                    .iter()
                    .map(|entry| entry.job.id().to_owned())
                    .collect()
            };
            self.batches.insert(
                undo,
                Batch {
                    sequence: self.sequence,
                    count: u32::try_from(guids.len()).unwrap_or(u32::MAX),
                    pending,
                    reused,
                    failed,
                    queue_order,
                },
            );
        }
        self.job_sequences
            .extend(guids.into_iter().map(|guid| (guid, self.sequence)));
        self.queue.enqueue(jobs);
        self.advance(now_ms, effects);
    }

    fn undo_enqueue_batch(
        &mut self,
        undo: u64,
        keep: &[String],
        now_ms: u64,
        effects: &mut Vec<DownloadEffect>,
    ) {
        let Some(batch) = self.batches.remove(&undo) else {
            return;
        };
        let keep: BTreeSet<_> = keep.iter().collect();
        let mut guids: BTreeSet<_> = self
            .job_sequences
            .iter()
            .filter(|(guid, sequence)| {
                **sequence == batch.sequence
                    && !keep.contains(*guid)
                    && self
                        .request_sequences
                        .get(*guid)
                        .is_none_or(|request| *request <= batch.sequence)
            })
            .map(|(guid, _)| guid.clone())
            .collect();
        let pending_count = self.pending.len();
        self.pending
            .extend(batch.pending.intersection(&guids).cloned());
        let stopped = if self.pending.len() == pending_count {
            false
        } else {
            effects.push(self.save_pending());
            self.hold_pending_jobs(effects)
        };
        for (guid, sequence) in batch.reused {
            if guids.remove(&guid) {
                if let Some(sequence) = sequence {
                    self.job_sequences.insert(guid, sequence);
                } else {
                    self.job_sequences.remove(&guid);
                }
            }
        }
        if guids.is_empty() {
            if stopped {
                self.advance(now_ms, effects);
            }
            return;
        }
        self.remove_downloads(&guids, effects);
        let mut restored = false;
        for failed in batch.failed.into_iter().filter(|failed| {
            guids.contains(failed.entry.job.id())
                && crate::play_block(failed.entry.job.is_explicit, self.show_explicit).is_none()
        }) {
            if let Some(sequence) = failed.sequence {
                self.job_sequences
                    .insert(failed.entry.job.id().to_owned(), sequence);
            }
            self.queue
                .restore_entry(&batch.queue_order, failed.index, failed.entry);
            restored = true;
        }
        if restored && !self.ready {
            effects.push(DownloadEffect::SaveQueue {
                json: self.queue.write(),
            });
        }
        self.advance(now_ms, effects);
    }

    /// Gives the number of tracks that the batch starts or shows
    #[must_use]
    pub fn batch_count(&self, undo: u64) -> u32 {
        self.batches.get(&undo).map_or(0, |batch| batch.count)
    }

    /// Gives the GUIDs of downloads and jobs that show and have requests after the batch
    #[must_use]
    pub fn later_downloads(&self, undo: u64) -> Vec<String> {
        let Some(batch) = self.batches.get(&undo) else {
            return Vec::new();
        };
        self.job_sequences
            .iter()
            .chain(&self.request_sequences)
            .filter(|(guid, sequence)| **sequence > batch.sequence && self.has_download(guid))
            .map(|(guid, _)| guid.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    /// Gives the track state with pending deletions hidden
    #[must_use]
    pub fn track_state(&self, track_guid: &str, in_library: bool) -> LibraryItemState {
        let pending = self.pending.contains(track_guid);
        track_item_state(
            in_library,
            !pending && self.files.contains(track_guid),
            if pending {
                None
            } else {
                self.queue.state(track_guid)
            },
            self.fractions.get(track_guid).copied(),
        )
    }
    /// Gives the release state from track GUIDs and Library membership
    #[must_use]
    pub fn release_state(&self, in_library: bool, tracks: &[(String, bool)]) -> LibraryItemState {
        release_item_state(
            in_library,
            &tracks
                .iter()
                .map(|(g, member)| self.track_state(g, *member))
                .collect::<Vec<_>>(),
        )
    }
    /// Gives the reason for a track that waits for Wi-Fi
    #[must_use]
    pub fn wait_reason(&self, track_guid: &str, language: Language) -> Option<String> {
        self.queue
            .entries
            .iter()
            .any(|entry| entry.job.id() == track_guid && self.waits_for_wifi(entry))
            .then(|| language.text(Message::DownloadWaitsForWifi, &[]))
    }

    /// Gives the reason when each existing job of the release waits for Wi-Fi
    #[must_use]
    pub fn release_wait_reason(
        &self,
        track_guids: &[String],
        language: Language,
    ) -> Option<String> {
        let guids: BTreeSet<_> = track_guids.iter().map(String::as_str).collect();
        let mut entries = self
            .queue
            .entries
            .iter()
            .filter(|entry| guids.contains(entry.job.id()));
        let first = entries.next()?;
        (self.waits_for_wifi(first) && entries.all(|entry| self.waits_for_wifi(entry)))
            .then(|| language.text(Message::DownloadWaitsForWifi, &[]))
    }

    fn waits_for_wifi(&self, entry: &Entry) -> bool {
        entry.state == DownloadJobState::Queued
            && !self.pending.contains(entry.job.id())
            && self
                .settings
                .for_group(entry.job.group.unwrap_or_default())
                .wifi_only
            && self.network != Some(DownloadNetwork::NotMetered)
    }

    /// Gives automatic download jobs for items that the person adds to the Library
    #[must_use]
    pub fn auto_download_jobs(&self, items: &LibraryAddItems) -> Vec<DownloadJob> {
        let tracks = match items {
            LibraryAddItems::Release { release }
                if release.download_group() == MediumGroup::Music
                    && self.settings.music.auto_download =>
            {
                &release.tracks
            }
            LibraryAddItems::Release { .. } => return Vec::new(),
            LibraryAddItems::Tracks { tracks } => tracks,
        };
        tracks
            .iter()
            .filter(|track| {
                crate::play_block(track.is_explicit, self.show_explicit).is_none()
                    && (matches!(items, LibraryAddItems::Release { .. })
                        || self
                            .settings
                            .for_group(track.download_group())
                            .auto_download)
            })
            .map(DownloadJob::from)
            .collect()
    }

    /// Tells if the app can start a job or end a pending deletion
    #[must_use]
    pub fn can_download(&self, track_guid: &str) -> bool {
        self.pending.contains(track_guid) || self.can_start_download(track_guid)
    }

    fn can_start_download(&self, track_guid: &str) -> bool {
        !self.files.contains(track_guid)
            && !matches!(
                self.queue.state(track_guid),
                Some(DownloadJobState::Queued | DownloadJobState::Running)
            )
    }
    /// Tells if a visible download or job exists
    #[must_use]
    pub fn has_download(&self, track_guid: &str) -> bool {
        !self.pending.contains(track_guid)
            && (self.files.contains(track_guid) || self.queue.state(track_guid).is_some())
    }
    /// Tells if playback can use a file, including a file pending deletion
    #[must_use]
    pub fn plays_from_file(&self, track_guid: &str) -> bool {
        self.files.contains(track_guid)
    }
    /// Checks the delegate file access rule before the app stores a response
    #[must_use]
    pub fn may_store(&self, track_guid: &str, task_id: &str) -> bool {
        !self.canceled.contains(task_id)
            && !self.pending.contains(track_guid)
            && !self.queue.entries.iter().any(|entry| {
                entry.job.id() == track_guid
                    && crate::play_block(entry.job.is_explicit, self.show_explicit).is_some()
            })
            && (!self.blocked.contains(track_guid)
                || self.allowed.get(task_id).is_some_and(|g| g == track_guid))
    }
    fn save_pending(&self) -> DownloadEffect {
        DownloadEffect::SavePendingDeletions {
            json: write_pending_deletions(&self.pending),
        }
    }
    fn advance(&mut self, now_ms: u64, effects: &mut Vec<DownloadEffect>) {
        if !self.ready {
            return;
        }
        let settings = self.settings;
        let network = self.network;
        let condition = |job: &DownloadJob| {
            let setting = settings.for_group(job.group.unwrap_or_default());
            setting.permits(network).then_some(setting.wifi_only)
        };
        let (mut started, requeued) =
            self.queue
                .start_available(now_ms, &self.pending, condition, self.paused);
        self.cancel_requeued_tasks(&requeued, effects);
        if self.paused {
            let (waiting, _) = self.queue.start_available(
                now_ms,
                &self.pending,
                |job| {
                    settings
                        .for_group(job.group.unwrap_or_default())
                        .wifi_only
                        .then_some(true)
                },
                false,
            );
            started.extend(waiting);
        }
        effects.extend(started.into_iter().map(|(job, needs_unmetered)| {
            DownloadEffect::StartDownload {
                job,
                needs_unmetered,
            }
        }));
        effects.push(DownloadEffect::SaveQueue {
            json: self.queue.write(),
        });
        if let Some(at_ms) = self.queue.next_start(now_ms) {
            effects.push(DownloadEffect::WakeAt { at_ms });
        }
    }
    fn cancel_and_delete(
        &mut self,
        guids: &BTreeSet<String>,
        now_ms: u64,
        effects: &mut Vec<DownloadEffect>,
    ) {
        self.remove_downloads(guids, effects);
        self.advance(now_ms, effects);
    }

    fn remove_downloads(&mut self, guids: &BTreeSet<String>, effects: &mut Vec<DownloadEffect>) {
        self.remove_jobs(guids, effects);
        effects.push(DownloadEffect::DeleteFiles {
            track_guids: guids.iter().cloned().collect(),
        });
        self.files.retain(|g| !guids.contains(g));
    }

    fn remove_blocked_jobs(&mut self, effects: &mut Vec<DownloadEffect>) -> bool {
        let guids = self.blocked_jobs();
        if guids.is_empty() {
            return false;
        }
        self.remove_jobs(&guids, effects);
        let remains: Vec<_> = guids.difference(&self.files).cloned().collect();
        if !remains.is_empty() {
            effects.push(DownloadEffect::DeleteFiles {
                track_guids: remains,
            });
        }
        true
    }

    fn remove_jobs(&mut self, guids: &BTreeSet<String>, effects: &mut Vec<DownloadEffect>) {
        self.blocked.extend(guids.iter().cloned());
        self.allowed.retain(|_, guid| !guids.contains(guid));
        for guid in guids {
            self.job_sequences.remove(guid);
            self.request_sequences.remove(guid);
            self.fractions.remove(guid);
            if let Some(task_id) = self.tasks.remove(guid) {
                self.canceled.insert(task_id.clone());
                effects.push(DownloadEffect::CancelTask { task_id });
            }
        }
        self.queue.cancel(guids);
    }

    fn hold_pending_jobs(&mut self, effects: &mut Vec<DownloadEffect>) -> bool {
        // `Recovered` stops these jobs after it reads the early results.
        if !self.ready {
            return false;
        }
        let pending = &self.pending;
        let guids = self
            .queue
            .requeue_matching(|entry| pending.contains(entry.job.id()));
        self.cancel_requeued_tasks(&guids, effects);
        !guids.is_empty()
    }

    fn apply_conditions(&mut self, now_ms: u64, effects: &mut Vec<DownloadEffect>) {
        if self.ready {
            self.requeue_incompatible_jobs(effects);
            self.advance(now_ms, effects);
        }
    }

    fn requeue_incompatible_jobs(&mut self, effects: &mut Vec<DownloadEffect>) {
        let (settings, network, paused) = (self.settings, self.network, self.paused);
        let tasks = &self.tasks;
        let guids = self.queue.requeue_matching(|entry| {
            let wifi_only = settings
                .for_group(entry.job.group.unwrap_or_default())
                .wifi_only;
            (self.ready || tasks.contains_key(entry.job.id()))
                && (entry.unmetered != wifi_only
                    || (!paused && wifi_only && network == Some(DownloadNetwork::Metered)))
        });
        self.cancel_requeued_tasks(&guids, effects);
    }

    fn cancel_requeued_tasks(&mut self, guids: &[String], effects: &mut Vec<DownloadEffect>) {
        for guid in guids {
            self.fractions.remove(guid);
            if let Some(task_id) = self.tasks.remove(guid) {
                self.allowed.remove(&task_id);
                self.canceled.insert(task_id.clone());
                effects.push(DownloadEffect::CancelTask { task_id });
            }
        }
    }

    fn completed(
        &mut self,
        guid: &str,
        task_id: &str,
        outcome: &DownloadOutcome,
        now_ms: u64,
        recovering: bool,
        effects: &mut Vec<DownloadEffect>,
    ) {
        let matches_task = self.tasks.get(guid).is_some_and(|id| id == task_id);
        let recovers_running = recovering
            && !self.tasks.contains_key(guid)
            && self.queue.state(guid) == Some(DownloadJobState::Running);
        if !matches_task && !recovers_running {
            return;
        }
        self.tasks.remove(guid);
        self.fractions.remove(guid);
        match outcome {
            DownloadOutcome::Stored => {
                self.queue.finished(guid);
                self.files.insert(guid.into());
            }
            DownloadOutcome::Failed {
                status,
                retry_after,
            } => self.queue.failed(
                guid,
                if *status == Some(429) {
                    Some(retry_after_secs(retry_after.as_deref()))
                } else {
                    None
                },
                now_ms,
            ),
        }
        self.advance(now_ms, effects);
    }
}

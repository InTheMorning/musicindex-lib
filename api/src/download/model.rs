//! The download step function from Rainbrook `DownloadModel.swift` at `530cfdb`.
use super::{
    DownloadJob, DownloadJobState, DownloadQueue, LibraryItemState, read_pending_deletions,
    release_item_state, track_item_state, write_pending_deletions,
};
use crate::paging::retry_after_secs;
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
    /// Gives the stored files and the audio GUIDs found at launch.
    Launch {
        queue: Option<Vec<u8>>,
        pending_deletions: Option<Vec<u8>>,
        downloaded: Vec<String>,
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
    /// Stops queued and running jobs only.
    Stop {
        track_guids: Vec<String>,
        now_ms: u64,
    },
    /// Hides downloads until the removal is kept or committed.
    MarkForDeletion { track_guids: Vec<String> },
    /// Removes the pending deletion marks.
    Keep { track_guids: Vec<String> },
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
    StartDownload { job: DownloadJob },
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

/// The download model without a clock, network client or file store
#[derive(Clone, Debug, Default)]
pub struct DownloadModel {
    queue: DownloadQueue,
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
            DownloadEvent::Launch {
                queue,
                pending_deletions,
                downloaded,
            } => {
                *self = Self::new();
                self.queue = queue
                    .as_deref()
                    .map(DownloadQueue::read)
                    .unwrap_or_default();
                self.blocked = pending_deletions
                    .as_deref()
                    .map(read_pending_deletions)
                    .unwrap_or_default();
                self.queue.cancel(&self.blocked);
                self.files = downloaded
                    .into_iter()
                    .filter(|g| !self.blocked.contains(g))
                    .collect();
                effects.push(DownloadEffect::DeleteFiles {
                    track_guids: self.blocked.iter().cloned().collect(),
                });
                effects.push(self.save_pending());
            }
            DownloadEvent::Recovered { tasks, now_ms } => {
                for task in tasks {
                    if let Some(guid) = task.track_guid.filter(|g| {
                        self.queue.state(g) == Some(DownloadJobState::Running) && task.live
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
                self.queue
                    .requeue_running(&self.tasks.keys().cloned().collect());
                self.ready = true;
                self.advance(now_ms, &mut effects);
            }
            DownloadEvent::TaskStarted {
                track_guid,
                task_id,
            } => {
                // Swift registers each task before a different event can run.
                // A late task for a stopped or replaced job thus gets no resume.
                if self.queue.state(&track_guid) != Some(DownloadJobState::Running)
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
                let jobs = jobs
                    .into_iter()
                    .filter(|job| self.can_download(job.id()))
                    .collect();
                self.queue.enqueue(jobs);
                self.advance(now_ms, &mut effects);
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
            DownloadEvent::MarkForDeletion { track_guids } => {
                self.pending.extend(track_guids);
                effects.push(self.save_pending());
            }
            DownloadEvent::Keep { track_guids } => {
                for guid in track_guids {
                    self.pending.remove(&guid);
                }
                effects.push(self.save_pending());
            }
            DownloadEvent::Commit {
                track_guids,
                now_ms,
            } => {
                let guids = track_guids
                    .into_iter()
                    .filter(|g| self.pending.contains(g))
                    .collect();
                self.cancel_and_delete(&guids, now_ms, &mut effects);
                self.pending.retain(|g| !guids.contains(g));
                effects.push(self.save_pending());
            }
            DownloadEvent::CancelAndDelete {
                track_guids,
                now_ms,
            } => self.cancel_and_delete(&track_guids.into_iter().collect(), now_ms, &mut effects),
            DownloadEvent::Wake { now_ms } => self.advance(now_ms, &mut effects),
        }
        effects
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
    /// Tells if the track can enter the download queue
    #[must_use]
    pub fn can_download(&self, track_guid: &str) -> bool {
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
        effects.extend(
            self.queue
                .start(now_ms)
                .into_iter()
                .map(|job| DownloadEffect::StartDownload { job }),
        );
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
        self.blocked.extend(guids.iter().cloned());
        self.allowed.retain(|_, guid| !guids.contains(guid));
        for guid in guids {
            self.fractions.remove(guid);
            if let Some(task_id) = self.tasks.remove(guid) {
                self.canceled.insert(task_id.clone());
                effects.push(DownloadEffect::CancelTask { task_id });
            }
        }
        self.queue.cancel(guids);
        effects.push(DownloadEffect::DeleteFiles {
            track_guids: guids.iter().cloned().collect(),
        });
        self.files.retain(|g| !guids.contains(g));
        self.advance(now_ms, effects);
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

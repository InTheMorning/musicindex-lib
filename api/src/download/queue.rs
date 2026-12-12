//! The download sequence and retry rules (Rainbrook ADR 0044 items 25 to 30).
use crate::library::LibraryTrack;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// One track to download
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadJob {
    /// The release identity.
    pub feed_guid: String,
    /// The job identity.
    pub track_guid: String,
    /// The source URL.
    #[serde(rename = "audioURL")]
    pub audio_url: String,
}
impl<D> From<&LibraryTrack<D>> for DownloadJob {
    fn from(track: &LibraryTrack<D>) -> Self {
        Self {
            feed_guid: track.feed_guid.clone(),
            track_guid: track.track_guid.clone(),
            audio_url: track.audio_url.clone(),
        }
    }
}
impl DownloadJob {
    /// Gives the track GUID used as the job identity
    #[must_use]
    pub fn id(&self) -> &str {
        &self.track_guid
    }
}

/// The queue state of one job
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DownloadJobState {
    /// The job waits for a slot.
    Queued,
    /// The job has a slot.
    Running,
    /// The job used all its tries.
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Entry {
    pub job: DownloadJob,
    #[serde(with = "super::stored::state")]
    pub state: DownloadJobState,
    pub tries: u32,
}

/// The ordered queue with host stops that are not stored
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadQueue {
    pub(super) entries: Vec<Entry>,
    #[serde(skip)]
    stopped_hosts: BTreeMap<String, u64>,
}
impl DownloadQueue {
    /// The maximum number of running jobs.
    pub const MAXIMUM_RUNNING: u32 = 3;
    /// The maximum number of tries before an explicit retry.
    pub const MAXIMUM_TRIES: u32 = 3;

    /// Makes an empty queue
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds new jobs and resets failed jobs in their original position
    pub fn enqueue(&mut self, jobs: Vec<DownloadJob>) {
        for job in jobs {
            if let Some(entry) = self.entries.iter_mut().find(|e| e.job.id() == job.id()) {
                if entry.state == DownloadJobState::Failed {
                    *entry = Entry {
                        job,
                        state: DownloadJobState::Queued,
                        tries: 0,
                    };
                }
            } else {
                self.entries.push(Entry {
                    job,
                    state: DownloadJobState::Queued,
                    tries: 0,
                });
            }
        }
    }

    /// Starts available jobs in stored sequence
    pub fn start(&mut self, now_ms: u64) -> Vec<DownloadJob> {
        let mut running = self
            .entries
            .iter()
            .filter(|e| e.state == DownloadJobState::Running)
            .count();
        let mut feeds: BTreeSet<String> = self
            .entries
            .iter()
            .filter(|e| e.state == DownloadJobState::Running)
            .map(|e| e.job.feed_guid.clone())
            .collect();
        let mut started = Vec::new();
        for entry in &mut self.entries {
            if running >= Self::MAXIMUM_RUNNING as usize {
                break;
            }
            let stopped = host(&entry.job)
                .and_then(|h| self.stopped_hosts.get(&h))
                .is_some_and(|until| now_ms < *until);
            if entry.state != DownloadJobState::Queued
                || feeds.contains(&entry.job.feed_guid)
                || stopped
            {
                continue;
            }
            entry.state = DownloadJobState::Running;
            running += 1;
            feeds.insert(entry.job.feed_guid.clone());
            started.push(entry.job.clone());
        }
        started
    }

    /// Removes the finished job
    pub fn finished(&mut self, track_guid: &str) {
        self.entries.retain(|e| e.job.track_guid != track_guid);
    }

    /// Records a failed running job and an optional host stop
    pub fn failed(&mut self, track_guid: &str, rate_limit_secs: Option<u64>, now_ms: u64) {
        let Some(entry) = self
            .entries
            .iter_mut()
            .find(|e| e.job.track_guid == track_guid && e.state == DownloadJobState::Running)
        else {
            return;
        };
        entry.tries = entry.tries.saturating_add(1);
        entry.state = if entry.tries >= Self::MAXIMUM_TRIES {
            DownloadJobState::Failed
        } else {
            DownloadJobState::Queued
        };
        if let Some((seconds, host)) = rate_limit_secs.zip(host(&entry.job)) {
            let until = now_ms.saturating_add(seconds.saturating_mul(1000));
            self.stopped_hosts
                .entry(host)
                .and_modify(|old| *old = (*old).max(until))
                .or_insert(until);
        }
    }

    /// Removes each named job
    pub fn cancel(&mut self, track_guids: &BTreeSet<String>) {
        self.entries
            .retain(|e| !track_guids.contains(&e.job.track_guid));
    }

    /// Requeues running jobs with no active task
    pub fn requeue_running(&mut self, except: &BTreeSet<String>) {
        for entry in &mut self.entries {
            if entry.state == DownloadJobState::Running && !except.contains(entry.job.id()) {
                entry.state = DownloadJobState::Queued;
            }
        }
    }

    /// Gives the job state for a track
    #[must_use]
    pub fn state(&self, track_guid: &str) -> Option<DownloadJobState> {
        self.entries
            .iter()
            .find(|e| e.job.id() == track_guid)
            .map(|e| e.state)
    }

    /// Gives the earliest host stop time after the supplied time
    #[must_use]
    pub fn next_start(&self, now_ms: u64) -> Option<u64> {
        self.stopped_hosts
            .values()
            .copied()
            .filter(|t| *t > now_ms)
            .min()
    }
}
fn host(job: &DownloadJob) -> Option<String> {
    url::Url::parse(&job.audio_url)
        .ok()?
        .host_str()
        .map(str::to_lowercase)
}

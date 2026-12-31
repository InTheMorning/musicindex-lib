//! The download sequence and retry rules (Rainbrook ADR 0044 items 25 to 30).
use crate::{MediumGroup, library::LibraryTrack};
use musicindex_feed::MediaCandidate;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::{BTreeMap, BTreeSet};

/// One track to download
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self", rename_all = "camelCase")]
pub struct DownloadJob {
    /// The track has the explicit mark.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_explicit: bool,
    /// The release identity.
    pub feed_guid: String,
    /// The job identity.
    pub track_guid: String,
    /// The first source URL in storage, or the current URL when the job starts.
    #[serde(rename = "audioURL")]
    pub audio_url: String,
    /// The media candidates in trial sequence.
    #[serde(default)]
    pub candidates: Vec<MediaCandidate>,
    /// The index of the current source across all candidates.
    #[serde(default)]
    pub source: u32,
    /// The download group. An earlier queue format can have no group.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<MediumGroup>,
}

impl Serialize for DownloadJob {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, serializer)
    }
}

impl<'de> Deserialize<'de> for DownloadJob {
    fn deserialize<R: Deserializer<'de>>(deserializer: R) -> Result<Self, R::Error> {
        let mut item = Self::deserialize(deserializer)?;
        if item.candidates.is_empty() {
            item.candidates
                .extend(MediaCandidate::from_url(&item.audio_url));
        }
        Ok(item)
    }
}
impl<D> From<&LibraryTrack<D>> for DownloadJob {
    fn from(track: &LibraryTrack<D>) -> Self {
        Self {
            is_explicit: track.is_explicit,
            feed_guid: track.feed_guid.clone(),
            track_guid: track.track_guid.clone(),
            audio_url: track.audio_url.clone(),
            candidates: track.candidates.clone(),
            source: 0,
            group: Some(track.download_group()),
        }
    }
}
impl DownloadJob {
    fn source_url(&self, source: u32) -> Option<&str> {
        self.candidates
            .iter()
            .flat_map(|candidate| &candidate.sources)
            .nth(usize::try_from(source).ok()?)
            .map(String::as_str)
    }

    fn current_url(&self) -> &str {
        self.source_url(self.source).unwrap_or(&self.audio_url)
    }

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
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unmetered: bool,
}

impl Entry {
    fn requeue(&mut self) -> String {
        self.state = DownloadJobState::Queued;
        self.unmetered = false;
        self.job.track_guid.clone()
    }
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
        for mut job in jobs {
            job.group.get_or_insert(MediumGroup::Music);
            if let Some(entry) = self.entries.iter_mut().find(|e| e.job.id() == job.id()) {
                if entry.state == DownloadJobState::Failed {
                    *entry = Entry {
                        job,
                        state: DownloadJobState::Queued,
                        tries: 0,
                        unmetered: false,
                    };
                }
            } else {
                self.entries.push(Entry {
                    job,
                    state: DownloadJobState::Queued,
                    tries: 0,
                    unmetered: false,
                });
            }
        }
    }

    /// Starts available jobs in stored sequence
    pub fn start(&mut self, now_ms: u64) -> Vec<DownloadJob> {
        self.start_available(now_ms, &BTreeSet::new(), |_| Some(false), false)
            .0
            .into_iter()
            .map(|(job, _)| job)
            .collect()
    }

    pub(super) fn start_available(
        &mut self,
        now_ms: u64,
        pending: &BTreeSet<String>,
        condition: impl Fn(&DownloadJob) -> Option<bool>,
        replace_held: bool,
    ) -> (Vec<(DownloadJob, bool)>, Vec<String>) {
        let mut running: Vec<_> = self
            .entries
            .iter()
            .enumerate()
            .filter_map(|(index, entry)| {
                (entry.state == DownloadJobState::Running).then_some(index)
            })
            .collect();
        let mut started = Vec::new();
        let mut requeued = Vec::new();
        for index in 0..self.entries.len() {
            let limit = Self::MAXIMUM_RUNNING as usize;
            let full = running.len() == limit;
            if running.len() > limit || (full && !replace_held) {
                break;
            }
            let entry = &self.entries[index];
            let stopped = host(&entry.job)
                .and_then(|h| self.stopped_hosts.get(&h))
                .is_some_and(|until| now_ms < *until);
            if entry.state != DownloadJobState::Queued
                || pending.contains(entry.job.id())
                || running
                    .iter()
                    .any(|&index| self.entries[index].job.feed_guid == entry.job.feed_guid)
                || stopped
            {
                continue;
            }
            let Some(unmetered) = condition(&entry.job) else {
                continue;
            };
            if full {
                let Some(position) = running
                    .iter()
                    .rposition(|&index| condition(&self.entries[index].job).is_none())
                else {
                    break;
                };
                let held = running.remove(position);
                requeued.push(self.entries[held].requeue());
            }
            let entry = &mut self.entries[index];
            entry.state = DownloadJobState::Running;
            entry.unmetered = unmetered;
            running.push(index);
            let mut job = entry.job.clone();
            entry.job.current_url().clone_into(&mut job.audio_url);
            started.push((job, unmetered));
        }
        (started, requeued)
    }

    /// Removes the finished job
    pub fn finished(&mut self, track_guid: &str) {
        self.entries.retain(|e| e.job.track_guid != track_guid);
    }

    /// Tries the next source or records a failed attempt
    ///
    /// A rate limit keeps the current source and stops new jobs on that host.
    pub fn failed(&mut self, track_guid: &str, rate_limit_secs: Option<u64>, now_ms: u64) {
        let Some(index) = self
            .entries
            .iter()
            .position(|e| e.job.track_guid == track_guid && e.state == DownloadJobState::Running)
        else {
            return;
        };
        let entry = &mut self.entries[index];
        if rate_limit_secs.is_none() {
            if let Some(next) = entry.job.source.checked_add(1)
                && entry.job.source_url(next).is_some()
            {
                let mut entry = self.entries.remove(index);
                entry.job.source = next;
                entry.state = DownloadJobState::Queued;
                entry.unmetered = false;
                self.entries.insert(0, entry);
                return;
            }
            entry.job.source = 0;
        }
        entry.unmetered = false;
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

    pub(super) fn restore_entry(&mut self, earlier_order: &[String], index: usize, entry: Entry) {
        let (before, after) = earlier_order.split_at(index);
        let index = self
            .entries
            .iter()
            .position(|entry| after[1..].iter().any(|guid| guid == entry.job.id()))
            .or_else(|| {
                self.entries
                    .iter()
                    .rposition(|entry| before.iter().any(|guid| guid == entry.job.id()))
                    .map(|index| index + 1)
            })
            .unwrap_or(0);
        self.entries.insert(index, entry);
    }

    /// Requeues running jobs with no active task
    pub fn requeue_running(&mut self, except: &BTreeSet<String>) {
        self.requeue_matching(|entry| !except.contains(entry.job.id()));
    }

    pub(super) fn requeue_matching(&mut self, matches: impl Fn(&Entry) -> bool) -> Vec<String> {
        self.entries
            .iter_mut()
            .filter(|entry| entry.state == DownloadJobState::Running && matches(entry))
            .map(Entry::requeue)
            .collect()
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
    url::Url::parse(job.current_url())
        .ok()?
        .host_str()
        .map(str::to_lowercase)
}

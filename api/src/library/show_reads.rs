//! Reads saved shows for automatic downloads (musicindex ADR 0177).

use super::followed::read_due;
use super::new_items::LibraryPage;
use super::stored::stored_date;
use super::{FollowList, LibraryContents, LibraryEffect, LibraryTrack};
use crate::feed_page::{FilteredRelease, TrackReadFilter};
use crate::{ListEffect, MediumGroup};
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

pub(super) const SHOW_SOURCE: u8 = 6;
const DOWNLOAD_LIMIT: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct KnownEpisodes {
    first_read: i64,
    known_guids: BTreeSet<String>,
}

#[derive(Debug)]
struct CurrentShow {
    guid: String,
    started_at: i64,
}

#[derive(Debug)]
pub(super) struct ShowReads {
    pub(super) reader: LibraryPage,
    setting: Option<bool>,
    shows: HashSet<String>,
    pending: VecDeque<String>,
    current: Option<CurrentShow>,
    reading: bool,
    round_started_at_ms: Option<u64>,
}

fn saved_shows(library: &LibraryContents) -> impl Iterator<Item = &str> {
    library.releases.iter().filter_map(|release| {
        (release.group == MediumGroup::Podcast
            && !release.is_private()
            && !crate::url::is_private_key(&release.feed_guid))
        .then_some(release.feed_guid.as_str())
    })
}

impl ShowReads {
    pub(super) fn new(base_url: &str) -> Self {
        Self {
            reader: LibraryPage::new(base_url),
            setting: None,
            shows: HashSet::new(),
            pending: VecDeque::new(),
            current: None,
            reading: false,
            round_started_at_ms: None,
        }
    }

    pub(super) fn set_enabled(&mut self, on: bool) {
        if self.setting.replace(on) != Some(on) && on {
            self.shows.clear();
        }
        if !on {
            self.reset();
        }
    }

    pub(super) fn reset(&mut self) {
        self.close();
        self.shows.clear();
        self.pending.clear();
        self.round_started_at_ms = None;
    }

    pub(super) fn close(&mut self) {
        if let Some(current) = self.current.take() {
            self.pending.push_front(current.guid);
        }
        self.reader.close();
        self.reading = false;
    }

    pub(super) fn read(&mut self, refresh: bool, now_ms: u64, library: &LibraryContents) {
        if self.setting != Some(true) {
            return;
        }
        let continues = !self.reading && !self.pending.is_empty();
        if refresh || (!continues && read_due(now_ms, self.round_started_at_ms)) {
            self.round_started_at_ms = Some(now_ms);
            self.pending = saved_shows(library)
                .filter(|guid| {
                    self.current
                        .as_ref()
                        .is_none_or(|current| current.guid != *guid)
                })
                .map(str::to_owned)
                .collect();
        }
        self.reading = true;
    }

    pub(super) fn sync(&mut self, library: &LibraryContents, follows: &mut FollowList) -> bool {
        if self.setting != Some(true) && follows.saved_shows.is_empty() {
            return false;
        }
        let shows: HashSet<_> = saved_shows(library).collect();
        let count = follows.saved_shows.len();
        follows
            .saved_shows
            .retain(|guid, _| self.setting != Some(false) && shows.contains(guid.as_str()));
        let mut changed = follows.saved_shows.len() != count;
        if !follows.saved_shows.is_empty() {
            for track in library
                .releases
                .iter()
                .flat_map(|release| &release.tracks)
                .chain(&library.single_tracks)
            {
                if let Some(known) = follows.saved_shows.get_mut(&track.feed_guid)
                    && !known.known_guids.contains(&track.track_guid)
                {
                    known.known_guids.insert(track.track_guid.clone());
                    changed = true;
                }
            }
        }
        if self.setting == Some(true) {
            self.pending.retain(|guid| shows.contains(guid.as_str()));
            if self
                .current
                .as_ref()
                .is_some_and(|current| !shows.contains(current.guid.as_str()))
            {
                self.current = None;
                self.reader.close();
            }
            for guid in saved_shows(library) {
                if !self.shows.contains(guid)
                    && !follows.saved_shows.contains_key(guid)
                    && !self.pending.iter().any(|pending| pending == guid)
                {
                    self.pending.push_back(guid.to_owned());
                    self.reading = true;
                }
            }
            self.shows = shows.into_iter().map(str::to_owned).collect();
        }
        changed
    }

    pub(super) fn is_active(&self) -> bool {
        self.current.is_some()
    }

    pub(super) fn next(&mut self, follows: &FollowList, unix_secs: i64) -> Vec<ListEffect> {
        if !self.reading || self.is_active() || !self.reader.page.requests_mut().app_is_active() {
            return Vec::new();
        }
        let Some(guid) = self.pending.pop_front() else {
            return Vec::new();
        };
        let filter = follows
            .saved_shows
            .get(&guid)
            .map_or(TrackReadFilter::Baseline, |known| TrackReadFilter::New {
                known: known.known_guids.clone(),
                first_read: known.first_read,
            });
        let effects =
            self.reader
                .page
                .open_filtered_release(guid.clone(), MediumGroup::Podcast, filter);
        self.current = Some(CurrentShow {
            guid,
            started_at: unix_secs,
        });
        effects
    }

    pub(super) fn finish(
        &mut self,
        library: &mut LibraryContents,
        follows: &mut FollowList,
        show_explicit: bool,
        effects: &mut Vec<LibraryEffect>,
    ) {
        if !self.reader.is_finished() {
            return;
        }
        let Some(current) = self.current.take() else {
            return;
        };
        let answer = self.reader.page.complete_filtered_release();
        self.reader.close();
        let Some(FilteredRelease {
            guids,
            release: page_release,
            items,
        }) = answer
        else {
            return;
        };
        let known = follows.saved_shows.get_mut(&current.guid);
        let Some(known) = known else {
            follows.saved_shows.insert(
                current.guid,
                KnownEpisodes {
                    first_read: current.started_at,
                    known_guids: guids.into_iter().collect(),
                },
            );
            effects.push(LibraryEffect::SaveFollows {
                json: follows.write(),
            });
            return;
        };
        let mut added = HashSet::new();
        let mut tracks: Vec<_> = items
            .iter()
            .filter(|item| {
                !known.known_guids.contains(&item.track_guid)
                    && !library.contains_track(&item.track_guid)
                    && added.insert(&item.track_guid)
            })
            .filter_map(|item| LibraryTrack::from_page(item, &page_release))
            .collect();

        let known_count = known.known_guids.len();
        known.known_guids.extend(guids.iter().cloned());
        let follows_changed = known.known_guids.len() != known_count;
        if !tracks.is_empty()
            && let Some(release) = library
                .releases
                .iter_mut()
                .find(|release| release.feed_guid == current.guid)
        {
            let positions: HashMap<_, _> = guids
                .iter()
                .enumerate()
                .map(|(index, guid)| (guid.as_str(), index))
                .collect();
            release.track_count = i64::try_from(page_release.track_count).ok();
            release.tracks.extend(
                tracks
                    .iter()
                    .cloned()
                    .map(|track| track.map_date(stored_date)),
            );
            for track in &mut release.tracks {
                track.track_count = release.track_count;
            }
            release.tracks.sort_by_key(|track| {
                positions
                    .get(track.track_guid.as_str())
                    .copied()
                    .unwrap_or(usize::MAX)
            });
            effects.push(LibraryEffect::SaveLibrary {
                json: library.write(),
            });
        }
        if follows_changed {
            effects.push(LibraryEffect::SaveFollows {
                json: follows.write(),
            });
        }
        tracks.retain(|track| crate::play_block(track.is_explicit, show_explicit).is_none());
        tracks.sort_by_key(|track| Reverse(track.pub_date));
        tracks.truncate(DOWNLOAD_LIMIT);
        if !tracks.is_empty() {
            effects.push(LibraryEffect::Download { tracks });
        }
    }
}

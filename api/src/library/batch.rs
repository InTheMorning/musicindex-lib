//! The items of one Library addition, with the data for undo.

use super::stored::same_key;
use super::{
    LibraryAddItems, LibraryContents, LibraryModel, LibraryRelease, LibraryTrack, stored_date,
};
use serde_json::Number;
use std::collections::{HashMap, HashSet};

#[derive(Debug)]
struct ReplacedTrack {
    track: LibraryTrack<Number>,
    preceding_guids: Vec<String>,
}

impl ReplacedTrack {
    fn new(track: LibraryTrack<Number>, preceding: &[LibraryTrack<Number>]) -> Self {
        Self {
            track,
            preceding_guids: preceding
                .iter()
                .map(|track| track.track_guid.clone())
                .collect(),
        }
    }

    fn restore(self, tracks: &mut Vec<LibraryTrack<Number>>) {
        let index = tracks
            .iter()
            .rposition(|track| self.preceding_guids.contains(&track.track_guid))
            .map_or(0, |index| index + 1);
        tracks.insert(index, self.track);
    }
}

#[derive(Debug)]
enum Item {
    Release {
        feed_guid: String,
        later_episodes: Vec<String>,
        replaced: Vec<ReplacedTrack>,
    },
    RefreshedRelease {
        earlier: Box<LibraryRelease<Number>>,
        track_guids: Vec<String>,
        replaced: Vec<ReplacedTrack>,
    },
    Track {
        feed_guid: String,
        track_guid: String,
        episode_identity: Option<String>,
        record_removal: bool,
        added_again: bool,
    },
}

#[derive(Debug)]
pub(super) struct Batch {
    items: Vec<Item>,
}

#[derive(Clone)]
enum UndoItem<'a> {
    Undo,
    UndoKeeping(Vec<&'a String>),
    Skip,
    Keep(Vec<&'a String>),
}

type ReleaseTracks<'a> = HashMap<&'a str, Vec<&'a LibraryTrack<Number>>>;

fn track_guids(release: &LibraryRelease<Number>) -> impl Iterator<Item = &String> {
    release.tracks.iter().map(|track| &track.track_guid)
}

impl Batch {
    fn undo_refreshes<'a>(
        &'a self,
        releases: &mut ReleaseTracks<'a>,
        later_downloads: &HashSet<&str>,
    ) -> Vec<UndoItem<'a>> {
        let mut blocked = HashSet::new();
        let mut plan = vec![UndoItem::Undo; self.items.len()];
        // Undo later entries before comparing a refreshed release with its saved sequence.
        for (item, action) in self.items.iter().zip(&mut plan).rev() {
            match item {
                Item::Track {
                    feed_guid,
                    episode_identity: Some(identity),
                    added_again: false,
                    ..
                } => {
                    if let Some(tracks) = releases.get_mut(feed_guid.as_str()) {
                        tracks.retain(|track| {
                            !same_key(track.episode_identity(), identity)
                                || later_downloads.contains(track.track_guid.as_str())
                        });
                    }
                }
                Item::RefreshedRelease {
                    earlier,
                    track_guids: recorded,
                    ..
                } => {
                    let feed = earlier.feed_guid.as_str();
                    let Some(tracks) = releases.get_mut(feed) else {
                        *action = UndoItem::Skip;
                        continue;
                    };
                    let guids = || tracks.iter().map(|track| &track.track_guid);
                    if blocked.contains(feed) || !guids().eq(recorded) {
                        blocked.insert(feed);
                        *action = UndoItem::Skip;
                    } else if guids().any(|guid| {
                        later_downloads.contains(guid.as_str())
                            && !track_guids(earlier).any(|earlier_guid| earlier_guid == guid)
                    }) {
                        blocked.insert(feed);
                        *action = UndoItem::Keep(guids().collect());
                    } else {
                        *tracks = earlier.tracks.iter().collect();
                    }
                }
                Item::Release { .. } | Item::Track { .. } => {}
            }
        }
        plan
    }

    fn undo_plan<'a>(
        &'a self,
        contents: &'a LibraryContents,
        later_downloads: &HashSet<&str>,
    ) -> Vec<UndoItem<'a>> {
        let added_feeds: HashSet<_> = self
            .items
            .iter()
            .filter_map(|item| {
                if let Item::Release { feed_guid, .. } = item {
                    Some(feed_guid.as_str())
                } else {
                    None
                }
            })
            .collect();
        let mut releases: HashMap<_, _> = contents
            .releases
            .iter()
            .rev()
            .map(|release| (release.feed_guid.as_str(), release.tracks.iter().collect()))
            .collect();
        let mut plan = self.undo_refreshes(&mut releases, later_downloads);
        for (item, action) in self.items.iter().zip(&mut plan) {
            if let Some(keep) = item.kept_tracks(contents, &added_feeds, &releases, later_downloads)
            {
                *action = keep;
            }
        }
        plan
    }

    fn replaced_tracks_for_add(
        &mut self,
        releases: &HashMap<&str, &LibraryRelease<Number>>,
        track_guid: &str,
    ) -> Vec<(&str, &mut Vec<ReplacedTrack>)> {
        let mut replaced_tracks = Vec::new();
        let mut after_undo = releases
            .iter()
            .map(|(&feed, release)| (feed, release.tracks.iter().collect()))
            .collect();
        let plan = self.undo_refreshes(&mut after_undo, &HashSet::new());
        let undo_refresh: Vec<_> = self
            .items
            .iter()
            .zip(plan)
            .map(|(item, action)| match item {
                Item::RefreshedRelease {
                    earlier,
                    track_guids: recorded,
                    ..
                } => {
                    matches!(action, UndoItem::Undo)
                        && recorded.iter().any(|guid| guid == track_guid)
                        && !track_guids(earlier).any(|guid| guid == track_guid)
                        && after_undo
                            .get(earlier.feed_guid.as_str())
                            .is_some_and(|tracks| {
                                !tracks.iter().any(|track| track.track_guid == track_guid)
                            })
                }
                Item::Release { .. } | Item::Track { .. } => false,
            })
            .collect();
        for (item, undo) in self.items.iter_mut().zip(undo_refresh) {
            match item {
                Item::Release {
                    feed_guid,
                    replaced,
                    ..
                } if releases.contains_key(feed_guid.as_str()) => {
                    replaced_tracks.push((feed_guid.as_str(), replaced));
                }
                Item::RefreshedRelease {
                    earlier, replaced, ..
                } if undo => {
                    replaced_tracks.push((earlier.feed_guid.as_str(), replaced));
                }
                _ => {}
            }
        }
        replaced_tracks
    }
}

impl Item {
    fn kept_tracks<'a>(
        &'a self,
        contents: &'a LibraryContents,
        added_feeds: &HashSet<&str>,
        releases: &ReleaseTracks<'a>,
        later_downloads: &HashSet<&str>,
    ) -> Option<UndoItem<'a>> {
        match self {
            Self::Release {
                feed_guid,
                later_episodes,
                ..
            } => {
                let release = contents
                    .releases
                    .iter()
                    .find(|r| r.feed_guid == *feed_guid)?;
                if track_guids(release).any(|guid| later_downloads.contains(guid.as_str())) {
                    return Some(UndoItem::Keep(track_guids(release).collect()));
                }
                let guids = later_episodes_in(release, later_episodes)
                    .map(|track| &track.track_guid)
                    .collect::<Vec<_>>();
                (!guids.is_empty()).then_some(UndoItem::UndoKeeping(guids))
            }
            Self::RefreshedRelease { .. } => None,
            Self::Track {
                feed_guid,
                track_guid,
                episode_identity,
                added_again,
                ..
            } => {
                let current_guid = episode_identity
                    .as_ref()
                    .and_then(|identity| {
                        contents
                            .releases
                            .iter()
                            .find(|release| release.feed_guid == *feed_guid)
                            .into_iter()
                            .flat_map(|release| &release.tracks)
                            .chain(&contents.single_tracks)
                            .find(|track| {
                                track.feed_guid == *feed_guid
                                    && same_key(track.episode_identity(), identity)
                            })
                            .map(|track| &track.track_guid)
                    })
                    .unwrap_or(track_guid);
                let stays = ((*added_again || later_downloads.contains(current_guid.as_str()))
                    && contents.contains_track(current_guid))
                    || releases.iter().any(|(feed, tracks)| {
                        !(added_feeds.contains(feed)
                            || episode_identity.is_some() && *feed == feed_guid)
                            && tracks.iter().any(|track| track.track_guid == *current_guid)
                    });
                stays.then(|| UndoItem::Keep(vec![current_guid]))
            }
        }
    }
}

fn later_episodes_in<'a>(
    release: &'a LibraryRelease<Number>,
    identities: &'a [String],
) -> impl Iterator<Item = &'a LibraryTrack<Number>> {
    release.tracks.iter().filter(|track| {
        identities
            .iter()
            .any(|identity| same_key(track.episode_identity(), identity))
    })
}

impl LibraryModel {
    pub(super) fn add_batch(&mut self, undo: u64, items: Vec<LibraryAddItems>) {
        let mut added = Vec::new();
        for item in items {
            match item {
                LibraryAddItems::Release { release } => {
                    let release = release.map_date(stored_date);
                    let earlier = self
                        .contents
                        .releases
                        .iter()
                        .find(|saved| saved.feed_guid == release.feed_guid);
                    if let Some(saved) = earlier
                        && (release.tracks.is_empty() || saved == &release)
                    {
                        continue;
                    }
                    let guids: HashSet<_> = track_guids(&release).collect();
                    let singles = &self.contents.single_tracks;
                    let replaced = singles
                        .iter()
                        .enumerate()
                        .filter(|(_, track)| guids.contains(&track.track_guid))
                        .map(|(index, track)| ReplacedTrack::new(track.clone(), &singles[..index]))
                        .collect();
                    added.push(match earlier {
                        Some(earlier) => Item::RefreshedRelease {
                            earlier: Box::new(earlier.clone()),
                            track_guids: track_guids(&release).cloned().collect(),
                            replaced,
                        },
                        None => Item::Release {
                            feed_guid: release.feed_guid.clone(),
                            later_episodes: Vec::new(),
                            replaced,
                        },
                    });
                    self.contents.add_release(release);
                }
                LibraryAddItems::Tracks { tracks } => {
                    for track in tracks {
                        let feed_guid = track.feed_guid.clone();
                        let track_guid = track.track_guid.clone();
                        let show = self.contents.saved_show_mut(&feed_guid);
                        let identity = track.episode_identity();
                        let record_removal = show.as_ref().is_some_and(|show| {
                            show.is_private() || show.episode_was_removed(identity)
                        });
                        let episode_identity = show.map(|_| identity.to_owned());
                        if self.contents.add_track(track.map_date(stored_date)) {
                            if let Some(identity) = &episode_identity {
                                self.record_episode_add(&feed_guid, identity);
                            }
                            added.push(Item::Track {
                                feed_guid,
                                track_guid,
                                episode_identity,
                                record_removal,
                                added_again: false,
                            });
                        }
                    }
                }
            }
        }
        self.batches.insert(undo, Batch { items: added });
    }

    fn record_episode_add(&mut self, feed: &str, identity: &str) {
        for item in self.batches.values_mut().flat_map(|batch| &mut batch.items) {
            match item {
                Item::Release {
                    feed_guid,
                    later_episodes,
                    ..
                } if feed_guid == feed => {
                    if !later_episodes.iter().any(|saved| same_key(saved, identity)) {
                        later_episodes.push(identity.to_owned());
                    }
                }
                Item::Track {
                    feed_guid,
                    episode_identity: Some(saved),
                    added_again,
                    ..
                } if feed_guid == feed && same_key(saved, identity) => {
                    *added_again = true;
                }
                _ => {}
            }
        }
    }

    pub(super) fn add_track(&mut self, track: LibraryTrack<Number>) -> bool {
        let mut changed = false;
        if let Some(show) = self.contents.saved_show_mut(&track.feed_guid) {
            let identity = track.episode_identity();
            changed = show.clear_removed_episode(identity);
            self.record_episode_add(&track.feed_guid, identity);
        }
        if !self.contents.contains_track(&track.track_guid) {
            return self.contents.add_track(track) || changed;
        }
        let singles = &self.contents.single_tracks;
        if singles
            .iter()
            .any(|single| single.track_guid == track.track_guid)
        {
            return changed;
        }
        let releases: HashMap<_, _> = self
            .contents
            .releases
            .iter()
            .filter(|release| {
                release
                    .tracks
                    .iter()
                    .any(|t| t.track_guid == track.track_guid)
            })
            .map(|release| (release.feed_guid.as_str(), release))
            .collect();
        let mut replaced_tracks: Vec<_> = self
            .batches
            .values_mut()
            .flat_map(|batch| batch.replaced_tracks_for_add(&releases, &track.track_guid))
            .collect();
        if releases
            .keys()
            .any(|feed| !replaced_tracks.iter().any(|(guid, _)| guid == feed))
        {
            return changed;
        }
        for (_, replaced) in &mut replaced_tracks {
            if !replaced
                .iter()
                .any(|saved| saved.track.track_guid == track.track_guid)
            {
                let mut saved = ReplacedTrack::new(track.clone(), singles);
                saved
                    .preceding_guids
                    .extend(replaced.iter().map(|saved| saved.track.track_guid.clone()));
                replaced.push(saved);
            }
        }
        for item in self.batches.values_mut().flat_map(|batch| &mut batch.items) {
            if let Item::Track {
                track_guid,
                added_again,
                ..
            } = item
                && *track_guid == track.track_guid
            {
                *added_again = true;
            }
        }
        changed
    }

    /// Gives the number of releases and individual tracks that the batch added
    #[must_use]
    pub fn batch_count(&self, undo: u64) -> u32 {
        self.batches.get(&undo).map_or(0, |batch| {
            let count = batch
                .items
                .iter()
                .filter(|item| !matches!(item, Item::RefreshedRelease { .. }))
                .count();
            u32::try_from(count).unwrap_or(u32::MAX)
        })
    }

    /// Gives the track GUIDs that stay in the Library after undo
    #[must_use]
    pub fn batch_kept(&self, undo: u64, later_downloads: &[String]) -> Vec<String> {
        let Some(batch) = self.batches.get(&undo) else {
            return Vec::new();
        };
        let later_downloads = later_downloads.iter().map(String::as_str).collect();
        let mut known = HashSet::new();
        batch
            .undo_plan(&self.contents, &later_downloads)
            .into_iter()
            .filter_map(|action| match action {
                UndoItem::Keep(guids) | UndoItem::UndoKeeping(guids) => Some(guids),
                UndoItem::Undo | UndoItem::Skip => None,
            })
            .flatten()
            .filter(|guid| known.insert(*guid))
            .cloned()
            .collect()
    }

    pub(super) fn undo_add_batch(&mut self, undo: u64, later_downloads: &[String]) -> bool {
        let Some(batch) = self.batches.remove(&undo) else {
            return false;
        };
        let later_downloads = later_downloads.iter().map(String::as_str).collect();
        let undo: Vec<_> = batch
            .undo_plan(&self.contents, &later_downloads)
            .into_iter()
            .map(|action| matches!(action, UndoItem::Undo | UndoItem::UndoKeeping(_)))
            .collect();
        for (item, undo) in batch.items.into_iter().zip(undo).rev() {
            if !undo {
                continue;
            }
            let mut kept_episodes = Vec::new();
            let replaced = match item {
                Item::Release {
                    feed_guid,
                    later_episodes,
                    replaced,
                } => {
                    let Some(index) = self
                        .contents
                        .releases
                        .iter()
                        .position(|release| release.feed_guid == feed_guid)
                    else {
                        continue;
                    };
                    let release = self.contents.releases.remove(index);
                    kept_episodes.extend(later_episodes_in(&release, &later_episodes).cloned());
                    self.cancel_new_add(&feed_guid);
                    replaced
                }
                Item::RefreshedRelease {
                    earlier, replaced, ..
                } => {
                    let Some(release) = self
                        .contents
                        .releases
                        .iter_mut()
                        .find(|release| release.feed_guid == earlier.feed_guid)
                    else {
                        continue;
                    };
                    *release = *earlier;
                    replaced
                }
                Item::Track {
                    feed_guid,
                    track_guid,
                    episode_identity,
                    record_removal,
                    ..
                } => {
                    if let Some(identity) = &episode_identity
                        && let Some(show) = self.contents.saved_show_mut(&feed_guid)
                    {
                        show.remove_episode_by_identity(identity, record_removal);
                    } else if let Some(index) =
                        self.contents.single_tracks.iter().position(|track| {
                            episode_identity.as_ref().map_or(
                                track.track_guid == track_guid,
                                |identity| {
                                    track.feed_guid == feed_guid
                                        && same_key(track.episode_identity(), identity)
                                },
                            )
                        })
                    {
                        self.contents.single_tracks.remove(index);
                        self.cancel_new_add(&feed_guid);
                    }
                    continue;
                }
            };
            let replaced: Vec<_> = replaced
                .into_iter()
                .filter(|saved| !self.contents.contains_track(&saved.track.track_guid))
                .collect();
            for saved in replaced {
                saved.restore(&mut self.contents.single_tracks);
            }
            for track in kept_episodes {
                self.contents.add_track(track);
            }
        }
        true
    }
}

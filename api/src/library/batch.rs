//! The items of one Library addition, with the data for undo.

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
    Skip,
    Keep(Vec<&'a String>),
}

fn track_guids(release: &LibraryRelease<Number>) -> impl Iterator<Item = &String> {
    release.tracks.iter().map(|track| &track.track_guid)
}

impl Batch {
    fn undo_refreshes<'a>(
        &'a self,
        releases: &mut HashMap<&str, &'a LibraryRelease<Number>>,
        later_downloads: &HashSet<&str>,
    ) -> Vec<UndoItem<'a>> {
        let mut blocked = HashSet::new();
        let mut plan = vec![UndoItem::Undo; self.items.len()];
        // Start with the last refresh to find the releases after Undo.
        for (item, action) in self.items.iter().zip(&mut plan).rev() {
            if let Item::RefreshedRelease {
                earlier,
                track_guids: recorded,
                ..
            } = item
            {
                let feed = earlier.feed_guid.as_str();
                let Some(release) = releases.get_mut(feed) else {
                    *action = UndoItem::Skip;
                    continue;
                };
                if blocked.contains(feed) || !track_guids(release).eq(recorded) {
                    blocked.insert(feed);
                    *action = UndoItem::Skip;
                } else if track_guids(release).any(|guid| {
                    later_downloads.contains(guid.as_str())
                        && !track_guids(earlier).any(|earlier_guid| earlier_guid == guid)
                }) {
                    blocked.insert(feed);
                    *action = UndoItem::Keep(track_guids(release).collect());
                } else {
                    *release = earlier;
                }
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
            .map(|release| (release.feed_guid.as_str(), release))
            .collect();
        let mut plan = self.undo_refreshes(&mut releases, later_downloads);
        for (item, action) in self.items.iter().zip(&mut plan) {
            if let Some(kept) = item.kept_tracks(contents, &added_feeds, &releases, later_downloads)
            {
                *action = UndoItem::Keep(kept);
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
        let mut after_undo = releases.clone();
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
                            .is_some_and(|release| {
                                !track_guids(release).any(|guid| guid == track_guid)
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
        releases: &HashMap<&str, &'a LibraryRelease<Number>>,
        later_downloads: &HashSet<&str>,
    ) -> Option<Vec<&'a String>> {
        match self {
            Self::Release { feed_guid, .. } => {
                let release = contents
                    .releases
                    .iter()
                    .find(|r| r.feed_guid == *feed_guid)?;
                track_guids(release)
                    .any(|guid| later_downloads.contains(guid.as_str()))
                    .then(|| track_guids(release).collect())
            }
            Self::RefreshedRelease { .. } => None,
            Self::Track {
                track_guid,
                added_again,
                ..
            } => {
                let stays = ((*added_again || later_downloads.contains(track_guid.as_str()))
                    && contents.contains_track(track_guid))
                    || releases.iter().any(|(feed, release)| {
                        !added_feeds.contains(feed)
                            && track_guids(release).any(|guid| guid == track_guid)
                    });
                stays.then(|| vec![track_guid])
            }
        }
    }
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
                            replaced,
                        },
                    });
                    self.contents.add_release(release);
                }
                LibraryAddItems::Tracks { tracks } => {
                    for track in tracks {
                        if !self.contents.contains_track(&track.track_guid) {
                            added.push(Item::Track {
                                feed_guid: track.feed_guid.clone(),
                                track_guid: track.track_guid.clone(),
                                added_again: false,
                            });
                            self.contents.add_track(track.map_date(stored_date));
                        }
                    }
                }
            }
        }
        self.batches.insert(undo, Batch { items: added });
    }

    pub(super) fn add_single_track(&mut self, track: LibraryTrack<Number>) {
        if !self.contents.contains_track(&track.track_guid) {
            self.contents.add_track(track);
            return;
        }
        let singles = &self.contents.single_tracks;
        if singles
            .iter()
            .any(|single| single.track_guid == track.track_guid)
        {
            return;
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
            return;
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
    }

    /// Gives the number of releases and single tracks that the batch added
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
                UndoItem::Keep(guids) => Some(guids),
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
            .map(|action| matches!(action, UndoItem::Undo))
            .collect();
        for (item, undo) in batch.items.into_iter().zip(undo).rev() {
            if !undo {
                continue;
            }
            let replaced = match item {
                Item::Release {
                    feed_guid,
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
                    self.contents.releases.remove(index);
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
                    ..
                } => {
                    if let Some(index) = self
                        .contents
                        .single_tracks
                        .iter()
                        .position(|track| track.track_guid == track_guid)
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
        }
        true
    }
}

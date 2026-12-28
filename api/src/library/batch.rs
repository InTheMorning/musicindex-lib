//! The items of one Library addition, with the data for undo.

use super::{LibraryAddItems, LibraryContents, LibraryModel, LibraryTrack, stored_date};
use serde_json::Number;
use std::collections::HashSet;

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

impl Batch {
    fn release_guids(&self) -> HashSet<&str> {
        self.items
            .iter()
            .filter_map(|item| match item {
                Item::Release { feed_guid, .. } => Some(feed_guid.as_str()),
                Item::Track { .. } => None,
            })
            .collect()
    }
}

impl Item {
    fn kept_tracks<'a>(
        &'a self,
        contents: &'a LibraryContents,
        added_feeds: &HashSet<&str>,
        later_downloads: &HashSet<&str>,
    ) -> Option<Vec<&'a String>> {
        match self {
            Self::Release { feed_guid, .. } => {
                let release = contents
                    .releases
                    .iter()
                    .find(|r| r.feed_guid == *feed_guid)?;
                release
                    .tracks
                    .iter()
                    .any(|track| later_downloads.contains(track.track_guid.as_str()))
                    .then(|| {
                        release
                            .tracks
                            .iter()
                            .map(|track| &track.track_guid)
                            .collect()
                    })
            }
            Self::Track {
                track_guid,
                added_again,
                ..
            } => {
                let stays = ((*added_again || later_downloads.contains(track_guid.as_str()))
                    && contents.contains_track(track_guid))
                    || contents.releases.iter().any(|release| {
                        !added_feeds.contains(release.feed_guid.as_str())
                            && release
                                .tracks
                                .iter()
                                .any(|track| track.track_guid == *track_guid)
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
                    if self.contents.contains_feed(&release.feed_guid) {
                        continue;
                    }
                    let guids: HashSet<_> = release.tracks.iter().map(|t| &t.track_guid).collect();
                    let singles = &self.contents.single_tracks;
                    let replaced = singles
                        .iter()
                        .enumerate()
                        .filter(|(_, track)| guids.contains(&track.track_guid))
                        .map(|(index, track)| ReplacedTrack::new(track.clone(), &singles[..index]))
                        .collect();
                    added.push(Item::Release {
                        feed_guid: release.feed_guid.clone(),
                        replaced,
                    });
                    self.contents.add_release(release.map_date(stored_date));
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
        let feeds: HashSet<_> = self
            .contents
            .releases
            .iter()
            .filter(|release| {
                release
                    .tracks
                    .iter()
                    .any(|t| t.track_guid == track.track_guid)
            })
            .map(|release| release.feed_guid.as_str())
            .collect();
        let mut releases: Vec<_> = self
            .batches
            .values_mut()
            .flat_map(|batch| &mut batch.items)
            .filter_map(|item| match item {
                Item::Release {
                    feed_guid,
                    replaced,
                } if feeds.contains(feed_guid.as_str()) => Some((feed_guid.as_str(), replaced)),
                _ => None,
            })
            .collect();
        if feeds
            .iter()
            .any(|feed| !releases.iter().any(|(guid, _)| guid == feed))
        {
            return;
        }
        for (_, replaced) in &mut releases {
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
            u32::try_from(batch.items.len()).unwrap_or(u32::MAX)
        })
    }

    /// Gives the track GUIDs that stay in the Library after undo
    #[must_use]
    pub fn batch_kept(&self, undo: u64, later_downloads: &[String]) -> Vec<String> {
        let Some(batch) = self.batches.get(&undo) else {
            return Vec::new();
        };
        let added_feeds = batch.release_guids();
        let later_downloads = later_downloads.iter().map(String::as_str).collect();
        let mut known = HashSet::new();
        batch
            .items
            .iter()
            .filter_map(|item| item.kept_tracks(&self.contents, &added_feeds, &later_downloads))
            .flatten()
            .filter(|guid| known.insert(*guid))
            .cloned()
            .collect()
    }

    pub(super) fn undo_add_batch(&mut self, undo: u64, later_downloads: &[String]) -> bool {
        let Some(batch) = self.batches.remove(&undo) else {
            return false;
        };
        let added_feeds = batch.release_guids();
        let later_downloads = later_downloads.iter().map(String::as_str).collect();
        let stays: Vec<_> = batch
            .items
            .iter()
            .map(|item| {
                item.kept_tracks(&self.contents, &added_feeds, &later_downloads)
                    .is_some()
            })
            .collect();
        for (item, stays) in batch.items.into_iter().zip(stays).rev() {
            if stays {
                continue;
            }
            match item {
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
                    let replaced: Vec<_> = replaced
                        .into_iter()
                        .filter(|saved| !self.contents.contains_track(&saved.track.track_guid))
                        .collect();
                    for saved in replaced {
                        saved.restore(&mut self.contents.single_tracks);
                    }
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
                }
            }
        }
        true
    }
}

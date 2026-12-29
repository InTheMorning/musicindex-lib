//! The Library items for More from… (Rainbrook ADR 0034).

use super::{
    LibraryModel, LibraryRelease, LibraryTrack, has_queue_media, is_queue_music_release,
    lists::name_key, stored::unix_date,
};
use crate::{MediumGroup, player::PlaybackQueue, url::is_private_key};
use std::collections::HashSet;

/// The menu items for More from… (Rainbrook ADR 0034)
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QueueMore {
    /// The album of the current track when the menu can offer it.
    pub album: Option<QueueMoreAlbum>,
    /// The first eligible release of the artist in Library sequence.
    pub artist_release: Option<LibraryRelease>,
}

impl QueueMore {
    /// Tells if the menu has no items
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.album.is_none() && self.artist_release.is_none()
    }
}

/// The album of the current track
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueueMoreAlbum {
    /// The feed GUID that the app uses to read the album.
    pub feed_guid: String,
    /// The track GUID of the current track.
    pub track_guid: String,
    /// The album title when available.
    pub title: Option<String>,
    /// The complete Library release. If the Library has no release, the app reads the album.
    pub release: Option<LibraryRelease>,
}

impl LibraryModel {
    /// Gives the items for More from… (Rainbrook ADR 0034)
    ///
    /// For each tap, call this method again.
    /// Use [`queue_more_tracks`] for the album. Use all tracks of `artist_release`.
    /// Make queue items with new identities.
    /// Send `AddToQueue` with those items.
    ///
    /// # Examples
    ///
    /// ```
    /// use musicindex_api::{LibraryModel, player::PlaybackQueue};
    ///
    /// let library = LibraryModel::new();
    /// let queue = PlaybackQueue::new();
    /// assert!(library.queue_more(&queue, None).is_empty());
    /// ```
    #[must_use]
    pub fn queue_more(&self, queue: &PlaybackQueue, album_title: Option<&str>) -> QueueMore {
        let Some(current) = queue
            .current_item()
            .filter(|item| item.group == MediumGroup::Music)
        else {
            return QueueMore::default();
        };
        let release = self
            .contents
            .releases
            .iter()
            .find(|release| release.feed_guid == current.feed_guid);
        if release.is_some_and(|release| !is_queue_music_release(release)) {
            return QueueMore::default();
        }

        let album_available = !queue.context_is_album(&current.feed_guid)
            && match release {
                Some(release) => release
                    .tracks
                    .iter()
                    .any(|track| track.track_guid != current.track_guid && has_queue_media(track)),
                None => !is_private_key(&current.feed_guid) && !is_private_key(&current.track_guid),
            };
        let album = album_available.then(|| QueueMoreAlbum {
            feed_guid: current.feed_guid.clone(),
            track_guid: current.track_guid.clone(),
            title: release
                .map(|release| release.title.as_str())
                .or(album_title)
                .filter(|title| !title.is_empty())
                .map(str::to_owned),
            release: release
                .cloned()
                .map(|release| release.map_date(|date| unix_date(&date))),
        });

        let artist = release
            .map(|release| release.artist.as_str())
            .or(current.artist.as_deref())
            .map(name_key)
            .unwrap_or_default();
        let artist_release = if artist.is_empty() {
            None
        } else {
            let queued: HashSet<_> = queue.feed_guids().into_iter().collect();
            self.contents
                .releases
                .iter()
                .find(|release| {
                    is_queue_music_release(release)
                        && !queued.contains(&release.feed_guid)
                        && name_key(&release.artist) == artist
                        && release.tracks.iter().any(has_queue_media)
                })
                .cloned()
                .map(|release| release.map_date(|date| unix_date(&date)))
        };
        QueueMore {
            album,
            artist_release,
        }
    }
}

/// Gives the tracks of an album in sequence with the current track removed
///
/// Use the tracks of the saved release or the release that the app read.
#[must_use]
pub fn queue_more_tracks(mut tracks: Vec<LibraryTrack>, track_guid: &str) -> Vec<LibraryTrack> {
    tracks.retain(|track| track.track_guid != track_guid);
    tracks
}

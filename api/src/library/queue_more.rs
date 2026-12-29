//! The Library items for More from… (Rainbrook ADR 0034).

use super::{
    LibraryModel, LibraryRelease, LibraryTrack, has_queue_media, is_queue_music_release,
    lists::name_key, stored::unix_date,
};
use crate::{
    MediumGroup,
    player::{PlaybackQueue, QueueToolReason},
    url::is_private_key,
};
use std::collections::HashSet;

/// The items for More from… or the cause of an empty menu (Rainbrook ADR 0034)
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QueueMore {
    /// The menu has the album item and can also have the artist item.
    Album {
        album: Box<QueueMoreAlbum>,
        artist_release: Option<LibraryRelease>,
    },
    /// The menu has only the artist item.
    Artist { release: LibraryRelease },
    /// The cause of an empty menu.
    NotAvailable { reason: QueueToolReason },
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
    /// Gives the items for More from… or the cause of an empty menu
    ///
    /// Use this method after each queue or Library change.
    /// Also use it after `Load`.
    /// For each tap, call this method again.
    /// Use [`queue_more_tracks`] for the album. Use all tracks of the artist release.
    /// Make queue items with new identities.
    /// Send `AddToQueue` with those items.
    ///
    /// # Examples
    ///
    /// ```
    /// use musicindex_api::{LibraryModel, library::QueueMore, player::{PlaybackQueue, QueueToolReason}};
    ///
    /// let library = LibraryModel::new();
    /// let queue = PlaybackQueue::new();
    /// assert_eq!(library.queue_more(&queue, None), QueueMore::NotAvailable {
    ///     reason: QueueToolReason::NoCurrentItem,
    /// });
    /// ```
    #[must_use]
    pub fn queue_more(&self, queue: &PlaybackQueue, album_title: Option<&str>) -> QueueMore {
        let Some(current) = queue.current_item() else {
            return QueueMore::NotAvailable {
                reason: QueueToolReason::NoCurrentItem,
            };
        };
        if current.group != MediumGroup::Music {
            return QueueMore::NotAvailable {
                reason: QueueToolReason::Episode,
            };
        }
        if !self.library_read {
            return QueueMore::NotAvailable {
                reason: QueueToolReason::LibraryNotRead,
            };
        }

        let release = self
            .contents
            .releases
            .iter()
            .find(|release| release.feed_guid == current.feed_guid);
        if release.is_some_and(|release| !is_queue_music_release(release)) {
            return QueueMore::NotAvailable {
                reason: QueueToolReason::Episode,
            };
        }

        let album_in_context = queue.context_is_album(&current.feed_guid);
        let album_available = !album_in_context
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
        let mut different_release = false;
        let mut playable_release_in_queue = false;
        let mut artist_release = None;
        if !artist.is_empty() {
            let queued: HashSet<_> = queue.feed_guids().into_iter().collect();
            for release in self.contents.releases.iter().filter(|release| {
                release.feed_guid != current.feed_guid
                    && is_queue_music_release(release)
                    && name_key(&release.artist) == artist
            }) {
                different_release = true;
                if release.tracks.iter().any(has_queue_media) {
                    if !queued.contains(&release.feed_guid) {
                        artist_release = Some(release.clone().map_date(|date| unix_date(&date)));
                        break;
                    }
                    playable_release_in_queue = true;
                }
            }
        }
        match (album, artist_release) {
            (Some(album), artist_release) => QueueMore::Album {
                album: Box::new(album),
                artist_release,
            },
            (None, Some(release)) => QueueMore::Artist { release },
            (None, None) => QueueMore::NotAvailable {
                reason: if playable_release_in_queue {
                    QueueToolReason::ArtistReleasesInQueue
                } else if album_in_context && !artist.is_empty() && !different_release {
                    QueueToolReason::AlbumInQueue
                } else {
                    QueueToolReason::NothingToAdd
                },
            },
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

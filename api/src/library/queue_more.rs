//! The Library items for More from… (Rainbrook ADR 0034).

use super::{
    LibraryModel, LibraryRelease, LibraryTrack, has_queue_media, is_queue_music_release,
    lists::name_key, playable_release, playable_track,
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
    /// The album title when available.
    pub title: Option<String>,
    /// The Library release with its playable tracks. If the Library has no release, the app reads the album.
    pub release: Option<LibraryRelease>,
}

impl LibraryModel {
    /// Gives the items for More from… or the cause of an empty menu
    ///
    /// Use this method after each queue or Library change.
    /// Also use it after `Load`.
    /// For each tap, call this method again.
    ///
    /// At the tap, call [`queue_more_tracks`] with the album tracks and the queue.
    /// An empty result means that no playable track can be added.
    /// For a saved album, the album item requires a playable track that the queue does not have.
    /// The artist item skips a release if the queue has one or more of its tracks.
    ///
    /// Use all tracks of the artist release.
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

        let show = self.remote.shows_explicit();
        let playable = |track: &LibraryTrack<_>| playable_track(track, show);
        let album_in_context = queue.context_is_album(&current.feed_guid);
        let outside_queue = track_outside_queue(queue);
        let album_has_blocked_track = release.is_some_and(|release| {
            release
                .tracks
                .iter()
                .any(|track| has_queue_media(track) && !playable(track) && outside_queue(track))
        });
        let album_available = !album_in_context
            && match release {
                Some(release) => release
                    .tracks
                    .iter()
                    .any(|track| playable(track) && outside_queue(track)),
                None => !is_private_key(&current.feed_guid) && !is_private_key(&current.track_guid),
            };
        let album =
            album_available.then(|| album_item(&current.feed_guid, release, album_title, show));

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
                if release.tracks.iter().any(playable) {
                    if !queued.contains(&release.feed_guid) {
                        artist_release = Some(playable_release(release, show));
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
                } else if !album_has_blocked_track
                    && !artist.is_empty()
                    && !different_release
                    && (album_in_context
                        || release.is_some_and(|release| {
                            release.tracks.iter().any(|track| {
                                playable(track)
                                    && (track.feed_guid != current.feed_guid
                                        || track.track_guid != current.track_guid)
                            })
                        }))
                {
                    QueueToolReason::AlbumInQueue
                } else {
                    QueueToolReason::NothingToAdd
                },
            },
        }
    }
}

fn album_item(
    feed_guid: &str,
    release: Option<&LibraryRelease<serde_json::Number>>,
    album_title: Option<&str>,
    show: bool,
) -> QueueMoreAlbum {
    QueueMoreAlbum {
        feed_guid: feed_guid.into(),
        title: release
            .map(|release| release.title.as_str())
            .or(album_title)
            .filter(|title| !title.is_empty())
            .map(str::to_owned),
        release: release.map(|release| playable_release(release, show)),
    }
}

/// Gives the album tracks that the queue does not have
///
/// Use the tracks of the saved release or the release that the app read.
/// Compare the feed GUID and track GUID with the current item, Up Next and the context.
/// The result keeps the album sequence.
/// The app can add a track from history again.
#[must_use]
pub fn queue_more_tracks(
    mut tracks: Vec<LibraryTrack>,
    queue: &PlaybackQueue,
) -> Vec<LibraryTrack> {
    let outside_queue = track_outside_queue(queue);
    tracks.retain(|track| playable_track(track, queue.shows_explicit()) && outside_queue(track));
    tracks
}

fn track_outside_queue<D>(queue: &PlaybackQueue) -> impl Fn(&LibraryTrack<D>) -> bool + '_ {
    let queued: HashSet<_> = queue
        .queued_items()
        .map(|item| (item.feed_guid.as_str(), item.track_guid.as_str()))
        .collect();
    move |track| !queued.contains(&(track.feed_guid.as_str(), track.track_guid.as_str()))
}

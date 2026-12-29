//! Routes and colors for the player lines (musicindex ADR 0173).

use super::QueueItem;
use crate::info_menu::{SongSource, payload_group, song_source};
use crate::library::LibraryArtistRoute;
use crate::{MediumGroup, PlayFeed, RowTarget, is_private_key};
use musicindex_relay_client::live_value::{LiveValuePayload, PLACEHOLDER_TITLE, PayloadKind};
use musicindex_search::name_order::sort_key;

/// The feed of the current song.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerSongFeed {
    /// The feed GUID.
    pub feed_guid: String,
    /// The medium group of the feed.
    pub group: MediumGroup,
}

/// Gives the feed of the queue item or live song.
///
/// Use the payload from [`BoostPairing::song_payload`](crate::boost::pairing::BoostPairing::song_payload).
#[must_use]
pub fn player_song_feed(
    queue: Option<&QueueItem>,
    payload: Option<&LiveValuePayload>,
) -> Option<PlayerSongFeed> {
    let source = player_song_source(queue, payload)?;
    Some(PlayerSongFeed {
        feed_guid: source.feed_guid.to_owned(),
        group: source.group,
    })
}

/// Gives the track GUID of the song that [`player_song_feed`] selects.
#[must_use]
pub fn player_song_track(
    queue: Option<&QueueItem>,
    payload: Option<&LiveValuePayload>,
) -> Option<String> {
    player_song_source(queue, payload)?
        .item_guid
        .filter(|guid| !guid.is_empty())
        .map(str::to_owned)
}

fn player_song_source<'a>(
    queue: Option<&'a QueueItem>,
    payload: Option<&'a LiveValuePayload>,
) -> Option<SongSource<'a>> {
    if queue.is_some() {
        return song_source(queue, None);
    }
    let payload = payload.filter(|payload| {
        payload.kind() == PayloadKind::Song && payload.title != PLACEHOLDER_TITLE
    })?;
    let feed_guid = payload
        .feed_guid
        .as_deref()
        .filter(|guid| !guid.is_empty())?;
    Some(SongSource {
        feed_guid,
        item_guid: payload.item_guid.as_deref(),
        group: payload_group(payload),
    })
}

/// The values that determine the routes of the player lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerLinesInput {
    /// The result of `player_song_feed`.
    pub song: Option<PlayerSongFeed>,
    /// The title of the song.
    pub title: String,
    /// The text of the artist line.
    pub artist_text: String,
    /// The source is a station or a live item.
    pub is_live_stream: bool,
    /// The result of `read_play_feed` for an HTTP 200 response.
    pub feed: Option<PlayFeed>,
    /// The result of `player_song_track`.
    pub track_guid: Option<String>,
}

/// The values that open a release or show page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerReleaseRoute {
    /// The feed GUID.
    pub feed_guid: String,
    /// The show title when available, or the song title.
    pub title: String,
    /// The medium group of the feed.
    pub group: MediumGroup,
}

/// The route and accent flag of each player line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayerLines {
    /// The page that the title line opens.
    pub title: Option<RowTarget>,
    /// The title line uses the accent color.
    pub title_accent: bool,
    /// The page that the artist line opens.
    pub artist: Option<RowTarget>,
    /// The artist line uses the accent color.
    pub artist_accent: bool,
    /// The page that the third line opens.
    pub release: Option<PlayerReleaseRoute>,
    /// The release line uses the accent color.
    pub release_accent: bool,
    /// The text of the third line for an episode.
    pub show_title: Option<String>,
}

/// Gives the routes and accent flags for the current song.
#[must_use]
pub fn player_lines(input: &PlayerLinesInput) -> PlayerLines {
    let Some(song) = input
        .song
        .as_ref()
        .filter(|song| !song.feed_guid.is_empty() && !is_private_key(&song.feed_guid))
    else {
        return PlayerLines::default();
    };
    let feed = input
        .feed
        .as_ref()
        .filter(|feed| feed.feed_guid.as_ref() == Some(&song.feed_guid));
    if input.is_live_stream && feed.is_none() {
        return PlayerLines::default();
    }

    let title = input
        .track_guid
        .as_ref()
        .map(|track_guid| {
            let feed_guid = song.feed_guid.clone();
            let track_guid = track_guid.clone();
            let title = input.title.clone();
            match song.group {
                MediumGroup::Music => RowTarget::Track {
                    feed_guid,
                    track_guid,
                    title,
                },
                MediumGroup::Podcast => RowTarget::Episode {
                    feed_guid,
                    track_guid,
                    title,
                },
            }
        })
        .filter(RowTarget::can_open);
    let show_title = feed
        .filter(|_| song.group == MediumGroup::Podcast)
        .and_then(|feed| feed.title.as_ref())
        .filter(|title| !title.trim().is_empty())
        .cloned();
    let release = PlayerReleaseRoute {
        feed_guid: song.feed_guid.clone(),
        title: show_title.as_ref().unwrap_or(&input.title).clone(),
        group: song.group,
    };
    let artist = match song.group {
        MediumGroup::Music => feed
            .and_then(|feed| feed.artist.as_ref())
            .filter(|artist| {
                let key = sort_key(&input.artist_text);
                !key.is_empty() && artist.names.iter().any(|name| sort_key(name) == key)
            })
            .map(|artist| match &artist.route {
                LibraryArtistRoute::Name { key, name } => RowTarget::ArtistName {
                    artist_key: key.clone(),
                    name: name.clone(),
                },
                LibraryArtistRoute::Publisher { feed_guid, name } => RowTarget::ArtistPublisher {
                    feed_guid: feed_guid.clone(),
                    name: name.clone(),
                },
            }),
        MediumGroup::Podcast => (!input.artist_text.trim().is_empty()).then(|| RowTarget::Show {
            feed_guid: release.feed_guid.clone(),
            title: release.title.clone(),
        }),
    }
    .filter(RowTarget::can_open);
    PlayerLines {
        title_accent: input.is_live_stream && title.is_some(),
        artist_accent: input.is_live_stream && artist.is_some(),
        release_accent: input.is_live_stream,
        title,
        artist,
        release: Some(release),
        show_title,
    }
}

//! Routes and colors for the player lines (musicindex ADR 0173).

use super::QueueItem;
use crate::info_menu::{payload_group, song_source};
use crate::library::LibraryArtistRoute;
use crate::{MediumGroup, PlayFeed, is_private_key};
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
    let (feed_guid, group) = if queue.is_some() {
        let source = song_source(queue, None)?;
        (source.feed_guid, source.group)
    } else {
        let payload = payload.filter(|payload| {
            payload.kind() == PayloadKind::Song && payload.title != PLACEHOLDER_TITLE
        })?;
        let feed_guid = payload
            .feed_guid
            .as_deref()
            .filter(|guid| !guid.is_empty())?;
        (feed_guid, payload_group(payload))
    };
    Some(PlayerSongFeed {
        feed_guid: feed_guid.to_owned(),
        group,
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
}

/// The values that open a release page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerReleaseRoute {
    /// The feed GUID.
    pub feed_guid: String,
    /// The title of the song.
    pub title: String,
    /// The medium group of the feed.
    pub group: MediumGroup,
}

/// The route and accent flag of each player line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayerLines {
    /// The route of the artist line.
    pub artist: Option<LibraryArtistRoute>,
    /// The artist line uses the accent color.
    pub artist_accent: bool,
    /// The route of the release line.
    pub release: Option<PlayerReleaseRoute>,
    /// The release line uses the accent color.
    pub release_accent: bool,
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
    let release = (!input.is_live_stream || feed.is_some()).then(|| PlayerReleaseRoute {
        feed_guid: song.feed_guid.clone(),
        title: input.title.clone(),
        group: song.group,
    });
    let artist = feed
        .filter(|_| song.group == MediumGroup::Music)
        .and_then(|feed| feed.artist.as_ref())
        .filter(|artist| {
            let key = sort_key(&input.artist_text);
            !key.is_empty() && artist.names.iter().any(|name| sort_key(name) == key)
        })
        .map(|artist| artist.route.clone());
    PlayerLines {
        artist_accent: input.is_live_stream && artist.is_some(),
        release_accent: input.is_live_stream && release.is_some(),
        artist,
        release,
    }
}

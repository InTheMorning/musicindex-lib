//! The display lines of a relay track or an ICY track (Rainbrook ADR 0019, ADR 0028 and
//! ADR 0031).
//!
//! The date text and its accessibility label stay in the app, because they use the locale
//! (Rainbrook ADR 0031 rules 6 to 8).

use crate::icy_title::IcyTrack;
use crate::station_identity::StationIdentity;
use musicindex_language::{Language, Message};
use musicindex_relay_client::track_display::{Artwork, PublicationDay, TrackDisplay};

/// The default Now Playing artist.
#[must_use]
pub fn default_now_playing_artist(language: Language) -> String {
    language.text(Message::StreamDefaultArtist, &[])
}

/// Display lines from a relay track or an ICY track
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TrackLines {
    /// The track title
    pub title: String,
    /// The track artist
    pub artist: Option<String>,
    /// The track artwork
    pub artwork: Option<Artwork>,
    /// The track album. Rainbrook ADR 0019: it comes only from the relay track.
    pub album: Option<String>,
    /// The publication day. Rainbrook ADR 0031 rule 3: it comes only from the relay track.
    pub date: Option<PublicationDay>,
}

impl TrackLines {
    fn title_only(title: String) -> Self {
        Self {
            title,
            artist: None,
            artwork: None,
            album: None,
            date: None,
        }
    }

    /// Selects the lines of a relay track or an ICY track.
    ///
    /// If there is a relay track, the function selects it before the ICY track.
    /// A relay track with display data and no title gets the fallback title.
    /// A spoken part with no title also gets the fallback title.
    /// If a relay track has no display data or `kind`, the function gives `None`.
    /// If there is no relay track or ICY track, the function also gives `None`.
    #[must_use]
    pub fn select(
        relay: Option<&TrackDisplay>,
        icy: Option<&IcyTrack>,
        fallback_title: &str,
    ) -> Option<Self> {
        if let Some(relay) = relay {
            if relay.kind.is_none()
                && relay.title.is_empty()
                && relay.artist.is_empty()
                && relay.artwork.is_none()
                && relay.album.is_none()
                && relay.pub_date.is_none()
            {
                return None;
            }
            Some(Self {
                title: if relay.title.is_empty() {
                    fallback_title.to_owned()
                } else {
                    relay.title.clone()
                },
                artist: (!relay.artist.is_empty()).then(|| relay.artist.clone()),
                artwork: relay.artwork.clone(),
                album: relay.album.clone(),
                date: relay.pub_date.clone(),
            })
        } else {
            // The ICY track has no artwork and no album (Rainbrook ADR 0019).
            icy.map(|icy| Self {
                artist: icy.artist.clone(),
                ..Self::title_only(icy.title.clone())
            })
        }
    }

    /// The artist text for Now Playing: the artist, or "Live radio" when the lines have no artist
    #[must_use]
    pub fn now_playing_artist(&self, language: Language) -> String {
        self.artist
            .clone()
            .unwrap_or_else(|| default_now_playing_artist(language))
    }

    /// If there are no track lines, the function gives only a title.
    /// If there is a station identity and the value ended, the function also gives only a title.
    ///
    /// If the station identity has a title, the function uses it.
    /// If the station identity has no title, the function uses the fallback title.
    /// Rainbrook ADR 0028 specifies that `IcySync::value_ended` supplies `value_ended`.
    #[must_use]
    pub fn with_station(
        lines: Option<Self>,
        station: Option<&StationIdentity>,
        value_ended: bool,
        fallback_title: &str,
    ) -> Self {
        match lines {
            Some(lines) if station.is_none() || !value_ended => lines,
            _ => Self::title_only(
                station
                    .and_then(|station| station.title.as_deref())
                    .unwrap_or(fallback_title)
                    .to_owned(),
            ),
        }
    }
}

//! The display lines of a relay track or an ICY track (Rainbrook ADR 0019, ADR 0028 and
//! ADR 0031).
//!
//! The date text and its accessibility label stay in the app, because they use the locale
//! (Rainbrook ADR 0031 rules 6 to 8).

use crate::icy_title::IcyTrack;
use crate::station_identity::StationIdentity;
use musicindex_relay_client::track_display::{Artwork, PublicationDay, TrackDisplay};

/// The default title.
pub const DEFAULT_TITLE: &str = "Rainbrook";
/// The default Now Playing artist.
pub const DEFAULT_NOW_PLAYING_ARTIST: &str = "Live radio";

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

    /// Selects a track to display
    ///
    /// A relay track has priority. Else the ICY track. Else the default lines.
    #[must_use]
    pub fn select(relay: Option<&TrackDisplay>, icy: Option<&IcyTrack>) -> Self {
        if let Some(relay) = relay {
            // An empty title gives the default. An empty artist gives no artist.
            // Rainbrook ADR 0019: the lines get the album of the relay track as it stands.
            Self {
                title: if relay.title.is_empty() {
                    DEFAULT_TITLE.to_owned()
                } else {
                    relay.title.clone()
                },
                artist: (!relay.artist.is_empty()).then(|| relay.artist.clone()),
                artwork: relay.artwork.clone(),
                album: relay.album.clone(),
                date: relay.pub_date.clone(),
            }
        } else if let Some(icy) = icy {
            // The ICY track has no artwork and no album (Rainbrook ADR 0019).
            Self {
                artist: icy.artist.clone(),
                ..Self::title_only(icy.title.clone())
            }
        } else {
            Self::title_only(DEFAULT_TITLE.to_owned())
        }
    }

    /// The artist text for Now Playing: the artist, or "Live radio" when the lines have no artist
    #[must_use]
    pub fn now_playing_artist(&self) -> &str {
        self.artist.as_deref().unwrap_or(DEFAULT_NOW_PLAYING_ARTIST)
    }

    /// Gives the station lines in place of the default lines and of the lines of a track whose
    /// value block ended
    ///
    /// Rainbrook ADR 0028: `value_ended` comes from `IcySync::value_ended`. Without a station
    /// identity, the lines stay as they are.
    #[must_use]
    pub fn with_station(self, station: Option<&StationIdentity>, value_ended: bool) -> Self {
        let Some(station) = station else {
            return self;
        };
        if value_ended {
            return Self::title_only(
                station
                    .title
                    .clone()
                    .unwrap_or_else(|| DEFAULT_TITLE.to_owned()),
            );
        }
        match &station.title {
            Some(title) if self == Self::select(None, None) => Self::title_only(title.clone()),
            _ => self,
        }
    }
}

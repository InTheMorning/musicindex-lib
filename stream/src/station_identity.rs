//! The station title and the station image from the dead block payload (Rainbrook ADR 0028).
//!
//! The publisher sends them in each dead block (publisher ADR 0029). They do not change between
//! blocks, so the app can show them at each time and needs no display delay.

use crate::text;
use musicindex_relay_client::live_value::{LiveValuePayload, PLACEHOLDER_TITLE};
use musicindex_relay_client::track_display::Artwork;

/// The station title and image of the dead block
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StationIdentity {
    /// The station title, or `None` for the default dead block title or an empty title
    pub title: Option<String>,
    /// The station image URL, or `None`
    pub image: Option<String>,
}

impl StationIdentity {
    /// Reads the identity from a dead block payload, and gives `None` for each other payload
    #[must_use]
    pub fn from_payload(payload: &LiveValuePayload) -> Option<Self> {
        if !payload.is_dead_block {
            return None;
        }
        let trimmed = text::trim(&payload.title);
        let is_default = trimmed.is_empty() || text::canonical_eq(trimmed, PLACEHOLDER_TITLE);
        Some(Self {
            title: (!is_default).then(|| trimmed.to_owned()),
            image: payload.image.clone(),
        })
    }

    /// The station image as an artwork, or `None`
    #[must_use]
    pub fn artwork(&self) -> Option<Artwork> {
        self.image.clone().map(|url| Artwork::Url { url })
    }
}

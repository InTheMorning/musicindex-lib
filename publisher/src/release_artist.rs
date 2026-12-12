//! The artist row of a release.
//!
//! musicindex ADR 0057 R-ARTIST-2 owns the rule. ADR 0067 items 79 to 84 give the
//! artist page of one `music_to_publisher` row: a stated artist or an inferred
//! artist. Item 93 reads each such row. Item 101 and Stophammer ADR 0070 §4 give
//! the name level. A release with two or more artist pages gives each one, and
//! no artist is the main artist (R-ARTIST-2 items 1 to 3).

use musicindex_search::name_order::sort_key;

use crate::names::{PLACEHOLDER_SOURCE, credit_match, publisher_names};
use crate::roles::rel_set;

/// One `music_to_publisher` row of `GET /v1/feeds/{guid}?include=publisher`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReleasePublisherRow {
    /// The GUID of the publisher feed.
    pub feed_guid: String,
    /// The title of the publisher feed. `None` or an empty text is a feed that
    /// the node does not hold.
    pub remote_feed_title: Option<String>,
    /// The own `itunes:author` of the publisher feed.
    pub remote_release_artist: Option<String>,
    /// The source of `remote_release_artist`.
    pub remote_release_artist_source: Option<String>,
    /// `true` when the two feeds name each other.
    pub two_way_validated: bool,
    /// The role agreement of the link (Stophammer ADR 0049 §6a). `None` is a
    /// row that does not give the field. Then the crate compares the two `rel`
    /// values.
    pub role_agreement: Option<String>,
    /// The `rel` value of the publisher feed.
    pub publisher_rel: Option<String>,
    /// The `rel` value of the release.
    pub music_rel: Option<String>,
}

impl ReleasePublisherRow {
    /// The role agreement: `both`, `conflict`, `one_side` or `none`.
    pub(crate) fn agreement(&self) -> String {
        if let Some(value) = &self.role_agreement {
            return if value.is_empty() {
                "none".to_owned()
            } else {
                value.clone()
            };
        }
        let publisher = rel_set(self.publisher_rel.as_deref().unwrap_or_default());
        let music = rel_set(self.music_rel.as_deref().unwrap_or_default());
        match (publisher.is_empty(), music.is_empty()) {
            (true, true) => "none",
            (true, false) | (false, true) => "one_side",
            (false, false) if publisher == music => "both",
            (false, false) => "conflict",
        }
        .to_owned()
    }

    /// The agreed role words (musicindex ADR 0067 item 83). Only the agreement
    /// `both` gives a role.
    pub(crate) fn agreed_roles(&self) -> Vec<String> {
        if self.agreement() == "both" {
            rel_set(self.publisher_rel.as_deref().unwrap_or_default())
        } else {
            Vec::new()
        }
    }

    fn is_indexed(&self) -> bool {
        self.remote_feed_title
            .as_deref()
            .is_some_and(|title| !title.is_empty())
    }

    /// `true` when the row gives an artist page of the release (musicindex ADR
    /// 0067 items 79 to 84): a confirmed link with the agreed role `artist`, or a
    /// confirmed link with no agreed role whose feed has the name of the credit.
    fn is_artist_page(&self, credit: Option<&str>) -> bool {
        if !self.two_way_validated || self.agreement() == "conflict" {
            return false;
        }
        let roles = self.agreed_roles();
        if !roles.is_empty() {
            return roles.iter().any(|role| role == "artist");
        }
        let Some(credit) = credit else {
            return false;
        };
        let names = publisher_names(
            self.remote_feed_title.as_deref().unwrap_or_default(),
            self.remote_release_artist.as_deref(),
            self.remote_release_artist_source.as_deref(),
        );
        credit_match(credit, &names).is_some()
    }
}

/// The artist row of a release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReleaseArtist {
    /// The artist pages of the release, by feed GUID, in the sequence of the
    /// rows. The list has one or more items.
    Publishers(Vec<String>),
    /// The name level (Stophammer ADR 0070 §4). `key` is the sort key of the
    /// name (Stophammer ADR 0070 §1), the key of the `name` row of
    /// `GET /v1/artist-names`. `text` is the artist text of the release.
    Name {
        /// The sort key of the name.
        key: String,
        /// The artist text of the release.
        text: String,
    },
    /// No artist row. The app gives its own words.
    NoArtist,
}

/// Gives the artist row of a release from its artist text and its
/// `music_to_publisher` rows.
///
/// 1. Each row that gives an artist page gives its feed GUID, one time each.
///    A `placeholder` artist text is not a credit, so it gives no name match.
/// 2. Else the name level, when the artist text is a credit, and each row of a
///    feed of the index has the agreement `both` and no role `artist`.
/// 3. Else no artist row.
#[must_use]
pub fn release_artist(
    release_artist: Option<&str>,
    release_artist_source: Option<&str>,
    rows: &[ReleasePublisherRow],
) -> ReleaseArtist {
    let credit = release_artist
        .filter(|text| !text.is_empty() && release_artist_source != Some(PLACEHOLDER_SOURCE));
    let mut guids: Vec<String> = Vec::new();
    for row in rows {
        if !row.feed_guid.is_empty()
            && row.is_artist_page(credit)
            && !guids.contains(&row.feed_guid)
        {
            guids.push(row.feed_guid.clone());
        }
    }
    if !guids.is_empty() {
        return ReleaseArtist::Publishers(guids);
    }
    let Some(text) = credit else {
        return ReleaseArtist::NoArtist;
    };
    let key = sort_key(text);
    let name_level = !key.is_empty()
        && rows.iter().filter(|row| row.is_indexed()).all(|row| {
            row.agreement() == "both" && !row.agreed_roles().iter().any(|role| role == "artist")
        });
    if name_level {
        ReleaseArtist::Name {
            key,
            text: text.to_owned(),
        }
    } else {
        ReleaseArtist::NoArtist
    }
}

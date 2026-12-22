//! The kind of a publisher feed and its artist group.
//!
//! The input is a row with link facts: a list row (Stophammer ADR 0068), an
//! artist name row (Stophammer ADR 0071 §2) or a search row (Stophammer ADR 0076
//! §3). `agreed_roles` holds the roles of the confirmed links only, so the row
//! needs no full read of the feed.
//!
//! musicindex ADR 0067 item 79 gives the sequence of the tests. A feed with no
//! confirmed release link is an unverified link first, before its roles. Then the
//! agreed roles give the kind. With no agreed role word, the name match of
//! [`crate::names`] can give an inferred artist (musicindex ADR 0156 item 79).

use crate::names::{credit_match, publisher_names};
use crate::roles::{KnownRole, agreed_role_token, agreed_roles, known_roles};

/// The link facts of one publisher feed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PublisherRow {
    /// The title of the feed.
    pub title: String,
    /// The own `itunes:author` of the feed.
    pub release_artist: Option<String>,
    /// The source of `release_artist`. The value `placeholder` is a name that
    /// the feed did not give.
    pub release_artist_source: Option<String>,
    /// The count of the confirmed release links. `None` is a count that the row
    /// does not give.
    pub two_way_link_count: Option<i64>,
    /// The count of the confirmed playlist links. The node gives it only with
    /// the capability `playlist_links`.
    pub two_way_playlist_link_count: Option<i64>,
    /// The count of the one-way release links (Stophammer ADR 0126 item 14).
    /// `None` is a node that does not give the field.
    pub one_way_link_count: Option<i64>,
    /// The role tokens of the confirmed links.
    pub agreed_roles: Option<Vec<String>>,
    /// The artist names of the confirmed release links (Stophammer ADR 0061).
    /// `None` is a row that does not give the field.
    pub confirmed_release_artists: Option<Vec<String>>,
    /// The count of the confirmed links that name the feed first (Stophammer
    /// ADR 0099 item 15). The kind reads it only when the row does not give
    /// `confirmed_release_artists`.
    pub first_named_count: Option<i64>,
}

/// The kind word of a publisher feed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The agreed roles hold `artist`, or the name match gives an artist.
    Artist,
    /// The agreed roles hold `label` and no `artist`.
    Label,
    /// A verified feed with neither the artist nor the label kind.
    Feed,
    /// The feed has no confirmed release link and no confirmed playlist link.
    Unverified,
}

/// The kind of a publisher feed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublisherKind {
    /// The kind word.
    pub kind: Kind,
    /// The known agreed roles, in the sequence of [`KnownRole::ALL`].
    pub roles: Vec<KnownRole>,
    /// The other agreed roles, in lowercase and in alphabetical sequence.
    pub other_roles: Vec<String>,
    /// `true` when the name match gives the artist, and no agreed role does.
    pub inferred: bool,
    /// The count of the confirmed playlist links that the kind reads. It is 0
    /// when the node does not state `playlist_links`.
    pub playlists: i64,
}

/// Gives the kind of a publisher feed. `playlist_links` is `true` when the node
/// states the capability `playlist_links`. `None` is a row with no
/// `two_way_link_count`, because the facts are not known.
#[must_use]
pub fn publisher_kind(row: &PublisherRow, playlist_links: bool) -> Option<PublisherKind> {
    let count = row.two_way_link_count?;
    let playlists = if playlist_links {
        row.two_way_playlist_link_count
            .filter(|count| *count > 0)
            .unwrap_or(0)
    } else {
        0
    };
    let plain = |kind| PublisherKind {
        kind,
        roles: Vec::new(),
        other_roles: Vec::new(),
        inferred: false,
        playlists,
    };
    if count <= 0 {
        return Some(plain(if playlists > 0 {
            Kind::Feed
        } else {
            Kind::Unverified
        }));
    }
    let (roles, other_roles) = agreed_roles(row.agreed_roles.as_deref().unwrap_or_default());
    if !roles.is_empty() || !other_roles.is_empty() {
        let kind = if roles.contains(&KnownRole::Artist) {
            Kind::Artist
        } else if roles.contains(&KnownRole::Label) {
            Kind::Label
        } else {
            Kind::Feed
        };
        return Some(PublisherKind {
            kind,
            roles,
            other_roles,
            inferred: false,
            playlists,
        });
    }
    let inferred = match &row.confirmed_release_artists {
        Some(artists) => {
            let names = publisher_names(
                &row.title,
                row.release_artist.as_deref(),
                row.release_artist_source.as_deref(),
            );
            artists
                .iter()
                .any(|artist| credit_match(artist, &names).is_some())
        }
        None => row.first_named_count.unwrap_or(0) > 0,
    };
    Some(if inferred {
        PublisherKind {
            inferred: true,
            ..plain(Kind::Artist)
        }
    } else {
        plain(Kind::Feed)
    })
}

/// Gives the roles of the search scopes that hold a publisher feed (musicindex
/// ADR 0085 R-SCOPE-1 items 3 and 4, ADR 0050 R-SITE-12 item 1). Each agreed
/// role gives its scope. The name match of [`publisher_kind`] also gives
/// [`KnownRole::Artist`], because the type word of that feed is "Artist". The
/// roles are in the sequence of [`KnownRole::ALL`].
#[must_use]
pub fn publisher_scope_roles(row: &PublisherRow, playlist_links: bool) -> Vec<KnownRole> {
    let mut roles = known_roles(row.agreed_roles.as_deref().unwrap_or_default());
    let inferred = publisher_kind(row, playlist_links).is_some_and(|publisher| publisher.inferred);
    if inferred && !roles.contains(&KnownRole::Artist) {
        roles.insert(0, KnownRole::Artist);
    }
    roles
}

/// Checks if a publisher feed belongs to Backstage (musicindex ADR 0158 R-AGREED-3)
///
/// Backstage includes known and other agreed roles. The check ignores capital letters.
#[must_use]
pub fn is_backstage(row: &PublisherRow) -> bool {
    row.agreed_roles
        .iter()
        .flatten()
        .filter_map(|value| agreed_role_token(value))
        .any(|word| word != KnownRole::Artist.word())
}

/// The group of a row in an artist list (musicindex ADR 0057 R-SITE-15).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArtistGroup {
    /// A feed whose agreed roles hold `artist`.
    Stated,
    /// A feed whose artist comes from the name match.
    Inferred,
    /// An artist name with no feed.
    Names,
}

/// The kind of a row of `GET /v1/artist-names` (Stophammer ADR 0071 §2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArtistRowKind {
    /// An artist name with no feed.
    Name,
    /// A publisher feed with link facts.
    Publisher,
    /// A kind that this crate does not know. It has no group.
    Other,
}

/// Gives the artist group of a row. `None` is a row that is in no artist group.
#[must_use]
pub fn artist_group(
    row_kind: ArtistRowKind,
    row: &PublisherRow,
    playlist_links: bool,
) -> Option<ArtistGroup> {
    match row_kind {
        ArtistRowKind::Name => Some(ArtistGroup::Names),
        ArtistRowKind::Other => None,
        ArtistRowKind::Publisher => {
            let kind = publisher_kind(row, playlist_links)?;
            match (kind.kind, kind.inferred) {
                (Kind::Artist, false) => Some(ArtistGroup::Stated),
                (Kind::Artist, true) => Some(ArtistGroup::Inferred),
                _ => None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{PublisherRow, is_backstage};

    #[test]
    fn artist_label_role_belongs_to_backstage() {
        let row = PublisherRow {
            agreed_roles: Some(vec!["artist label".to_owned()]),
            ..PublisherRow::default()
        };
        assert!(is_backstage(&row));
    }
}

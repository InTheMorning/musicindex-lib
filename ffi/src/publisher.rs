//! The publisher subject: the crate `musicindex-publisher` (musicindex ADR 0057
//! R-SITE-15, ADR 0067 items 79 and 80, and ADR 0119 R-CURATOR-7 to
//! R-CURATOR-9).
//!
//! Each type copies a crate type, because UniFFI cannot export a type of a
//! different crate. Each function calls the crate, so the rules have one copy.

use musicindex_publisher::curators::{
    self, CuratorOrder as CrateOrder, CuratorRouteRow, PlaylistLink as CrateLink,
};
use musicindex_publisher::kind::{self, ArtistGroup, ArtistRowKind, Kind, PublisherRow};
use musicindex_publisher::names;
use musicindex_publisher::roles::{self, KnownRole};

/// One known role, in the sequence of musicindex ADR 0081 R-CURATOR-1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum PublisherRole {
    /// `artist`.
    Artist,
    /// `label`.
    Label,
    /// `hosting`. Its screen word is "Publisher".
    Hosting,
    /// `curator`.
    Curator,
    /// `producer`.
    Producer,
    /// `host`.
    Host,
    /// `author`.
    Author,
    /// `network`.
    Network,
    /// `sponsor`.
    Sponsor,
}

impl From<KnownRole> for PublisherRole {
    fn from(role: KnownRole) -> Self {
        match role {
            KnownRole::Artist => Self::Artist,
            KnownRole::Label => Self::Label,
            KnownRole::Hosting => Self::Hosting,
            KnownRole::Curator => Self::Curator,
            KnownRole::Producer => Self::Producer,
            KnownRole::Host => Self::Host,
            KnownRole::Author => Self::Author,
            KnownRole::Network => Self::Network,
            KnownRole::Sponsor => Self::Sponsor,
        }
    }
}

fn roles_of(roles: &[KnownRole]) -> Vec<PublisherRole> {
    roles.iter().copied().map(PublisherRole::from).collect()
}

/// The link facts of one publisher feed. See `PublisherRow` of the crate.
#[derive(Clone, Debug, Default, PartialEq, Eq, uniffi::Record)]
pub struct PublisherFacts {
    /// The title of the feed.
    pub title: String,
    /// The own `itunes:author` of the feed.
    pub release_artist: Option<String>,
    /// The source of `release_artist`. `placeholder` is not a name of the feed.
    pub release_artist_source: Option<String>,
    /// The count of the confirmed release links.
    pub two_way_link_count: Option<i64>,
    /// The count of the confirmed playlist links.
    pub two_way_playlist_link_count: Option<i64>,
    /// The roles of the confirmed links.
    pub agreed_roles: Option<Vec<String>>,
    /// The artist names of the confirmed release links. `None` is a row that
    /// does not give the field.
    pub confirmed_release_artists: Option<Vec<String>>,
    /// The count of the confirmed links that name the feed first.
    pub first_named_count: Option<i64>,
}

impl From<PublisherFacts> for PublisherRow {
    fn from(facts: PublisherFacts) -> Self {
        Self {
            title: facts.title,
            release_artist: facts.release_artist,
            release_artist_source: facts.release_artist_source,
            two_way_link_count: facts.two_way_link_count,
            two_way_playlist_link_count: facts.two_way_playlist_link_count,
            agreed_roles: facts.agreed_roles,
            confirmed_release_artists: facts.confirmed_release_artists,
            first_named_count: facts.first_named_count,
        }
    }
}

/// The kind word of a publisher feed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum PublisherKindWord {
    /// An artist, stated or inferred.
    Artist,
    /// A label with no `artist` role.
    Label,
    /// A different feed.
    Feed,
    /// A feed with no confirmed release link and no confirmed playlist link.
    Unverified,
}

/// The kind of a publisher feed.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PublisherKind {
    /// The kind word.
    pub kind: PublisherKindWord,
    /// The known agreed roles.
    pub roles: Vec<PublisherRole>,
    /// `true` when the name match gives the artist.
    pub inferred: bool,
    /// The count of the confirmed playlist links that the kind reads.
    pub playlists: i64,
}

/// Gives the kind of a publisher feed. `playlist_links` is `true` when the node
/// states the capability `playlist_links`. `None` is a row with no
/// `two_way_link_count`.
#[uniffi::export]
#[must_use]
pub fn publisher_kind(facts: PublisherFacts, playlist_links: bool) -> Option<PublisherKind> {
    kind::publisher_kind(&facts.into(), playlist_links).map(|found| PublisherKind {
        kind: match found.kind {
            Kind::Artist => PublisherKindWord::Artist,
            Kind::Label => PublisherKindWord::Label,
            Kind::Feed => PublisherKindWord::Feed,
            Kind::Unverified => PublisherKindWord::Unverified,
        },
        roles: roles_of(&found.roles),
        inferred: found.inferred,
        playlists: found.playlists,
    })
}

/// The kind of a row of `GET /v1/artist-names`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum ArtistNameKind {
    /// An artist name with no feed.
    Name,
    /// A publisher feed with link facts.
    Publisher,
    /// A kind that the crate does not know.
    Other,
}

/// The group of a row in an artist list (musicindex ADR 0057 R-SITE-15).
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum ArtistListGroup {
    /// A feed whose agreed roles hold `artist`.
    Stated,
    /// A feed whose artist comes from the name match.
    Inferred,
    /// An artist name with no feed.
    Names,
}

/// Gives the artist group of a row. `None` is a row that is in no artist group.
#[uniffi::export]
#[must_use]
pub fn artist_group(
    row_kind: ArtistNameKind,
    facts: PublisherFacts,
    playlist_links: bool,
) -> Option<ArtistListGroup> {
    let row_kind = match row_kind {
        ArtistNameKind::Name => ArtistRowKind::Name,
        ArtistNameKind::Publisher => ArtistRowKind::Publisher,
        ArtistNameKind::Other => ArtistRowKind::Other,
    };
    kind::artist_group(row_kind, &facts.into(), playlist_links).map(|group| match group {
        ArtistGroup::Stated => ArtistListGroup::Stated,
        ArtistGroup::Inferred => ArtistListGroup::Inferred,
        ArtistGroup::Names => ArtistListGroup::Names,
    })
}

/// The role label of a feed and the role of its dot.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PublisherRoleLabel {
    /// The screen words, for example "Artist · Label", or "Feed".
    pub text: String,
    /// The role of the dot. `None` is a feed with no known role, and its dot is
    /// a ring.
    pub role: Option<PublisherRole>,
}

impl From<roles::RoleLabel> for PublisherRoleLabel {
    fn from(label: roles::RoleLabel) -> Self {
        Self {
            text: label.text,
            role: label.role.map(PublisherRole::from),
        }
    }
}

/// Gives the role label of a list of role values. Each word that is not a
/// known role is not a role.
#[uniffi::export]
#[must_use]
#[allow(
    clippy::needless_pass_by_value,
    reason = "UniFFI gives each argument that is not a text by value"
)]
pub fn publisher_role_label(roles: Vec<String>) -> PublisherRoleLabel {
    roles::role_label(&roles::known_roles(&roles)).into()
}

/// One row of the route `playlist-publishers`.
#[derive(Clone, Debug, Default, PartialEq, Eq, uniffi::Record)]
pub struct CuratorRouteItem {
    /// The GUID of the publisher feed.
    pub feed_guid: String,
    /// The title of the publisher feed.
    pub title: String,
    /// The roles of the confirmed release links of the feed.
    pub agreed_roles: Option<Vec<String>>,
    /// The count of the confirmed playlist links of the feed.
    pub two_way_playlist_link_count: Option<i64>,
    /// The time of the newest playlist of the feed, in seconds.
    pub newest_playlist_at: Option<i64>,
}

/// The `confirmed_publisher` of one loaded playlist.
#[derive(Clone, Debug, Default, PartialEq, Eq, uniffi::Record)]
pub struct CuratorPlaylistLink {
    /// The GUID of the publisher feed that the link names.
    pub feed_guid: String,
    /// The `rel` value of the link.
    pub role: Option<String>,
    /// The role agreement of the link. Only `both` gives a role.
    pub role_agreement: Option<String>,
}

/// The sort of the curator rows (musicindex ADR 0119 R-CURATOR-9).
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum CuratorOrder {
    /// Newest playlist first. A row with no date comes last in each direction.
    Newest,
    /// The titles of the feeds, from A to Z.
    Title,
}

/// One curator row.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct CuratorRow {
    /// The GUID of the publisher feed.
    pub feed_guid: String,
    /// The title of the publisher feed.
    pub title: String,
    /// The known roles of the row.
    pub roles: Vec<PublisherRole>,
    /// The role label and the role of the dot.
    pub label: PublisherRoleLabel,
    /// The count of the confirmed playlists.
    pub count: Option<i64>,
    /// The count words, for example "4 playlists".
    pub count_text: Option<String>,
    /// The time of the newest playlist, in seconds. The app formats the date.
    pub newest_playlist_at: Option<i64>,
}

/// Gives the curator rows of the route rows in the sequence of the sort.
#[uniffi::export]
#[must_use]
pub fn curator_rows(
    route: Vec<CuratorRouteItem>,
    links: Vec<CuratorPlaylistLink>,
    order: CuratorOrder,
    reversed: bool,
) -> Vec<CuratorRow> {
    let route: Vec<CuratorRouteRow> = route
        .into_iter()
        .map(|item| CuratorRouteRow {
            feed_guid: item.feed_guid,
            title: item.title,
            agreed_roles: item.agreed_roles,
            two_way_playlist_link_count: item.two_way_playlist_link_count,
            newest_playlist_at: item.newest_playlist_at,
        })
        .collect();
    let links: Vec<CrateLink> = links
        .into_iter()
        .map(|link| CrateLink {
            feed_guid: link.feed_guid,
            role: link.role,
            role_agreement: link.role_agreement,
        })
        .collect();
    let order = match order {
        CuratorOrder::Newest => CrateOrder::Newest,
        CuratorOrder::Title => CrateOrder::Title,
    };
    curators::curator_rows(&route, &links, order, reversed)
        .into_iter()
        .map(|row| CuratorRow {
            feed_guid: row.feed_guid,
            title: row.title,
            roles: roles_of(&row.roles),
            label: row.label.into(),
            count: row.count,
            count_text: row.count_text,
            newest_playlist_at: row.newest_playlist_at,
        })
        .collect()
}

/// How a credit matches the names of a feed (musicindex ADR 0067 item 80).
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum PublisherCreditMatch {
    /// The credit is a name of the feed.
    Same,
    /// The credit holds a name of the feed as full words.
    With,
}

/// Gives how a credit matches the title of a feed and its own `itunes:author`.
/// `None` is no match.
#[uniffi::export]
#[must_use]
#[allow(
    clippy::needless_pass_by_value,
    reason = "UniFFI gives each argument that is not a text by value"
)]
pub fn publisher_credit_match(
    credit: &str,
    title: &str,
    release_artist: Option<String>,
    release_artist_source: Option<String>,
) -> Option<PublisherCreditMatch> {
    let names = names::publisher_names(
        title,
        release_artist.as_deref(),
        release_artist_source.as_deref(),
    );
    names::credit_match(credit, &names).map(|found| match found {
        names::CreditMatch::Same => PublisherCreditMatch::Same,
        names::CreditMatch::With => PublisherCreditMatch::With,
    })
}

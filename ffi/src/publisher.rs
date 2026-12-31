//! The publisher subject: the crate `musicindex-publisher` (musicindex ADR 0057
//! R-SITE-15, ADR 0067 items 79 and 80, and ADR 0119 R-CURATOR-7 to
//! R-CURATOR-9), and the row text of ADR 0122 R-CLIENT-2 item 4.
//!
//! Each type copies a crate type, because UniFFI cannot export a type of a
//! different crate. Each function calls the crate, so the rules have one copy.

use musicindex_language::Language;
use musicindex_publisher::curators::{
    self, CuratorOrder as CrateOrder, CuratorRouteRow, PlaylistLink as CrateLink,
};
use musicindex_publisher::kind::{self, ArtistGroup, ArtistRowKind, Kind, PublisherRow};
use musicindex_publisher::link_state as links;
use musicindex_publisher::names;
use musicindex_publisher::roles::{self, KnownRole};
use musicindex_publisher::row_text::{self, RowDot, SearchEntity, SearchRow};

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
    /// The count of the one-way release links. `None` is a node that does not
    /// give the field.
    #[uniffi(default = None)]
    pub one_way_link_count: Option<i64>,
    /// The role tokens of the confirmed links.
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
            one_way_link_count: facts.one_way_link_count,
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
    /// The other agreed roles, in lowercase and in alphabetical sequence.
    pub other_roles: Vec<String>,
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
        other_roles: found.other_roles,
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
    /// The first known role, if the label has one.
    pub role: Option<PublisherRole>,
    /// The color of the dot.
    pub dot: RowDotColor,
}

impl From<roles::RoleLabel> for PublisherRoleLabel {
    fn from(label: roles::RoleLabel) -> Self {
        Self {
            text: label.text,
            role: label.role.map(PublisherRole::from),
            dot: label.dot.into(),
        }
    }
}

/// Gives the label and dot from a list of agreed role tokens.
#[uniffi::export]
#[must_use]
#[allow(
    clippy::needless_pass_by_value,
    reason = "UniFFI gives each argument that is not a text by value"
)]
pub fn publisher_role_label(roles: Vec<String>, language: String) -> PublisherRoleLabel {
    roles::agreed_values_label(&roles, Language::from_tag(&language)).into()
}

/// One row of the route `playlist-publishers`.
#[derive(Clone, Debug, Default, PartialEq, Eq, uniffi::Record)]
pub struct CuratorRouteItem {
    /// The GUID of the publisher feed.
    pub feed_guid: String,
    /// The title of the publisher feed.
    pub title: String,
    /// The role tokens of the confirmed release links of the feed.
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
    /// The normalized role value of the link.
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
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI passes the language by value."
)]
pub fn curator_rows(
    route: Vec<CuratorRouteItem>,
    links: Vec<CuratorPlaylistLink>,
    order: CuratorOrder,
    reversed: bool,
    language: String,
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
    curators::curator_rows(
        &route,
        &links,
        order,
        reversed,
        Language::from_tag(&language),
    )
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

/// One `music_to_publisher` row of `GET /v1/feeds/{guid}?include=publisher`.
#[derive(Clone, Debug, Default, PartialEq, Eq, uniffi::Record)]
pub struct ReleasePublisherLink {
    /// The GUID of the publisher feed.
    pub feed_guid: String,
    /// The title of the publisher feed. `None` is a feed that the node does
    /// not hold.
    pub remote_feed_title: Option<String>,
    /// The own `itunes:author` of the publisher feed.
    pub remote_release_artist: Option<String>,
    /// The source of `remote_release_artist`.
    pub remote_release_artist_source: Option<String>,
    /// `true` when the two feeds name each other.
    pub two_way_validated: bool,
    /// The role agreement of the link. `None` is a row with no field.
    pub role_agreement: Option<String>,
    /// The `rel` value of the publisher feed.
    pub publisher_rel: Option<String>,
    /// The `rel` value of the release.
    pub music_rel: Option<String>,
}

/// The artist row of a release (musicindex ADR 0057 R-ARTIST-2).
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum ReleaseArtistRow {
    /// The artist pages, stated and inferred, by feed GUID, in the sequence of
    /// the rows (R-ARTIST-2 items 1 and 3). The list has one or more items, and
    /// no item is the main artist (item 2).
    Publishers {
        /// The GUIDs of the artist feeds.
        feed_guids: Vec<String>,
    },
    /// The name level. `key` is the key of the `name` row of
    /// `GET /v1/artist-names`.
    Name {
        /// The sort key of the name.
        key: String,
        /// The artist text of the release.
        text: String,
    },
    /// No artist row. The app gives its own words.
    NoArtist,
}

/// Gives the artist row of a release from its artist text, the source of that
/// text and its `music_to_publisher` rows.
#[uniffi::export]
#[must_use]
#[allow(
    clippy::needless_pass_by_value,
    reason = "UniFFI gives each argument that is not a text by value"
)]
pub fn release_artist_row(
    release_artist: Option<String>,
    release_artist_source: Option<String>,
    links: Vec<ReleasePublisherLink>,
) -> ReleaseArtistRow {
    use musicindex_publisher::release_artist::{
        ReleaseArtist, ReleasePublisherRow, release_artist as artist_of,
    };
    let rows: Vec<ReleasePublisherRow> = links.into_iter().map(Into::into).collect();
    match artist_of(
        release_artist.as_deref(),
        release_artist_source.as_deref(),
        &rows,
    ) {
        ReleaseArtist::Publishers(feed_guids) => ReleaseArtistRow::Publishers { feed_guids },
        ReleaseArtist::Name { key, text } => ReleaseArtistRow::Name { key, text },
        ReleaseArtist::NoArtist => ReleaseArtistRow::NoArtist,
    }
}

/// The state of a link (musicindex ADR 0143 R-LINKSTATE-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum LinkState {
    /// The two sides name each other, and they give the same role.
    Confirmed,
    /// The two sides name each other. The role comes only from the release.
    RoleFromRelease,
    /// Only one side names the other.
    Claim,
    /// A name with no link to a feed.
    Name,
}

impl From<links::LinkState> for LinkState {
    fn from(value: links::LinkState) -> Self {
        match value {
            links::LinkState::Confirmed => Self::Confirmed,
            links::LinkState::RoleFromRelease => Self::RoleFromRelease,
            links::LinkState::Claim => Self::Claim,
            links::LinkState::Name => Self::Name,
        }
    }
}

impl From<LinkState> for links::LinkState {
    fn from(value: LinkState) -> Self {
        match value {
            LinkState::Confirmed => Self::Confirmed,
            LinkState::RoleFromRelease => Self::RoleFromRelease,
            LinkState::Claim => Self::Claim,
            LinkState::Name => Self::Name,
        }
    }
}

/// The marker of a link state (musicindex ADR 0143 R-LINKSTATE-3). The app draws
/// the dot in the entity color of the role.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum LinkMarker {
    /// A filled dot.
    Filled,
    /// A hollow dot.
    Hollow,
    /// A hollow dot, and the word "claim" in the muted text color.
    HollowWithClaim,
    /// No dot. The name has the text color.
    None,
}

impl From<links::LinkMarker> for LinkMarker {
    fn from(value: links::LinkMarker) -> Self {
        match value {
            links::LinkMarker::Filled => LinkMarker::Filled,
            links::LinkMarker::Hollow => LinkMarker::Hollow,
            links::LinkMarker::HollowWithClaim => LinkMarker::HollowWithClaim,
            links::LinkMarker::None => LinkMarker::None,
        }
    }
}

/// The words and the marker of a link state (musicindex ADR 0143 R-LINKSTATE-2
/// and R-LINKSTATE-3).
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LinkStateView {
    /// The label in a list that shows more than one state.
    pub label: String,
    /// The tooltip of the marker, and the accessibility hint on a phone.
    pub help_text: String,
    /// The marker.
    pub marker: LinkMarker,
    /// `true` when an entity page lists the work of the link in its works.
    pub on_entity_page: bool,
}

/// Gives the words and the marker of a link state.
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI passes the language by value."
)]
pub fn link_state_view(state: LinkState, language: String) -> LinkStateView {
    let language = Language::from_tag(&language);
    let state = links::LinkState::from(state);
    LinkStateView {
        label: state.label(language),
        help_text: state.help_text(language),
        marker: state.marker().into(),
        on_entity_page: state.on_entity_page(),
    }
}

/// Gives the row text of a role word and a link state, for example "Artist ·
/// claim" (musicindex ADR 0143 R-LINKSTATE-2 item 2).
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI passes the language by value."
)]
pub fn link_row_text(state: LinkState, role_word: &str, language: String) -> String {
    links::LinkState::from(state).row_text(role_word, Language::from_tag(&language))
}

/// Gives the state of a link. `None` as the link is a name with no feed. The
/// result `None` is a two-way link whose sides give different roles: it does not
/// count (musicindex ADR 0132 item 84).
#[uniffi::export]
#[must_use]
#[allow(
    clippy::needless_pass_by_value,
    reason = "UniFFI gives each argument that is not a text by value"
)]
pub fn link_state(link: Option<ReleasePublisherLink>) -> Option<LinkState> {
    let row = link.map(musicindex_publisher::release_artist::ReleasePublisherRow::from);
    links::link_state(row.as_ref()).map(Into::into)
}

/// What a tap on a link opens (musicindex ADR 0143 R-LINKSTATE-2 item 4).
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum LinkTap {
    /// The entity page of the feed.
    EntityPage {
        /// The GUID of the feed.
        feed_guid: String,
    },
    /// A search for the name.
    Search {
        /// The name to search for.
        name: String,
    },
}

/// Gives what a tap on a link opens. A name with no feed starts a search for
/// `name`.
#[uniffi::export]
#[must_use]
#[allow(
    clippy::needless_pass_by_value,
    reason = "UniFFI gives each argument that is not a text by value"
)]
pub fn link_tap(link: Option<ReleasePublisherLink>, name: &str) -> LinkTap {
    let row = link.map(musicindex_publisher::release_artist::ReleasePublisherRow::from);
    match links::link_tap(row.as_ref(), name) {
        links::LinkTap::EntityPage { feed_guid } => LinkTap::EntityPage { feed_guid },
        links::LinkTap::Search { name } => LinkTap::Search { name },
    }
}

/// The works of an entity page, by feed GUID (musicindex ADR 0143 R-LINKSTATE-1
/// item 2).
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct EntityPageWorks {
    /// The works of the confirmed links and of the links with the role from the
    /// release.
    pub listed: Vec<String>,
    /// The works of the claims, for the separate section with a note.
    pub claims: Vec<String>,
}

/// Divides the links of an entity page into its works and its claims. In each
/// link, `feed_guid` is the GUID of the work.
#[uniffi::export]
#[must_use]
pub fn entity_page_works(links: Vec<ReleasePublisherLink>) -> EntityPageWorks {
    let rows: Vec<musicindex_publisher::release_artist::ReleasePublisherRow> =
        links.into_iter().map(Into::into).collect();
    let works = links::entity_page_works(&rows);
    EntityPageWorks {
        listed: works.listed,
        claims: works.claims,
    }
}

/// The credit line of a row (musicindex ADR 0122 R-CLIENT-3).
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct RowCreditLine {
    /// The text of the line.
    pub text: String,
    /// `true` when the text is "Unknown artist". The app shows it in its muted
    /// color.
    pub fallback: bool,
}

impl From<row_text::CreditLine> for RowCreditLine {
    fn from(line: row_text::CreditLine) -> Self {
        Self {
            text: line.text,
            fallback: line.fallback,
        }
    }
}

/// Gives the credit line of a track row or an episode row. `medium` is the
/// medium of the feed. With the music words, the line is the track artist, else
/// "Unknown artist". For a feed that is not music, the line is the
/// `itunes:author` value, or no line.
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI gives an optional text by value"
)]
pub fn track_credit_line(
    medium: Option<String>,
    track_artist: Option<String>,
    language: String,
) -> Option<RowCreditLine> {
    row_text::track_credit_line(
        medium.as_deref(),
        track_artist.as_deref(),
        Language::from_tag(&language),
    )
    .map(Into::into)
}

/// Gives the credit line of a release row or a show row. `medium` is the medium
/// of the feed. With the music words, the line is the release artist, else
/// "Unknown artist". For a feed that is not music, the line is the
/// `itunes:author` value of the channel, or no line. A release artist with the
/// source `placeholder` is not a name.
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI gives an optional text by value"
)]
pub fn release_credit_line(
    medium: Option<String>,
    release_artist: Option<String>,
    release_artist_source: Option<String>,
    language: String,
) -> Option<RowCreditLine> {
    row_text::release_credit_line(
        medium.as_deref(),
        release_artist.as_deref(),
        release_artist_source.as_deref(),
        Language::from_tag(&language),
    )
    .map(Into::into)
}

/// Gives the type word of an item row: "Track" for a music feed, else
/// "Episode". `medium` is the medium of the feed.
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI gives an optional text by value"
)]
pub fn item_type_word(medium: Option<String>, language: String) -> String {
    row_text::item_type_word(medium.as_deref(), Language::from_tag(&language))
}

/// The entity type of a search row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SearchRowEntity {
    /// A feed row: a release or a playlist.
    Feed,
    /// A track row.
    Track,
    /// A publisher feed row.
    Publisher,
}

impl From<SearchEntity> for SearchRowEntity {
    fn from(entity: SearchEntity) -> Self {
        match entity {
            SearchEntity::Feed => Self::Feed,
            SearchEntity::Track => Self::Track,
            SearchEntity::Publisher => Self::Publisher,
        }
    }
}

/// The color of the dot of a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum RowDotColor {
    /// `feed`: a release or a publisher feed with no role.
    Feed,
    /// `playlist`.
    Playlist,
    /// `track`.
    Track,
    /// `artist`.
    Artist,
    /// `label`.
    Label,
    /// `hosting`.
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
    /// The muted text color for a label with only other agreed roles.
    Neutral,
}

impl From<RowDot> for RowDotColor {
    fn from(dot: RowDot) -> Self {
        match dot {
            RowDot::Feed => Self::Feed,
            RowDot::Neutral => Self::Neutral,
            RowDot::Playlist => Self::Playlist,
            RowDot::Track => Self::Track,
            RowDot::Role(role) => match role {
                KnownRole::Artist => Self::Artist,
                KnownRole::Label => Self::Label,
                KnownRole::Hosting => Self::Hosting,
                KnownRole::Curator => Self::Curator,
                KnownRole::Producer => Self::Producer,
                KnownRole::Host => Self::Host,
                KnownRole::Author => Self::Author,
                KnownRole::Network => Self::Network,
                KnownRole::Sponsor => Self::Sponsor,
            },
        }
    }
}

impl From<RowDotColor> for RowDot {
    fn from(color: RowDotColor) -> Self {
        match color {
            RowDotColor::Feed => RowDot::Feed,
            RowDotColor::Neutral => RowDot::Neutral,
            RowDotColor::Playlist => RowDot::Playlist,
            RowDotColor::Track => RowDot::Track,
            RowDotColor::Artist => Self::Role(KnownRole::Artist),
            RowDotColor::Label => Self::Role(KnownRole::Label),
            RowDotColor::Hosting => Self::Role(KnownRole::Hosting),
            RowDotColor::Curator => Self::Role(KnownRole::Curator),
            RowDotColor::Producer => Self::Role(KnownRole::Producer),
            RowDotColor::Host => Self::Role(KnownRole::Host),
            RowDotColor::Author => Self::Role(KnownRole::Author),
            RowDotColor::Network => Self::Role(KnownRole::Network),
            RowDotColor::Sponsor => Self::Role(KnownRole::Sponsor),
        }
    }
}

/// The facts of a search row that give its type word.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SearchRowFacts {
    /// The entity type of the row.
    pub entity: SearchRowEntity,
    /// The medium of a feed row: `medium`, else `raw_medium`. `None` or an empty
    /// text is `music`.
    pub medium: Option<String>,
    /// The release kind that the feed states.
    pub release_kind: Option<String>,
    /// The track count of a feed row (`episode_count`).
    pub episode_count: Option<i64>,
    /// The link facts of a publisher row. The function reads them only for a
    /// publisher row.
    pub publisher: PublisherFacts,
}

/// The type word and the dot of a search row.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SearchRowTypeWord {
    /// The type word. `None` is a row with no type word, and the app shows no
    /// other word in its place.
    pub word: Option<String>,
    /// The entity color of the dot.
    pub dot: RowDotColor,
    /// `true` when nothing confirms the role, so the dot is a ring.
    pub hollow: bool,
    /// The link state of a publisher row (musicindex ADR 0143). `None` on a
    /// release, a playlist and a track row, and on a publisher row with no link
    /// facts, or with no confirmed link and no one-way link. With a state,
    /// `word` is the row text of R-LINKSTATE-2 item 2. A claim has the word
    /// "Claim" (R-LINKSTATE-4 item 2).
    #[uniffi(default = None)]
    pub state: Option<LinkState>,
}

/// Gives the type word and the dot of a search row. The word comes from the
/// item, not from the search scope. `playlist_links` is `true` when the node
/// states the capability `playlist_links`.
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI passes the language by value."
)]
pub fn search_row_type_word(
    row: SearchRowFacts,
    playlist_links: bool,
    language: String,
) -> SearchRowTypeWord {
    let entity = match row.entity {
        SearchRowEntity::Feed => SearchEntity::Feed,
        SearchRowEntity::Track => SearchEntity::Track,
        SearchRowEntity::Publisher => SearchEntity::Publisher,
    };
    let found = row_text::search_row_type_word(
        &SearchRow {
            entity,
            medium: row.medium,
            release_kind: row.release_kind,
            episode_count: row.episode_count,
            publisher: row.publisher.into(),
        },
        playlist_links,
        Language::from_tag(&language),
    );
    SearchRowTypeWord {
        word: found.word,
        dot: found.dot.into(),
        hollow: found.hollow,
        state: found.state.map(Into::into),
    }
}

/// Gives the type word of a release: "Album", "EP" or "Single". A stated kind
/// wins, else the track count gives the kind. With no stated kind and no count,
/// the release has no type word. A search row, a release page and a Library
/// release use it. `medium` is the medium of the feed. A feed that is not music
/// gets "Show".
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI gives an optional text by value"
)]
pub fn release_type_word(
    medium: Option<String>,
    release_kind: Option<String>,
    track_count: Option<i64>,
    language: String,
) -> Option<String> {
    row_text::release_type_word(
        medium.as_deref(),
        release_kind.as_deref(),
        track_count,
        Language::from_tag(&language),
    )
}

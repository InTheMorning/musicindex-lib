//! The four states of a link and their words (musicindex ADR 0143).
//!
//! A link connects two feeds, for example a release and an artist page. Each side
//! is written in its own feed. The state comes from the index fields of the link:
//! `two_way_validated` and the role agreement of the two sides (Stophammer ADR
//! 0049 §6a). R-LINKSTATE-2 gives the label and the help text of each state, and
//! R-LINKSTATE-3 gives the marker. This module is the one place for these words.

use crate::kind::{ArtistGroup, Kind, PublisherKind};
use crate::release_artist::ReleasePublisherRow;
use musicindex_language::{Language, Message};

/// The state of a link (musicindex ADR 0143 R-LINKSTATE-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

/// The marker of a link state (musicindex ADR 0143 R-LINKSTATE-3). The app draws
/// the dot in the entity color of the role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

impl LinkState {
    /// The label of the state in a list that shows more than one state
    /// (R-LINKSTATE-2 item 1).
    #[must_use]
    pub fn label(self, language: Language) -> String {
        let message = match self {
            Self::Confirmed => Message::LinkLabelConfirmed,
            Self::RoleFromRelease => Message::LinkLabelRoleFromRelease,
            Self::Claim => Message::LinkLabelClaim,
            Self::Name => Message::LinkLabelName,
        };
        language.text(message, &[])
    }

    /// The help text: the tooltip of the marker on a pointer device, and the
    /// accessibility hint on a phone (R-LINKSTATE-2 item 3).
    #[must_use]
    pub fn help_text(self, language: Language) -> String {
        let message = match self {
            Self::Confirmed => Message::LinkHelpConfirmed,
            Self::RoleFromRelease => Message::LinkHelpRoleFromRelease,
            Self::Claim => Message::LinkHelpClaim,
            Self::Name => Message::LinkHelpName,
        };
        language.text(message, &[])
    }

    /// The marker of the state (R-LINKSTATE-3).
    #[must_use]
    pub const fn marker(self) -> LinkMarker {
        match self {
            Self::Confirmed => LinkMarker::Filled,
            Self::RoleFromRelease => LinkMarker::Hollow,
            Self::Claim => LinkMarker::HollowWithClaim,
            Self::Name => LinkMarker::None,
        }
    }

    /// `true` when an entity page lists the work of the link in its works
    /// (R-LINKSTATE-1 item 2). A claim shows in a separate section.
    #[must_use]
    pub const fn on_entity_page(self) -> bool {
        matches!(self, Self::Confirmed | Self::RoleFromRelease)
    }

    /// The row text of a role word and the state (R-LINKSTATE-2 item 2): the role
    /// word first, then the state in lower case when it is not `Confirmed`. Thus
    /// "Artist", "Artist · role from the release" and "Artist · claim".
    #[must_use]
    pub fn row_text(self, role_word: &str, language: Language) -> String {
        let message = match self {
            Self::RoleFromRelease => Message::LinkRowRoleFromRelease,
            Self::Claim => Message::LinkRowClaim,
            Self::Name => Message::LinkRowName,
            Self::Confirmed => return role_word.to_owned(),
        };
        let state = language.text(message, &[]);
        if role_word.is_empty() {
            state
        } else {
            format!("{role_word} · {state}")
        }
    }
}

/// What a tap on a link opens (R-LINKSTATE-2 item 4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkTap {
    /// The entity page of the feed.
    EntityPage {
        /// The GUID of the feed.
        feed_guid: String,
    },
    /// A search for the name. A name with no feed opens no entity page.
    Search {
        /// The name to search for.
        name: String,
    },
}

impl LinkState {
    /// The state of a publisher feed in a list row, from the link facts that
    /// also give its type word and its dot (musicindex ADR 0102 R-WORD-3).
    /// `two_way_link_count` counts no conflict (Stophammer ADR 0068 §1), so a
    /// feed with only conflicts has no confirmed link.
    ///
    /// - No confirmed link and one one-way link or more: `Claim`. The feed
    ///   names its works, but no work names it back.
    /// - No confirmed link and no one-way link, or a node that gives no
    ///   `one_way_link_count`: `None`. The word "claim" is false for a feed
    ///   with no link (api task 032, item 6).
    /// - A confirmed link with an agreed role: `Confirmed`.
    /// - A confirmed link with no agreed role, also an inferred artist:
    ///   `RoleFromRelease`.
    #[must_use]
    pub fn of_publisher(kind: &PublisherKind, one_way_link_count: Option<i64>) -> Option<Self> {
        if kind.kind == Kind::Unverified {
            one_way_link_count
                .is_some_and(|count| count > 0)
                .then_some(Self::Claim)
        } else if kind.roles.is_empty() && kind.other_roles.is_empty() {
            Some(Self::RoleFromRelease)
        } else {
            Some(Self::Confirmed)
        }
    }

    /// The state of a row of an artist list. It agrees with
    /// [`LinkState::of_publisher`]: a stated artist has the agreed role
    /// `artist`, and an inferred artist has no agreed role.
    #[must_use]
    pub const fn of_artist_group(group: ArtistGroup) -> Self {
        match group {
            ArtistGroup::Stated => Self::Confirmed,
            ArtistGroup::Inferred => Self::RoleFromRelease,
            ArtistGroup::Names => Self::Name,
        }
    }
}

impl ReleasePublisherRow {
    /// The state of the link (R-LINKSTATE-1 item 1). `None` is a two-way link
    /// whose two sides give different roles: it does not count (musicindex ADR
    /// 0132 item 84), and ADR 0143 gives it no state.
    #[must_use]
    pub fn link_state(&self) -> Option<LinkState> {
        if !self.two_way_validated {
            return Some(LinkState::Claim);
        }
        match self.agreement().as_str() {
            "both" => Some(LinkState::Confirmed),
            "conflict" => None,
            _ => Some(LinkState::RoleFromRelease),
        }
    }
}

/// Gives the state of a link. `None` as the link is a name with no feed, so the
/// state is `Name`. A link that does not count gives `None`.
#[must_use]
pub fn link_state(link: Option<&ReleasePublisherRow>) -> Option<LinkState> {
    link.map_or(Some(LinkState::Name), ReleasePublisherRow::link_state)
}

/// Gives what a tap on a link opens. A name with no feed starts a search for
/// `name` (R-LINKSTATE-2 item 4). Each other link opens the page of its feed.
#[must_use]
pub fn link_tap(link: Option<&ReleasePublisherRow>, name: &str) -> LinkTap {
    match link.filter(|row| !row.feed_guid.is_empty()) {
        Some(row) => LinkTap::EntityPage {
            feed_guid: row.feed_guid.clone(),
        },
        None => LinkTap::Search {
            name: name.to_owned(),
        },
    }
}

/// The works of an entity page, by feed GUID (R-LINKSTATE-1 item 2).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EntityPageWorks {
    /// The works of the links with the state `Confirmed` or `RoleFromRelease`,
    /// in the sequence of the rows.
    pub listed: Vec<String>,
    /// The works of the claims, for the separate section with a note.
    pub claims: Vec<String>,
}

/// Divides the links of an entity page into its works and its claims. Each row is
/// a link of the page feed, and `feed_guid` is the GUID of the work. A link that
/// does not count is in no list. A work is in a list one time.
#[must_use]
pub fn entity_page_works(rows: &[ReleasePublisherRow]) -> EntityPageWorks {
    let mut works = EntityPageWorks::default();
    for row in rows.iter().filter(|row| !row.feed_guid.is_empty()) {
        let list = match row.link_state() {
            Some(state) if state.on_entity_page() => &mut works.listed,
            Some(LinkState::Claim) => &mut works.claims,
            _ => continue,
        };
        if !list.contains(&row.feed_guid) {
            list.push(row.feed_guid.clone());
        }
    }
    works.claims.retain(|guid| !works.listed.contains(guid));
    works
}

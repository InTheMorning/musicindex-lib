//! The artist rows with public facts (Rainbrook ADR 0044).

use super::stored::same_key;
use super::{FollowKind, LibraryArtistInputs, LibraryView, ListSort};
use crate::MediumGroup;
use crate::row_lines::{RowItem, RowItemKind, RowLine, RowLineDot, RowList, row_lines};
use musicindex_language::Language;
use musicindex_publisher::kind::ArtistGroup;
use musicindex_publisher::link_state::LinkState;
use musicindex_publisher::release_artist::{ReleaseArtist, ReleasePublisherRow, release_artist};
use musicindex_publisher::roles::KnownRole;
use musicindex_publisher::row_text::{RowDot, artist_row_type_word, unknown_artist};
use serde::{Serialize, Serializer};

/// The kind of a Library artist row
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum LibraryArtistKind {
    /// An artist stated by public facts.
    Stated,
    /// An artist inferred from public facts.
    Inferred,
    /// An artist name.
    Names,
    /// A publisher without artist facts.
    Other,
    /// No artist is known.
    NoArtist,
}

/// The values for an artist route in the app
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum LibraryArtistRoute {
    /// An artist name route.
    Name { key: String, name: String },
    /// A publisher route.
    Publisher { feed_guid: String, name: String },
}

/// One Library artist and its Library item IDs
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LibraryArtistRow {
    /// The lines below the title.
    #[serde(skip)]
    pub lines: Vec<RowLine>,
    /// The item has the explicit mark.
    pub is_explicit: bool,
    /// The stable row ID.
    pub id: String,
    /// The display name.
    pub title: String,
    /// The image URL from the publisher facts.
    pub artwork_url: Option<String>,
    /// The cover image URLs of the publisher's releases.
    #[serde(default)]
    pub cover_image_urls: Vec<String>,
    /// The artist kind.
    pub kind: LibraryArtistKind,
    /// The type word of the kind: the row text of musicindex ADR 0143
    /// R-LINKSTATE-2 item 2, as on an artist browse row. `None` on a publisher
    /// with no artist facts and on a row with no artist.
    pub type_word: Option<String>,
    /// `true` when the dot is a ring. A row with the link state `Name` has no
    /// dot and no ring (musicindex ADR 0143 R-LINKSTATE-3).
    pub hollow: bool,
    /// The link state of the kind (musicindex ADR 0143 R-LINKSTATE-1).
    #[serde(serialize_with = "state_key")]
    pub link_state: Option<LinkState>,
    /// The route values, or no route for an unknown artist.
    pub route: Option<LibraryArtistRoute>,
    /// The newest date of the items of the artist.
    pub sort_date: Option<i64>,
    /// The feed GUIDs in Library sequence.
    pub feed_guids: Vec<String>,
    /// The release IDs in Library sequence.
    pub release_ids: Vec<String>,
    /// The single track IDs in Library sequence.
    pub single_track_ids: Vec<String>,
}
impl LibraryArtistInputs {
    fn artist(&self) -> ReleaseArtist {
        let links: Vec<_> = self
            .publishers
            .iter()
            .filter(|p| p.direction.as_deref() == Some("music_to_publisher"))
            .filter_map(|p| {
                Some(ReleasePublisherRow {
                    feed_guid: p.publisher_feed_guid.clone()?,
                    remote_feed_title: p.remote_feed_title.clone(),
                    remote_release_artist: p.remote_release_artist.clone(),
                    remote_release_artist_source: p.remote_release_artist_source.clone(),
                    two_way_validated: p.two_way_validated.unwrap_or(false),
                    role_agreement: p.role_agreement.clone(),
                    publisher_rel: p.publisher_rel.clone(),
                    music_rel: p.music_rel.clone(),
                })
            })
            .collect();
        release_artist(
            self.release_artist.as_deref(),
            self.release_artist_source.as_deref(),
            &links,
        )
    }
}
impl LibraryArtistRow {
    fn set_lines(&mut self, language: Language) {
        let facts = RowItem {
            dot: self.link_state.map(|_| RowLineDot {
                color: RowDot::Role(KnownRole::Artist),
                hollow: self.hollow,
            }),
            link_state: self.link_state,
            count: Some(self.feed_guids.len() as u64),
            ..RowItem::new(RowItemKind::Publisher)
        };
        self.lines = row_lines(RowList::LibraryArtists, &facts, language);
    }

    /// Sets the kind, and the type word, the dot and the link state of the kind.
    /// The values are those of an artist browse row of the same group
    /// (`artist_row_type_word`).
    fn set_kind(&mut self, kind: LibraryArtistKind, language: Language) {
        let group = match kind {
            LibraryArtistKind::Stated => Some(ArtistGroup::Stated),
            LibraryArtistKind::Inferred => Some(ArtistGroup::Inferred),
            LibraryArtistKind::Names => Some(ArtistGroup::Names),
            LibraryArtistKind::Other | LibraryArtistKind::NoArtist => None,
        };
        let word = group.map(|group| artist_row_type_word(group, language));
        self.kind = kind;
        self.hollow = word.as_ref().is_some_and(|word| word.hollow);
        self.link_state = word.as_ref().and_then(|word| word.state);
        self.type_word = word.and_then(|word| word.word);
    }
}
// The case files write a state as its snake case key.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    clippy::ref_option,
    reason = "serde gives the field by reference"
)]
fn state_key<S: Serializer>(state: &Option<LinkState>, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_some(&state.map(|state| match state {
        LinkState::Confirmed => "confirmed",
        LinkState::RoleFromRelease => "role_from_release",
        LinkState::Claim => "claim",
        LinkState::Name => "name",
    }))
}
fn row(
    id: String,
    title: String,
    kind: LibraryArtistKind,
    route: Option<LibraryArtistRoute>,
    language: Language,
) -> LibraryArtistRow {
    let mut row = LibraryArtistRow {
        lines: Vec::new(),
        is_explicit: false,
        id,
        title,
        kind,
        type_word: None,
        hollow: false,
        link_state: None,
        route,
        artwork_url: None,
        cover_image_urls: Vec::new(),
        sort_date: None,
        feed_guids: vec![],
        release_ids: vec![],
        single_track_ids: vec![],
    };
    row.set_kind(kind, language);
    row
}
fn add(
    rows: &mut Vec<LibraryArtistRow>,
    row: LibraryArtistRow,
    feed: Option<&str>,
    date: Option<i64>,
) {
    // Swift joins rows by canonical equivalence, so an NFC name and an NFD name give one row.
    let index = rows
        .iter()
        .position(|r| same_key(&r.id, &row.id))
        .unwrap_or_else(|| {
            rows.push(row);
            rows.len() - 1
        });
    let row = &mut rows[index];
    if let Some(feed) = feed
        && !row.feed_guids.iter().any(|guid| guid == feed)
    {
        row.feed_guids.push(feed.to_owned());
    }
    row.sort_date = row.sort_date.into_iter().chain(date).max();
}
#[derive(Clone, Copy)]
struct ArtistItem<'a> {
    guid: &'a str,
    name: &'a str,
    inputs: Option<&'a LibraryArtistInputs>,
    date: Option<i64>,
}

fn publisher_row(
    guid: &str,
    items: &[ArtistItem<'_>],
    follows: &[&super::Follow],
    data: Option<&super::remote::ArtistData>,
    language: Language,
) -> LibraryArtistRow {
    let fact = data.and_then(|d| d.publishers.iter().find(|p| p.feed_guid == guid));
    let title = fact
        .map(|f| f.title.clone())
        .or_else(|| {
            items
                .iter()
                .filter_map(|item| item.inputs)
                .flat_map(|i| &i.publishers)
                .find(|p| {
                    p.publisher_feed_guid.as_deref() == Some(guid) && p.remote_feed_title.is_some()
                })
                .and_then(|p| p.remote_feed_title.clone())
        })
        .or_else(|| {
            follows
                .iter()
                .find(|f| f.kind == FollowKind::ArtistPublisher && f.key == guid)
                .map(|f| f.name.clone())
        })
        .unwrap_or_else(|| guid.to_owned());
    let mut row = row(
        format!("publisher:{guid}"),
        title.clone(),
        LibraryArtistKind::Other,
        Some(LibraryArtistRoute::Publisher {
            feed_guid: guid.to_owned(),
            name: title,
        }),
        language,
    );
    if let Some(fact) = fact {
        use musicindex_publisher::kind::{ArtistGroup, ArtistRowKind, PublisherRow, artist_group};
        row.is_explicit = crate::list_filter::is_explicit(Some(fact.explicit), None);
        let facts = PublisherRow {
            title: fact.title.clone(),
            release_artist: fact.release_artist.clone(),
            release_artist_source: fact.release_artist_source.clone(),
            two_way_link_count: fact.two_way_link_count,
            two_way_playlist_link_count: fact.two_way_playlist_link_count,
            one_way_link_count: fact.one_way_link_count,
            agreed_roles: fact.agreed_roles.clone(),
            confirmed_release_artists: fact.confirmed_release_artists.clone(),
            first_named_count: fact.first_named_count,
        };
        let kind = match artist_group(
            ArtistRowKind::Publisher,
            &facts,
            data.is_some_and(|d| d.playlist_links),
        ) {
            Some(ArtistGroup::Stated) => LibraryArtistKind::Stated,
            Some(ArtistGroup::Inferred) => LibraryArtistKind::Inferred,
            Some(ArtistGroup::Names) => LibraryArtistKind::Names,
            None => LibraryArtistKind::Other,
        };
        row.set_kind(kind, language);
        row.artwork_url.clone_from(&fact.image_url);
        row.cover_image_urls = fact.cover_image_urls.clone().unwrap_or_default();
    }
    row
}
fn artist_items(view: &LibraryView) -> Vec<ArtistItem<'_>> {
    view.releases
        .iter()
        .filter(|r| !r.is_private() && r.group == MediumGroup::Music)
        .map(|r| ArtistItem {
            guid: &r.feed_guid,
            name: &r.artist,
            inputs: r.artist_inputs.as_ref(),
            date: r.release_date,
        })
        .chain(
            view.single_tracks
                .iter()
                .filter(|t| !t.is_private() && t.group == MediumGroup::Music)
                .map(|t| ArtistItem {
                    guid: &t.feed_guid,
                    name: &t.artist,
                    inputs: t.artist_inputs.as_ref(),
                    date: t.release_date,
                }),
        )
        .collect()
}

pub(super) fn rows(
    view: &LibraryView,
    sort: ListSort,
    data: Option<&super::remote::ArtistData>,
    language: Language,
) -> (Vec<LibraryArtistRow>, bool, Vec<String>) {
    let items = artist_items(view);
    let follows: Vec<_> = view
        .follows
        .iter()
        .filter(|f| matches!(f.kind, FollowKind::ArtistName | FollowKind::ArtistPublisher))
        .collect();
    let publisher = |guid: &str| publisher_row(guid, &items, &follows, data, language);
    let mut feeds: Vec<ArtistItem<'_>> = Vec::new();
    let mut missing = Vec::new();
    // Releases come first, so the first item supplies the stored name.
    for item in &items {
        if item.inputs.is_none() && !missing.iter().any(|guid| guid == item.guid) {
            missing.push(item.guid.to_owned());
        }
        if let Some(existing) = feeds.iter_mut().find(|feed| feed.guid == item.guid) {
            existing.inputs = existing.inputs.or(item.inputs);
            existing.date = existing.date.into_iter().chain(item.date).max();
        } else {
            feeds.push(*item);
        }
    }
    let mut rows = Vec::new();
    let mut needs = follows
        .iter()
        .any(|f| f.kind == FollowKind::ArtistPublisher);
    for ArtistItem {
        guid,
        name,
        inputs,
        date,
    } in feeds
    {
        let artist = inputs.map_or_else(
            || release_artist(Some(name), None, &[]),
            LibraryArtistInputs::artist,
        );
        match artist {
            ReleaseArtist::Publishers(guids) => {
                needs = true;
                for publisher_guid in guids {
                    add(&mut rows, publisher(&publisher_guid), Some(guid), date);
                }
            }
            ReleaseArtist::Name { key, text } => add(
                &mut rows,
                row(
                    format!("name:{key}"),
                    text.clone(),
                    LibraryArtistKind::Names,
                    Some(LibraryArtistRoute::Name { key, name: text }),
                    language,
                ),
                Some(guid),
                date,
            ),
            ReleaseArtist::NoArtist => add(
                &mut rows,
                row(
                    "noArtist".into(),
                    unknown_artist(language),
                    LibraryArtistKind::NoArtist,
                    None,
                    language,
                ),
                Some(guid),
                date,
            ),
        }
    }
    // Facts can be needed by an input that a preceding item of the same feed hides.
    needs |= items
        .iter()
        .filter_map(|item| item.inputs)
        .any(|i| matches!(i.artist(), ReleaseArtist::Publishers(_)));
    for follow in &follows {
        if follow.kind == FollowKind::ArtistPublisher {
            add(&mut rows, publisher(&follow.key), None, None);
        } else {
            add(
                &mut rows,
                row(
                    format!("name:{}", follow.key),
                    follow.name.clone(),
                    LibraryArtistKind::Names,
                    Some(LibraryArtistRoute::Name {
                        key: follow.key.clone(),
                        name: follow.name.clone(),
                    }),
                    language,
                ),
                None,
                None,
            );
        }
    }
    for row in &mut rows {
        row.set_lines(language);
    }
    let rows = sorted_rows(rows, view, sort);
    (rows, needs, missing)
}

fn sorted_rows(
    mut rows: Vec<LibraryArtistRow>,
    view: &LibraryView,
    sort: ListSort,
) -> Vec<LibraryArtistRow> {
    let mut unknown = Vec::new();
    rows.retain(|r| {
        if r.kind == LibraryArtistKind::NoArtist {
            unknown.push(r.clone());
            false
        } else {
            true
        }
    });
    let mut rows = sort.sorted(rows, |r| &r.title, |r| r.sort_date);
    rows.extend(unknown);
    for row in &mut rows {
        row.release_ids = view
            .releases
            .iter()
            .filter(|r| {
                !r.is_private()
                    && r.group == MediumGroup::Music
                    && row.feed_guids.contains(&r.feed_guid)
            })
            .map(|r| r.feed_guid.clone())
            .collect();
        row.single_track_ids = view
            .single_tracks
            .iter()
            .filter(|t| {
                !t.is_private()
                    && t.group == MediumGroup::Music
                    && row.feed_guids.contains(&t.feed_guid)
            })
            .map(|t| t.track_guid.clone())
            .collect();
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonically_equal_names_give_one_row() {
        let mut rows = Vec::new();
        for (key, feed) in [("caf\u{e9}", "r1"), ("cafe\u{301}", "r2")] {
            let id = format!("name:{key}");
            add(
                &mut rows,
                row(id, key.into(), LibraryArtistKind::Names, None, Language::En),
                Some(feed),
                None,
            );
        }
        assert_eq!(
            rows.len(),
            1,
            "an NFC name and an NFD name must give one artist row"
        );
        assert_eq!(rows[0].feed_guids, ["r1", "r2"]);
    }
}

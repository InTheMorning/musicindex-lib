//! The public follow rows (Rainbrook ADR 0044 items 5 to 14 and 36).

use super::remote::SavedRows;
use super::{Follow, FollowKind, ListSort};
use crate::generated::{FeedResponse, PlaylistPublisherRow};
use crate::list_filter::is_explicit;
use crate::row_lines::{RowItem, RowItemKind, RowLine, RowList, row_lines};
use crate::search_list::named_artist_line;
use musicindex_language::{Language, Message};
use musicindex_publisher::curators::{CuratorOrder, CuratorRouteRow, PlaylistLink, curator_rows};
use musicindex_publisher::row_text::RowDot;
use serde::Serialize;

/// The route values of a public follow row
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LibraryFollowRoute {
    /// The route kind.
    pub kind: FollowKind,
    /// The feed key.
    pub key: String,
    /// The saved route title.
    pub name: String,
}
/// The curator details, with the date for the app to format
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LibraryCuratorData {
    /// The known roles in their display sequence.
    pub roles: Vec<String>,
    /// The curator feed GUID.
    pub feed_guid: String,
    /// The curator title.
    pub title: String,
    /// The role label.
    pub label: String,
    /// The color token of the dot: the first known role, or `neutral` for a
    /// label with only other roles (musicindex ADR 0158 R-AGREED-2). `None`
    /// gives the feed ring.
    pub role: Option<String>,
    /// The playlist count.
    pub count: Option<i64>,
    /// The playlist count words.
    pub count_text: Option<String>,
    /// The newest playlist date in Unix seconds.
    pub newest_playlist_at: Option<i64>,
}
/// A followed curator, followed playlist or public playlist
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LibraryFollowRow {
    /// The lines below the title.
    #[serde(skip)]
    pub lines: Vec<RowLine>,
    /// The row has the explicit mark.
    pub is_explicit: bool,
    /// The stable row ID.
    pub id: String,
    /// The saved follow or public playlist identity.
    pub follow: Follow,
    /// The display title.
    pub title: String,
    /// The name for sorting.
    pub sort_name: String,
    /// The date for sorting, in Unix seconds.
    pub sort_date: Option<i64>,
    /// The curator details.
    pub curator: Option<LibraryCuratorData>,
    /// The note, if available.
    pub note: Option<String>,
    /// The artwork URL.
    pub artwork_url: Option<String>,
    /// The listener follows this row.
    pub is_followed: bool,
    /// The route values.
    pub route: LibraryFollowRoute,
}
fn row(follow: &Follow) -> LibraryFollowRow {
    LibraryFollowRow {
        lines: Vec::new(),
        is_explicit: false,
        id: format!(
            "{}:{}",
            match follow.kind {
                FollowKind::Curator => "curator",
                FollowKind::Playlist => "playlist",
                FollowKind::ArtistName => "artistName",
                FollowKind::ArtistPublisher => "artistPublisher",
                FollowKind::Release => "release",
            },
            follow.key
        ),
        title: follow.name.clone(),
        sort_name: follow.name.clone(),
        sort_date: None,
        curator: None,
        note: None,
        artwork_url: None,
        is_followed: true,
        route: LibraryFollowRoute {
            kind: follow.kind,
            key: follow.key.clone(),
            name: follow.name.clone(),
        },
        follow: follow.clone(),
    }
}
fn sorted(sort: ListSort, rows: Vec<LibraryFollowRow>) -> Vec<LibraryFollowRow> {
    sort.sorted(rows, |r| &r.sort_name, |r| r.sort_date)
}
pub(super) fn rows(
    follows: &[Follow],
    sort: ListSort,
    data: Option<&SavedRows>,
    public_playlists: &[FeedResponse],
    language: Language,
) -> Vec<LibraryFollowRow> {
    let curators: Vec<_> = follows
        .iter()
        .filter(|f| f.kind == FollowKind::Curator)
        .collect();
    let playlists: Vec<_> = follows
        .iter()
        .filter(|f| f.kind == FollowKind::Playlist)
        .collect();
    let route: Vec<_> = data
        .into_iter()
        .flat_map(|data| &data.curators)
        .filter(|c| curators.iter().any(|f| f.key == c.feed_guid))
        .collect();
    let loaded: Vec<_> = data
        .into_iter()
        .flat_map(|data| &data.playlists)
        .filter(|p| playlists.iter().any(|f| f.key == p.feed_guid))
        .collect();
    let details = curator_rows(
        &route
            .iter()
            .map(|c| CuratorRouteRow {
                feed_guid: c.feed_guid.clone(),
                title: c.title.clone(),
                agreed_roles: c.agreed_roles.clone(),
                two_way_playlist_link_count: c.two_way_playlist_link_count,
                newest_playlist_at: c.newest_playlist_at,
            })
            .collect::<Vec<_>>(),
        &loaded
            .iter()
            .filter_map(|p| p.confirmed_publisher.as_ref())
            .map(|p| PlaylistLink {
                feed_guid: p.feed_guid.clone(),
                role: p.role.clone(),
                role_agreement: p.role_agreement.clone(),
            })
            .collect::<Vec<_>>(),
        if matches!(sort, ListSort::AToZ | ListSort::ZToA) {
            CuratorOrder::Title
        } else {
            CuratorOrder::Newest
        },
        matches!(sort, ListSort::Oldest | ListSort::ZToA),
        language,
    );
    let mut rows = Vec::new();
    for detail in details {
        let Some(follow) = curators.iter().find(|f| f.key == detail.feed_guid) else {
            continue;
        };
        let facts = route
            .iter()
            .copied()
            .find(|c| c.feed_guid == detail.feed_guid);
        rows.push(curator_row(follow, detail, facts, language));
    }
    let plain = curators
        .iter()
        .filter(|f| !rows.iter().any(|r| r.follow.key == f.key))
        .map(|f| row(f))
        .collect();
    rows.extend(sorted(sort, plain));
    let hidden = |p: &FeedResponse| {
        p.confirmed_publisher
            .as_ref()
            .is_some_and(|p| curators.iter().any(|f| f.key == p.feed_guid))
    };
    rows.extend(sorted(
        sort,
        playlists
            .iter()
            .filter_map(|f| {
                let playlist = loaded.iter().copied().find(|p| p.feed_guid == f.key);
                if playlist.is_some_and(hidden) {
                    return None;
                }
                let mut item = row(f);
                if let Some(playlist) = playlist {
                    item.lines = playlist_lines(playlist, language);
                    item.artwork_url.clone_from(&playlist.image_url);
                    item.is_explicit = is_explicit(Some(playlist.explicit), None);
                    if playlist.unconfirmed_publisher.is_some() {
                        item.note = Some(language.text(Message::LinkRowClaim, &[]));
                    }
                }
                Some(item)
            })
            .collect(),
    ));
    rows.extend(public_playlist_rows(
        public_playlists,
        &playlists,
        &hidden,
        sort,
        language,
    ));
    rows
}

fn curator_row(
    follow: &Follow,
    detail: musicindex_publisher::curators::CuratorRow,
    curator: Option<&PlaylistPublisherRow>,
    language: Language,
) -> LibraryFollowRow {
    let mut item = row(follow);
    item.title.clone_from(&detail.title);
    item.sort_name.clone_from(&detail.title);
    if let Some(curator) = curator {
        item.artwork_url.clone_from(&curator.image_url);
        item.is_explicit = is_explicit(Some(curator.explicit), None);
    }
    let facts = RowItem {
        count: detail.count.and_then(|count| u64::try_from(count).ok()),
        date: detail.newest_playlist_at,
        ..RowItem::new(RowItemKind::Publisher)
    };
    item.lines = row_lines(RowList::LibraryCurators, &facts, language);
    item.curator = Some(detail.into());
    item
}

fn public_playlist_rows(
    rows: &[FeedResponse],
    playlists: &[&Follow],
    hidden: &impl Fn(&FeedResponse) -> bool,
    sort: ListSort,
    language: Language,
) -> Vec<LibraryFollowRow> {
    let mut seen = std::collections::HashSet::new();
    sorted(
        sort,
        rows.iter()
            .filter(|p| {
                !playlists.iter().any(|f| f.key == p.feed_guid)
                    && !hidden(p)
                    && seen.insert(&p.feed_guid)
            })
            .map(|p| {
                let mut item = row(&Follow {
                    kind: FollowKind::Playlist,
                    key: p.feed_guid.clone(),
                    name: p.title.clone(),
                });
                item.lines = playlist_lines(p, language);
                item.is_followed = false;
                item.is_explicit = is_explicit(Some(p.explicit), None);
                // A playlist row gets no "Unknown artist" fallback (musicindex
                // ADR 0122 R-CLIENT-3 item 2), and no empty note.
                item.note = named_artist_line(
                    p.release_artist.as_deref(),
                    p.release_artist_source.as_deref(),
                )
                .map(|line| line.text);
                item.artwork_url.clone_from(&p.image_url);
                item.sort_date = p.release_date;
                item
            })
            .collect(),
    )
}

fn playlist_lines(playlist: &FeedResponse, language: Language) -> Vec<RowLine> {
    let facts = RowItem {
        credit: named_artist_line(
            playlist.release_artist.as_deref(),
            playlist.release_artist_source.as_deref(),
        )
        .map(|line| line.text),
        ..RowItem::new(RowItemKind::Playlist)
    };
    row_lines(RowList::LibraryPublicPlaylists, &facts, language)
}

impl From<musicindex_publisher::curators::CuratorRow> for LibraryCuratorData {
    fn from(row: musicindex_publisher::curators::CuratorRow) -> Self {
        Self {
            roles: row.roles.iter().map(|r| r.word().to_owned()).collect(),
            feed_guid: row.feed_guid,
            title: row.title,
            label: row.label.text,
            role: (row.label.dot != RowDot::Feed).then(|| row.label.dot.token().to_owned()),
            count: row.count,
            count_text: row.count_text,
            newest_playlist_at: row.newest_playlist_at,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_agreed_studio_role_gives_a_neutral_library_dot() {
        let rows = curator_rows(
            &[CuratorRouteRow {
                feed_guid: "g".into(),
                agreed_roles: Some(vec!["studio".into()]),
                ..CuratorRouteRow::default()
            }],
            &[],
            CuratorOrder::Title,
            false,
            Language::En,
        );
        let curator = LibraryCuratorData::from(rows.into_iter().next().unwrap());
        assert_eq!(curator.label, "Studio");
        assert_eq!(curator.role.as_deref(), Some("neutral"));
    }
}

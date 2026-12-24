//! The curator rows of the Playlists browse (musicindex ADR 0119 R-CURATOR-7 to
//! R-CURATOR-9).
//!
//! The set of rows is the rows of the route `playlist-publishers`, one row for
//! each feed (R-CURATOR-7). A loaded playlist adds no row. It can only add the
//! role of its confirmed link (musicindex ADR 0081 R-CURATOR-3 items 2 and 5).

use musicindex_language::{Language, Message, Value};
use std::cmp::Ordering;

use musicindex_search::name_order::order_key;

use crate::roles::{KnownRole, RoleLabel, agreed_role_label, agreed_roles, normalized_role_values};

/// One row of the route `playlist-publishers`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CuratorRouteRow {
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

/// The confirmed link of one loaded playlist: its `confirmed_publisher`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlaylistLink {
    /// The GUID of the publisher feed that the link names.
    pub feed_guid: String,
    /// The normalized role value of the link.
    pub role: Option<String>,
    /// The role agreement of the link (Stophammer ADR 0049 §6a). Only `both`
    /// gives a role.
    pub role_agreement: Option<String>,
}

/// The sort of the curator rows (musicindex ADR 0119 R-CURATOR-9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CuratorOrder {
    /// Newest playlist first. A row with no date comes last in each direction.
    Newest,
    /// The titles of the feeds, from A to Z.
    Title,
}

/// One curator row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CuratorRow {
    /// The GUID of the publisher feed. The row opens its publisher page.
    pub feed_guid: String,
    /// The title of the publisher feed.
    pub title: String,
    /// The known roles of the row, in the sequence of [`KnownRole::ALL`].
    pub roles: Vec<KnownRole>,
    /// The role label and the role of the dot.
    pub label: RoleLabel,
    /// The count of the confirmed playlists. `None` is a count that the route
    /// does not give.
    pub count: Option<i64>,
    /// The count words, for example "4 playlists". `None` when `count` is
    /// `None`.
    pub count_text: Option<String>,
    /// The time of the newest playlist, in seconds. The app formats the date.
    pub newest_playlist_at: Option<i64>,
}

/// Gives the count words of a curator row (R-CURATOR-8 item 3): "1 playlist" or
/// "N playlists".
#[must_use]
pub fn playlist_count_text(count: i64, language: Language) -> String {
    language.text(Message::CountPlaylist, &[("count", Value::Count(count))])
}

/// Gives the curator rows in the sequence of the sort.
///
/// - Each route row with a feed GUID that is not blank gives one row. A second
///   route row with the same GUID gives no row.
/// - The roles join the agreed roles of the route row and the role of each link
///   in `links` that names the feed with the agreement `both`.
/// - [`CuratorOrder::Newest`] sorts by `newest_playlist_at`, newest first, then
///   by the GUID. `reversed` reverses only the rows with a date. The rows with no
///   date come last, sorted by the GUID.
/// - [`CuratorOrder::Title`] sorts by the order key of the title (Stophammer
///   ADR 0090 §2), then by the GUID. `reversed` reverses the full list.
#[must_use]
pub fn curator_rows(
    route: &[CuratorRouteRow],
    links: &[PlaylistLink],
    order: CuratorOrder,
    reversed: bool,
    language: Language,
) -> Vec<CuratorRow> {
    let mut rows: Vec<CuratorRow> = Vec::new();
    for item in route {
        if item.feed_guid.trim().is_empty()
            || rows.iter().any(|row| row.feed_guid == item.feed_guid)
        {
            continue;
        }
        let mut values = item.agreed_roles.clone().unwrap_or_default();
        values.extend(
            links
                .iter()
                .filter(|link| {
                    link.feed_guid == item.feed_guid
                        && link.role_agreement.as_deref() == Some("both")
                })
                .filter_map(|link| link.role.as_deref())
                .flat_map(normalized_role_values),
        );
        let (roles, other_roles) = agreed_roles(&values);
        rows.push(CuratorRow {
            feed_guid: item.feed_guid.clone(),
            title: item.title.clone(),
            label: agreed_role_label(&roles, &other_roles, language),
            roles,
            count: item.two_way_playlist_link_count,
            count_text: item
                .two_way_playlist_link_count
                .map(|count| playlist_count_text(count, language)),
            newest_playlist_at: item.newest_playlist_at,
        });
    }
    match order {
        CuratorOrder::Newest => {
            let (mut dated, mut undated): (Vec<_>, Vec<_>) = rows
                .into_iter()
                .partition(|row| row.newest_playlist_at.is_some());
            dated.sort_by(|a, b| {
                b.newest_playlist_at
                    .cmp(&a.newest_playlist_at)
                    .then_with(|| a.feed_guid.cmp(&b.feed_guid))
            });
            if reversed {
                dated.reverse();
            }
            undated.sort_by(|a, b| a.feed_guid.cmp(&b.feed_guid));
            dated.extend(undated);
            dated
        }
        CuratorOrder::Title => {
            rows.sort_by(compare_titles);
            if reversed {
                rows.reverse();
            }
            rows
        }
    }
}

fn compare_titles(a: &CuratorRow, b: &CuratorRow) -> Ordering {
    order_key(&a.title)
        .cmp(&order_key(&b.title))
        .then_with(|| a.feed_guid.cmp(&b.feed_guid))
}

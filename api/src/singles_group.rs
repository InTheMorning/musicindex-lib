//! Gives the groups and group pages of Browse Releases (musicindex ADR 0169).

use crate::row_lines::{RowItem, RowItemKind, RowLine, singles_group_row_lines};
use musicindex_language::{Language, Message, Value};
use musicindex_publisher::{
    names::PLACEHOLDER_SOURCE,
    release_artist::{ReleaseArtist, ReleasePublisherRow, release_artist},
};
use musicindex_search::{
    kind::ReleaseKind,
    name_order::sort_key,
    window_groups::{
        WindowEntry, WindowGroup, WindowGroups, WindowLength, WindowOptions, window_groups,
    },
};

use crate::{ListArrangement, ListRowFacts, ListSelections, PhoneList, list_arrangement};
use crate::{RecentFeedRow, RowTarget, generated::FeedResponse, recent_feeds::feed_kind};

/// An item in the Browse Releases list
#[derive(Clone, Debug, Eq, PartialEq)]
#[expect(
    clippy::large_enum_variant,
    reason = "The list API specifies a group value."
)]
pub enum RecentFeedItem {
    /// One release by its index in the list rows.
    Release { row: u32 },
    /// Two or more singles of one artist in one window.
    Singles { group: SinglesGroup },
}

/// The display data of a group of singles
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SinglesGroup {
    /// The lines below the title.
    pub lines: Vec<RowLine>,
    /// The group ID from the feed GUID of the anchor.
    pub id: String,
    /// The artist name to show.
    pub artist: String,
    /// The indexes in the list rows, with the newest single first.
    pub rows: Vec<u32>,
    /// The date of the newest single in Unix seconds.
    pub newest_date: i64,
    /// The date of the oldest single in Unix seconds.
    pub oldest_date: i64,
    /// This group can include more singles.
    pub open: bool,
    /// The count in the selected language.
    pub count_text: String,
    /// A maximum of four different cover URLs in the sequence of the singles.
    pub cover_image_urls: Vec<String>,
    /// The artist page or the search for the link to all singles.
    pub target: RowTarget,
}

/// A copy of the group page at the time it opens
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SinglesPage {
    /// The artist name to show.
    pub artist: String,
    /// The date of the newest single in Unix seconds.
    pub newest_date: i64,
    /// The date of the oldest single in Unix seconds.
    pub oldest_date: i64,
    /// The singles of the group, with the newest first.
    pub rows: Vec<RecentFeedRow>,
    /// The label of the play button.
    pub play_label: String,
    /// The label of the link to all singles.
    pub all_label: String,
    /// The artist page or the search for the link to all singles.
    pub all_target: RowTarget,
}

/// Gives the display sequence and controls of a group page
///
/// Use the display sequence for Play n Singles (musicindex ADR 0169 R-SINGLES-6 item 2).
///
/// # Panics
///
/// Panics if a source row index exceeds `u32::MAX`.
#[must_use]
pub fn singles_page_list(
    page: &SinglesPage,
    selections: &ListSelections,
    language: Language,
) -> ListArrangement {
    let rows: Vec<_> = page
        .rows
        .iter()
        .map(|row| ListRowFacts {
            name: row.title.clone(),
            date: row.newest_item_at,
        })
        .collect();
    list_arrangement(
        PhoneList::SinglesGroup,
        &rows,
        true,
        false,
        selections,
        language,
    )
}

/// A local day and its date texts from the app
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SpanDay {
    /// The local year.
    pub year: i32,
    /// The local month.
    pub month: u32,
    /// The local day of the month.
    pub day: u32,
    /// The text with the month and day.
    pub month_day_text: String,
    /// The text with the year, month and day.
    pub date_text: String,
}

/// Gives the date range from two local days
#[must_use]
pub fn singles_span_text(oldest: &SpanDay, newest: &SpanDay, language: Language) -> String {
    let (from, to) = if oldest.year != newest.year {
        (&oldest.date_text, &newest.date_text)
    } else if oldest.month == newest.month && oldest.day == newest.day {
        return newest.month_day_text.clone();
    } else {
        (&oldest.month_day_text, &newest.month_day_text)
    };
    language.text(
        Message::SinglesSpan,
        &[("from", Value::Text(from)), ("to", Value::Text(to))],
    )
}

/// Gives the group label for a screen reader
#[must_use]
pub fn singles_group_label(group: &SinglesGroup, dates: &str, language: Language) -> String {
    language.text(
        if group.open {
            Message::SinglesGroupOpenLabel
        } else {
            Message::SinglesGroupLabel
        },
        &[
            ("artist", Value::Text(&group.artist)),
            ("count", row_count(group.rows.len())),
            ("dates", Value::Text(dates)),
        ],
    )
}

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum ArtistKey {
    Feed(String),
    Name(String),
}

fn row_artist(row: &FeedResponse) -> ReleaseArtist {
    let publishers: Vec<_> = row
        .named_feeds
        .iter()
        .flatten()
        .map(|entry| {
            let role = entry
                .role
                .as_ref()
                .filter(|_| entry.role_agreement.as_deref() == Some("both"))
                // The node separates roles with commas. The last comma keeps the
                // words of one role together, because `rel_set` splits a value
                // without commas at spaces.
                .map(|role| format!("{role},"));
            ReleasePublisherRow {
                feed_guid: entry.publisher_feed_guid.clone(),
                remote_feed_title: entry.remote_feed_title.clone(),
                two_way_validated: entry.two_way_validated,
                role_agreement: entry.role_agreement.clone(),
                music_rel: role.clone(),
                publisher_rel: role,
                ..ReleasePublisherRow::default()
            }
        })
        .collect();
    release_artist(
        row.release_artist.as_deref(),
        row.release_artist_source.as_deref(),
        &publishers,
    )
}

fn artist_key(row: &FeedResponse) -> Option<ArtistKey> {
    match row_artist(row) {
        ReleaseArtist::Publishers(mut guids) if guids.len() == 1 => {
            guids.pop().map(ArtistKey::Feed)
        }
        ReleaseArtist::Publishers(_) => None,
        ReleaseArtist::Name { key, .. } => Some(ArtistKey::Name(key)),
        ReleaseArtist::NoArtist => row
            .release_artist
            .as_deref()
            .filter(|_| row.release_artist_source.as_deref() != Some(PLACEHOLDER_SOURCE))
            .map(sort_key)
            .filter(|key| !key.is_empty())
            .map(ArtistKey::Name),
    }
}

pub(crate) fn groups(
    rows: &[FeedResponse],
    ended: bool,
) -> (Vec<WindowEntry<ArtistKey>>, WindowGroups) {
    let entries: Vec<_> = rows
        .iter()
        .map(|row| {
            let kind = feed_kind(row, crate::MediumGroup::Music);
            WindowEntry {
                group_key: (kind == Some(ReleaseKind::Single))
                    .then(|| artist_key(row))
                    .flatten(),
                kind,
                date: row.newest_item_at,
                order_date: row.newest_item_at,
            }
        })
        .collect();
    let grouped = window_groups(
        &entries,
        WindowOptions {
            length: WindowLength::DEFAULT,
            newest_first: true,
            list_end: ended,
        },
    );
    (entries, grouped)
}

impl SinglesGroup {
    pub(crate) fn from_window(
        window: &WindowGroup,
        key: &ArtistKey,
        rows: &[FeedResponse],
        language: Language,
    ) -> Self {
        let anchor = &rows[window.anchor()];
        let credit = anchor.release_artist.as_deref().unwrap_or_default();
        let (artist, target) = match key {
            ArtistKey::Feed(feed_guid) => {
                let name = anchor
                    .named_feeds
                    .iter()
                    .flatten()
                    .filter(|entry| &entry.publisher_feed_guid == feed_guid)
                    .filter_map(|entry| entry.remote_feed_title.as_deref())
                    .find(|title| !title.trim().is_empty())
                    .unwrap_or(credit)
                    .to_owned();
                let target = RowTarget::ArtistPublisher {
                    feed_guid: feed_guid.clone(),
                    name: name.clone(),
                };
                (name, target)
            }
            ArtistKey::Name(artist_key) => {
                // The node gives a release on the page of a name only at the name
                // level. A search finds the other releases of the name.
                let on_name_page = window
                    .members
                    .iter()
                    .all(|&index| matches!(row_artist(&rows[index]), ReleaseArtist::Name { .. }));
                let target = if on_name_page {
                    RowTarget::ArtistName {
                        artist_key: artist_key.clone(),
                        name: credit.to_owned(),
                    }
                } else {
                    RowTarget::Search {
                        query: credit.to_owned(),
                    }
                };
                (credit.to_owned(), target)
            }
        };
        let mut cover_image_urls = Vec::new();
        for url in window
            .members
            .iter()
            .filter_map(|&index| rows[index].image_url.as_ref())
        {
            if !cover_image_urls.contains(url) {
                cover_image_urls.push(url.clone());
                if cover_image_urls.len() == 4 {
                    break;
                }
            }
        }
        let count = window.members.len() as u64;
        let facts = RowItem {
            count: Some(count),
            date: Some(window.anchor_date),
            oldest_date: Some(window.oldest_date),
            ..RowItem::new(RowItemKind::SinglesGroup)
        };
        Self {
            lines: singles_group_row_lines(&facts, window.open, language),
            id: format!("singles:{}", anchor.feed_guid),
            artist,
            rows: window.members.iter().copied().map(row_index).collect(),
            newest_date: window.anchor_date,
            oldest_date: window.oldest_date,
            open: window.open,
            count_text: singles_count_text(count, window.open, language),
            cover_image_urls,
            target,
        }
    }

    pub(crate) fn page(
        self,
        rows: Vec<RecentFeedRow>,
        all_count: Option<u32>,
        language: Language,
    ) -> SinglesPage {
        SinglesPage {
            artist: self.artist,
            newest_date: self.newest_date,
            oldest_date: self.oldest_date,
            play_label: language.text(Message::SinglesPlay, &[("count", row_count(rows.len()))]),
            all_label: match all_count {
                Some(count @ 2..) => language.text(
                    Message::SinglesAllCount,
                    &[("count", Value::Count(i64::from(count)))],
                ),
                _ => language.text(Message::SinglesAll, &[]),
            },
            all_target: self.target,
            rows,
        }
    }
}

pub(crate) fn row_index(index: usize) -> u32 {
    u32::try_from(index).expect("release row index fits in u32")
}

fn row_count(count: usize) -> Value<'static> {
    Value::Count(i64::from(row_index(count)))
}

pub(crate) fn singles_count_text(count: u64, open: bool, language: Language) -> String {
    let message = if open {
        Message::SinglesOpenCount
    } else {
        Message::SinglesCount
    };
    language.text(message, &[("count", Value::WideCount(i128::from(count)))])
}

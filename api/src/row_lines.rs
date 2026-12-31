//! The parts of a row line (musicindex ADR 0180 R-ROWTEXT-1)
//!
//! The app draws the dot and writes each value. It puts " · " between the parts.
//! The app does not add or remove parts. It keeps the sequence of the parts.

use musicindex_language::Language;
use musicindex_publisher::link_state::LinkState;
use musicindex_publisher::release_artist::ReleasePublisherRow;
use musicindex_publisher::roles::KnownRole;
use musicindex_publisher::row_text::{RowDot, release_type_word, work_type_word};
use musicindex_search::kind::ReleaseKind;

use crate::feed_page::FeedPageKind;
use crate::generated::PublisherResponse;
use crate::recent_feeds::FeedRowKind;

/// A line below the title of a row
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RowLine {
    /// The optional dot before the first part.
    pub dot: Option<RowLineDot>,
    /// The parts in display sequence.
    pub parts: Vec<RowPart>,
}

/// The dot of a row line
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RowLineDot {
    /// The color of the dot.
    pub color: RowDot,
    /// The app draws a hollow dot when this value is `true`.
    pub hollow: bool,
}

/// One value in a row line
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RowPart {
    /// The type of the item.
    Type {
        /// The type word in the language of the labels.
        word: String,
    },
    /// A date that the app writes in the language of the labels and in the reader's time zone.
    Date {
        /// The date in Unix seconds.
        unix_secs: i64,
        /// The part of the date to show.
        part: RowDatePart,
    },
    /// The label for the link's `LinkState`.
    State {
        /// The word in the language of the labels.
        word: String,
    },
}

/// The part of a date to show
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RowDatePart {
    /// The year only.
    Year,
    /// The day, short month name and year (musicindex ADR 0163 R-DATE-1 item 1).
    Day,
}

fn state_part(state: LinkState, first: bool, language: Language) -> Option<RowPart> {
    (state != LinkState::Confirmed).then(|| RowPart::State {
        word: if first {
            state.label(language)
        } else {
            state.row_text("", language)
        },
    })
}

/// Gives the row line of a work on an entity page
pub(crate) fn entity_work_line(
    page_kind: FeedPageKind,
    link: &PublisherResponse,
    row: &ReleasePublisherRow,
    state: LinkState,
    kind: Option<ReleaseKind>,
    language: Language,
) -> Option<RowLine> {
    let mut parts = Vec::new();
    let color = match page_kind {
        FeedPageKind::ArtistPublisher => {
            let medium = link.remote_feed_medium.as_deref();
            let word = match FeedRowKind::of(medium) {
                FeedRowKind::MusicRelease => kind.map(|kind| kind.label(language)),
                FeedRowKind::Podcast | FeedRowKind::Other => {
                    release_type_word(medium, None, link.remote_episode_count, language)
                }
                FeedRowKind::Playlist | FeedRowKind::Publisher => None,
            };
            parts.extend(word.map(|word| RowPart::Type { word }));
            parts.extend(link.newest_item_at.map(|unix_secs| RowPart::Date {
                unix_secs,
                part: RowDatePart::Year,
            }));
            RowDot::Feed
        }
        FeedPageKind::Curator if state != LinkState::Confirmed => {
            work_type_word(row, KnownRole::Curator, language)?.dot
        }
        FeedPageKind::Curator | FeedPageKind::Release | FeedPageKind::PublicPlaylist => {
            return None;
        }
    };
    parts.extend(state_part(state, parts.is_empty(), language));
    Some(RowLine {
        dot: Some(RowLineDot {
            color,
            hollow: state != LinkState::Confirmed,
        }),
        parts,
    })
}

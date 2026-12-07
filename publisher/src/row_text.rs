//! The credit line and the type word of a row (musicindex ADR 0122 R-CLIENT-2 item
//! 4, R-CLIENT-3 and R-CLIENT-4).
//!
//! The client apps call these functions, so a row shows the same text in each app
//! and on the site. The sources are `resultLines`, `artistText`, `releaseKind` and
//! `publisherRowKind` in `search.html` of the site. Where the site and ADR 0122 do
//! not agree, ADR 0122 decides.
//!
//! A text is empty only when it has no characters. A text of white space is not
//! empty, as on the site.

use musicindex_search::kind::ReleaseKind;

use crate::kind::{PublisherRow, publisher_kind};
use crate::roles::{FEED_WORD, KnownRole, role_label};

/// The credit line of a row with no artist (musicindex ADR 0122 R-CLIENT-3).
pub const UNKNOWN_ARTIST: &str = "Unknown artist";

/// The type word of a playlist feed (musicindex ADR 0080 R-WORD-1 item 3).
const PLAYLIST_WORD: &str = "Playlist";

/// The type word of a track row (musicindex ADR 0122 R-CLIENT-4 item 2).
const TRACK_WORD: &str = "Track";

/// The credit line of a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreditLine {
    /// The text of the line.
    pub text: String,
    /// `true` when the text is [`UNKNOWN_ARTIST`]. The app shows a fallback in
    /// its muted color (R-CLIENT-3 item 3).
    pub fallback: bool,
}

impl CreditLine {
    fn of(artist: Option<&str>) -> Self {
        match artist.filter(|artist| !artist.is_empty()) {
            Some(artist) => Self {
                text: artist.to_owned(),
                fallback: false,
            },
            None => Self {
                text: UNKNOWN_ARTIST.to_owned(),
                fallback: true,
            },
        }
    }
}

/// Gives the credit line of a track row: the track artist, else
/// [`UNKNOWN_ARTIST`]. The release artist is not a replacement (R-CLIENT-3 item 1).
#[must_use]
pub fn track_credit_line(track_artist: Option<&str>) -> CreditLine {
    CreditLine::of(track_artist)
}

/// Gives the credit line of a release row: the release artist, else
/// [`UNKNOWN_ARTIST`]. A release artist with the source `placeholder` is not a
/// name of the feed (R-CLIENT-3 item 2, musicindex ADR 0067 item 78).
#[must_use]
pub fn release_credit_line(
    release_artist: Option<&str>,
    release_artist_source: Option<&str>,
) -> CreditLine {
    CreditLine::of(release_artist.filter(|_| release_artist_source != Some("placeholder")))
}

/// The entity type of a search row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchEntity {
    /// A feed row: a release or a playlist.
    Feed,
    /// A track row.
    Track,
    /// A publisher feed row.
    Publisher,
}

/// The entity color of the dot of a row. Each value is a key of the `entity`
/// colors in `tokens/tokens.json` of musicindex-assets (musicindex ADR 0032
/// R-DOT-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowDot {
    /// A release, or a publisher feed with no known role.
    Feed,
    /// A playlist feed.
    Playlist,
    /// A track.
    Track,
    /// The color of a known role.
    Role(KnownRole),
}

impl RowDot {
    /// The key of the color in `tokens/tokens.json`, for example `feed` or
    /// `hosting`.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::Feed => "feed",
            Self::Playlist => "playlist",
            Self::Track => "track",
            Self::Role(role) => role.word(),
        }
    }
}

/// The facts of a search row that give its type word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchRow {
    /// The entity type of the row.
    pub entity: SearchEntity,
    /// The medium of a feed row: `medium`, else `raw_medium`. `None` or an empty
    /// text is `music`, as on the site.
    pub medium: Option<String>,
    /// The release kind that the feed states, for example `album` or `unknown`.
    pub release_kind: Option<String>,
    /// The track count of a feed row (`episode_count`).
    pub episode_count: Option<i64>,
    /// The link facts of a publisher row (Stophammer ADR 0076 §3). The function
    /// reads them only for a publisher row.
    pub publisher: PublisherRow,
}

/// The type word and the dot of a search row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeWord {
    /// The type word. `None` is a row with no type word: a music feed with no
    /// stated kind and no count (musicindex ADR 0080 R-WORD-1 item 7), or a feed
    /// with a medium that is not music. The app shows no other word in its place.
    pub word: Option<String>,
    /// The entity color of the dot.
    pub dot: RowDot,
    /// `true` when nothing confirms the role, so the dot is a ring (R-CLIENT-4
    /// item 4).
    pub hollow: bool,
}

impl TypeWord {
    fn filled(word: Option<&str>, dot: RowDot) -> Self {
        Self {
            word: word.map(str::to_owned),
            dot,
            hollow: false,
        }
    }

    fn hollow(word: &str, dot: RowDot) -> Self {
        Self {
            word: Some(word.to_owned()),
            dot,
            hollow: true,
        }
    }
}

/// Gives the type word and the dot of a search row. The word comes from the item,
/// not from the search scope (R-CLIENT-4 item 1). `playlist_links` is `true` when
/// the node states the capability `playlist_links`.
#[must_use]
pub fn search_row_type_word(row: &SearchRow, playlist_links: bool) -> TypeWord {
    match row.entity {
        SearchEntity::Feed => feed_type_word(row),
        SearchEntity::Track => TypeWord::filled(Some(TRACK_WORD), RowDot::Track),
        SearchEntity::Publisher => publisher_type_word(&row.publisher, playlist_links),
    }
}

/// The type label of a feed row (musicindex ADR 0080 R-WORD-1).
fn feed_type_word(row: &SearchRow) -> TypeWord {
    let medium = row
        .medium
        .as_deref()
        .filter(|medium| !medium.is_empty())
        .unwrap_or("music");
    if medium.eq_ignore_ascii_case("musicL") {
        return TypeWord::filled(Some(PLAYLIST_WORD), RowDot::Playlist);
    }
    if !medium.eq_ignore_ascii_case("music") {
        return TypeWord::filled(None, RowDot::Feed);
    }
    TypeWord::filled(
        release_type_word(row.release_kind.as_deref(), row.episode_count),
        RowDot::Feed,
    )
}

/// Gives the type word of a release: "Album", "EP" or "Single" (musicindex ADR
/// 0122 R-CLIENT-2, ADR 0080 R-WORD-1). A search row, a release page and a
/// Library release use it.
///
/// `release_kind` is the kind that the feed states. A stated kind wins. Else the
/// track count gives the kind (`ReleaseKind::resolve`). With no stated kind and
/// no count, the release has no type word. A count below zero is a count that no
/// kind holds, so it gives "Album".
#[must_use]
pub fn release_type_word(
    release_kind: Option<&str>,
    track_count: Option<i64>,
) -> Option<&'static str> {
    let of_one = ReleaseKind::resolve(release_kind, 1);
    // A stated kind gives the same kind for each count.
    let kind = if of_one == ReleaseKind::resolve(release_kind, 2) {
        Some(of_one)
    } else {
        track_count
            .map(|count| ReleaseKind::resolve(release_kind, usize::try_from(count).unwrap_or(0)))
    };
    kind.map(ReleaseKind::label)
}

/// The first word of the label of a publisher feed, from the kind of
/// [`publisher_kind`] (R-CLIENT-4 item 3, musicindex ADR 0102 R-WORD-3 and
/// R-WORD-7). An inferred artist keeps the word "Artist" with a ring (R-WORD-3
/// item 3). Each feed with no role has the word "Feed" with a ring (R-WORD-3 item
/// 5).
fn publisher_type_word(facts: &PublisherRow, playlist_links: bool) -> TypeWord {
    let Some(kind) = publisher_kind(facts, playlist_links) else {
        return TypeWord::hollow(FEED_WORD, RowDot::Feed);
    };
    if kind.inferred {
        return TypeWord::hollow(
            KnownRole::Artist.screen_word(),
            RowDot::Role(KnownRole::Artist),
        );
    }
    match role_label(&kind.roles).role {
        Some(role) => TypeWord::filled(Some(role.screen_word()), RowDot::Role(role)),
        None => TypeWord::hollow(FEED_WORD, RowDot::Feed),
    }
}

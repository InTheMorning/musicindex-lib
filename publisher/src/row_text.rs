//! The credit line and the type word of a row (musicindex ADR 0180 R-CLIENT-2 item
//! 4, R-CLIENT-3 and R-CLIENT-4).
//!
//! The functions of a Library row take the medium of the feed (musicindex ADR
//! 0124 R-PRIVATE-4 items 2 and 3). A feed with the medium `music` or `musicL`
//! uses the music words. A feed with each other medium uses the podcast words of
//! musicindex ADR 0087 R-WORD-11 item 3. No medium, or an empty medium, is the
//! music words (R-WORD-11 item 5).
//!
//! The client apps call these functions, so a row shows the same text in each app
//! and on the site. The sources are `resultLines`, `artistText`, `releaseKind` and
//! `publisherRowKind` in `search.html` of the site. Where the site and ADR 0180 do
//! not agree, ADR 0180 decides.
//!
//! A text is empty only when it has no characters. A text of white space is not
//! empty, as on the site.

use musicindex_language::{Language, Message, Value};
use musicindex_search::kind::ReleaseKind;

use crate::kind::{ArtistGroup, PublisherRow, publisher_kind};
use crate::link_state::LinkState;
use crate::release_artist::ReleasePublisherRow;
use crate::roles::{
    KnownRole, agreed_role_label, agreed_values_label, feed_word, known_roles, rel_set, role_label,
};

/// The credit line of a row with no artist (musicindex ADR 0180 R-CLIENT-3).
#[must_use]
pub fn unknown_artist(language: Language) -> String {
    language.text(Message::RowUnknownArtist, &[])
}

/// The type word of a playlist feed (musicindex ADR 0080 R-WORD-1 item 3).
#[must_use]
pub fn playlist_word(language: Language) -> String {
    language.text(Message::RowPlaylist, &[])
}

/// The "Track not indexed" row of the musicindex glossary
#[must_use]
pub fn track_not_indexed(language: Language) -> String {
    language.text(Message::RowTrackNotIndexed, &[])
}

/// The type word of a track row (musicindex ADR 0180 R-CLIENT-4 item 2).
#[must_use]
fn track_word(language: Language) -> String {
    language.text(Message::RowTrack, &[])
}

/// The type word of an artist name with no feed (musicindex ADR 0138 R-ARTIST-3
/// item 3).
#[must_use]
pub fn artist_name_word(language: Language) -> String {
    language.text(Message::RowArtistName, &[])
}

/// The word of a feed that is not music (musicindex ADR 0087 R-WORD-11 item 3).
#[must_use]
pub fn show_word(language: Language) -> String {
    language.text(Message::RowShow, &[])
}

/// The word of an item of a feed that is not music (musicindex ADR 0087
/// R-WORD-11 item 3).
#[must_use]
pub fn episode_word(language: Language) -> String {
    language.text(Message::RowEpisode, &[])
}

/// `true` when the feed uses the music words: the medium `music` or `musicL`,
/// no medium or an empty medium (musicindex ADR 0087 R-WORD-11 items 3 and 5).
#[must_use]
pub fn uses_music_words(medium: Option<&str>) -> bool {
    medium.map(str::trim).is_none_or(|medium| {
        medium.is_empty()
            || medium.eq_ignore_ascii_case("music")
            || medium.eq_ignore_ascii_case("musicL")
    })
}

/// The credit line of a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreditLine {
    /// The text of the line.
    pub text: String,
    /// `true` when the text is [`unknown_artist`]. The app shows a fallback in
    /// its muted color (R-CLIENT-3 item 3).
    pub fallback: bool,
}

impl CreditLine {
    /// Gives the `itunes:author` value of a podcast
    ///
    /// If the feed has no author, the result is `None` (ADR 0124 R-PRIVATE-4 item 3).
    fn of_author(author: Option<&str>) -> Option<Self> {
        author
            .filter(|author| !author.is_empty())
            .map(|author| Self {
                text: author.to_owned(),
                fallback: false,
            })
    }

    fn of(artist: Option<&str>, language: Language) -> Self {
        match artist.filter(|artist| !artist.is_empty()) {
            Some(artist) => Self {
                text: artist.to_owned(),
                fallback: false,
            },
            None => Self {
                text: unknown_artist(language),
                fallback: true,
            },
        }
    }
}

/// Gives the credit line of a track row or an episode row. `medium` is the
/// medium of the feed.
///
/// With the music words, the line is the track artist, else [`unknown_artist`].
/// The release artist is not a replacement (R-CLIENT-3 item 1). For a feed that
/// is not music, `track_artist` is the `itunes:author` of the item, and an item
/// with no author has no line (ADR 0124 R-PRIVATE-4 item 3).
#[must_use]
pub fn track_credit_line(
    medium: Option<&str>,
    track_artist: Option<&str>,
    language: Language,
) -> Option<CreditLine> {
    if uses_music_words(medium) {
        Some(CreditLine::of(track_artist, language))
    } else {
        CreditLine::of_author(track_artist)
    }
}

/// Gives the credit line of a release row or a show row. `medium` is the medium
/// of the feed.
///
/// With the music words, the line is the release artist, else
/// [`unknown_artist`]. A release artist with the source `placeholder` is not a
/// name of the feed (R-CLIENT-3 item 2, musicindex ADR 0067 item 78). For a feed
/// that is not music, `release_artist` is the `itunes:author` of the channel, and
/// a show with no author has no line. The source `placeholder` also gives no line.
/// This follows the episode row of ADR 0124 R-PRIVATE-4 item 3 (feed task 001).
#[must_use]
pub fn release_credit_line(
    medium: Option<&str>,
    release_artist: Option<&str>,
    release_artist_source: Option<&str>,
    language: Language,
) -> Option<CreditLine> {
    let artist = release_artist.filter(|_| release_artist_source != Some("placeholder"));
    if uses_music_words(medium) {
        Some(CreditLine::of(artist, language))
    } else {
        CreditLine::of_author(artist)
    }
}

/// Gives the type word of an item row: "Track" with the music words, else
/// "Episode" (musicindex ADR 0087 R-WORD-11 item 3, ADR 0124 R-PRIVATE-4).
/// `medium` is the medium of the feed.
#[must_use]
pub fn item_type_word(medium: Option<&str>, language: Language) -> String {
    if uses_music_words(medium) {
        track_word(language)
    } else {
        episode_word(language)
    }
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

/// The color of the dot of a row (musicindex ADR 0032 R-DOT-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowDot {
    /// A release or a publisher feed with no role.
    Feed,
    /// The muted text color for a label with only other agreed roles.
    Neutral,
    /// A playlist feed.
    Playlist,
    /// A track.
    Track,
    /// The color of a known role.
    Role(KnownRole),
}

impl RowDot {
    /// The color name. Entity colors use the keys in `tokens/tokens.json`.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::Feed => "feed",
            Self::Neutral => "neutral",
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
    /// The type word with no link state suffix.
    pub role_word: Option<String>,
    /// The entity color of the dot.
    pub dot: RowDot,
    /// `true` when nothing confirms the role, so the dot is a ring (R-CLIENT-4
    /// item 4).
    pub hollow: bool,
    /// The link state of a row that names a person or a page (musicindex ADR
    /// 0143 R-LINKSTATE-1). `None` on a release, a playlist and a track row, and
    /// on a publisher row with no link facts, or with no confirmed link and no
    /// one-way link. With a state, `word` is the row text of R-LINKSTATE-2 item 2.
    /// A claim has the word "Claim" (R-LINKSTATE-4 item 2).
    pub state: Option<LinkState>,
}

impl TypeWord {
    fn filled(word: Option<String>, dot: RowDot) -> Self {
        Self {
            role_word: word.clone(),
            word,
            dot,
            hollow: false,
            state: None,
        }
    }

    fn hollow(word: String, dot: RowDot) -> Self {
        Self {
            role_word: Some(word.clone()),
            word: Some(word),
            dot,
            hollow: true,
            state: None,
        }
    }

    /// A row with a link state. The word is the row text of the role word and
    /// the state. The dot is filled only for `Confirmed` (R-LINKSTATE-3).
    fn linked(role_word: &str, dot: RowDot, state: LinkState, language: Language) -> Self {
        Self {
            role_word: Some(role_word.to_owned()),
            word: Some(state.row_text(role_word, language)),
            dot,
            hollow: state != LinkState::Confirmed,
            state: Some(state),
        }
    }
}

/// Gives the type word and the dot of a search row. The word comes from the item,
/// not from the search scope (R-CLIENT-4 item 1). `playlist_links` is `true` when
/// the node states the capability `playlist_links`.
#[must_use]
pub fn search_row_type_word(row: &SearchRow, playlist_links: bool, language: Language) -> TypeWord {
    match row.entity {
        SearchEntity::Feed => feed_type_word(row, language),
        SearchEntity::Track => TypeWord::filled(Some(track_word(language)), RowDot::Track),
        SearchEntity::Publisher => publisher_type_word(&row.publisher, playlist_links, language),
    }
}

/// The type label of a feed row (musicindex ADR 0080 R-WORD-1).
fn feed_type_word(row: &SearchRow, language: Language) -> TypeWord {
    let medium = row
        .medium
        .as_deref()
        .filter(|medium| !medium.is_empty())
        .unwrap_or("music");
    if medium.eq_ignore_ascii_case("musicL") {
        return TypeWord::filled(Some(playlist_word(language)), RowDot::Playlist);
    }
    if !medium.eq_ignore_ascii_case("music") {
        return TypeWord::filled(None, RowDot::Feed);
    }
    TypeWord::filled(
        release_type_word(
            Some(medium),
            row.release_kind.as_deref(),
            row.episode_count,
            language,
        ),
        RowDot::Feed,
    )
}

/// Gives the release type for a feed that uses music words.
#[must_use]
pub fn resolve_release_kind(
    medium: Option<&str>,
    release_kind: Option<&str>,
    track_count: Option<i64>,
) -> Option<ReleaseKind> {
    if uses_music_words(medium) {
        ReleaseKind::resolve_with_count(release_kind, track_count)
    } else {
        None
    }
}

/// Gives the type word of a release: "Album", "EP" or "Single" (musicindex ADR
/// 0180 R-CLIENT-2, ADR 0080 R-WORD-1). A search row, a release page and a
/// Library release use it. `medium` is the medium of the feed. A feed that is not
/// music gets [`show_word`] (ADR 0124 R-PRIVATE-4 item 3).
///
/// `release_kind` is the kind that the feed states. A stated kind wins. Else the
/// track count gives the kind (`ReleaseKind::resolve`). With no stated kind and
/// no count, the release has no type word. A count below zero is a count that no
/// kind holds, so it gives "Album".
#[must_use]
pub fn release_type_word(
    medium: Option<&str>,
    release_kind: Option<&str>,
    track_count: Option<i64>,
    language: Language,
) -> Option<String> {
    resolve_release_kind(medium, release_kind, track_count)
        .map(|kind| kind.label(language))
        .or_else(|| (!uses_music_words(medium)).then(|| show_word(language)))
}

/// Gives the label and dot of a publisher feed (musicindex ADR 0158 R-AGREED-2).
/// An inferred artist has the word "Artist" with a ring (ADR 0102 R-WORD-3 item 3).
///
/// A row with no link count, or with no confirmed link and no one-way link, has the word "Feed", a ring, and `None`
/// in `TypeWord::state`.
/// A claim has the word "Claim" (musicindex ADR 0143 R-LINKSTATE-4 item 2).
fn publisher_type_word(facts: &PublisherRow, playlist_links: bool, language: Language) -> TypeWord {
    let Some(kind) = publisher_kind(facts, playlist_links) else {
        return TypeWord::hollow(feed_word(language), RowDot::Feed);
    };
    let Some(state) = LinkState::of_publisher(&kind, facts.one_way_link_count) else {
        return TypeWord::hollow(feed_word(language), RowDot::Feed);
    };
    if state == LinkState::Claim {
        return TypeWord {
            state: Some(state),
            role_word: None,
            ..TypeWord::hollow(state.label(language), RowDot::Feed)
        };
    }
    if kind.inferred {
        return TypeWord::linked(
            &KnownRole::Artist.screen_word(language),
            RowDot::Role(KnownRole::Artist),
            state,
            language,
        );
    }
    let label = agreed_role_label(&kind.roles, &kind.other_roles, language);
    TypeWord::linked(&label.text, label.dot, state, language)
}

/// Gives the agreed role words of a publisher page (musicindex ADR 0158 R-AGREED-2)
///
/// With no agreed role on a confirmed link, the page uses `page_role`.
///
/// # Examples
///
/// ```
/// use musicindex_language::Language;
/// use musicindex_publisher::roles::KnownRole;
/// use musicindex_publisher::row_text::publisher_page_word;
/// assert_eq!(publisher_page_word(&[], KnownRole::Artist, Language::En), "Artist");
/// ```
#[must_use]
pub fn publisher_page_word(
    rows: &[ReleasePublisherRow],
    page_role: KnownRole,
    language: Language,
) -> String {
    let roles: Vec<_> = rows
        .iter()
        .filter(|row| row.link_state() == Some(LinkState::Confirmed))
        .flat_map(ReleasePublisherRow::agreed_roles)
        .collect();
    if roles.is_empty() {
        page_role.screen_word(language)
    } else {
        agreed_values_label(&roles, language).text
    }
}

/// Gives the type word and dot of a work on an entity page.
/// A confirmed link uses its agreed roles (musicindex ADR 0158 R-AGREED-2).
/// A link with the role from the release uses the known roles of the release.
/// If the label has no role, the word and dot use `page_role`.
/// A claim has the word "Claim" and a feed ring (ADR 0143 R-LINKSTATE-4 item 2).
/// A link that does not count gives `None` (musicindex ADR 0132 item 84).
#[must_use]
pub fn work_type_word(
    row: &ReleasePublisherRow,
    page_role: KnownRole,
    language: Language,
) -> Option<TypeWord> {
    let state = row.link_state()?;
    let label = match state {
        LinkState::Claim => {
            return Some(TypeWord {
                state: Some(state),
                role_word: None,
                ..TypeWord::hollow(state.label(language), RowDot::Feed)
            });
        }
        LinkState::Name => return None,
        LinkState::Confirmed => agreed_values_label(&row.agreed_roles(), language),
        LinkState::RoleFromRelease => {
            let roles = rel_set(row.music_rel.as_deref().unwrap_or_default());
            role_label(&known_roles(&roles), language)
        }
    };
    Some(if label.dot == RowDot::Feed {
        TypeWord::linked(
            &page_role.screen_word(language),
            RowDot::Role(page_role),
            state,
            language,
        )
    } else {
        TypeWord::linked(&label.text, label.dot, state, language)
    })
}

/// Gives the type word and the dot of a row of the Artists browse tab
/// (musicindex ADR 0138 R-ARTIST-3 item 3). Each dot has the artist color. Only a
/// stated artist has a filled dot, and an inferred artist has a ring. The state
/// is [`LinkState::of_artist_group`] (musicindex ADR 0143). A name has no dot
/// and no ring (R-LINKSTATE-3): `hollow` is `false`, and the app shows no dot
/// for the state `Name`. A name keeps the word "Artist name", because the row
/// text of a name is open for the operator (publisher task 005, choice 4).
#[must_use]
pub fn artist_row_type_word(group: ArtistGroup, language: Language) -> TypeWord {
    let dot = RowDot::Role(KnownRole::Artist);
    let state = LinkState::of_artist_group(group);
    match group {
        ArtistGroup::Stated | ArtistGroup::Inferred => TypeWord::linked(
            &KnownRole::Artist.screen_word(language),
            dot,
            state,
            language,
        ),
        ArtistGroup::Names => TypeWord {
            word: Some(artist_name_word(language)),
            role_word: None,
            dot,
            hollow: false,
            state: Some(state),
        },
    }
}

/// Gives the second line of an artist row: the type word and the number of
/// releases, for example "Artist · 3 releases" (musicindex ADR 0180 R-CLIENT-2).
/// With no count above 0, the line has only the type word.
#[must_use]
pub fn artist_row_line(type_word: &str, releases: Option<i64>, language: Language) -> String {
    match releases {
        Some(count) if count > 0 => {
            let count = language.text(Message::CountRelease, &[("count", Value::Count(count))]);
            format!("{type_word} · {count}")
        }
        _ => type_word.to_owned(),
    }
}

/// Gives the second line of a track row of the Tracks browse tab: the type word
/// and the credit line, for example "Track · Ada" (musicindex ADR 0180 R-CLIENT-2,
/// Rainbrook ADR 0050 item 16). `fallback` is `true` when the credit is
/// [`unknown_artist`].
#[must_use]
pub fn track_row_line(track_artist: Option<&str>, language: Language) -> CreditLine {
    let credit = CreditLine::of(track_artist, language);
    CreditLine {
        text: format!("{} · {}", track_word(language), credit.text),
        fallback: credit.fallback,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publisher_page_uses_only_confirmed_agreed_roles() {
        fn row(publisher: &str, music: &str, validated: bool) -> ReleasePublisherRow {
            ReleasePublisherRow {
                feed_guid: "g".to_owned(),
                two_way_validated: validated,
                publisher_rel: Some(publisher.to_owned()),
                music_rel: Some(music.to_owned()),
                ..ReleasePublisherRow::default()
            }
        }
        let cases = [
            (vec![row("label", "label", true)], "Label"),
            (
                vec![row("label, artist", "label, artist", true)],
                "Artist · Label",
            ),
            (
                vec![row("label", "label", true), row("artist", "artist", true)],
                "Artist · Label",
            ),
            (vec![row("studio", "studio", true)], "Studio"),
            (vec![row("label", "", true)], "Artist"),
            (vec![row("label", "artist", true)], "Artist"),
            (vec![row("label", "label", false)], "Artist"),
            (vec![], "Artist"),
        ];
        for (rows, expected) in cases {
            assert_eq!(
                publisher_page_word(&rows, KnownRole::Artist, Language::En),
                expected
            );
        }
    }

    #[test]
    fn a_confirmed_work_keeps_a_role_with_two_words() {
        let row = ReleasePublisherRow {
            feed_guid: "g".to_owned(),
            remote_feed_title: Some("A".to_owned()),
            two_way_validated: true,
            role_agreement: Some("both".to_owned()),
            publisher_rel: Some("record label, zine".to_owned()),
            music_rel: Some("record label, zine".to_owned()),
            ..ReleasePublisherRow::default()
        };
        let word = work_type_word(&row, KnownRole::Label, Language::En).expect("a confirmed link");
        assert_eq!(word.word.as_deref(), Some("Record label · Zine"));
        assert_eq!(word.dot, RowDot::Neutral);
    }
}

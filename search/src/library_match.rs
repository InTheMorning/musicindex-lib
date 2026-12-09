//! The match of a query to the local Library rows of a phone app (musicindex ADR
//! 0117 R-CORE-1, design B item P-9).
//!
//! Under the scope "All", Search shows the Library rows that match the query
//! before the Index rows. This module selects those rows. The app sorts and
//! groups them. The choices are in `docs/tasks/search-task-004.md`.
//!
//! The module has no I/O.

use crate::name_order::fold_marks;
use crate::query::{
    FieldValue, FieldValueState, QueryFieldName, QueryScope, QueryTerm, SearchQuery, TermKind,
};

/// One local Library row. The app gives the text values and an id that the
/// crate does not read.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LibraryItem {
    /// The id of the row in the app.
    pub id: String,
    /// The title of the track or of the release.
    pub title: String,
    /// The artist name.
    pub artist: String,
    /// The release title of a track. It is empty for a release.
    pub release_title: String,
    /// The host of the feed URL, when known.
    pub feed_host: Option<String>,
    /// The release kind, when known.
    pub kind: Option<crate::kind::ReleaseKind>,
    /// The release date in Unix seconds, when known.
    pub release_date: Option<i64>,
    /// The track duration in seconds, when known.
    pub duration_secs: Option<u32>,
}

/// The fields of one row in the fold of [`fold_marks`].
pub(crate) struct FoldedItem {
    title: String,
    artist: String,
    release_title: String,
}

impl FoldedItem {
    pub(crate) fn new(item: &LibraryItem) -> Self {
        Self {
            title: fold_marks(&item.title),
            artist: fold_marks(&item.artist),
            release_title: fold_marks(&item.release_title),
        }
    }

    /// The text that `release:` reads: the release title, or the title of a
    /// release.
    fn release(&self) -> &str {
        if self.release_title.is_empty() {
            &self.title
        } else {
            &self.release_title
        }
    }

    fn contains(&self, part: TermPart, needle: &str) -> bool {
        match part {
            TermPart::Any => {
                self.title.contains(needle)
                    || self.artist.contains(needle)
                    || self.release_title.contains(needle)
            }
            TermPart::Title => self.title.contains(needle),
            TermPart::Artist => self.artist.contains(needle),
            TermPart::Release => self.release().contains(needle),
        }
    }
}

/// The fields of a row that one term reads.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TermPart {
    /// A word or a phrase reads the title, the artist and the release title.
    Any,
    Title,
    Artist,
    Release,
}

/// One term that the match applies: the fields, the folded text and the `-`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct TextTerm {
    part: TermPart,
    needle: String,
    excluded: bool,
}

impl TextTerm {
    /// The text term of a query term. A word or a phrase with no alphanumeric
    /// character, a field that is not correct and each field other than
    /// `title:`, `artist:` and `release:` give `None`.
    pub(crate) fn of(term: &QueryTerm) -> Option<Self> {
        let (part, text) = match &term.kind {
            TermKind::Word(text) | TermKind::Phrase(text) => (TermPart::Any, text),
            TermKind::Field(field) => {
                let FieldValueState::Valid(FieldValue::Text(text)) = &field.value else {
                    return None;
                };
                let part = match field.name {
                    QueryFieldName::Title => TermPart::Title,
                    QueryFieldName::Artist => TermPart::Artist,
                    QueryFieldName::Release => TermPart::Release,
                    _ => return None,
                };
                (part, text)
            }
        };
        if !text.chars().any(char::is_alphanumeric) {
            return None;
        }
        let needle = fold_marks(text);
        (!needle.is_empty()).then_some(Self {
            part,
            needle,
            excluded: term.excluded,
        })
    }

    pub(crate) fn keeps(&self, item: &FoldedItem) -> bool {
        item.contains(self.part, &self.needle) != self.excluded
    }
}

/// The ids of the Library rows that match `query`, in the sequence of `items`.
///
/// 1. Each word and each phrase without `-` must be in the title, the artist or
///    the release title. The terms can be in different fields.
/// 2. Each word and each phrase with `-` removes each row that has it in one of
///    those fields.
/// 3. `title:`, `artist:` and `release:` read only their field. `release:` reads
///    the title of a row with no release title. With `-`, the field removes the
///    row.
/// 4. The compare ignores case and diacritics with the fold of
///    [`crate::name_order::order_key`] step 1, so "Beyonce" matches "Beyoncé".
///    A term matches a part of a word.
/// 5. A query that [`SearchQuery::has_runnable_content`] refuses gives no id,
///    for example an empty query or a query with only exclusions.
/// 6. The scopes [`QueryScope::IndexOnly`] and [`QueryScope::Conflict`] give no
///    id.
///
/// The function does not apply the other fields, for example `kind:`, `host:`
/// or `is:`. The app applies them with its own data.
#[must_use]
pub fn library_match<'a>(query: &SearchQuery, items: &'a [LibraryItem]) -> Vec<&'a str> {
    if !query.has_runnable_content()
        || matches!(query.scope(), QueryScope::IndexOnly | QueryScope::Conflict)
    {
        return Vec::new();
    }
    let terms: Vec<TextTerm> = query.terms().iter().filter_map(TextTerm::of).collect();
    items
        .iter()
        .filter(|item| {
            let folded = FoldedItem::new(item);
            terms.iter().all(|term| term.keeps(&folded))
        })
        .map(|item| item.id.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{LibraryItem, library_match};
    use crate::query::SearchQuery;

    fn item(id: &str, title: &str, artist: &str, release_title: &str) -> LibraryItem {
        LibraryItem {
            id: id.to_owned(),
            title: title.to_owned(),
            artist: artist.to_owned(),
            release_title: release_title.to_owned(),
            ..LibraryItem::default()
        }
    }

    #[test]
    fn a_row_with_the_term_in_two_fields_shows_one_time() {
        let items = [item("r", "Rain", "Late Rain", "")];
        assert_eq!(library_match(&SearchQuery::parse("rain"), &items), ["r"]);
    }

    #[test]
    fn the_fold_also_applies_to_the_term() {
        let items = [item("t", "Halo", "Beyonce", "")];
        assert_eq!(library_match(&SearchQuery::parse("BEYONCÉ"), &items), ["t"]);
    }
}

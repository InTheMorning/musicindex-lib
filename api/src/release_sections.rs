//! Gives the release sections of an artist page (musicindex ADR 0169 R-SINGLES-5).

use std::cmp::Reverse;

use musicindex_language::{Language, Message};
use musicindex_search::kind::ReleaseKind;

/// The type of a section on an artist page.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReleaseSectionKind {
    /// Albums, EPs and releases with no known type.
    AlbumsAndEps,
    /// Singles.
    Singles,
}

/// A section of releases that show on an artist page.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReleaseSection {
    /// The section type.
    pub kind: ReleaseSectionKind,
    /// The title in the selected language.
    pub title: String,
    /// The count of rows that show when the list is complete.
    pub count: Option<u32>,
    /// The indexes in the source list, with the newest row first.
    pub rows: Vec<u32>,
}

/// Gives sections for rows that show, in date sequence.
pub(crate) fn release_sections(
    rows: impl Iterator<Item = (Option<ReleaseKind>, Option<i64>)>,
    complete: bool,
    language: Language,
) -> Vec<ReleaseSection> {
    let mut albums = Vec::new();
    let mut singles = Vec::new();
    for (index, (kind, newest_item_at)) in rows.enumerate() {
        let section = if kind == Some(ReleaseKind::Single) {
            &mut singles
        } else {
            &mut albums
        };
        section.push((
            u32::try_from(index).expect("release row index fits in u32"),
            newest_item_at,
        ));
    }
    [
        (
            ReleaseSectionKind::AlbumsAndEps,
            Message::ReleaseSectionAlbums,
            albums,
        ),
        (
            ReleaseSectionKind::Singles,
            Message::ReleaseSectionSingles,
            singles,
        ),
    ]
    .into_iter()
    .filter(|(_, _, rows)| !rows.is_empty())
    .map(|(kind, title, mut rows)| {
        rows.sort_by_key(|&(_, date)| Reverse(date));
        ReleaseSection {
            kind,
            title: language.text(title, &[]),
            count: complete
                .then(|| u32::try_from(rows.len()).expect("release row count fits in u32")),
            rows: rows.into_iter().map(|(index, _)| index).collect(),
        }
    })
    .collect()
}

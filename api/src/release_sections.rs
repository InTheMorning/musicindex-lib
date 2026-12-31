//! Gives the release sections of an artist page (musicindex ADR 0169 R-SINGLES-5).

use musicindex_language::{Language, Message};
use musicindex_search::kind::ReleaseKind;

use crate::library::ListSort;
use crate::{ListLayout, ListMenu, ListRowFacts, ListSelections, PhoneList, list_arrangement};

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
    /// The indexes in the source list, in display sequence.
    pub rows: Vec<u32>,
    /// The current layout.
    pub layout: ListLayout,
    /// The section menu, if there is a choice.
    pub menu: Option<ListMenu>,
}

/// Gives the release sections and their display sequences
pub(crate) fn release_sections(
    rows: impl Iterator<Item = (Option<ReleaseKind>, ListRowFacts, bool)>,
    complete: bool,
    selections: &ListSelections,
    language: Language,
) -> Vec<ReleaseSection> {
    let mut albums = Vec::new();
    let mut singles = Vec::new();
    for (index, (kind, facts, page_order)) in rows.enumerate() {
        let section = if kind == Some(ReleaseKind::Single) {
            &mut singles
        } else {
            &mut albums
        };
        section.push((
            u32::try_from(index).expect("release row index fits in u32"),
            facts,
            page_order,
        ));
    }
    [
        (
            ReleaseSectionKind::AlbumsAndEps,
            PhoneList::AlbumsAndEps,
            Message::ReleaseSectionAlbums,
            albums,
        ),
        (
            ReleaseSectionKind::Singles,
            PhoneList::Singles,
            Message::ReleaseSectionSingles,
            singles,
        ),
    ]
    .into_iter()
    .filter(|(_, _, _, rows)| !rows.is_empty())
    .map(|(kind, list, title, mut rows)| {
        if !complete {
            rows = ListSort::Newest.sorted(rows, |row| &row.1.name, |row| row.1.date);
        }
        let page_order = rows.iter().all(|row| row.2);
        let (indexes, facts): (Vec<_>, Vec<_>) =
            rows.into_iter().map(|(i, facts, _)| (i, facts)).unzip();
        let arrangement =
            list_arrangement(list, &facts, complete, page_order, selections, language);
        ReleaseSection {
            kind,
            title: language.text(title, &[]),
            count: complete
                .then(|| u32::try_from(indexes.len()).expect("release row count fits in u32")),
            rows: arrangement
                .order
                .into_iter()
                .map(|index| indexes[index as usize])
                .collect(),
            layout: arrangement.layout,
            menu: arrangement.menu,
        }
    })
    .collect()
}

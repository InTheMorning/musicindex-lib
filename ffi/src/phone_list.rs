//! The binding types for the list controls (musicindex ADR 0180 R-CLIENT-6)

use musicindex_api as api;
use musicindex_language::Language;

use crate::{
    api::SinglesPage,
    library::{LibraryTrack, ListSort},
};

/// A phone list with its own saved selection
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum PhoneList {
    AlbumsAndEps,
    Singles,
    SinglesGroup,
    Episodes,
    BrowseReleases,
    BrowsePodcasts,
    BrowseArtists,
    BrowseBackstage,
}

impl From<PhoneList> for api::PhoneList {
    fn from(list: PhoneList) -> Self {
        match list {
            PhoneList::AlbumsAndEps => Self::AlbumsAndEps,
            PhoneList::Singles => Self::Singles,
            PhoneList::SinglesGroup => Self::SinglesGroup,
            PhoneList::Episodes => Self::Episodes,
            PhoneList::BrowseReleases => Self::BrowseReleases,
            PhoneList::BrowsePodcasts => Self::BrowsePodcasts,
            PhoneList::BrowseArtists => Self::BrowseArtists,
            PhoneList::BrowseBackstage => Self::BrowseBackstage,
        }
    }
}

/// The layout of a phone list
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum ListLayout {
    Rows,
    Tiles,
}

impl From<ListLayout> for api::ListLayout {
    fn from(layout: ListLayout) -> Self {
        match layout {
            ListLayout::Rows => Self::Rows,
            ListLayout::Tiles => Self::Tiles,
        }
    }
}

impl From<api::ListLayout> for ListLayout {
    fn from(layout: api::ListLayout) -> Self {
        match layout {
            api::ListLayout::Rows => Self::Rows,
            api::ListLayout::Tiles => Self::Tiles,
        }
    }
}

/// The saved selections of the phone lists
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct ListSelections {
    /// The JSON bytes of the saved selections.
    pub saved: Vec<u8>,
    /// The default layout that the app gives.
    pub browse_layout: ListLayout,
}

impl ListSelections {
    pub(crate) fn core(&self) -> api::ListSelections {
        api::ListSelections::read(Some(&self.saved), self.browse_layout.into())
    }
}

/// Reads saved selections with the app's default layout
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn read_list_selections(json: Option<Vec<u8>>, browse_layout: ListLayout) -> ListSelections {
    ListSelections {
        saved: api::ListSelections::read(json.as_deref(), browse_layout.into()).write(),
        browse_layout,
    }
}

#[uniffi::export]
impl ListSelections {
    /// Gives the bytes for the app to store
    #[must_use]
    pub fn write(&self) -> Vec<u8> {
        self.core().write()
    }

    /// Gives a copy of the selections with the new sort
    #[must_use]
    pub fn select_sort(&self, list: PhoneList, sort: ListSort) -> Self {
        let mut selections = self.core();
        selections.select_sort(list.into(), sort.into());
        Self {
            saved: selections.write(),
            browse_layout: self.browse_layout,
        }
    }

    /// Gives a copy of the selections with the new layout
    #[must_use]
    pub fn select_layout(&self, list: PhoneList, layout: ListLayout) -> Self {
        let mut selections = self.core();
        selections.select_layout(list.into(), layout.into());
        Self {
            saved: selections.write(),
            browse_layout: self.browse_layout,
        }
    }

    /// Gives the saved sort, or the default
    #[must_use]
    pub fn sort(&self, list: PhoneList) -> ListSort {
        self.core().sort(list.into()).into()
    }

    /// Gives the saved layout, or the default
    #[must_use]
    pub fn layout(&self, list: PhoneList) -> ListLayout {
        self.core().layout(list.into()).into()
    }
}

/// Gives the sorts in menu sequence
#[uniffi::export]
#[must_use]
pub fn phone_list_sorts(list: PhoneList, page_order: bool) -> Vec<ListSort> {
    api::PhoneList::from(list)
        .sorts(page_order)
        .iter()
        .copied()
        .map(Into::into)
        .collect()
}

/// Gives the layouts in menu sequence
#[uniffi::export]
#[must_use]
pub fn phone_list_layouts(list: PhoneList) -> Vec<ListLayout> {
    api::PhoneList::from(list)
        .layouts()
        .iter()
        .copied()
        .map(Into::into)
        .collect()
}

/// The facts that a row gives to a sort
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct ListRowFacts {
    pub name: String,
    pub date: Option<i64>,
}

/// A sort entry in the menu
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct SortEntry {
    pub sort: ListSort,
    pub label: String,
    pub checked: bool,
}

/// A layout entry in the menu
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct LayoutEntry {
    pub layout: ListLayout,
    pub label: String,
    pub checked: bool,
}

/// The groups and trigger text of a list menu
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct ListMenu {
    pub sort_title: String,
    pub sorts: Vec<SortEntry>,
    pub view_title: String,
    pub layouts: Vec<LayoutEntry>,
    pub sort_name: String,
    pub layout: ListLayout,
    pub accessible_name: String,
}

impl From<api::ListMenu> for ListMenu {
    fn from(menu: api::ListMenu) -> Self {
        Self {
            sort_title: menu.sort_title,
            sorts: menu
                .sorts
                .into_iter()
                .map(|entry| SortEntry {
                    sort: entry.sort.into(),
                    label: entry.label,
                    checked: entry.checked,
                })
                .collect(),
            view_title: menu.view_title,
            layouts: menu
                .layouts
                .into_iter()
                .map(|entry| LayoutEntry {
                    layout: entry.layout.into(),
                    label: entry.label,
                    checked: entry.checked,
                })
                .collect(),
            sort_name: menu.sort_name,
            layout: menu.layout.into(),
            accessible_name: menu.accessible_name,
        }
    }
}

/// The display sequence and controls of a list
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct ListArrangement {
    pub order: Vec<u32>,
    pub layout: ListLayout,
    pub menu: Option<ListMenu>,
}

impl From<api::ListArrangement> for ListArrangement {
    fn from(arrangement: api::ListArrangement) -> Self {
        Self {
            order: arrangement.order,
            layout: arrangement.layout.into(),
            menu: arrangement.menu.map(Into::into),
        }
    }
}

/// Gives the display sequence and controls for a list
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn list_arrangement(
    list: PhoneList,
    rows: Vec<ListRowFacts>,
    complete: bool,
    page_order: bool,
    selections: ListSelections,
    language: String,
) -> ListArrangement {
    let rows: Vec<_> = rows
        .into_iter()
        .map(|row| api::ListRowFacts {
            name: row.name,
            date: row.date,
        })
        .collect();
    api::list_arrangement(
        list.into(),
        &rows,
        complete,
        page_order,
        &selections.core(),
        Language::from_tag(&language),
    )
    .into()
}

/// Gives the display sequence for the group page and Play n Singles
#[uniffi::export]
#[must_use]
pub fn singles_page_list(
    page: SinglesPage,
    selections: ListSelections,
    language: String,
) -> ListArrangement {
    let rows = page
        .rows
        .into_iter()
        .map(|row| ListRowFacts {
            name: row.title,
            date: row.newest_item_at,
        })
        .collect();
    list_arrangement(
        PhoneList::SinglesGroup,
        rows,
        true,
        false,
        selections,
        language,
    )
}

/// Gives the arrangement for tracks from `LibraryModel::show_episodes`
#[uniffi::export]
#[must_use]
pub fn library_episodes_list(
    tracks: Vec<LibraryTrack>,
    selections: ListSelections,
    language: String,
) -> ListArrangement {
    let rows = tracks
        .into_iter()
        .map(|track| ListRowFacts {
            name: track.title,
            date: track.pub_date,
        })
        .collect();
    list_arrangement(PhoneList::Episodes, rows, true, false, selections, language)
}

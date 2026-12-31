//! List controls and saved selections for the phone apps (musicindex ADR 0180 R-CLIENT-6)
//!
//! The app stores the bytes from [`ListSelections::write`] and draws the groups in [`ListMenu`].
//! [`list_arrangement`] gives the display sequence as indexes into the source rows.
//! The app can keep the source sequence for actions that use it.

use std::collections::BTreeMap;

use musicindex_language::{Language, Message, Value};
use serde::{Deserialize, Serialize};

use crate::library::{LibraryTrack, ListSort};

/// A phone list with its own saved selection
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum PhoneList {
    /// The Albums and EPs section.
    AlbumsAndEps,
    /// The Singles section.
    Singles,
    /// The page of a group of singles.
    SinglesGroup,
    /// The episodes of a show page.
    Episodes,
    /// Browse Releases.
    BrowseReleases,
    /// Browse Podcasts.
    BrowsePodcasts,
    /// Browse Artists.
    BrowseArtists,
    /// Browse Backstage.
    BrowseBackstage,
}

impl PhoneList {
    /// Gives the sorts in menu sequence, with the default first
    #[must_use]
    pub fn sorts(self, page_order: bool) -> &'static [ListSort] {
        use ListSort::{AToZ, Newest, Oldest, PageOrder, PageOrderReversed, ZToA};

        match self {
            Self::Episodes => &[Newest, Oldest],
            Self::BrowseArtists | Self::BrowseBackstage => &[AToZ, ZToA, Newest, Oldest],
            Self::AlbumsAndEps | Self::Singles if page_order => {
                &[Newest, Oldest, AToZ, ZToA, PageOrder, PageOrderReversed]
            }
            Self::AlbumsAndEps
            | Self::Singles
            | Self::SinglesGroup
            | Self::BrowseReleases
            | Self::BrowsePodcasts => &[Newest, Oldest, AToZ, ZToA],
        }
    }

    /// Gives the layouts in menu sequence
    #[must_use]
    pub fn layouts(self) -> &'static [ListLayout] {
        match self {
            Self::Episodes => &[ListLayout::Rows],
            _ => &[ListLayout::Rows, ListLayout::Tiles],
        }
    }
}

/// The layout of a phone list
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum ListLayout {
    /// Show rows.
    #[default]
    Rows,
    /// Show tiles.
    Tiles,
}

impl ListLayout {
    fn message(self) -> Message {
        match self {
            Self::Rows => Message::ListRows,
            Self::Tiles => Message::ListTiles,
        }
    }
}

impl ListSort {
    fn message(self) -> Message {
        match self {
            Self::Newest => Message::ListNewest,
            Self::Oldest => Message::ListOldest,
            Self::AToZ => Message::ListAToZ,
            Self::ZToA => Message::ListZToA,
            Self::PageOrder => Message::ListPageOrder,
            Self::PageOrderReversed => Message::ListPageOrderReversed,
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
struct Selection {
    #[serde(skip_serializing_if = "Option::is_none")]
    sort: Option<ListSort>,
    #[serde(skip_serializing_if = "Option::is_none")]
    layout: Option<ListLayout>,
}

/// The saved selections and the layout that the app gives by default
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ListSelections {
    selected: BTreeMap<PhoneList, Selection>,
    browse_layout: ListLayout,
}

impl ListSelections {
    /// Reads saved selections with the app's default layout for Browse Releases and Podcasts
    ///
    /// Each unknown list, sort or layout has no effect on other selections.
    ///
    /// # Examples
    ///
    /// ```
    /// use musicindex_api::{ListLayout, ListSelections, PhoneList};
    ///
    /// let selections = ListSelections::read(None, ListLayout::Tiles);
    /// assert_eq!(selections.layout(PhoneList::BrowsePodcasts), ListLayout::Tiles);
    /// ```
    #[must_use]
    pub fn read(json: Option<&[u8]>, browse_layout: ListLayout) -> Self {
        let mut selections = Self {
            browse_layout,
            ..Self::default()
        };
        let saved: BTreeMap<String, serde_json::Value> = json
            .and_then(|bytes| serde_json::from_slice(bytes).ok())
            .unwrap_or_default();
        for (key, entry) in saved {
            let Ok(list) = serde_json::from_value(serde_json::Value::String(key)) else {
                continue;
            };
            if let Some(sort) = entry
                .get("sort")
                .and_then(|v| serde_json::from_value(v.clone()).ok())
            {
                selections.select_sort(list, sort);
            }
            if let Some(layout) = entry
                .get("layout")
                .and_then(|v| serde_json::from_value(v.clone()).ok())
            {
                selections.select_layout(list, layout);
            }
        }
        selections
    }

    /// Gives the JSON bytes for the app to store
    ///
    /// The bytes contain only explicit selections.
    ///
    /// # Panics
    ///
    /// Panics if JSON cannot serialize the enum names.
    #[must_use]
    pub fn write(&self) -> Vec<u8> {
        serde_json::to_vec(&self.selected).expect("list selections contain only enum names")
    }

    /// Saves a sort that the list can offer
    ///
    /// This includes Page Order for sections that can get that order from a publisher.
    pub fn select_sort(&mut self, list: PhoneList, sort: ListSort) {
        if list.sorts(true).contains(&sort) {
            self.selected.entry(list).or_default().sort = Some(sort);
        }
    }

    /// Saves a layout that the list can show
    pub fn select_layout(&mut self, list: PhoneList, layout: ListLayout) {
        if list.layouts().contains(&layout) {
            self.selected.entry(list).or_default().layout = Some(layout);
        }
    }

    /// Gives the saved sort, or the default
    #[must_use]
    pub fn sort(&self, list: PhoneList) -> ListSort {
        self.selected
            .get(&list)
            .and_then(|entry| entry.sort)
            .unwrap_or(list.sorts(false)[0])
    }

    pub(crate) fn available_sort(&self, list: PhoneList, sorts: &[ListSort]) -> ListSort {
        let saved = self.sort(list);
        if sorts.contains(&saved) {
            saved
        } else {
            list.sorts(false)[0]
        }
    }

    /// Gives the saved layout, or the default
    #[must_use]
    pub fn layout(&self, list: PhoneList) -> ListLayout {
        self.selected
            .get(&list)
            .and_then(|entry| entry.layout)
            .unwrap_or(match list {
                PhoneList::BrowseReleases | PhoneList::BrowsePodcasts => self.browse_layout,
                _ => ListLayout::Rows,
            })
    }
}

/// A sort entry in the menu
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SortEntry {
    /// The sort to select.
    pub sort: ListSort,
    /// The text of the entry.
    pub label: String,
    /// The entry has a check mark.
    pub checked: bool,
}

/// A layout entry in the menu
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LayoutEntry {
    /// The layout to select.
    pub layout: ListLayout,
    /// The text of the entry.
    pub label: String,
    /// The entry has a check mark.
    pub checked: bool,
}

/// The groups and trigger text of a list menu
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListMenu {
    /// The title of the Sort group.
    pub sort_title: String,
    /// The sort entries in menu sequence.
    pub sorts: Vec<SortEntry>,
    /// The title of the View group.
    pub view_title: String,
    /// The layout entries in menu sequence.
    pub layouts: Vec<LayoutEntry>,
    /// The name of the current sort.
    pub sort_name: String,
    /// The current layout.
    pub layout: ListLayout,
    /// The accessible name of the menu trigger.
    pub accessible_name: String,
}

/// The facts that a row gives to a sort
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListRowFacts {
    /// The name of the row.
    pub name: String,
    /// The date in Unix seconds, if known.
    pub date: Option<i64>,
}

/// The display sequence and controls of a list
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListArrangement {
    /// The indexes of the source rows, in display sequence.
    pub order: Vec<u32>,
    /// The current layout.
    pub layout: ListLayout,
    /// The menu, if there is a choice.
    pub menu: Option<ListMenu>,
}

/// Gives the display sequence and controls for a list
///
/// An incomplete list keeps its source sequence. Its View group can still show.
/// A saved sort that is unavailable stays saved. The list shows its default sort.
///
/// # Examples
///
/// ```
/// use musicindex_api::{ListSelections, PhoneList, list_arrangement};
/// use musicindex_language::Language;
///
/// let empty = list_arrangement(PhoneList::Episodes, &[], true, false,
///     &ListSelections::default(), Language::En);
/// assert!(empty.menu.is_none());
/// ```
///
/// # Panics
///
/// Panics if a source row index exceeds `u32::MAX`.
#[must_use]
pub fn list_arrangement(
    list: PhoneList,
    rows: &[ListRowFacts],
    complete: bool,
    page_order: bool,
    selections: &ListSelections,
    language: Language,
) -> ListArrangement {
    let sorts = list.sorts(page_order);
    let sort = if complete {
        selections.available_sort(list, sorts)
    } else {
        sorts[0]
    };
    let layout = selections.layout(list);
    let indexed: Vec<_> = rows.iter().enumerate().collect();
    let order = if complete {
        sort.sorted(indexed, |(_, row)| &row.name, |(_, row)| row.date)
    } else {
        indexed
    };
    let menu = (rows.len() >= 2)
        .then(|| {
            list_menu(
                if complete { sorts } else { &[] },
                list.layouts(),
                sort,
                layout,
                language,
            )
        })
        .flatten();
    ListArrangement {
        order: order
            .into_iter()
            .map(|(i, _)| u32::try_from(i).expect("row index fits in u32"))
            .collect(),
        layout,
        menu,
    }
}

pub(crate) fn list_menu(
    sorts: &[ListSort],
    layouts: &[ListLayout],
    sort: ListSort,
    layout: ListLayout,
    language: Language,
) -> Option<ListMenu> {
    let sort_name = language.text(sort.message(), &[]);
    let layout_name = language.text(layout.message(), &[]);
    let sort_text = ("sort", Value::Text(&sort_name));
    let layout_text = ("layout", Value::Text(&layout_name));
    let accessible_name = match (sorts.len() >= 2, layouts.len() >= 2) {
        (true, true) => language.text(Message::ListSortViewNow, &[sort_text, layout_text]),
        (true, false) => language.text(Message::ListSortNow, &[sort_text]),
        (false, true) => language.text(Message::ListViewNow, &[layout_text]),
        (false, false) => return None,
    };
    Some(ListMenu {
        sort_title: language.text(Message::ListSort, &[]),
        sorts: sorts
            .iter()
            .filter(|_| sorts.len() >= 2)
            .map(|&entry| SortEntry {
                sort: entry,
                label: language.text(entry.message(), &[]),
                checked: entry == sort,
            })
            .collect(),
        view_title: language.text(Message::ListView, &[]),
        layouts: layouts
            .iter()
            .filter(|_| layouts.len() >= 2)
            .map(|&entry| LayoutEntry {
                layout: entry,
                label: language.text(entry.message(), &[]),
                checked: entry == layout,
            })
            .collect(),
        sort_name,
        layout,
        accessible_name,
    })
}

/// Gives the arrangement for tracks from [`crate::LibraryModel::show_episodes`]
///
/// # Panics
///
/// Panics if a source row index exceeds `u32::MAX`.
#[must_use]
pub fn library_episodes_list(
    tracks: &[LibraryTrack],
    selections: &ListSelections,
    language: Language,
) -> ListArrangement {
    let rows: Vec<_> = tracks
        .iter()
        .map(|track| ListRowFacts {
            name: track.title.clone(),
            date: track.pub_date,
        })
        .collect();
    list_arrangement(
        PhoneList::Episodes,
        &rows,
        true,
        false,
        selections,
        language,
    )
}

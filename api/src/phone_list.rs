//! List controls and saved selections for the phone apps (musicindex ADR 0180 R-CLIENT-6 and ADR 0181)
//!
//! The app stores the bytes from [`ListSelections::write`] and draws the groups in [`ListMenu`].
//! [`list_arrangement`] gives the display sequence as indexes into the source rows.
//! The app can keep the source sequence for actions that use it.

use std::collections::BTreeMap;

use musicindex_language::{Language, Message, Value};
use serde::{Deserialize, Serialize};

use crate::library::{LibraryList, LibraryTrack, ListSort};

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
            Self::Relevance => Message::ListRelevance,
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

/// The groups and accessible name of a list menu
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListMenu {
    /// The groups in display sequence, with a separator between two groups.
    pub groups: Vec<ListMenuGroup>,
    /// An entry of Show that is not the default is active.
    pub filter_active: bool,
    /// The accessible name of the menu trigger.
    pub accessible_name: String,
}

/// One group of a list menu
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListMenuGroup {
    /// The heading. A group with no heading shows no check mark.
    pub title: Option<String>,
    /// The entries in display sequence.
    pub entries: Vec<ListMenuEntry>,
}

/// One entry of a list menu
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListMenuEntry {
    /// The choice to apply.
    pub choice: ListMenuChoice,
    /// The text of the entry.
    pub label: String,
    /// The entry has a check mark.
    pub checked: bool,
}

/// A choice in a list menu
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ListMenuChoice {
    /// Change the sort.
    Sort {
        /// The sort to apply.
        sort: ListSort,
    },
    /// Change the filter.
    Show {
        /// The filter to apply.
        show: ListShow,
    },
    /// Change the layout.
    View {
        /// The layout to apply.
        layout: ListLayout,
    },
    /// Shuffle Up Next.
    Shuffle,
    /// Clear Up Next.
    Clear,
    /// Start Select mode.
    Select,
}

/// The filter of a list. The first entry is the default.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ListShow {
    /// Show all releases.
    #[default]
    AllReleases,
    /// Show only downloaded releases.
    DownloadedOnly,
    /// Show only private feeds.
    PrivateFeedsOnly,
}

impl ListMenuChoice {
    fn message(self) -> Message {
        match self {
            Self::Sort { sort } => sort.message(),
            Self::Show {
                show: ListShow::AllReleases,
            } => Message::ListAllReleases,
            Self::Show {
                show: ListShow::DownloadedOnly,
            } => Message::ListDownloadedOnly,
            Self::Show {
                show: ListShow::PrivateFeedsOnly,
            } => Message::ListPrivateFeedsOnly,
            Self::View { layout } => layout.message(),
            Self::Shuffle => Message::ListShuffle,
            Self::Clear => Message::ListClear,
            Self::Select => Message::ListSelect,
        }
    }
}

/// The state of a Library list menu
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LibraryMenuState {
    /// The current sort.
    pub sort: ListSort,
    /// The current filter.
    pub show: ListShow,
    /// The current layout.
    pub layout: ListLayout,
    /// The number of rows that the list shows.
    pub row_count: u32,
    /// The number of shown rows that a person can select.
    pub selectable_count: u32,
    /// Select mode is active.
    pub selecting: bool,
}

/// Gives the Library list menu from the shown rows and the current selections
#[must_use]
pub fn library_list_menu(
    list: LibraryList,
    state: &LibraryMenuState,
    language: Language,
) -> Option<ListMenu> {
    let sorts = list.sorts();
    let sort = if sorts.contains(&state.sort) {
        state.sort
    } else {
        sorts[0]
    };
    let multiple_rows = state.row_count >= 2;
    let show = list == LibraryList::Releases
        && (state.row_count >= 1 || state.show != ListShow::AllReleases);
    build_menu(
        &MenuGroups {
            sort: multiple_rows.then_some((sorts.as_slice(), sort)),
            show: show.then_some(state.show),
            view: multiple_rows.then_some((&[ListLayout::Rows, ListLayout::Tiles], state.layout)),
            select: state.selectable_count > 0
                && !state.selecting
                && list != LibraryList::Playlists,
            ..MenuGroups::default()
        },
        language,
    )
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
    build_menu(
        &MenuGroups {
            sort: Some((sorts, sort)),
            view: Some((layouts, layout)),
            ..MenuGroups::default()
        },
        language,
    )
}

pub(crate) fn queue_list_menu(
    shuffle: bool,
    clear: bool,
    select: bool,
    language: Language,
) -> Option<ListMenu> {
    build_menu(
        &MenuGroups {
            shuffle,
            clear,
            select,
            ..MenuGroups::default()
        },
        language,
    )
}

#[derive(Default)]
struct MenuGroups<'a> {
    sort: Option<(&'a [ListSort], ListSort)>,
    show: Option<ListShow>,
    view: Option<(&'a [ListLayout], ListLayout)>,
    shuffle: bool,
    clear: bool,
    select: bool,
}

fn build_menu(available: &MenuGroups<'_>, language: Language) -> Option<ListMenu> {
    use ListMenuChoice::{Clear, Select, Show, Shuffle, Sort, View};

    let mut groups = Vec::new();
    let mut active_labels = Vec::new();
    let filter_active = available
        .show
        .is_some_and(|show| show != ListShow::AllReleases);
    let mut add_group =
        |title: Option<Message>, choices: Vec<ListMenuChoice>, current, announce| {
            if choices.is_empty() {
                return;
            }
            let entries = choices
                .into_iter()
                .map(|choice| {
                    let label = language.text(choice.message(), &[]);
                    let checked = current == Some(choice);
                    if checked && announce {
                        active_labels.push(label.clone());
                    }
                    ListMenuEntry {
                        choice,
                        label,
                        checked,
                    }
                })
                .collect();
            groups.push(ListMenuGroup {
                title: title.map(|message| language.text(message, &[])),
                entries,
            });
        };

    if let Some((sorts, sort)) = available.sort.filter(|(sorts, _)| sorts.len() >= 2) {
        add_group(
            Some(Message::ListSort),
            sorts.iter().map(|&sort| Sort { sort }).collect(),
            Some(Sort { sort }),
            true,
        );
    }
    if let Some(show) = available.show {
        add_group(
            Some(Message::ListShow),
            [
                ListShow::AllReleases,
                ListShow::DownloadedOnly,
                ListShow::PrivateFeedsOnly,
            ]
            .map(|show| Show { show })
            .to_vec(),
            Some(Show { show }),
            filter_active,
        );
    }
    if let Some((layouts, layout)) = available.view.filter(|(layouts, _)| layouts.len() >= 2) {
        add_group(
            Some(Message::ListView),
            layouts.iter().map(|&layout| View { layout }).collect(),
            Some(View { layout }),
            true,
        );
    }
    add_group(
        None,
        [
            available.shuffle.then_some(Shuffle),
            available.clear.then_some(Clear),
        ]
        .into_iter()
        .flatten()
        .collect(),
        None,
        false,
    );
    add_group(
        None,
        available.select.then_some(Select).into_iter().collect(),
        None,
        false,
    );

    if groups.is_empty() {
        return None;
    }
    let accessible_name = if active_labels.is_empty() {
        language.text(Message::ListOptions, &[])
    } else {
        language.text(
            Message::ListOptionsNow,
            &[("state", Value::Text(&active_labels.join(", ")))],
        )
    };
    Some(ListMenu {
        groups,
        filter_active,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accessible_name_includes_each_active_group_in_order() {
        let expected = [
            ("", ""),
            ("Newest", "Plus récents"),
            ("Downloaded only", "Téléchargées uniquement"),
            (
                "Newest, Downloaded only",
                "Plus récents, Téléchargées uniquement",
            ),
            ("Rows", "Lignes"),
            ("Newest, Rows", "Plus récents, Lignes"),
            ("Downloaded only, Rows", "Téléchargées uniquement, Lignes"),
            (
                "Newest, Downloaded only, Rows",
                "Plus récents, Téléchargées uniquement, Lignes",
            ),
        ];
        for (bits, (en, fr)) in expected.into_iter().enumerate() {
            for (language, base, prefix, state) in [
                (Language::En, "List Options", "List Options, now ", en),
                (
                    Language::Fr,
                    "Options de la liste",
                    "Options de la liste, actuellement ",
                    fr,
                ),
            ] {
                let menu = build_menu(
                    &MenuGroups {
                        sort: (bits & 1 != 0)
                            .then_some((&[ListSort::Newest, ListSort::Oldest], ListSort::Newest)),
                        show: (bits & 2 != 0).then_some(ListShow::DownloadedOnly),
                        view: (bits & 4 != 0)
                            .then_some((&[ListLayout::Rows, ListLayout::Tiles], ListLayout::Rows)),
                        select: true,
                        ..MenuGroups::default()
                    },
                    language,
                )
                .unwrap();
                let name = if state.is_empty() {
                    base.to_owned()
                } else {
                    format!("{prefix}{state}")
                };
                assert_eq!(menu.accessible_name, name);
            }
        }
    }
}

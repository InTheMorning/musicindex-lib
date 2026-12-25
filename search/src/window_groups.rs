//! Groups singles by date (musicindex ADR 0169 R-SINGLES-1 to R-SINGLES-3).
//!
//! The caller supplies the group key and the resolved release kind of each row.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use crate::kind::ReleaseKind;

const SECONDS_PER_DAY: i64 = 86_400;

/// The maximum number of extra pages for one page request
pub const EXTRA_PAGE_CAP: usize = 5;

/// The length of a window in days
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct WindowLength(u32);

impl WindowLength {
    /// The default length of 14 days
    pub const DEFAULT: Self = Self(14);
    /// The minimum length in days
    pub const MIN_DAYS: u32 = 1;
    /// The maximum length in days
    pub const MAX_DAYS: u32 = 60;

    /// Gives the window length when `days` is in the range from 1 to 60
    #[must_use]
    pub fn from_days(days: u32) -> Option<Self> {
        (Self::MIN_DAYS..=Self::MAX_DAYS)
            .contains(&days)
            .then_some(Self(days))
    }

    /// Gives the window length in days
    #[must_use]
    pub const fn days(self) -> u32 {
        self.0
    }
}

impl Default for WindowLength {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// One row of the list
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WindowEntry<K> {
    /// The group key from the caller
    pub group_key: Option<K>,
    /// The resolved release kind
    pub kind: Option<ReleaseKind>,
    /// The date of the group rule in Unix seconds
    ///
    /// For an index release it is `newest_item_at`, not `release_date` (R-SINGLES-1 item 5).
    pub date: Option<i64>,
    /// The date that sets the list sequence, in Unix seconds
    pub order_date: Option<i64>,
}

/// The window length and list options
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WindowOptions {
    /// The length of each window
    pub length: WindowLength,
    /// `true` when the list has the newest rows first
    pub newest_first: bool,
    /// `true` when the list has no more pages
    pub list_end: bool,
}

/// Two or more singles of one key in one window
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WindowGroup {
    /// The row positions by date, with the newest first
    pub members: Vec<usize>,
    /// The date of the anchor in Unix seconds
    pub anchor_date: i64,
    /// The date of the oldest member in Unix seconds
    pub oldest_date: i64,
    /// The start of the window in Unix seconds
    pub window_start: i64,
    /// `true` when the window is open
    pub open: bool,
}

impl WindowGroup {
    /// Gives the position of the anchor
    ///
    /// # Panics
    ///
    /// Panics if `members` is empty.
    #[must_use]
    pub fn anchor(&self) -> usize {
        self.members[0]
    }
}

/// One item in the list after grouping
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WindowItem {
    /// A row at its initial position
    Plain(usize),
    /// A group at the position of its anchor
    Group(WindowGroup),
}

/// The list after grouping
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WindowGroups {
    /// The items in the sequence of the list
    pub items: Vec<WindowItem>,
    /// `true` when the list has one or more open groups
    pub any_open: bool,
}

/// Groups the singles in `entries` by key and date
///
/// Equal dates keep the sequence of the list. Each group replaces its anchor row.
/// The other members give no item. A window with one Single gives a plain row.
///
/// At the end of the list, all groups are closed. When the newest rows come first, each group checks the order dates.
/// A missing order date or an order date before the start of the window closes the group.
#[must_use]
pub fn window_groups<K: Ord>(entries: &[WindowEntry<K>], options: WindowOptions) -> WindowGroups {
    let mut by_key: BTreeMap<&K, Vec<(i64, usize)>> = BTreeMap::new();
    for (position, entry) in entries.iter().enumerate() {
        if let (Some(key), Some(date)) = (&entry.group_key, entry.date)
            && entry.kind.is_some_and(ReleaseKind::is_single)
        {
            by_key.entry(key).or_default().push((date, position));
        }
    }

    // The minimum is `None` if a row has no order date.
    let oldest_order_date = entries.iter().map(|entry| entry.order_date).min().flatten();
    let length_seconds = i64::from(options.length.days()) * SECONDS_PER_DAY;
    let mut items: Vec<_> = (0..entries.len())
        .map(|position| Some(WindowItem::Plain(position)))
        .collect();
    let mut any_open = false;

    for mut dated in by_key.into_values() {
        dated.sort_unstable_by_key(|&(date, position)| (Reverse(date), position));
        let mut remaining = dated.as_slice();
        while let Some(&(anchor_date, anchor)) = remaining.first() {
            let window_start = anchor_date.saturating_sub(length_seconds);
            let count = remaining
                .iter()
                .take_while(|&&(date, _)| date >= window_start)
                .count();
            let (window, rest) = remaining.split_at(count);
            remaining = rest;
            if count < 2 {
                continue;
            }

            let open = !options.list_end
                && (!options.newest_first
                    || oldest_order_date.is_some_and(|date| date >= window_start));
            any_open |= open;
            for &(_, position) in &window[1..] {
                items[position] = None;
            }
            items[anchor] = Some(WindowItem::Group(WindowGroup {
                members: window.iter().map(|&(_, position)| position).collect(),
                anchor_date,
                oldest_date: window[count - 1].0,
                window_start,
                open,
            }));
        }
    }

    WindowGroups {
        items: items.into_iter().flatten().collect(),
        any_open,
    }
}

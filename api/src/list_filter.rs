//! The filter state of a catalog list (musicindex ADR 0128 R-QUERY-26).

use musicindex_language::Language;
use musicindex_search::note::exclusion_limit_title;
use musicindex_search::plan::IndexFilters;
use musicindex_search::request::index_filter_pairs;
use musicindex_search::saved_filter::{
    FilterFields, FilteredRequest, ListRoute, SavedFilter, apply_saved_filter,
    not_fully_filtered_note,
};

/// A saved filter and the fields of its node
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ListFilter {
    /// The parsed saved text.
    pub saved: SavedFilter,
    /// The supported parameters of the node.
    pub fields: FilterFields,
    /// The list shows explicit items.
    pub show_explicit: bool,
}

/// The applied filter state of a list
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum FilterState {
    #[default]
    /// The list has no saved filter.
    Off,
    /// Each saved field applies to the list.
    Full,
    /// Some saved fields do not apply to the list.
    Partial { missing: Vec<String> },
    /// No row can match the filters.
    NoRow,
    /// The merged request has more than ten exclusions.
    TooManyExclusions,
}
impl FilterState {
    pub(crate) fn unrequested(filter: Option<&ListFilter>) -> Self {
        if filter.is_some_and(|filter| !filter.saved.is_empty()) {
            Self::Full
        } else {
            Self::Off
        }
    }

    pub(crate) fn blocks(&self) -> bool {
        matches!(self, Self::NoRow | Self::TooManyExclusions)
    }
    /// Gives the worst state of `states`, for a screen that sends more than one
    /// catalog request (musicindex ADR 0128 R-QUERY-26 item 5). The sequence
    /// from the worst state is `NoRow`, `TooManyExclusions`, `Partial`, `Full`
    /// and `Off`. A `Partial` result holds each missing token of each `Partial`
    /// state, one time, so the note names each field that a request did not
    /// apply. No state gives `None`.
    #[must_use]
    pub fn worst(states: impl IntoIterator<Item = Self>) -> Option<Self> {
        let states: Vec<Self> = states.into_iter().collect();
        let worst = states.iter().max_by_key(|state| state.rank())?.clone();
        if !matches!(worst, Self::Partial { .. }) {
            return Some(worst);
        }
        let mut tokens: Vec<String> = Vec::new();
        for state in states {
            if let Self::Partial { missing, .. } = state {
                for token in missing {
                    if !tokens.contains(&token) {
                        tokens.push(token);
                    }
                }
            }
        }
        Some(Self::Partial { missing: tokens })
    }

    /// Gives the note for the saved filter when applicable.
    #[must_use]
    pub fn note(&self, language: Language) -> Option<String> {
        match self {
            Self::Partial { missing } => Some(not_fully_filtered_note(missing, language)),
            Self::TooManyExclusions => Some(exclusion_limit_title(language)),
            Self::Off | Self::Full | Self::NoRow => None,
        }
    }

    fn rank(&self) -> u8 {
        match self {
            Self::NoRow => 4,
            Self::TooManyExclusions => 3,
            Self::Partial { .. } => 2,
            Self::Full => 1,
            Self::Off => 0,
        }
    }
}

/// Adds the saved filter of `filter` to the filter of one catalog request
/// (musicindex ADR 0128 R-QUERY-25 and R-QUERY-26). `fields` are the parameter
/// names that the route takes, from [`ListFilter::fields`]. The result is the
/// state of the request and the filter to send. `None` is a request that the
/// app does not send: the state is then `NoRow` or `TooManyExclusions`. No
/// filter, or an empty one, gives `Off` and the filter of the request.
#[must_use]
pub fn filtered_request(
    request: &IndexFilters,
    filter: Option<&ListFilter>,
    fields: &std::collections::BTreeSet<&str>,
) -> (FilterState, Option<IndexFilters>) {
    let Some(filter) = filter.filter(|filter| !filter.saved.is_empty()) else {
        return (FilterState::Off, Some(request.clone()));
    };
    match apply_saved_filter(request, &filter.saved, fields) {
        FilteredRequest::Send { filters, missing } => {
            let state = if missing.is_empty() {
                FilterState::Full
            } else {
                FilterState::Partial { missing }
            };
            (state, Some(filters))
        }
        FilteredRequest::NoRow => (FilterState::NoRow, None),
        FilteredRequest::TooManyExclusions => (FilterState::TooManyExclusions, None),
    }
}

/// Gives the state and parameters of a filter on a list route
#[must_use]
pub fn list_filter_params(
    filter: &ListFilter,
    route: ListRoute,
    medium: Option<&str>,
) -> (FilterState, Vec<(&'static str, String)>) {
    let (state, filters) = filtered_request(
        &IndexFilters::default(),
        Some(filter),
        &filter.fields.list_fields(route, medium),
    );
    let params = filters.map_or_else(Vec::new, |filters| {
        let mut params = index_filter_pairs(&filters);
        params.extend(explicit_list_param(Some(filter), route, medium));
        params
    });
    (state, params)
}

pub(crate) fn optional_params(
    filter: Option<&ListFilter>,
    route: ListRoute,
    medium: Option<&str>,
) -> (FilterState, Vec<(&'static str, String)>) {
    filter.map_or_else(
        || (FilterState::Off, Vec::new()),
        |filter| list_filter_params(filter, route, medium),
    )
}

pub(crate) const NOT_EXPLICIT: &str = "not_explicit";

pub(crate) fn shows_explicit(filter: Option<&ListFilter>) -> bool {
    filter.is_some_and(|filter| filter.show_explicit)
}

pub(crate) fn explicit_param(
    filter: Option<&ListFilter>,
    supports: impl FnOnce(&FilterFields, &str) -> bool,
) -> Option<(&'static str, String)> {
    filter
        .filter(|filter| !filter.show_explicit && supports(&filter.fields, NOT_EXPLICIT))
        .map(|_| (NOT_EXPLICIT, "true".to_owned()))
}

pub(crate) fn explicit_list_param(
    filter: Option<&ListFilter>,
    route: ListRoute,
    medium: Option<&str>,
) -> Option<(&'static str, String)> {
    explicit_param(filter, |fields, field| {
        if matches!(route, ListRoute::FeedsRecent | ListRoute::FeedsByName)
            && let Some(types) = fields.lists.get(route.key())
            && let Some(fields) = medium
                .and_then(|medium| types.get(medium))
                .or_else(|| types.get("feed"))
        {
            fields.contains(field)
        } else {
            fields.list_fields(route, medium).contains(field)
        }
    })
}

/// Checks the explicit flags of the item and its feed.
pub(crate) fn is_explicit(item: Option<bool>, feed: Option<bool>) -> bool {
    item == Some(true) || feed == Some(true)
}

/// Removes explicit rows when the setting is off.
/// Returns `true` if this removes all rows of a page that had rows.
pub(crate) fn retain_visible<T>(
    rows: &mut Vec<T>,
    show_explicit: bool,
    flag: impl Fn(&T) -> Option<bool>,
) -> bool {
    let had_rows = !rows.is_empty();
    if !show_explicit {
        rows.retain(|row| !is_explicit(flag(row), None));
    }
    had_rows && rows.is_empty()
}

#[cfg(test)]
mod tests {
    use super::is_explicit;

    #[test]
    fn the_item_or_its_feed_can_have_the_explicit_flag() {
        assert!(is_explicit(Some(true), Some(false)));
        assert!(is_explicit(Some(false), Some(true)));
        assert!(is_explicit(Some(true), Some(true)));
        assert!(is_explicit(None, Some(true)));
        assert!(!is_explicit(Some(false), Some(false)));
        assert!(!is_explicit(None, None));
    }
}

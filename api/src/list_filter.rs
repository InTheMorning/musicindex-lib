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
    (
        state,
        filters.as_ref().map(index_filter_pairs).unwrap_or_default(),
    )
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

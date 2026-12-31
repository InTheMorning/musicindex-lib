//! The names lists of the search field panel (musicindex ADR 0125 R-VIEW-1).
//!
//! [`ArtistNamesList::new`] gives the artist names after `artist:`,
//! [`ArtistNamesList::releases`] gives the release titles after `release:`, and
//! [`ArtistNamesList::hosts`] gives the host values after `host:` (musicindex
//! ADR 0112 R-QUERY-19 and R-QUERY-20).
//!
//! The panel reads the next page if it hides all rows on a page.
//! The list compares each name with the prefix through [`fold_marks`] and keeps
//! the first eight different IDs in the sequence of the node. It sends the
//! prefix of a name or a title through [`order_key`]. Each time is in milliseconds on the app clock.
//!
//! # Examples
//!
//! ```
//! use musicindex_api::{ArtistNamesEvent, ArtistNamesList, ListEffect};
//!
//! let mut list = ArtistNamesList::new("https://node.example");
//! let effects = list.update(ArtistNamesEvent::Open { prefix: "Écho".into() });
//! assert!(matches!(&effects[0], ListEffect::Send { url, .. }
//!     if url.ends_with("/v1/artist-names?from=echo")));
//! ```
use crate::list_filter::{
    NOT_EXPLICIT, is_explicit, optional_params, retain_visible, shows_explicit,
};
use crate::{FilterState, ListFilter};
use musicindex_language::Language;
use musicindex_search::saved_filter::ListRoute;

use crate::generated::{ArtistNameRow, ArtistNamesPage, HostListResponse, RecentFeedsPage};
use crate::request::{ListFailure, PagedRequest, Requests, Response};
use crate::url::url;
use crate::{ListEffect, ListState};
use musicindex_search::name_order::{fold_marks, order_key, sort_key};
use std::collections::HashSet;

/// The maximum number of names in the panel
pub const NAME_ROW_LIMIT: usize = 8;

/// The stable ID of a row of `GET /v1/artist-names`, in the form `kind:key`.
pub(crate) fn row_id(row: &ArtistNameRow) -> String {
    format!("{}:{}", row.kind, row.key)
}

/// The route of a names list
#[derive(Clone, Copy, Debug)]
enum NameSource {
    Artists,
    Releases,
    Hosts,
}
impl NameSource {
    fn path(self) -> &'static str {
        match self {
            Self::Artists => "/v1/artist-names",
            Self::Releases => "/v1/feeds/by-name",
            Self::Hosts => "/v1/hosts",
        }
    }
    /// The parameters of the saved filter. A read of the hosts is not a catalog
    /// request, so it gets no filter (musicindex ADR 0128, open point 3).
    fn filter(self, saved: Option<&ListFilter>) -> (FilterState, Vec<(&'static str, String)>) {
        match self {
            Self::Artists => optional_params(saved, ListRoute::ArtistNames, None),
            Self::Releases => optional_params(saved, ListRoute::FeedsByName, None),
            Self::Hosts => (FilterState::Off, Vec::new()),
        }
    }
    /// The value of the parameter `from`.
    fn start(self, prefix: &str) -> String {
        match self {
            Self::Artists | Self::Releases => order_key(prefix),
            Self::Hosts => sort_key(prefix),
        }
    }
}

/// A row of a names list for the search field panel
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArtistNameListRow {
    /// The row has the explicit mark.
    pub is_explicit: bool,
    /// The stable ID. An artist name has the form `kind:key`. A release title
    /// has its sort key, and a host has its value.
    pub id: String,
    /// The artist name, the release title or the host.
    pub name: String,
    /// The publisher feed GUID of an artist name, or `None`.
    pub feed_guid: Option<String>,
    /// The publisher image URL of an artist name, or `None`.
    pub image_url: Option<String>,
}

/// An event for the artist names list
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ArtistNamesEvent {
    /// Changes the saved filter and opens the first page again.
    Filter { filter: Option<ListFilter> },
    /// Opens the list, or retries a failed request with the same parameters.
    Open { prefix: String },
    /// The HTTP response of an open request.
    Response {
        request: u64,
        status: u16,
        retry_after: Option<String>,
        body: Vec<u8>,
        now_ms: u64,
    },
    /// The request gave no HTTP response.
    NetworkFailed { request: u64 },
    /// The time of a wake effect came.
    Clock { now_ms: u64 },
    /// The screen closed.
    Closed,
    /// The app went to the background.
    AppPaused,
    /// The app came back from the background.
    AppResumed { now_ms: u64 },
}

/// The view of the artist names list
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArtistNamesView {
    /// A row that shows has an unknown explicit flag.
    pub explicit_unknown: bool,
    /// The state of the saved filter.
    pub filter: FilterState,
    /// The rows in the sequence of the node.
    pub rows: Vec<ArtistNameListRow>,
    /// The request state.
    pub state: ListState,
}

/// The rows and request of one open artist names query.
#[derive(Debug)]
struct ArtistNamesQueryState {
    source: NameSource,
    filter: FilterState,
    show_explicit: bool,
    filter_params: Vec<(&'static str, String)>,
    prefix: String,
    page: PagedRequest,
    rows: Vec<ArtistNameListRow>,
    has_unknown_flag: bool,
    ids: HashSet<String>,
}
impl ArtistNamesQueryState {
    fn with_filter(source: NameSource, prefix: String, saved: Option<&ListFilter>) -> Self {
        let (filter, filter_params) = source.filter(saved);
        Self {
            source,
            filter: filter.clone(),
            filter_params,
            show_explicit: shows_explicit(saved),
            prefix,
            page: PagedRequest::new(!filter.blocks()),
            rows: Vec::new(),
            has_unknown_flag: false,
            ids: HashSet::new(),
        }
    }
    fn send(&mut self, base: &str, requests: &mut Requests, effects: &mut Vec<ListEffect>) {
        let mut pairs = vec![("from", self.source.start(&self.prefix))];
        pairs.extend(self.filter_params.clone());
        requests.send(
            &mut self.page,
            |cursor| {
                if let Some(cursor) = cursor {
                    pairs.push(("cursor", cursor.to_owned()));
                }
                url(base, self.source.path(), &pairs)
            },
            effects,
        );
    }
    fn response(
        &mut self,
        requests: &mut Requests,
        response: Response<'_>,
        effects: &mut Vec<ListEffect>,
    ) {
        let page = &mut self.page;
        let rows = match self.source {
            NameSource::Artists => requests
                .response::<ArtistNamesPage>(page, response, ListFailure::Unavailable, effects)
                .map(|mut rows| {
                    let empty = retain_visible(&mut rows, self.show_explicit, |row| row.explicit);
                    page.continue_if(empty);
                    rows.into_iter().map(artist_row).collect::<Vec<_>>()
                }),
            NameSource::Releases => requests
                .response::<RecentFeedsPage>(page, response, ListFailure::Unavailable, effects)
                .map(|mut rows| {
                    let empty =
                        retain_visible(&mut rows, self.show_explicit, |feed| Some(feed.explicit));
                    page.continue_if(empty);
                    rows.into_iter()
                        .map(|feed| text_row(feed.title, Some(feed.explicit)))
                        .collect()
                }),
            NameSource::Hosts => requests
                .response::<HostListResponse>(page, response, ListFailure::Unavailable, effects)
                .map(|rows| {
                    rows.into_iter()
                        .map(|row| text_row(row.host, None))
                        .collect()
                }),
        };
        // `sort_name` of the node is an order key. An order key adds zeros before a
        // number, so it cannot find "50 Cent" from "5" (Stophammer ADR 0090 §2).
        let prefix = fold_marks(&self.prefix);
        for (row, explicit) in rows.into_iter().flatten() {
            if self.rows.len() == NAME_ROW_LIMIT {
                break;
            }
            if fold_marks(&row.name).starts_with(&prefix) && self.ids.insert(row.id.clone()) {
                self.has_unknown_flag |= explicit.is_none();
                self.rows.push(row);
            }
        }
    }
    fn view(&self, requests: &Requests, language: Language) -> ArtistNamesView {
        ArtistNamesView {
            // A release title always has its flag, and a host is not an item with a
            // flag (musicindex ADR 0164 R-EXPLICIT-1).
            explicit_unknown: matches!(self.source, NameSource::Artists)
                && !self.show_explicit
                && self.has_unknown_flag
                && !self
                    .filter_params
                    .iter()
                    .any(|(key, _)| *key == NOT_EXPLICIT),
            filter: self.filter.clone(),
            rows: self.rows.clone(),
            state: requests.state(&self.page).view(language),
        }
    }
}

fn artist_row(item: ArtistNameRow) -> (ArtistNameListRow, Option<bool>) {
    let id = row_id(&item);
    (
        ArtistNameListRow {
            is_explicit: is_explicit(item.explicit, None),
            id,
            name: item.name,
            feed_guid: item.feed_guid,
            image_url: item.image_url,
        },
        item.explicit,
    )
}

/// A row with only a text. Two texts with the same sort key are one row, so a
/// title shows one time (musicindex ADR 0112 R-QUERY-19 item 2).
fn text_row(name: String, explicit: Option<bool>) -> (ArtistNameListRow, Option<bool>) {
    (
        ArtistNameListRow {
            is_explicit: is_explicit(explicit, None),
            id: sort_key(&name),
            name,
            feed_guid: None,
            image_url: None,
        },
        explicit,
    )
}

/// One names list with its own request state
#[derive(Debug)]
pub struct ArtistNamesList {
    source: NameSource,
    filter: Option<ListFilter>,
    base_url: String,
    open: Option<ArtistNamesQueryState>,
    requests: Requests,
}
impl ArtistNamesList {
    /// Makes a list of the artist names with no open query
    #[must_use]
    pub fn new(base_url: &str) -> Self {
        Self::with_source(base_url, NameSource::Artists)
    }

    /// Makes a list of the release titles after `release:` (musicindex ADR 0112
    /// R-QUERY-19)
    #[must_use]
    pub fn releases(base_url: &str) -> Self {
        Self::with_source(base_url, NameSource::Releases)
    }

    /// Makes a list of the hosts after `host:` (musicindex ADR 0112 R-QUERY-20).
    /// The app opens it only when [`crate::NodeOptions::host_list`] is `true`.
    #[must_use]
    pub fn hosts(base_url: &str) -> Self {
        Self::with_source(base_url, NameSource::Hosts)
    }

    fn with_source(base_url: &str, source: NameSource) -> Self {
        Self {
            source,
            filter: None,
            base_url: base_url.to_owned(),
            open: None,
            requests: Requests::default(),
        }
    }

    /// Applies one event and gives the effects for the app
    pub fn update(&mut self, event: ArtistNamesEvent) -> Vec<ListEffect> {
        let mut effects = Vec::new();
        match event {
            ArtistNamesEvent::Filter { filter } => {
                self.filter = filter;
                if let Some(open) = self.open.take() {
                    self.open = Some(ArtistNamesQueryState::with_filter(
                        self.source,
                        open.prefix,
                        self.filter.as_ref(),
                    ));
                }
                self.requests.wake(self.waiting(), &mut effects);
            }
            ArtistNamesEvent::Open { prefix } => {
                if let Some(open) = self.open.as_mut().filter(|open| open.prefix == prefix) {
                    open.page.retry();
                } else {
                    self.open = Some(ArtistNamesQueryState::with_filter(
                        self.source,
                        prefix,
                        self.filter.as_ref(),
                    ));
                }
                self.requests.wake(self.waiting(), &mut effects);
            }
            ArtistNamesEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            } => {
                if let Some(open) = self.open.as_mut().filter(|open| open.page.sending(request)) {
                    open.response(
                        &mut self.requests,
                        Response {
                            status,
                            retry_after: retry_after.as_deref(),
                            body: &body,
                            now_ms,
                        },
                        &mut effects,
                    );
                }
            }
            ArtistNamesEvent::NetworkFailed { request } => {
                if let Some(open) = self.open.as_mut().filter(|open| open.page.sending(request)) {
                    self.requests.network_failed(&mut open.page, &mut effects);
                } else {
                    return effects;
                }
            }
            ArtistNamesEvent::Clock { now_ms } => {
                self.requests.clock(now_ms, self.waiting(), &mut effects);
            }
            ArtistNamesEvent::Closed => {
                self.open = None;
                return effects;
            }
            ArtistNamesEvent::AppPaused => {
                self.requests.pause_app();
                return effects;
            }
            ArtistNamesEvent::AppResumed { now_ms } => {
                if let Some(open) = &mut self.open {
                    open.page.retry_transport();
                }
                self.requests.resume(now_ms, self.waiting(), &mut effects);
            }
        }
        if let Some(open) = &mut self.open {
            open.send(&self.base_url, &mut self.requests, &mut effects);
        }
        effects
    }
    fn waiting(&self) -> bool {
        self.open.as_ref().is_some_and(|open| open.page.waiting())
    }

    /// Gives the rows and state of the list
    #[must_use]
    pub fn view(&self, language: Language) -> ArtistNamesView {
        self.open.as_ref().map_or_else(
            || ArtistNamesView {
                explicit_unknown: false,
                filter: self.source.filter(self.filter.as_ref()).0,
                rows: Vec::new(),
                state: ListState::Idle,
            },
            |open| open.view(&self.requests, language),
        )
    }
}

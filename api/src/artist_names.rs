//! The artist names list (musicindex ADR 0125 R-VIEW-1).
//!
//! The panel reads one page. The list filters names with [`sort_key`] and keeps
//! the first eight different IDs in the sequence of the node. It sends the
//! prefix through [`order_key`]. Each time is in milliseconds on the app clock.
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
use crate::list_filter::optional_params;
use crate::{FilterState, ListFilter};
use musicindex_search::saved_filter::ListRoute;

use crate::generated::{ArtistNameRow, ArtistNamesPage};
use crate::request::{PagedRequest, Requests, Response};
use crate::url::url;
use crate::{ListEffect, ListState, UNAVAILABLE_TEXT};
use musicindex_search::name_order::{order_key, sort_key};
use std::collections::HashSet;

/// The maximum number of names in the panel
pub const NAME_ROW_LIMIT: usize = 8;

/// The stable ID of a row of `GET /v1/artist-names`, in the form `kind:key`.
pub(crate) fn row_id(row: &ArtistNameRow) -> String {
    format!("{}:{}", row.kind, row.key)
}

/// An artist name row for the search field panel
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArtistNameListRow {
    /// The stable ID, in the form `kind:key`.
    pub id: String,
    /// The artist name.
    pub name: String,
    /// The publisher feed GUID, or `None`.
    pub feed_guid: Option<String>,
    /// The publisher image URL, or `None`.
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
    /// The state of the saved filter.
    pub filter: FilterState,
    /// The rows in the sequence of the node.
    pub rows: Vec<ArtistNameListRow>,
    /// The request state.
    pub state: ListState,
}

/// The rows and request of one open artist names query.
#[derive(Debug)]
pub(crate) struct ArtistNamesQueryState {
    filter: FilterState,
    filter_params: Vec<(&'static str, String)>,
    prefix: String,
    pub(crate) page: PagedRequest,
    rows: Vec<ArtistNameListRow>,
    ids: HashSet<String>,
}
impl ArtistNamesQueryState {
    pub(crate) fn with_filter(prefix: String, saved: Option<&ListFilter>) -> Self {
        let (filter, filter_params) = optional_params(saved, ListRoute::ArtistNames, None);
        Self {
            filter: filter.clone(),
            filter_params,
            prefix,
            page: PagedRequest::new(!filter.blocks()),
            rows: Vec::new(),
            ids: HashSet::new(),
        }
    }
    pub(crate) fn send(
        &mut self,
        base: &str,
        requests: &mut Requests,
        effects: &mut Vec<ListEffect>,
    ) {
        let mut pairs = vec![("from", order_key(&self.prefix))];
        pairs.extend(self.filter_params.clone());
        requests.send(
            &mut self.page,
            |_| url(base, "/v1/artist-names", &pairs),
            effects,
        );
    }
    pub(crate) fn response(
        &mut self,
        requests: &mut Requests,
        response: Response<'_>,
        effects: &mut Vec<ListEffect>,
    ) {
        if let Some(rows) = requests.response::<ArtistNamesPage>(
            &mut self.page,
            response,
            UNAVAILABLE_TEXT,
            effects,
        ) {
            let prefix = sort_key(&self.prefix);
            for item in rows {
                if self.rows.len() == NAME_ROW_LIMIT {
                    break;
                }
                if !item.sort_name.starts_with(&prefix) {
                    continue;
                }
                let id = row_id(&item);
                if self.ids.insert(id.clone()) {
                    self.rows.push(ArtistNameListRow {
                        id,
                        name: item.name,
                        feed_guid: item.feed_guid,
                        image_url: item.image_url,
                    });
                }
            }
        }
    }
    pub(crate) fn view(&self, requests: &Requests) -> ArtistNamesView {
        ArtistNamesView {
            filter: self.filter.clone(),
            rows: self.rows.clone(),
            state: requests.state(&self.page),
        }
    }
}

/// One artist names list with its own request state
#[derive(Debug)]
pub struct ArtistNamesList {
    filter: Option<ListFilter>,
    base_url: String,
    open: Option<ArtistNamesQueryState>,
    requests: Requests,
}
impl ArtistNamesList {
    /// Makes a list with no open query
    #[must_use]
    pub fn new(base_url: &str) -> Self {
        Self {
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
                return effects;
            }
            ArtistNamesEvent::NetworkFailed { request } => {
                if let Some(open) = self.open.as_mut().filter(|open| open.page.sending(request)) {
                    open.page.fail(UNAVAILABLE_TEXT);
                }
                return effects;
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
    pub fn view(&self) -> ArtistNamesView {
        self.open.as_ref().map_or_else(
            || ArtistNamesView {
                filter: optional_params(self.filter.as_ref(), ListRoute::ArtistNames, None).0,
                rows: Vec::new(),
                state: ListState::Idle,
            },
            |open| open.view(&self.requests),
        )
    }
}

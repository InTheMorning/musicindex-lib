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
use crate::generated::ArtistNamesPage;
use crate::request::{PagedRequest, Requests, Response};
use crate::url::url;
use crate::{ListEffect, ListState, UNAVAILABLE_TEXT};
use musicindex_search::name_order::{order_key, sort_key};
use std::collections::HashSet;

/// The maximum number of names in the panel
pub const NAME_ROW_LIMIT: usize = 8;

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
    /// The rows in the sequence of the node.
    pub rows: Vec<ArtistNameListRow>,
    /// The request state.
    pub state: ListState,
}

/// The rows and request of one open artist names query.
#[derive(Debug)]
pub(crate) struct ArtistNamesQueryState {
    prefix: String,
    pub(crate) page: PagedRequest,
    rows: Vec<ArtistNameListRow>,
    ids: HashSet<String>,
}
impl ArtistNamesQueryState {
    pub(crate) fn new(prefix: String) -> Self {
        Self {
            prefix,
            page: PagedRequest::new(true),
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
        requests.send(
            &mut self.page,
            |_| {
                url(
                    base,
                    "/v1/artist-names",
                    &[("from", order_key(&self.prefix))],
                )
            },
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
                let id = format!("{}:{}", item.kind, item.key);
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
            rows: self.rows.clone(),
            state: requests.state(&self.page),
        }
    }
}

/// One artist names list with its own request state
#[derive(Debug)]
pub struct ArtistNamesList {
    base_url: String,
    open: Option<ArtistNamesQueryState>,
    requests: Requests,
}
impl ArtistNamesList {
    /// Makes a list with no open query
    #[must_use]
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.to_owned(),
            open: None,
            requests: Requests::default(),
        }
    }

    /// Applies one event and gives the effects for the app
    pub fn update(&mut self, event: ArtistNamesEvent) -> Vec<ListEffect> {
        let mut effects = Vec::new();
        match event {
            ArtistNamesEvent::Open { prefix } => {
                if let Some(open) = self.open.as_mut().filter(|open| open.prefix == prefix) {
                    open.page.retry();
                } else {
                    self.open = Some(ArtistNamesQueryState::new(prefix));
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
                rows: Vec::new(),
                state: ListState::Idle,
            },
            |open| open.view(&self.requests),
        )
    }
}

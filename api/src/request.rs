//! Shared request state for API lists (musicindex ADR 0125 R-API-1).

use crate::generated::{ArtistNamesPage, Pagination, RecentFeedsPage, SearchPage};
use crate::paging::{PAGE_LIMIT, retry_after_secs};
use musicindex_language::{Language, Message};
use serde::de::DeserializeOwned;
use std::collections::HashSet;

const MAX_RATE_LIMIT_REPEATS: u8 = 5;

/// Gives the text of an unavailable list
#[must_use]
pub fn unavailable_text(language: Language) -> String {
    language.text(Message::RequestUnavailable, &[])
}

/// The note for a node with no podcast group (musicindex ADR 0140 and ADR 0149)
#[must_use]
pub fn no_podcasts_text(language: Language) -> String {
    language.text(Message::RequestNoPodcasts, &[])
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ListFailure {
    Unavailable,
    Transport,
    CannotRunSearch,
}

impl ListFailure {
    pub(crate) fn cause(self) -> ReadFailure {
        match self {
            Self::Transport => ReadFailure::Transport,
            Self::Unavailable | Self::CannotRunSearch => ReadFailure::Answer,
        }
    }

    pub(crate) fn text(self, language: Language) -> String {
        match self {
            Self::Unavailable | Self::Transport => unavailable_text(language),
            Self::CannotRunSearch => crate::search_list::cannot_run_text(language),
        }
    }
}

/// An effect that the app does after a list update.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ListEffect {
    /// Send GET with no body, or POST with a JSON body.
    /// For POST, set `Content-Type: application/json`.
    /// Give the result with `request`.
    Send {
        request: u64,
        url: String,
        body: Option<String>,
    },
    /// Give a clock event at `at_ms` or later.
    WakeAt { at_ms: u64 },
}

/// The cause of the read error
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReadFailure {
    /// The read got no HTTP status, also after one repeat.
    Transport,
    /// The node gave an answer that the model cannot use.
    Answer,
}

/// The load state of a scope.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ListState {
    /// No request of the scope is open.
    Idle,
    /// A request of the scope is open, or it waits for the app to resume.
    Loading,
    /// The request of the scope waits for the 429 pause to end at `until_ms`.
    Paused { until_ms: u64 },
    /// The last request of the scope failed. `text` is the text to show.
    Failed { text: String, failure: ReadFailure },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum RequestState {
    Idle,
    Loading,
    Paused { until_ms: u64 },
    Failed { failure: ListFailure },
}

impl RequestState {
    pub(crate) fn view(self, language: Language) -> ListState {
        match self {
            Self::Idle => ListState::Idle,
            Self::Loading => ListState::Loading,
            Self::Paused { until_ms } => ListState::Paused { until_ms },
            Self::Failed { failure } => ListState::Failed {
                text: failure.text(language),
                failure: failure.cause(),
            },
        }
    }
}

/// The state of the request of one entity type.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Load {
    Idle,
    /// The request `request` for the page `cursor` is open.
    Sending {
        request: u64,
        cursor: Option<String>,
    },
    /// The request for the page `cursor` waits for the 429 pause or for the app
    /// to resume.
    Waiting {
        cursor: Option<String>,
    },
    Failed {
        failure: ListFailure,
        cursor: Option<String>,
    },
}

/// The page data and pagination of a generated response.
pub(crate) trait Page: DeserializeOwned {
    type Row;
    fn into_parts(self) -> (Vec<Self::Row>, Pagination);
}
macro_rules! page {
    ($page:ty, $row:ty) => {
        impl Page for $page {
            type Row = $row;
            fn into_parts(self) -> (Vec<Self::Row>, Pagination) {
                (self.data, self.pagination)
            }
        }
    };
}
page!(SearchPage, crate::generated::SearchResponseItem);
page!(RecentFeedsPage, crate::generated::FeedResponse);
page!(ArtistNamesPage, crate::generated::ArtistNameRow);
page!(
    crate::generated::HostListResponse,
    crate::generated::HostRow
);
page!(
    crate::generated::LiveItemsPage,
    crate::generated::LiveItemListResponse
);
page!(
    crate::generated::RecentTracksPage,
    crate::generated::ArtistTrackItem
);
page!(
    crate::generated::TrackBatchPage,
    crate::generated::TrackBatchResult
);

/// `true` when the app saw the list edge `seen` and no new row came there. `row` is
/// the ID of the row that is now at that edge. A list with no row has no new row.
pub(crate) fn at_edge(row: Option<&str>, seen: Option<&str>) -> bool {
    row.is_none() || row == seen
}

#[derive(Debug)]
pub(crate) struct PagedRequest {
    load: Load,
    rate_limit_repeats: u8,
    transport_repeated: bool,
    pages: u32,
    /// The maximum count of pages, or `None` for a list that the person scrolls.
    page_limit: Option<u32>,
    pub(crate) has_more: bool,
    next_cursor: Option<String>,
    /// The cursor of each page that the node gave. `None` is the first page.
    read_cursors: HashSet<Option<String>>,
}
impl PagedRequest {
    pub(crate) fn new(enabled: bool) -> Self {
        Self {
            load: if enabled {
                Load::Waiting { cursor: None }
            } else {
                Load::Idle
            },
            rate_limit_repeats: 0,
            transport_repeated: false,
            pages: 0,
            page_limit: Some(PAGE_LIMIT),
            has_more: false,
            next_cursor: None,
            read_cursors: HashSet::new(),
        }
    }
    /// Sets the maximum count of pages. `None` reads to the last page of the node.
    pub(crate) fn with_page_limit(mut self, page_limit: Option<u32>) -> Self {
        self.page_limit = page_limit;
        self
    }
    pub(crate) fn idle(&self) -> bool {
        matches!(self.load, Load::Idle)
    }
    pub(crate) fn waiting(&self) -> bool {
        matches!(self.load, Load::Waiting { .. })
    }
    pub(crate) fn sending(&self, id: u64) -> bool {
        matches!(self.load, Load::Sending { request, .. } if request == id)
    }
    pub(crate) fn has_next_page(&self) -> bool {
        self.has_more
            && self.next_cursor.is_some()
            && self.page_limit.is_none_or(|limit| self.pages < limit)
    }
    /// `true` when the node gave its last page.
    pub(crate) fn ended(&self) -> bool {
        self.pages > 0 && self.idle() && !self.has_next_page()
    }
    /// `true` when the app can read the next page with no action by the person. A
    /// failure and a page that the node repeats give `false`, and `can_load_more`
    /// permits them.
    pub(crate) fn can_continue(&self) -> bool {
        self.idle() && self.has_next_page() && !self.read_cursors.contains(&self.next_cursor)
    }
    pub(crate) fn continue_if(&mut self, condition: bool) {
        if condition && self.can_continue() {
            self.load_more();
        }
    }
    pub(crate) fn can_load_more(&self) -> bool {
        match self.load {
            Load::Failed { .. } => true,
            Load::Idle => self.has_next_page(),
            Load::Sending { .. } | Load::Waiting { .. } => false,
        }
    }
    pub(crate) fn retry(&mut self) {
        if let Load::Failed { cursor, .. } = &self.load {
            self.rate_limit_repeats = 0;
            self.transport_repeated = false;
            self.load = Load::Waiting {
                cursor: cursor.clone(),
            };
        }
    }
    pub(crate) fn transport_failed(&self) -> bool {
        matches!(
            self.load,
            Load::Failed {
                failure: ListFailure::Transport,
                ..
            }
        )
    }
    pub(crate) fn retry_transport(&mut self) {
        if self.transport_failed() {
            self.retry();
        }
    }
    pub(crate) fn repeating_transport(&self) -> bool {
        self.transport_repeated && self.waiting()
    }
    pub(crate) fn network_failed(&mut self) {
        if !matches!(self.load, Load::Sending { .. }) {
            return;
        }
        if self.transport_repeated {
            self.fail(ListFailure::Transport);
        } else {
            self.transport_repeated = true;
            self.load = Load::Waiting {
                cursor: self.cursor(),
            };
        }
    }
    pub(crate) fn load_more(&mut self) {
        if self.can_load_more() {
            if matches!(self.load, Load::Failed { .. }) {
                self.retry();
            } else {
                self.load = Load::Waiting {
                    cursor: self.next_cursor.clone(),
                };
            }
        }
    }
    fn cursor(&self) -> Option<String> {
        match &self.load {
            Load::Sending { cursor, .. } => cursor.clone(),
            _ => None,
        }
    }
    pub(crate) fn fail(&mut self, failure: ListFailure) {
        self.load = Load::Failed {
            failure,
            cursor: self.cursor(),
        };
    }
    fn page(&mut self, pagination: Pagination) {
        self.rate_limit_repeats = 0;
        self.transport_repeated = false;
        self.read_cursors.insert(self.cursor());
        self.pages += 1;
        self.has_more = pagination.has_more;
        self.next_cursor = pagination.cursor;
        self.load = Load::Idle;
    }
}

#[derive(Debug)]
pub(crate) struct Requests {
    next_request: u64,
    paused_until: Option<u64>,
    app_paused: bool,
}
impl Default for Requests {
    fn default() -> Self {
        Self {
            next_request: 1,
            paused_until: None,
            app_paused: false,
        }
    }
}
impl Requests {
    /// Gives the longest 429 pause to each owner, because Swift has one client for all routes.
    pub(crate) fn share_pause(owners: &mut [&mut Self]) {
        let until = owners.iter().filter_map(|r| r.paused_until).max();
        for owner in owners {
            owner.paused_until = until;
        }
    }
    pub(crate) fn app_is_active(&self) -> bool {
        !self.app_paused
    }
    pub(crate) fn pause_app(&mut self) {
        self.app_paused = true;
    }
    pub(crate) fn resume(&mut self, now: u64, waiting: bool, effects: &mut Vec<ListEffect>) {
        self.app_paused = false;
        self.clock(now, waiting, effects);
    }
    pub(crate) fn wake(&self, waiting: bool, effects: &mut Vec<ListEffect>) {
        if let Some(at_ms) = self.paused_until.filter(|_| waiting) {
            effects.push(ListEffect::WakeAt { at_ms });
        }
    }
    pub(crate) fn clock(&mut self, now: u64, waiting: bool, effects: &mut Vec<ListEffect>) {
        if self.paused_until.is_some_and(|until| now >= until) {
            self.paused_until = None;
        } else {
            self.wake(waiting, effects);
        }
    }
    pub(crate) fn network_failed(&self, page: &mut PagedRequest, effects: &mut Vec<ListEffect>) {
        page.network_failed();
        self.wake(page.waiting(), effects);
    }
    pub(crate) fn send(
        &mut self,
        page: &mut PagedRequest,
        url: impl FnOnce(Option<&str>) -> String,
        effects: &mut Vec<ListEffect>,
    ) {
        self.send_with_body(page, url, None, effects);
    }
    pub(crate) fn send_with_body(
        &mut self,
        page: &mut PagedRequest,
        url: impl FnOnce(Option<&str>) -> String,
        body: Option<String>,
        effects: &mut Vec<ListEffect>,
    ) {
        if self.app_paused || self.paused_until.is_some() {
            return;
        }
        if let Load::Waiting { cursor } = &page.load {
            let cursor = cursor.clone();
            let request = self.next_request;
            self.next_request = self.next_request.saturating_add(1);
            effects.push(ListEffect::Send {
                request,
                url: url(cursor.as_deref()),
                body,
            });
            page.load = Load::Sending { request, cursor };
        }
    }
    pub(crate) fn response<P: Page>(
        &mut self,
        page: &mut PagedRequest,
        response: Response<'_>,
        bad_request: ListFailure,
        effects: &mut Vec<ListEffect>,
    ) -> Option<Vec<P::Row>> {
        match response.status {
            200 => match serde_json::from_slice::<P>(response.body) {
                Ok(value) => {
                    let (rows, pagination) = value.into_parts();
                    page.page(pagination);
                    return Some(rows);
                }
                Err(_) => page.fail(ListFailure::Unavailable),
            },
            429 => self.rate_limited(page, response, effects),
            400 => page.fail(bad_request),
            _ => page.fail(ListFailure::Unavailable),
        }
        None
    }
    pub(crate) fn rate_limited(
        &mut self,
        page: &mut PagedRequest,
        response: Response<'_>,
        effects: &mut Vec<ListEffect>,
    ) {
        if page.rate_limit_repeats == MAX_RATE_LIMIT_REPEATS {
            page.fail(ListFailure::Unavailable);
        } else {
            page.rate_limit_repeats += 1;
            page.load = Load::Waiting {
                cursor: page.cursor(),
            };
        }
        let until = response
            .now_ms
            .saturating_add(retry_after_secs(response.retry_after).saturating_mul(1000));
        let until = self
            .paused_until
            .map_or(until, |current| current.max(until));
        self.paused_until = Some(until);
        effects.push(ListEffect::WakeAt { at_ms: until });
    }
    pub(crate) fn state(&self, page: &PagedRequest) -> RequestState {
        match &page.load {
            Load::Idle => RequestState::Idle,
            Load::Sending { .. } => RequestState::Loading,
            Load::Waiting { .. } => {
                self.paused_until
                    .map_or(RequestState::Loading, |until_ms| RequestState::Paused {
                        until_ms,
                    })
            }
            Load::Failed { failure, .. } => RequestState::Failed { failure: *failure },
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Response<'a> {
    pub(crate) status: u16,
    pub(crate) retry_after: Option<&'a str>,
    pub(crate) body: &'a [u8],
    pub(crate) now_ms: u64,
}

impl Page for crate::generated::FeedDetailPage {
    type Row = crate::generated::FeedResponse;
    fn into_parts(self) -> (Vec<Self::Row>, Pagination) {
        (vec![self.data], self.pagination)
    }
}
impl Page for crate::generated::TrackDetailPage {
    type Row = crate::generated::TrackResponse;
    fn into_parts(self) -> (Vec<Self::Row>, Pagination) {
        (vec![self.data], self.pagination)
    }
}

//! The publisher facts and public Library reads (Rainbrook ADR 0044).

use super::LibraryEvent;
use crate::generated::{
    FeedResponse, Pagination, PlaylistPublisherResponse, PlaylistPublisherRow, RecentFeedsPage,
};
use crate::list_filter::{retain_visible, shows_explicit};
use crate::request::{ListFailure, Page, PagedRequest, RequestState, Requests, Response};
use crate::{
    FilterState, ListEffect, ListFilter, ListState, NodeOptions, RecentFeedsEvent, RecentFeedsList,
    RecentFeedsQuery,
};
use musicindex_language::Language;

impl Page for PlaylistPublisherResponse {
    type Row = PlaylistPublisherRow;
    fn into_parts(self) -> (Vec<Self::Row>, Pagination) {
        (self.data, self.pagination)
    }
}

#[derive(Debug, PartialEq)]
pub(super) struct ArtistData {
    pub publishers: Vec<FeedResponse>,
    pub playlist_links: bool,
}
pub(super) const FILTERED_PLAYLISTS_SOURCE: u8 = 5;

#[derive(Debug, PartialEq)]
pub(super) struct SavedRows {
    pub curators: Vec<PlaylistPublisherRow>,
    pub playlists: Vec<FeedResponse>,
}

#[derive(Debug)]
enum PublicPlaylists {
    Hidden,
    Reading,
    TransportFailed,
    Ready {
        rows: Vec<FeedResponse>,
        filter: FilterState,
    },
}

impl PublicPlaylists {
    fn rows(&self) -> Option<&[FeedResponse]> {
        match self {
            Self::Ready { rows, .. } => Some(rows),
            Self::Hidden | Self::Reading | Self::TransportFailed => None,
        }
    }
}

#[derive(Debug)]
struct Read<T> {
    page: PagedRequest,
    rows: Vec<T>,
    params: Vec<(&'static str, String)>,
    start: i64,
    start_ms: u64,
}
impl<T> Read<T> {
    fn new(params: Vec<(&'static str, String)>, start: i64, start_ms: u64) -> Self {
        Self {
            page: PagedRequest::new(true),
            rows: vec![],
            params,
            start,
            start_ms,
        }
    }
}
#[derive(Debug)]
pub(super) struct Remote {
    base: String,
    options: NodeOptions,
    filter: Option<ListFilter>,
    requests: Requests,
    pub facts: Option<ArtistData>,
    pub facts_at: Option<i64>,
    /// The facts read time in `now_ms`, for the elapsed interval as in Swift.
    facts_at_ms: Option<u64>,
    facts_read: Option<Read<FeedResponse>>,
    facts_failure: Option<ListFailure>,
    pub saved_rows: Option<SavedRows>,
    public: PublicPlaylists,
    public_filter_on: bool,
    public_open: bool,
    public_transport_failed: bool,
    curator_read: Option<Read<PlaylistPublisherRow>>,
    curators: Option<Vec<PlaylistPublisherRow>>,
    recent: RecentFeedsList,
    filtered: RecentFeedsList,
    now_ms: u64,
    unix_secs: i64,
    facts_revision: u64,
    saved_rows_revision: u64,
    public_rows_revision: u64,
}
impl Default for Remote {
    fn default() -> Self {
        Self::new("")
    }
}
impl Remote {
    pub fn new(base: &str) -> Self {
        Self {
            base: base.into(),
            options: NodeOptions::default(),
            filter: None,
            requests: Requests::default(),
            facts: None,
            facts_at: None,
            facts_at_ms: None,
            facts_read: None,
            facts_failure: None,
            saved_rows: None,
            public: PublicPlaylists::Hidden,
            public_filter_on: true,
            public_open: false,
            public_transport_failed: false,
            curator_read: None,
            curators: None,
            recent: {
                let mut list = RecentFeedsList::automatic(base);
                list.update(RecentFeedsEvent::Filter {
                    filter: Some(ListFilter {
                        show_explicit: true,
                        ..ListFilter::default()
                    }),
                });
                list
            },
            filtered: RecentFeedsList::automatic(base),
            now_ms: 0,
            unix_secs: 0,
            facts_revision: 0,
            saved_rows_revision: 0,
            public_rows_revision: 0,
        }
    }
    pub fn requests_mut(&mut self) -> [&mut Requests; 3] {
        [
            &mut self.requests,
            self.recent.requests_mut(),
            self.filtered.requests_mut(),
        ]
    }
    pub fn facts_state(&self, language: Language) -> ListState {
        self.facts_request_state().view(language)
    }
    pub(super) fn facts_request_state(&self) -> RequestState {
        self.facts_read.as_ref().map_or_else(
            || {
                self.facts_failure
                    .map_or(RequestState::Idle, |failure| RequestState::Failed {
                        failure,
                    })
            },
            |r| self.requests.state(&r.page),
        )
    }
    pub fn public_rows(&self) -> Option<&[FeedResponse]> {
        self.public.rows()
    }
    pub(super) fn revisions(&self) -> [u64; 3] {
        [
            self.facts_revision,
            self.saved_rows_revision,
            self.public_rows_revision,
        ]
    }

    fn set_facts(&mut self, facts: Option<ArtistData>) {
        if self.facts != facts {
            self.facts_revision = self.facts_revision.wrapping_add(1);
        }
        self.facts = facts;
    }

    fn set_saved_rows(&mut self, rows: Option<SavedRows>) {
        if self.saved_rows != rows {
            self.saved_rows_revision = self.saved_rows_revision.wrapping_add(1);
        }
        self.saved_rows = rows;
    }

    fn set_public(&mut self, public: PublicPlaylists) {
        if self.public_rows() != public.rows() {
            self.public_rows_revision = self.public_rows_revision.wrapping_add(1);
        }
        self.public = public;
    }

    pub fn public_filter(&self) -> FilterState {
        match &self.public {
            PublicPlaylists::Ready { filter, .. } => filter.clone(),
            _ => FilterState::Off,
        }
    }
    pub(super) fn shows_explicit(&self) -> bool {
        shows_explicit(self.filter.as_ref())
    }

    pub fn changes_public_filter(&self, event: &LibraryEvent) -> bool {
        match event {
            LibraryEvent::Filter { filter } => self.filter != *filter,
            LibraryEvent::PublicPlaylistsFilter { on } => self.public_filter_on != *on,
            LibraryEvent::NodeOptions { options } => self
                .filter
                .as_ref()
                .is_some_and(|filter| filter.fields != options.filter_fields),
            _ => false,
        }
    }
    fn stop_public_reads(&mut self) {
        self.public_open = false;
        self.public_transport_failed = false;
        self.curator_read = None;
        self.curators = None;
        self.recent.update(RecentFeedsEvent::Closed);
        self.filtered.update(RecentFeedsEvent::Closed);
        if matches!(
            self.public,
            PublicPlaylists::Reading | PublicPlaylists::TransportFailed
        ) {
            self.set_public(PublicPlaylists::Hidden);
        }
    }
    fn start_public(&mut self, effects: &mut Vec<ListEffect>) {
        self.stop_public_reads();
        self.set_saved_rows(None);
        self.set_public(PublicPlaylists::Hidden);
        self.public_open = self.options.list.playlist_links;
        if self.public_open {
            self.curator_read = Some(Read::new(
                vec![("limit", "200".into())],
                self.unix_secs,
                self.now_ms,
            ));
            self.requests.wake(true, effects);
        }
    }
    fn playlist_query() -> RecentFeedsQuery {
        RecentFeedsQuery {
            medium: Some("musicL".into()),
            limit: Some(200),
            ..RecentFeedsQuery::default()
        }
    }
    fn restart_playlists(&mut self, effects: &mut Vec<ListEffect>) {
        self.filtered.update(RecentFeedsEvent::Closed);
        let Some(saved_rows) = &self.saved_rows else {
            return;
        };
        let filter = self
            .filter
            .as_ref()
            .filter(|filter| self.public_filter_on && !filter.saved.is_empty());
        let public = match filter {
            Some(filter) if self.public_open => {
                self.filtered.update(RecentFeedsEvent::Clock {
                    now_ms: self.now_ms,
                });
                self.filtered.update(RecentFeedsEvent::Filter {
                    filter: Some(filter.clone()),
                });
                effects.extend(self.filtered.update(RecentFeedsEvent::Open {
                    query: Self::playlist_query(),
                }));
                PublicPlaylists::Reading
            }
            Some(_) => PublicPlaylists::Hidden,
            None => {
                let mut rows = saved_rows.playlists.clone();
                retain_visible(&mut rows, shows_explicit(self.filter.as_ref()), |row| {
                    Some(row.explicit)
                });
                PublicPlaylists::Ready {
                    rows,
                    filter: FilterState::Off,
                }
            }
        };
        self.set_public(public);
    }
    fn finish_recent(&mut self, effects: &mut Vec<ListEffect>, filtered: &mut Vec<ListEffect>) {
        if self.curators.is_none() {
            return;
        }
        let Some((state, can_load_more)) = self.recent.read() else {
            return;
        };
        match state {
            RequestState::Failed { failure } => {
                self.public_transport_failed = failure == ListFailure::Transport;
                self.curators = None;
                self.recent.update(RecentFeedsEvent::Closed);
            }
            RequestState::Idle if can_load_more => {
                effects.extend(self.recent.update(RecentFeedsEvent::LoadMore));
            }
            RequestState::Idle => {
                let rows = self.curators.take().map(|curators| SavedRows {
                    curators,
                    playlists: self.recent.take_rows().0,
                });
                self.set_saved_rows(rows);
                self.recent.update(RecentFeedsEvent::Closed);
                self.restart_playlists(filtered);
            }
            _ => {}
        }
    }
    fn finish_filtered(&mut self, effects: &mut Vec<ListEffect>) {
        if !matches!(self.public, PublicPlaylists::Reading) {
            return;
        }
        let Some((state, can_load_more)) = self.filtered.read() else {
            return;
        };
        let public = match state {
            RequestState::Failed {
                failure: ListFailure::Transport,
            } => PublicPlaylists::TransportFailed,
            RequestState::Failed { .. } => PublicPlaylists::Hidden,
            RequestState::Idle if can_load_more => {
                effects.extend(self.filtered.update(RecentFeedsEvent::LoadMore));
                return;
            }
            RequestState::Idle => {
                let (rows, filter) = self.filtered.take_rows();
                PublicPlaylists::Ready { rows, filter }
            }
            _ => return,
        };
        self.set_public(public);
        self.filtered.update(RecentFeedsEvent::Closed);
    }
    pub fn event(
        &mut self,
        event: &LibraryEvent,
        route: Option<(u8, u64)>,
    ) -> Vec<(u8, Vec<ListEffect>)> {
        let mut effects = Vec::new();
        let mut recent_effects = Vec::new();
        let mut filtered_effects = Vec::new();
        self.start_event(event, &mut effects, &mut filtered_effects);
        match event {
            LibraryEvent::Response {
                status,
                retry_after,
                body,
                now_ms,
                ..
            } => {
                self.now_ms = *now_ms;
                let response = Response {
                    status: *status,
                    retry_after: retry_after.as_deref(),
                    body,
                    now_ms: *now_ms,
                };
                self.response(
                    route,
                    response,
                    &mut effects,
                    &mut recent_effects,
                    &mut filtered_effects,
                );
            }
            LibraryEvent::NetworkFailed { .. } => {
                self.network_failed(
                    route,
                    &mut effects,
                    &mut recent_effects,
                    &mut filtered_effects,
                );
            }
            LibraryEvent::Clock {
                now_ms, unix_secs, ..
            } => {
                self.now_ms = *now_ms;
                self.unix_secs = *unix_secs;
                self.requests.clock(
                    *now_ms,
                    self.facts_read.is_some() || self.curator_read.is_some(),
                    &mut effects,
                );
                recent_effects.extend(
                    self.recent
                        .update(RecentFeedsEvent::Clock { now_ms: *now_ms }),
                );
                filtered_effects.extend(
                    self.filtered
                        .update(RecentFeedsEvent::Clock { now_ms: *now_ms }),
                );
            }
            LibraryEvent::AppPaused => {
                self.requests.pause_app();
                self.recent.update(RecentFeedsEvent::AppPaused);
                self.filtered.update(RecentFeedsEvent::AppPaused);
            }
            LibraryEvent::AppResumed => {
                self.resume(&mut effects, &mut recent_effects, &mut filtered_effects);
            }
            LibraryEvent::Closed => {
                self.facts_read = None;
                self.facts_failure = None;
                self.stop_public_reads();
            }
            _ => {}
        }
        self.finish_recent(&mut recent_effects, &mut filtered_effects);
        self.finish_filtered(&mut filtered_effects);
        let mut facts_effects = Vec::new();
        let mut curator_effects = Vec::new();
        if let Some(read) = &mut self.facts_read {
            send(
                &self.base,
                "/v1/feeds/recent",
                read,
                &mut self.requests,
                &mut facts_effects,
            );
        }
        if let Some(read) = &mut self.curator_read {
            send(
                &self.base,
                "/v1/feeds/playlist-publishers",
                read,
                &mut self.requests,
                &mut curator_effects,
            );
        }
        vec![
            (1, effects),
            (1, facts_effects),
            (2, curator_effects),
            (3, recent_effects),
            (FILTERED_PLAYLISTS_SOURCE, filtered_effects),
        ]
    }
    fn resume(
        &mut self,
        effects: &mut Vec<ListEffect>,
        recent_effects: &mut Vec<ListEffect>,
        filtered_effects: &mut Vec<ListEffect>,
    ) {
        if self.facts_failure == Some(ListFailure::Transport) && self.options.link_facts {
            self.start_facts();
        }
        self.requests.resume(
            self.now_ms,
            self.facts_read.is_some() || self.curator_read.is_some(),
            effects,
        );
        recent_effects.extend(self.recent.update(RecentFeedsEvent::AppResumed {
            now_ms: self.now_ms,
        }));
        filtered_effects.extend(self.filtered.update(RecentFeedsEvent::AppResumed {
            now_ms: self.now_ms,
        }));
        if self.public_transport_failed && self.options.list.playlist_links {
            self.start_public(effects);
        }
        if matches!(self.public, PublicPlaylists::TransportFailed) && self.public_open {
            self.restart_playlists(filtered_effects);
        }
    }

    fn network_failed(
        &mut self,
        route: Option<(u8, u64)>,
        effects: &mut Vec<ListEffect>,
        recent_effects: &mut Vec<ListEffect>,
        filtered_effects: &mut Vec<ListEffect>,
    ) {
        match route {
            Some((1, request))
                if repeat_read(&mut self.facts_read, request, &self.requests, effects) =>
            {
                if let Some(read) = self.facts_read.take() {
                    self.fail_facts(&read, ListFailure::Transport);
                }
            }
            Some((2, request))
                if repeat_read(&mut self.curator_read, request, &self.requests, effects) =>
            {
                self.curator_read = None;
                self.public_transport_failed = true;
            }
            Some((source @ (3 | FILTERED_PLAYLISTS_SOURCE), request)) => {
                let (list, effects) = if source == 3 {
                    (&mut self.recent, recent_effects)
                } else {
                    (&mut self.filtered, filtered_effects)
                };
                effects.extend(list.update(RecentFeedsEvent::NetworkFailed { request }));
            }
            _ => {}
        }
    }

    fn start_facts(&mut self) {
        self.facts_failure = None;
        self.facts_read = Some(Read::new(
            vec![
                ("medium", "publisher".into()),
                ("include", "link_facts".into()),
                ("limit", "200".into()),
            ],
            self.unix_secs,
            self.now_ms,
        ));
    }

    fn start_event(
        &mut self,
        event: &LibraryEvent,
        effects: &mut Vec<ListEffect>,
        filtered_effects: &mut Vec<ListEffect>,
    ) {
        let filter_changed = self.changes_public_filter(event);
        match event {
            LibraryEvent::ReadFollowedFeeds {
                now_ms, unix_secs, ..
            } => {
                self.now_ms = *now_ms;
                self.unix_secs = *unix_secs;
            }
            LibraryEvent::NodeOptions { options } => {
                self.options.clone_from(options);
                if !options.link_facts {
                    self.set_facts(None);
                    self.facts_at = None;
                    self.facts_at_ms = None;
                    self.facts_read = None;
                    self.facts_failure = None;
                }
                if !options.list.playlist_links {
                    self.stop_public_reads();
                    self.set_saved_rows(None);
                    self.set_public(PublicPlaylists::Hidden);
                }
                if filter_changed && let Some(filter) = &mut self.filter {
                    filter.fields.clone_from(&options.filter_fields);
                    self.restart_playlists(filtered_effects);
                }
            }
            LibraryEvent::Filter { filter } if filter_changed => {
                self.filter.clone_from(filter);
                self.restart_playlists(filtered_effects);
            }
            LibraryEvent::PublicPlaylistsFilter { on } if filter_changed => {
                self.public_filter_on = *on;
                self.restart_playlists(filtered_effects);
            }
            LibraryEvent::ReadArtistFacts {
                now_ms,
                unix_secs,
                refresh,
            } => {
                self.now_ms = *now_ms;
                self.unix_secs = *unix_secs;
                self.requests.clock(*now_ms, false, effects);
                if self.facts_read.is_none()
                    && (*refresh
                        || self
                            .facts_at_ms
                            .is_none_or(|at| now_ms.saturating_sub(at) >= 3_600_000))
                {
                    if self.options.link_facts {
                        self.start_facts();
                        self.requests.wake(true, effects);
                    } else {
                        self.set_facts(None);
                        self.facts_at = Some(*unix_secs);
                        self.facts_at_ms = Some(*now_ms);
                    }
                }
            }
            LibraryEvent::ReadPublicData { now_ms, unix_secs } => {
                self.now_ms = *now_ms;
                self.unix_secs = *unix_secs;
                self.requests.clock(*now_ms, false, effects);
                self.start_public(effects);
            }
            _ => {}
        }
    }
    fn response(
        &mut self,
        route: Option<(u8, u64)>,
        response: Response<'_>,
        effects: &mut Vec<ListEffect>,
        recent_effects: &mut Vec<ListEffect>,
        filtered_effects: &mut Vec<ListEffect>,
    ) {
        match route {
            Some((1, request)) => {
                if let Some(result) = read_page::<RecentFeedsPage>(
                    &mut self.facts_read,
                    request,
                    &mut self.requests,
                    response,
                    effects,
                ) {
                    match result {
                        Ok(read) => {
                            self.facts_at = Some(read.start);
                            self.facts_at_ms = Some(read.start_ms);
                            self.set_facts(Some(ArtistData {
                                publishers: read.rows,
                                playlist_links: self.options.list.playlist_links,
                            }));
                        }
                        Err(read) => self.fail_facts(&read, ListFailure::Unavailable),
                    }
                }
            }
            Some((2, request)) => {
                if let Some(Ok(read)) = read_page::<PlaylistPublisherResponse>(
                    &mut self.curator_read,
                    request,
                    &mut self.requests,
                    response,
                    effects,
                ) {
                    self.curators = Some(read.rows);
                    self.recent.update(RecentFeedsEvent::Clock {
                        now_ms: self.now_ms,
                    });
                    recent_effects.extend(self.recent.update(RecentFeedsEvent::Open {
                        query: Self::playlist_query(),
                    }));
                }
            }
            Some((source @ (3 | FILTERED_PLAYLISTS_SOURCE), request)) => {
                let (list, effects) = if source == 3 {
                    (&mut self.recent, recent_effects)
                } else {
                    (&mut self.filtered, filtered_effects)
                };
                effects.extend(list.update(RecentFeedsEvent::Response {
                    request,
                    status: response.status,
                    retry_after: response.retry_after.map(str::to_owned),
                    body: response.body.to_vec(),
                    now_ms: response.now_ms,
                }));
            }
            _ => {}
        }
    }
    fn fail_facts(&mut self, read: &Read<FeedResponse>, failure: ListFailure) {
        self.facts_at = Some(read.start);
        self.facts_at_ms = Some(read.start_ms);
        self.set_facts(None);
        self.facts_failure = Some(failure);
    }
}

fn repeat_read<T>(
    read: &mut Option<Read<T>>,
    request: u64,
    requests: &Requests,
    effects: &mut Vec<ListEffect>,
) -> bool {
    read.as_mut()
        .filter(|r| r.page.sending(request))
        .is_some_and(|read| {
            requests.network_failed(&mut read.page, effects);
            read.page.transport_failed()
        })
}

fn send<T>(
    base: &str,
    path: &str,
    read: &mut Read<T>,
    requests: &mut Requests,
    effects: &mut Vec<ListEffect>,
) {
    let mut params = read.params.clone();
    requests.send(
        &mut read.page,
        |cursor| {
            if let Some(cursor) = cursor {
                params.push(("cursor", cursor.into()));
            }
            crate::url::url(base, path, &params)
        },
        effects,
    );
}

/// A finished read: `Ok` has all pages, and `Err` has the read that failed.
type Finished<T> = Result<Read<T>, Read<T>>;

fn read_page<P: Page>(
    current: &mut Option<Read<P::Row>>,
    request: u64,
    requests: &mut Requests,
    response: Response<'_>,
    effects: &mut Vec<ListEffect>,
) -> Option<Finished<P::Row>> {
    let read = current.as_mut().filter(|r| r.page.sending(request))?;
    if let Some(rows) =
        requests.response::<P>(&mut read.page, response, ListFailure::Unavailable, effects)
    {
        read.rows.extend(rows);
        if read.page.has_next_page() {
            read.page.load_more();
        } else {
            return current.take().map(Ok);
        }
    } else if matches!(requests.state(&read.page), RequestState::Failed { .. }) {
        return current.take().map(Err);
    }
    None
}

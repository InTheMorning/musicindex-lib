//! The publisher facts and public Library reads (Rainbrook ADR 0044).

use super::LibraryEvent;
use crate::generated::{
    FeedResponse, Pagination, PlaylistPublisherResponse, PlaylistPublisherRow, RecentFeedsPage,
};
use crate::list_filter::optional_params;
use crate::request::{ListFailure, Page, PagedRequest, RequestState, Requests, Response};
use crate::{
    FilterState, ListEffect, ListFilter, ListState, NodeOptions, RecentFeedRow, RecentFeedsEvent,
    RecentFeedsList, RecentFeedsQuery,
};
use musicindex_language::Language;
use musicindex_search::saved_filter::ListRoute;

impl Page for PlaylistPublisherResponse {
    type Row = PlaylistPublisherRow;
    fn into_parts(self) -> (Vec<Self::Row>, Pagination) {
        (self.data, self.pagination)
    }
}

#[derive(Debug)]
pub(super) struct ArtistData {
    pub publishers: Vec<FeedResponse>,
    pub playlist_links: bool,
}
#[derive(Debug)]
pub(super) struct PublicData {
    pub curators: Vec<PlaylistPublisherRow>,
    pub playlists: Vec<RecentFeedRow>,
    pub filter: FilterState,
    pub curator_filter: FilterState,
    saved: Option<ListFilter>,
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
    public: Option<PublicData>,
    curator_read: Option<Read<PlaylistPublisherRow>>,
    public_start: Option<ListFilter>,
    curator_filter: FilterState,
    curators: Option<Vec<PlaylistPublisherRow>>,
    recent: RecentFeedsList,
    public_active: bool,
    now_ms: u64,
    unix_secs: i64,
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
            public: None,
            curator_read: None,
            public_start: None,
            curator_filter: FilterState::Off,
            curators: None,
            recent: RecentFeedsList::automatic(base),
            public_active: false,
            now_ms: 0,
            unix_secs: 0,
        }
    }
    pub fn requests_mut(&mut self) -> [&mut Requests; 2] {
        [&mut self.requests, self.recent.requests_mut()]
    }
    pub fn facts_state(&self, language: Language) -> ListState {
        self.facts_read.as_ref().map_or(ListState::Idle, |r| {
            self.requests.state(&r.page).view(language)
        })
    }
    pub fn matching(&self) -> Option<&PublicData> {
        self.public.as_ref().filter(|d| d.saved == self.filter)
    }
    fn start_public(&mut self, effects: &mut Vec<ListEffect>) {
        self.public = None;
        self.curator_read = None;
        self.curators = None;
        self.recent.update(RecentFeedsEvent::Closed);
        self.recent.update(RecentFeedsEvent::Clock {
            now_ms: self.now_ms,
        });
        self.public_active = self.options.list.playlist_links;
        if !self.public_active {
            return;
        }
        self.public_start.clone_from(&self.filter);
        let (state, params) =
            optional_params(self.filter.as_ref(), ListRoute::PlaylistPublishers, None);
        let blocked = state.blocks();
        self.curator_filter = state;
        if blocked {
            self.curators = Some(vec![]);
        } else {
            self.curator_read = Some(Read::new(params, self.unix_secs, self.now_ms));
        }
        self.recent.update(RecentFeedsEvent::Filter {
            filter: self.filter.clone(),
        });
        // The curator route completes before the recent list starts, as in Swift.
        self.requests.wake(true, effects);
    }
    fn start_recent(&mut self, effects: &mut Vec<ListEffect>) {
        if self.public_active && self.curators.is_some() {
            effects.extend(self.recent.update(RecentFeedsEvent::Open {
                query: RecentFeedsQuery {
                    artist_key: None,
                    medium: Some("musicL".into()),
                    limit: Some(200),
                    ..RecentFeedsQuery::default()
                },
            }));
        }
    }
    fn finish_public(&mut self, effects: &mut Vec<ListEffect>) {
        if !self.public_active || self.curators.is_none() {
            return;
        }
        let view = self.recent.view(Language::En);
        match view.state {
            ListState::Failed { .. } => {
                self.public = None;
                self.public_active = false;
            }
            ListState::Idle if view.can_load_more => {
                effects.extend(self.recent.update(RecentFeedsEvent::LoadMore));
            }
            ListState::Idle => {
                self.public = Some(PublicData {
                    curators: self.curators.take().unwrap_or_default(),
                    playlists: view.rows,
                    filter: view.filter,
                    curator_filter: self.curator_filter.clone(),
                    saved: self.public_start.clone(),
                });
                self.public_active = false;
            }
            _ => {}
        }
    }
    pub fn event(
        &mut self,
        event: &LibraryEvent,
        route: Option<(u8, u64)>,
    ) -> Vec<(u8, Vec<ListEffect>)> {
        let mut effects = Vec::new();
        let mut recent_effects = Vec::new();
        self.start_event(event, &mut effects, &mut recent_effects);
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
                self.response(route, response, &mut effects, &mut recent_effects);
            }
            LibraryEvent::NetworkFailed { .. } => self.network_failed(route, &mut recent_effects),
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
            }
            LibraryEvent::AppPaused => {
                self.requests.pause_app();
                self.recent.update(RecentFeedsEvent::AppPaused);
            }
            LibraryEvent::AppResumed => {
                self.requests.resume(
                    self.now_ms,
                    self.facts_read.is_some() || self.curator_read.is_some(),
                    &mut effects,
                );
                recent_effects.extend(self.recent.update(RecentFeedsEvent::AppResumed {
                    now_ms: self.now_ms,
                }));
            }
            LibraryEvent::Closed => {
                self.facts_read = None;
                self.curator_read = None;
                self.public_active = false;
                self.recent.update(RecentFeedsEvent::Closed);
            }
            _ => {}
        }
        self.finish_public(&mut recent_effects);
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
        ]
    }
    fn network_failed(&mut self, route: Option<(u8, u64)>, recent_effects: &mut Vec<ListEffect>) {
        match route {
            Some((1, request))
                if self
                    .facts_read
                    .as_ref()
                    .is_some_and(|r| r.page.sending(request)) =>
            {
                self.fail_facts();
            }
            Some((2, request))
                if self
                    .curator_read
                    .as_ref()
                    .is_some_and(|r| r.page.sending(request)) =>
            {
                self.curator_read = None;
                self.public = None;
                self.public_active = false;
            }
            Some((3, request)) => {
                recent_effects.extend(
                    self.recent
                        .update(RecentFeedsEvent::NetworkFailed { request }),
                );
                self.finish_public(recent_effects);
            }
            _ => {}
        }
    }
    fn start_event(
        &mut self,
        event: &LibraryEvent,
        effects: &mut Vec<ListEffect>,
        recent_effects: &mut Vec<ListEffect>,
    ) {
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
                    self.facts = None;
                    self.facts_at = None;
                    self.facts_at_ms = None;
                    self.facts_read = None;
                }
                if !options.list.playlist_links {
                    self.public = None;
                    self.public_active = false;
                    self.curator_read = None;
                    self.recent.update(RecentFeedsEvent::Closed);
                }
            }
            LibraryEvent::Filter { filter } => {
                if self.filter != *filter {
                    self.filter.clone_from(filter);
                    self.start_public(effects);
                    self.start_recent(recent_effects);
                }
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
                        self.facts_read = Some(Read::new(
                            vec![
                                ("medium", "publisher".into()),
                                ("include", "link_facts".into()),
                                ("limit", "200".into()),
                            ],
                            *unix_secs,
                            *now_ms,
                        ));
                        self.requests.wake(true, effects);
                    } else {
                        self.facts = None;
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
                self.start_recent(recent_effects);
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
                            self.facts = Some(ArtistData {
                                publishers: read.rows,
                                playlist_links: self.options.list.playlist_links,
                            });
                        }
                        Err(read) => {
                            self.facts = None;
                            self.facts_at = Some(read.start);
                            self.facts_at_ms = Some(read.start_ms);
                        }
                    }
                }
            }
            Some((2, request)) => {
                if let Some(result) = read_page::<PlaylistPublisherResponse>(
                    &mut self.curator_read,
                    request,
                    &mut self.requests,
                    response,
                    effects,
                ) {
                    if let Ok(read) = result {
                        self.curators = Some(read.rows);
                        self.start_recent(recent_effects);
                    } else {
                        self.public = None;
                        self.public_active = false;
                    }
                }
            }
            Some((3, request)) => {
                recent_effects.extend(self.recent.update(RecentFeedsEvent::Response {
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
    fn fail_facts(&mut self) {
        let read = self.facts_read.take();
        self.facts_at = read.as_ref().map(|r| r.start);
        self.facts_at_ms = read.map(|r| r.start_ms);
        self.facts = None;
    }
}
fn send<T>(
    base: &str,
    path: &str,
    read: &mut Read<T>,
    requests: &mut Requests,
    effects: &mut Vec<ListEffect>,
) {
    let mut params = Vec::new();
    if path.ends_with("playlist-publishers") {
        params.push(("limit", "200".into()));
    }
    params.extend(read.params.clone());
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

//! The Live tab list (musicindex ADR 0125 R-VIEW-1).
//!
//! The app gives the two clocks and runs each effect. All requests share one
//! request state. Each section keeps its earlier rows if its read fails.
//!
//! # Examples
//!
//! ```
//! use musicindex_api::{LiveTabEvent, LiveTabList, ListEffect};
//!
//! let mut tab = LiveTabList::new("https://node.example");
//! let effects = tab.update(LiveTabEvent::Open {
//!     feeds: vec!["feed-guid".into()], artist_keys: vec![],
//!     now_ms: 100, unix_secs: 1_000_000,
//! });
//! assert_eq!(effects.len(), 3);
//! assert!(matches!(&effects[0], ListEffect::Send { url, .. }
//!     if url == "https://node.example/v1/live-items?view=now"));
//! ```

use std::collections::HashSet;

use musicindex_relay_client::live_item::LiveValueTag;

use crate::list_filter::optional_params;
use crate::{FilterState, ListFilter};
use musicindex_search::saved_filter::ListRoute;

use crate::generated::{LiveItemListResponse, LiveItemsPage};
use crate::recent_feeds::RecentFeedsQueryState;
use crate::request::{PagedRequest, Requests, Response};
use crate::url::url;
use crate::{ListEffect, ListState, RecentFeedRow, RecentFeedsQuery, UNAVAILABLE_TEXT};

/// The time between reads, in milliseconds
pub const READ_INTERVAL_MS: u64 = 60_000;
/// The time that an ended item stays, in seconds
pub const RECENTLY_LIVE_SECS: i64 = 604_800;
/// The maximum number of new releases
pub const NEW_RELEASE_COUNT: usize = 20;

/// A section of live items
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LiveTabSection {
    /// Items that are live now.
    LiveNow,
    /// Items that start soon.
    StartingSoon,
    /// Items that ended recently.
    RecentlyLive,
}

/// One live item of the tab
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LiveTabRow {
    /// The live item GUID.
    pub id: String,
    /// The section of the row.
    pub section: LiveTabSection,
    /// The feed GUID.
    pub feed_guid: String,
    /// The item title.
    pub title: String,
    /// The feed title.
    pub feed_title: Option<String>,
    /// The feed image URL with a scheme.
    pub image_url: Option<String>,
    /// The scheduled start in Unix seconds.
    pub scheduled_start: Option<i64>,
    /// The scheduled end in Unix seconds.
    pub scheduled_end: Option<i64>,
    /// The enclosure URL with a scheme.
    pub stream_url: Option<String>,
    /// The live values in feed sequence.
    pub live_values: Vec<LiveValueTag>,
    /// `true` for a row of Live Now.
    pub shows_live_dot: bool,
    /// `true` when the row has a stream URL.
    pub can_play: bool,
}

/// An event for the Live tab
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LiveTabEvent {
    /// Changes the saved filter and starts a new read.
    Filter { filter: Option<ListFilter> },
    /// Opens the tab with the current follows and the two app clocks.
    Open {
        feeds: Vec<String>,
        artist_keys: Vec<String>,
        now_ms: u64,
        unix_secs: i64,
    },
    /// Changes the follows and gives the two app clocks.
    Follows {
        feeds: Vec<String>,
        artist_keys: Vec<String>,
        now_ms: u64,
        unix_secs: i64,
    },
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
    /// Gives the two app clocks.
    Clock { now_ms: u64, unix_secs: i64 },
    /// Closes the tab and stops its read.
    Closed,
    /// Stops new requests until the app resumes.
    AppPaused,
    /// Resumes requests and gives the two app clocks.
    AppResumed { now_ms: u64, unix_secs: i64 },
}

/// The rows and state of the Live tab
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LiveTabView {
    /// The state of the saved filter.
    pub filter: FilterState,
    /// Items that are live now.
    pub live_now: Vec<LiveTabRow>,
    /// Items with the earliest scheduled start first.
    pub starting_soon: Vec<LiveTabRow>,
    /// Items with the newest end first.
    pub recently_live: Vec<LiveTabRow>,
    /// The newest releases from followed artists.
    pub new_releases: Vec<RecentFeedRow>,
    /// The read state.
    pub state: ListState,
    /// The start time of the last completed read.
    pub read_at_ms: Option<u64>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct Follows {
    feeds: Vec<String>,
    artist_keys: Vec<String>,
}
#[derive(Debug)]
struct SectionRead {
    filter_params: Vec<(&'static str, String)>,
    section: LiveTabSection,
    page: PagedRequest,
    rows: Vec<LiveTabRow>,
    ids: HashSet<String>,
    published: bool,
}
impl SectionRead {
    fn new(section: LiveTabSection, enabled: bool, saved: Option<&ListFilter>) -> Self {
        let (filter, filter_params) = optional_params(saved, ListRoute::LiveItems, None);
        Self {
            filter_params,
            section,
            page: PagedRequest::new(enabled && !filter.blocks()),
            rows: Vec::new(),
            ids: HashSet::new(),
            published: false,
        }
    }
    fn send(&mut self, base: &str, requests: &mut Requests, effects: &mut Vec<ListEffect>) {
        let mut pairs = match self.section {
            LiveTabSection::LiveNow => vec![("view", "now".to_owned())],
            LiveTabSection::StartingSoon => vec![("view", "upcoming".to_owned())],
            LiveTabSection::RecentlyLive => {
                vec![("view", "all".to_owned()), ("status", "ended".to_owned())]
            }
        };
        pairs.extend(self.filter_params.clone());
        requests.send(
            &mut self.page,
            |cursor| {
                if let Some(cursor) = cursor {
                    pairs.push(("cursor", cursor.to_owned()));
                }
                url(base, "/v1/live-items", &pairs)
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
        if let Some(rows) =
            requests.response::<LiveItemsPage>(&mut self.page, response, UNAVAILABLE_TEXT, effects)
        {
            for item in rows {
                if self.ids.insert(item.live_item_guid.clone()) {
                    self.rows.push(row(item, self.section));
                }
            }
            if self.page.has_next_page() {
                self.page.load_more();
            }
        }
    }
}
#[derive(Debug)]
struct Read {
    start: u64,
    unix_secs: i64,
    follows: Follows,
    sections: [SectionRead; 3],
    artists: Vec<RecentFeedsQueryState>,
}
impl Read {
    fn states(&self, requests: &Requests) -> Vec<ListState> {
        self.sections
            .iter()
            .map(|s| requests.state(&s.page))
            .chain(self.artists.iter().map(|a| requests.state(&a.page)))
            .collect()
    }
    fn waiting(&self) -> bool {
        self.sections.iter().any(|s| s.page.waiting())
            || self.artists.iter().any(|a| a.page.waiting())
    }
}

/// The Live tab with shared request state and no input or output
#[derive(Debug)]
pub struct LiveTabList {
    filter: Option<ListFilter>,
    base_url: String,
    requests: Requests,
    visible: bool,
    follows: Follows,
    last_follows: Option<Follows>,
    read: Option<Read>,
    view: LiveTabView,
    pending: bool,
    now_ms: u64,
    unix_secs: i64,
}
impl LiveTabList {
    /// Makes a tab with no completed read
    #[must_use]
    pub fn new(base_url: &str) -> Self {
        Self {
            filter: None,
            base_url: base_url.to_owned(),
            requests: Requests::default(),
            visible: false,
            follows: Follows::default(),
            last_follows: None,
            read: None,
            pending: false,
            now_ms: 0,
            unix_secs: 0,
            view: LiveTabView {
                filter: FilterState::Off,
                live_now: Vec::new(),
                starting_soon: Vec::new(),
                recently_live: Vec::new(),
                new_releases: Vec::new(),
                state: ListState::Idle,
                read_at_ms: None,
            },
        }
    }

    /// Applies one event and gives the effects for the app
    pub fn update(&mut self, event: LiveTabEvent) -> Vec<ListEffect> {
        let mut effects = Vec::new();
        let mut wake_again = false;
        let opens = matches!(&event, LiveTabEvent::Open { .. });
        match event {
            LiveTabEvent::Filter { filter } => {
                self.set_filter(filter);
            }
            LiveTabEvent::Open {
                feeds,
                artist_keys,
                now_ms,
                unix_secs,
            }
            | LiveTabEvent::Follows {
                feeds,
                artist_keys,
                now_ms,
                unix_secs,
            } => {
                wake_again = opens;
                self.visible |= opens;
                self.follows = Follows { feeds, artist_keys };
                self.time(now_ms, unix_secs);
                self.pending =
                    self.last_follows.as_ref() != Some(&self.follows) || (opens && self.due());
                self.requests.clock(now_ms, self.waiting(), &mut effects);
            }
            LiveTabEvent::Clock { now_ms, unix_secs } => {
                self.time(now_ms, unix_secs);
                self.requests.clock(now_ms, self.waiting(), &mut effects);
                self.pending |= self.visible && self.due();
            }
            LiveTabEvent::AppResumed { now_ms, unix_secs } => {
                self.time(now_ms, unix_secs);
                self.requests.resume(now_ms, self.waiting(), &mut effects);
                self.pending |= self.visible && self.due();
            }
            LiveTabEvent::AppPaused => {
                self.requests.pause_app();
                return effects;
            }
            LiveTabEvent::Closed => {
                self.visible = false;
                self.read = None;
                self.pending = false;
                return effects;
            }
            LiveTabEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            } => {
                self.response(
                    request,
                    Response {
                        status,
                        retry_after: retry_after.as_deref(),
                        body: &body,
                        now_ms,
                    },
                    &mut effects,
                );
            }
            LiveTabEvent::NetworkFailed { request } => {
                if let Some(read) = &mut self.read {
                    if let Some(section) =
                        read.sections.iter_mut().find(|s| s.page.sending(request))
                    {
                        section.page.fail(UNAVAILABLE_TEXT);
                    } else if let Some(artist) =
                        read.artists.iter_mut().find(|a| a.page.sending(request))
                    {
                        artist.page.fail(UNAVAILABLE_TEXT);
                    }
                }
            }
        }
        self.complete(&mut effects);
        if self.visible && self.read.is_none() && self.pending && self.requests.app_is_active() {
            self.start(&mut effects);
        } else if wake_again && self.visible && self.read.is_none() {
            self.wake(&mut effects);
        }
        if let Some(read) = &mut self.read {
            for section in &mut read.sections {
                section.send(&self.base_url, &mut self.requests, &mut effects);
            }
            for artist in &mut read.artists {
                artist.send(&self.base_url, &mut self.requests, &mut effects);
            }
        }
        self.complete(&mut effects);
        effects
    }
    fn set_filter(&mut self, filter: Option<ListFilter>) {
        self.filter = filter;
        self.read = None;
        self.last_follows = None;
        self.view.live_now.clear();
        self.view.starting_soon.clear();
        self.view.recently_live.clear();
        self.view.new_releases.clear();
        self.view.read_at_ms = None;
        self.view.state = ListState::Idle;
        self.pending = self.visible;
    }
    fn response(&mut self, request: u64, response: Response<'_>, effects: &mut Vec<ListEffect>) {
        if self.read.as_ref().is_none_or(|read| {
            !read
                .sections
                .iter()
                .any(|section| section.page.sending(request))
                && !read
                    .artists
                    .iter()
                    .any(|artist| artist.page.sending(request))
        }) {
            return;
        }
        self.now_ms = response.now_ms;
        if let Some(read) = &mut self.read {
            if let Some(section) = read.sections.iter_mut().find(|s| s.page.sending(request)) {
                section.response(&mut self.requests, response, effects);
            } else if let Some(artist) = read.artists.iter_mut().find(|a| a.page.sending(request)) {
                artist.response(&mut self.requests, response, effects);
            }
        }
    }
    fn time(&mut self, now_ms: u64, unix_secs: i64) {
        self.now_ms = now_ms;
        self.unix_secs = unix_secs;
    }
    fn due(&self) -> bool {
        self.view
            .read_at_ms
            .is_none_or(|at| self.now_ms >= at.saturating_add(READ_INTERVAL_MS))
    }
    fn waiting(&self) -> bool {
        self.read.as_ref().is_some_and(Read::waiting)
    }
    fn wake(&self, effects: &mut Vec<ListEffect>) {
        if let Some(at) = self.view.read_at_ms {
            effects.push(ListEffect::WakeAt {
                at_ms: at.saturating_add(READ_INTERVAL_MS),
            });
        }
    }
    fn start(&mut self, effects: &mut Vec<ListEffect>) {
        self.pending = false;
        self.read = Some(Read {
            start: self.now_ms,
            unix_secs: self.unix_secs,
            follows: self.follows.clone(),
            sections: [
                LiveTabSection::LiveNow,
                LiveTabSection::StartingSoon,
                LiveTabSection::RecentlyLive,
            ]
            .map(|s| SectionRead::new(s, !self.follows.feeds.is_empty(), self.filter.as_ref())),
            artists: self
                .follows
                .artist_keys
                .iter()
                .map(|key| {
                    RecentFeedsQueryState::with_filter(
                        RecentFeedsQuery {
                            artist_key: Some(key.clone()),
                            ..RecentFeedsQuery::default()
                        },
                        self.filter.as_ref(),
                    )
                })
                .collect(),
        });
        self.requests.wake(self.waiting(), effects);
    }
    fn publish_sections(&mut self) {
        let Some(read) = &mut self.read else {
            return;
        };
        for section in &mut read.sections {
            if section.published || !matches!(self.requests.state(&section.page), ListState::Idle) {
                continue;
            }
            section.published = true;
            let mut rows = std::mem::take(&mut section.rows);
            match section.section {
                LiveTabSection::LiveNow => self.view.live_now = rows,
                LiveTabSection::StartingSoon => {
                    rows.sort_by_key(|r| (r.scheduled_start.is_none(), r.scheduled_start));
                    self.view.starting_soon = rows;
                }
                LiveTabSection::RecentlyLive => {
                    rows.retain(|r| {
                        end(r).is_some_and(|end| {
                            i128::from(read.unix_secs)
                                < i128::from(end) + i128::from(RECENTLY_LIVE_SECS)
                        })
                    });
                    rows.sort_by_key(|r| std::cmp::Reverse(end(r)));
                    self.view.recently_live = rows;
                }
            }
        }
    }
    fn complete(&mut self, effects: &mut Vec<ListEffect>) {
        self.publish_sections();
        let Some(read) = &self.read else {
            return;
        };
        let states = read.states(&self.requests);
        if states
            .iter()
            .any(|s| matches!(s, ListState::Loading | ListState::Paused { .. }))
        {
            return;
        }
        let read = self.read.take().expect("completed read");
        let failed = states.iter().any(|s| matches!(s, ListState::Failed { .. }));
        if !read
            .artists
            .iter()
            .any(|a| matches!(self.requests.state(&a.page), ListState::Failed { .. }))
        {
            let mut ids = HashSet::new();
            let mut rows: Vec<_> = read
                .artists
                .iter()
                .flat_map(|a| a.view(&self.requests).rows)
                .filter(|r| ids.insert(r.feed_guid.clone()))
                .collect();
            rows.sort_by_key(|r| std::cmp::Reverse(r.release_date));
            rows.truncate(NEW_RELEASE_COUNT);
            self.view.new_releases = rows;
        }
        self.view.state = if failed {
            ListState::Failed {
                text: UNAVAILABLE_TEXT.to_owned(),
            }
        } else {
            ListState::Idle
        };
        self.view.read_at_ms = Some(read.start);
        self.pending = read.follows != self.follows;
        self.last_follows = Some(read.follows);
        self.wake(effects);
    }

    /// Gives the rows and state of the tab
    #[must_use]
    pub fn view(&self) -> LiveTabView {
        let mut view = self.view.clone();
        let states = [
            (!self.follows.feeds.is_empty(), ListRoute::LiveItems),
            (!self.follows.artist_keys.is_empty(), ListRoute::FeedsRecent),
        ]
        .into_iter()
        .filter(|(enabled, _)| *enabled)
        .map(|(_, route)| optional_params(self.filter.as_ref(), route, None).0);
        view.filter = FilterState::worst(states)
            .unwrap_or_else(|| FilterState::unrequested(self.filter.as_ref()));
        for rows in [
            &mut view.live_now,
            &mut view.starting_soon,
            &mut view.recently_live,
        ] {
            rows.retain(|r| self.follows.feeds.contains(&r.feed_guid));
        }
        if let Some(read) = &self.read {
            view.state = read
                .states(&self.requests)
                .into_iter()
                .find(|s| matches!(s, ListState::Paused { .. }))
                .unwrap_or(ListState::Loading);
        } else if self.pending && self.visible {
            view.state = ListState::Loading;
        }
        view
    }
}
fn end(row: &LiveTabRow) -> Option<i64> {
    row.scheduled_end.or(row.scheduled_start)
}
fn scheme(value: &str) -> bool {
    let Some((scheme, _)) = value.split_once(':') else {
        return false;
    };
    let mut bytes = scheme.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_alphabetic())
        && bytes.all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
}
fn row(item: LiveItemListResponse, section: LiveTabSection) -> LiveTabRow {
    let stream_url = item.enclosure_url.filter(|s| scheme(s));
    LiveTabRow {
        id: item.live_item_guid,
        section,
        feed_guid: item.feed_guid,
        title: item.title,
        feed_title: item.feed_title,
        image_url: item.feed_image_url.filter(|s| scheme(s)),
        scheduled_start: item.scheduled_start,
        scheduled_end: item.scheduled_end,
        can_play: stream_url.is_some(),
        stream_url,
        live_values: item
            .live_values
            .into_iter()
            .map(|v| LiveValueTag {
                uri: v.uri,
                protocol: v.protocol.unwrap_or_default(),
            })
            .collect(),
        shows_live_dot: section == LiveTabSection::LiveNow,
    }
}

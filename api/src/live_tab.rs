//! The Live tab list (musicindex ADR 0125 R-VIEW-1).
//!
//! The app gives the two clocks and runs each effect. All requests share one
//! request state. Each section keeps its earlier rows if its read fails.
//! Music opens first. The app can select My Stations or Podcasts. The view
//! gives the three segments from the first view. After a `404` answer to the
//! podcast read, Podcasts stays and gives a note (musicindex ADR 0140
//! R-LIVETAB-1 item 3).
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
//! assert_eq!(effects.len(), 4);
//! assert!(matches!(&effects[0], ListEffect::Send { url, .. }
//!     if url == "https://node.example/v1/live-items?view=now"));
//! ```

use std::collections::HashSet;

use musicindex_feed::MediaCandidate;
use musicindex_relay_client::live_item::LiveValueTag;

use crate::list_filter::optional_params;
use crate::{FilterState, ListFilter, MediumGroup};
use musicindex_search::saved_filter::ListRoute;

use crate::generated::{LiveItemListResponse, LiveItemsPage};
use crate::recent_feeds::RecentFeedsQueryState;
use crate::request::{PagedRequest, Requests, Response};
use crate::station::live_item_candidates;
use crate::url::url;
use crate::{
    ListEffect, ListState, NO_PODCASTS_TEXT, RecentFeedRow, RecentFeedsQuery, UNAVAILABLE_TEXT,
};

/// The time between reads, in milliseconds
pub const READ_INTERVAL_MS: u64 = 60_000;
/// The time that an ended item stays, in seconds
pub const RECENTLY_LIVE_SECS: i64 = 604_800;
/// The maximum number of new releases
pub const NEW_RELEASE_COUNT: usize = 20;

/// A segment of the Live tab
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LiveSegment {
    /// The stations and followed sections.
    MyStations,
    /// The music live items.
    Music,
    /// The podcast live items.
    Podcasts,
}
impl LiveSegment {
    const fn index(self) -> usize {
        match self {
            Self::MyStations => 0,
            Self::Music => 1,
            Self::Podcasts => 2,
        }
    }
    const fn group(self) -> MediumGroup {
        match self {
            Self::Podcasts => MediumGroup::Podcast,
            _ => MediumGroup::Music,
        }
    }
}
const SEGMENTS: [LiveSegment; 3] = [
    LiveSegment::MyStations,
    LiveSegment::Music,
    LiveSegment::Podcasts,
];

/// The rows and read state of a catalog segment
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LiveSegmentView {
    /// The saved filter state.
    pub filter: FilterState,
    /// The live rows in time order.
    pub live_now: Vec<LiveTabRow>,
    /// The upcoming rows in time order.
    pub starting_soon: Vec<LiveTabRow>,
    /// The current read state.
    pub state: ListState,
    /// The start time of the last completed read.
    pub read_at_ms: Option<u64>,
    /// The note to show in place of the rows, or `None`. Podcasts gives
    /// [`NO_PODCASTS_TEXT`] after a `404` answer.
    pub note: Option<String>,
}
impl Default for LiveSegmentView {
    fn default() -> Self {
        Self {
            filter: FilterState::Off,
            live_now: vec![],
            starting_soon: vec![],
            state: ListState::Idle,
            read_at_ms: None,
            note: None,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Availability {
    Unknown,
    Present,
    Absent,
}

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
    /// The source route group.
    pub group: MediumGroup,
    /// The status from the index.
    pub status: String,
    /// The feed is in the station list.
    pub added: bool,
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
    /// The first source URL, if present.
    pub stream_url: Option<String>,
    /// The media candidates in trial sequence.
    pub candidates: Vec<MediaCandidate>,
    /// The live values in feed sequence.
    pub live_values: Vec<LiveValueTag>,
    /// The followed section rule, or status `live` for a catalog row.
    pub shows_live_dot: bool,
    /// `true` when the row has a media candidate.
    pub can_play: bool,
}

/// An event for the Live tab
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LiveTabEvent {
    /// Selects the segment and gives the two clocks.
    Segment {
        segment: LiveSegment,
        now_ms: u64,
        unix_secs: i64,
    },
    /// Gives the current station feed GUIDs without a new read.
    Stations { feed_guids: Vec<String> },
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
    /// The three segments in control order.
    pub segments: Vec<LiveSegment>,
    /// The selected segment.
    pub segment: LiveSegment,
    /// The music catalog rows and state.
    pub music: LiveSegmentView,
    /// The podcast catalog rows and state.
    pub podcasts: LiveSegmentView,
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
    group: MediumGroup,
    followed: bool,
    filter_params: Vec<(&'static str, String)>,
    section: LiveTabSection,
    page: PagedRequest,
    rows: Vec<LiveTabRow>,
    ids: HashSet<String>,
    published: bool,
}
impl SectionRead {
    fn new(
        section: LiveTabSection,
        enabled: bool,
        saved: Option<&ListFilter>,
        segment: LiveSegment,
    ) -> Self {
        let (filter, filter_params) = segment_filter(saved, segment);
        Self {
            group: segment.group(),
            followed: segment == LiveSegment::MyStations,
            filter_params,
            section,
            page: PagedRequest::new(enabled && !filter.blocks()).with_page_limit(
                if segment == LiveSegment::MyStations {
                    Some(crate::paging::PAGE_LIMIT)
                } else {
                    None
                },
            ),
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
                url(base, &format!("{}/live-items", self.group.path()), &pairs)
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
                    self.rows
                        .push(row(item, self.section, self.group, self.followed));
                }
            }
            if if self.followed {
                self.page.has_next_page()
            } else {
                self.page.can_continue()
            } {
                self.page.load_more();
            }
        }
    }
}
#[derive(Debug)]
struct Read {
    probe: bool,
    start: u64,
    unix_secs: i64,
    follows: Follows,
    sections: Vec<SectionRead>,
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
    reads: [Option<Read>; 3],
    view: LiveTabView,
    pending: [bool; 3],
    availability: Availability,
    station_feeds: HashSet<String>,
    now_ms: u64,
    unix_secs: i64,
}
impl LiveTabList {
    /// Makes a tab with Music selected and no completed read
    #[must_use]
    pub fn new(base_url: &str) -> Self {
        Self {
            filter: None,
            base_url: base_url.to_owned(),
            requests: Requests::default(),
            visible: false,
            follows: Follows::default(),
            last_follows: None,
            reads: std::array::from_fn(|_| None),
            pending: [false; 3],
            availability: Availability::Unknown,
            station_feeds: HashSet::new(),
            now_ms: 0,
            unix_secs: 0,
            view: LiveTabView {
                segments: SEGMENTS.to_vec(),
                segment: LiveSegment::Music,
                music: LiveSegmentView::default(),
                podcasts: LiveSegmentView::default(),
                filter: FilterState::Off,
                live_now: vec![],
                starting_soon: vec![],
                recently_live: vec![],
                new_releases: vec![],
                state: ListState::Idle,
                read_at_ms: None,
            },
        }
    }
    /// Applies one event and gives the effects for the app
    #[expect(
        clippy::too_many_lines,
        reason = "The event match keeps the three segment transitions together."
    )]
    pub fn update(&mut self, event: LiveTabEvent) -> Vec<ListEffect> {
        let mut effects = Vec::new();
        let opens = matches!(&event, LiveTabEvent::Open { .. });
        let mut wake_again = false;
        match event {
            LiveTabEvent::Segment {
                segment,
                now_ms,
                unix_secs,
            } => {
                self.time(now_ms, unix_secs);
                let shown = self.view.segment;
                self.view.segment = segment;
                if self.visible && self.reads_segment(segment) {
                    let opened = if self.view.segment == shown {
                        self.due(shown)
                    } else {
                        self.due_on_open(self.view.segment)
                    };
                    self.pending[self.view.segment.index()] |= opened;
                    self.requests.clock(now_ms, self.waiting(), &mut effects);
                    wake_again = true;
                }
            }
            LiveTabEvent::Stations { feed_guids } => {
                self.station_feeds = feed_guids.into_iter().collect();
            }
            LiveTabEvent::Filter { filter } => {
                self.filter = filter;
                self.reads = std::array::from_fn(|_| None);
                self.last_follows = None;
                self.view.live_now.clear();
                self.view.starting_soon.clear();
                self.view.recently_live.clear();
                self.view.new_releases.clear();
                self.view.read_at_ms = None;
                self.view.state = ListState::Idle;
                self.view.music = LiveSegmentView::default();
                self.view.podcasts = LiveSegmentView::default();
                self.pending = [false; 3];
                if self.visible && self.reads_segment(self.view.segment) {
                    self.pending[self.view.segment.index()] = true;
                }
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
                self.pending[0] = self.last_follows.as_ref() != Some(&self.follows)
                    || (opens && self.due(LiveSegment::MyStations));
                if opens && self.reads_segment(self.view.segment) {
                    self.pending[self.view.segment.index()] |= self.due_on_open(self.view.segment);
                }
                if opens && self.availability == Availability::Unknown && self.reads[2].is_none() {
                    self.pending[2] = true;
                }
                self.requests.clock(now_ms, self.waiting(), &mut effects);
            }
            LiveTabEvent::Clock { now_ms, unix_secs } => {
                self.time(now_ms, unix_secs);
                self.requests.clock(now_ms, self.waiting(), &mut effects);
                if self.visible && self.reads_segment(self.view.segment) {
                    self.pending[self.view.segment.index()] |= self.due(self.view.segment);
                }
            }
            LiveTabEvent::AppResumed { now_ms, unix_secs } => {
                self.time(now_ms, unix_secs);
                self.requests.resume(now_ms, self.waiting(), &mut effects);
                if self.visible && self.reads_segment(self.view.segment) {
                    self.pending[self.view.segment.index()] |= self.due(self.view.segment);
                }
            }
            LiveTabEvent::AppPaused => {
                self.requests.pause_app();
                return effects;
            }
            LiveTabEvent::Closed => {
                self.visible = false;
                self.reads = std::array::from_fn(|_| None);
                self.pending = [false; 3];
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
                for read in self.reads.iter_mut().flatten() {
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
        for segment in SEGMENTS {
            self.complete(segment, &mut effects);
        }
        if self.visible && self.requests.app_is_active() {
            for segment in SEGMENTS {
                let i = segment.index();
                let probe =
                    segment == LiveSegment::Podcasts && self.availability == Availability::Unknown;
                if (segment == self.view.segment || probe) && self.reads[i].is_none() {
                    if self.pending[i] {
                        self.start(segment, &mut effects);
                    } else if wake_again && segment == self.view.segment {
                        self.wake(segment, &mut effects);
                    }
                }
            }
            for segment in SEGMENTS {
                // An open request can finish after a segment change. Its next page waits until that segment shows.
                if segment != self.view.segment
                    && !(segment == LiveSegment::Podcasts
                        && self.reads[2].as_ref().is_some_and(|r| r.probe))
                {
                    continue;
                }
                if let Some(read) = &mut self.reads[segment.index()] {
                    for section in &mut read.sections {
                        section.send(&self.base_url, &mut self.requests, &mut effects);
                    }
                    for artist in &mut read.artists {
                        artist.send(&self.base_url, &mut self.requests, &mut effects);
                    }
                }
            }
        }
        for segment in SEGMENTS {
            self.complete(segment, &mut effects);
        }
        effects
    }
    fn response(&mut self, request: u64, response: Response<'_>, effects: &mut Vec<ListEffect>) {
        let owner = SEGMENTS.into_iter().find(|s| {
            self.reads[s.index()].as_ref().is_some_and(|r| {
                r.sections.iter().any(|s| s.page.sending(request))
                    || r.artists.iter().any(|a| a.page.sending(request))
            })
        });
        let Some(segment) = owner else {
            return;
        };
        self.now_ms = response.now_ms;
        if segment == LiveSegment::Podcasts {
            if response.status == 404 {
                self.availability = Availability::Absent;
                self.reads[2] = None;
                self.pending[2] = false;
                self.view.podcasts = LiveSegmentView::default();
                return;
            }
            if (200..300).contains(&response.status) {
                self.availability = Availability::Present;
            }
        }
        if let Some(read) = &mut self.reads[segment.index()] {
            if let Some(section) = read.sections.iter_mut().find(|s| s.page.sending(request)) {
                section.response(&mut self.requests, response, effects);
            } else if let Some(artist) = read.artists.iter_mut().find(|a| a.page.sending(request)) {
                artist.response(&mut self.requests, response, effects);
            }
        }
    }
    /// After a `404` answer, Podcasts sends no read (musicindex ADR 0140 R-LIVETAB-1 item 3).
    fn reads_segment(&self, segment: LiveSegment) -> bool {
        segment != LiveSegment::Podcasts || self.availability != Availability::Absent
    }
    fn time(&mut self, now_ms: u64, unix_secs: i64) {
        self.now_ms = now_ms;
        self.unix_secs = unix_secs;
    }
    fn read_at(&self, segment: LiveSegment) -> Option<u64> {
        match segment {
            LiveSegment::MyStations => self.view.read_at_ms,
            LiveSegment::Music => self.view.music.read_at_ms,
            LiveSegment::Podcasts => self.view.podcasts.read_at_ms,
        }
    }
    fn due(&self, segment: LiveSegment) -> bool {
        self.reads[segment.index()].is_none()
            && self
                .read_at(segment)
                .is_none_or(|at| self.now_ms >= at.saturating_add(READ_INTERVAL_MS))
    }
    /// A catalog segment reads each time it opens (musicindex ADR 0140 R-LIVETAB-2 item 2).
    fn due_on_open(&self, segment: LiveSegment) -> bool {
        if segment == LiveSegment::MyStations {
            self.due(segment)
        } else {
            self.reads[segment.index()].is_none()
        }
    }
    fn waiting(&self) -> bool {
        self.reads.iter().flatten().any(Read::waiting)
    }
    fn wake(&self, segment: LiveSegment, effects: &mut Vec<ListEffect>) {
        if let Some(at) = self.read_at(segment) {
            effects.push(ListEffect::WakeAt {
                at_ms: at.saturating_add(READ_INTERVAL_MS),
            });
        }
    }
    fn start(&mut self, segment: LiveSegment, effects: &mut Vec<ListEffect>) {
        self.pending[segment.index()] = false;
        let followed = segment == LiveSegment::MyStations;
        let sections = if followed {
            vec![
                LiveTabSection::LiveNow,
                LiveTabSection::StartingSoon,
                LiveTabSection::RecentlyLive,
            ]
        } else {
            vec![LiveTabSection::LiveNow, LiveTabSection::StartingSoon]
        };
        self.reads[segment.index()] = Some(Read {
            probe: segment == LiveSegment::Podcasts && self.availability == Availability::Unknown,
            start: self.now_ms,
            unix_secs: self.unix_secs,
            follows: self.follows.clone(),
            sections: sections
                .into_iter()
                .map(|s| {
                    SectionRead::new(
                        s,
                        !followed || !self.follows.feeds.is_empty(),
                        self.filter.as_ref(),
                        segment,
                    )
                })
                .collect(),
            artists: if followed {
                self.follows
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
                    .collect()
            } else {
                vec![]
            },
        });
        self.requests.wake(self.waiting(), effects);
    }
    fn publish_sections(&mut self, segment: LiveSegment) {
        let Some(read) = &mut self.reads[segment.index()] else {
            return;
        };
        for section in &mut read.sections {
            if section.published || !matches!(self.requests.state(&section.page), ListState::Idle) {
                continue;
            }
            section.published = true;
            let mut rows = std::mem::take(&mut section.rows);
            if segment == LiveSegment::MyStations {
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
            } else {
                match section.section {
                    LiveTabSection::LiveNow => rows.sort_by_key(|r| {
                        (
                            r.scheduled_start.is_none(),
                            std::cmp::Reverse(r.scheduled_start),
                        )
                    }),
                    _ => rows.sort_by_key(|r| (r.scheduled_start.is_none(), r.scheduled_start)),
                }
                let view = if segment == LiveSegment::Music {
                    &mut self.view.music
                } else {
                    &mut self.view.podcasts
                };
                match section.section {
                    LiveTabSection::LiveNow => view.live_now = rows,
                    _ => view.starting_soon = rows,
                }
            }
        }
    }
    fn complete(&mut self, segment: LiveSegment, effects: &mut Vec<ListEffect>) {
        self.publish_sections(segment);
        let Some(read) = &self.reads[segment.index()] else {
            return;
        };
        let states = read.states(&self.requests);
        if states
            .iter()
            .any(|s| matches!(s, ListState::Loading | ListState::Paused { .. }))
        {
            return;
        }
        let read = self.reads[segment.index()].take().expect("completed read");
        let state = if states.iter().any(|s| matches!(s, ListState::Failed { .. })) {
            ListState::Failed {
                text: UNAVAILABLE_TEXT.into(),
            }
        } else {
            ListState::Idle
        };
        if segment == LiveSegment::MyStations {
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
            self.view.state = state;
            self.view.read_at_ms = Some(read.start);
            self.pending[0] = read.follows != self.follows;
            self.last_follows = Some(read.follows);
        } else {
            let view = if segment == LiveSegment::Music {
                &mut self.view.music
            } else {
                &mut self.view.podcasts
            };
            view.state = state;
            view.read_at_ms = Some(read.start);
        }
        self.wake(segment, effects);
    }
    /// Gives the rows and state of each segment
    #[must_use]
    pub fn view(&self) -> LiveTabView {
        let mut view = self.view.clone();
        view.segments = SEGMENTS.to_vec();
        view.podcasts.note =
            (!self.reads_segment(LiveSegment::Podcasts)).then(|| NO_PODCASTS_TEXT.to_owned());
        let states = [
            (!self.follows.feeds.is_empty(), ListRoute::LiveItems),
            (!self.follows.artist_keys.is_empty(), ListRoute::FeedsRecent),
        ]
        .into_iter()
        .filter(|(enabled, _)| *enabled)
        .map(|(_, route)| optional_params(self.filter.as_ref(), route, None).0);
        view.filter = FilterState::worst(states)
            .unwrap_or_else(|| FilterState::unrequested(self.filter.as_ref()));
        view.music.filter = segment_filter(self.filter.as_ref(), LiveSegment::Music).0;
        view.podcasts.filter = segment_filter(self.filter.as_ref(), LiveSegment::Podcasts).0;
        for rows in [
            &mut view.live_now,
            &mut view.starting_soon,
            &mut view.recently_live,
        ] {
            rows.retain(|r| self.follows.feeds.contains(&r.feed_guid));
        }
        for rows in [
            &mut view.live_now,
            &mut view.starting_soon,
            &mut view.recently_live,
            &mut view.music.live_now,
            &mut view.music.starting_soon,
            &mut view.podcasts.live_now,
            &mut view.podcasts.starting_soon,
        ] {
            for row in rows {
                row.added = self.station_feeds.contains(&row.feed_guid);
            }
        }
        for segment in SEGMENTS {
            let state = match segment {
                LiveSegment::MyStations => &mut view.state,
                LiveSegment::Music => &mut view.music.state,
                LiveSegment::Podcasts => &mut view.podcasts.state,
            };
            if let Some(read) = &self.reads[segment.index()] {
                *state = read
                    .states(&self.requests)
                    .into_iter()
                    .find(|s| matches!(s, ListState::Paused { .. }))
                    .unwrap_or(ListState::Loading);
            } else if self.pending[segment.index()] && self.visible && segment == self.view.segment
            {
                *state = ListState::Loading;
            }
        }
        view
    }
}
fn segment_filter(
    saved: Option<&ListFilter>,
    segment: LiveSegment,
) -> (FilterState, Vec<(&'static str, String)>) {
    if segment == LiveSegment::Podcasts {
        (
            crate::filtered_request(
                &musicindex_search::plan::IndexFilters::default(),
                saved,
                &std::collections::BTreeSet::new(),
            )
            .0,
            vec![],
        )
    } else {
        optional_params(saved, ListRoute::LiveItems, None)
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
fn row(
    item: LiveItemListResponse,
    section: LiveTabSection,
    group: MediumGroup,
    followed: bool,
) -> LiveTabRow {
    let candidates = live_item_candidates(
        item.enclosure_url.as_deref(),
        item.enclosure_type.as_deref(),
        &item.alternate_enclosures,
    );
    let stream_url = candidates
        .first()
        .and_then(|candidate| candidate.sources.first())
        .cloned();
    LiveTabRow {
        group,
        added: false,
        shows_live_dot: if followed {
            section == LiveTabSection::LiveNow
        } else {
            item.status == "live"
        },
        status: item.status,
        id: item.live_item_guid,
        section,
        feed_guid: item.feed_guid,
        title: item.title,
        feed_title: item.feed_title,
        image_url: item.feed_image_url.filter(|s| scheme(s)),
        scheduled_start: item.scheduled_start,
        scheduled_end: item.scheduled_end,
        can_play: !candidates.is_empty(),
        stream_url,
        candidates,
        live_values: item
            .live_values
            .into_iter()
            .map(|v| LiveValueTag {
                uri: v.uri,
                protocol: v.protocol.unwrap_or_default(),
            })
            .collect(),
    }
}

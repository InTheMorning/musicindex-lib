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
//!     feeds: vec!["feed-guid".into()],
//!     now_ms: 100, unix_secs: 1_000_000,
//! });
//! assert_eq!(effects.len(), 4);
//! assert!(matches!(&effects[0], ListEffect::Send { url, .. }
//!     if url == "https://node.example/v1/live-items?view=now"));
//! ```

use crate::row_lines::{RowItem, RowItemKind, RowLine, RowList, RowLive, row_lines};
use musicindex_language::Language;
use std::collections::{HashMap, HashSet};

use musicindex_feed::MediaCandidate;
use musicindex_relay_client::live_item::LiveValueTag;

use crate::list_filter::{
    explicit_list_param, is_explicit, optional_params, retain_visible, shows_explicit,
};
use crate::{FilterState, ListFilter, MediumGroup};
use musicindex_search::saved_filter::ListRoute;

use crate::generated::{FeedResponse, LiveItemListResponse, LiveItemResponse, LiveItemsPage};
use crate::request::{ListFailure, PagedRequest, RequestState, Requests, Response};
use crate::station::live_item_media;
use crate::url::url;
use crate::{ListEffect, ListState, no_podcasts_text};

/// The time between reads, in milliseconds
pub const READ_INTERVAL_MS: u64 = 60_000;
/// The time that an ended item stays, in seconds
pub const RECENTLY_LIVE_SECS: i64 = 604_800;

/// A segment of the Live tab
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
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
    /// A row that shows has an unknown explicit flag.
    pub explicit_unknown: bool,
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
    /// [`no_podcasts_text`] after a `404` answer.
    pub note: Option<String>,
}
impl Default for LiveSegmentView {
    fn default() -> Self {
        Self {
            explicit_unknown: false,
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
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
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
#[expect(
    clippy::struct_excessive_bools,
    reason = "Each flag gives a different property."
)]
pub struct LiveTabRow {
    /// The lines below the title.
    pub lines: Vec<RowLine>,
    /// The row has the explicit mark.
    pub is_explicit: bool,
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
    /// The feed title. `None` for a missing, empty or blank title.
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
    /// The versions in feed sequence.
    pub versions: Vec<MediaCandidate>,
    /// The live values in feed sequence.
    pub live_values: Vec<LiveValueTag>,
    /// The followed section rule, or status `live` for a catalog row.
    pub shows_live_dot: bool,
    /// A `StartingSoon` row cannot play (musicindex ADR 0172 R-PUSH-11 item 1).
    /// Other rows can play if they have a media candidate.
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
        now_ms: u64,
        unix_secs: i64,
    },
    /// Changes the follows and gives the two app clocks.
    Follows {
        feeds: Vec<String>,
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
    /// A row that shows has an unknown explicit flag.
    pub explicit_unknown: bool,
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
    /// The read state.
    pub state: ListState,
    /// The start time of the last completed read.
    pub read_at_ms: Option<u64>,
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
    show_explicit: bool,
    unknown: HashSet<String>,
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
            show_explicit: shows_explicit(saved),
            unknown: HashSet::new(),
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
        if let Some(mut rows) = requests.response::<LiveItemsPage>(
            &mut self.page,
            response,
            ListFailure::Unavailable,
            effects,
        ) {
            let removed_page = retain_visible(&mut rows, self.show_explicit, |row| row.explicit);
            for item in rows {
                if self.ids.insert(item.live_item_guid.clone()) {
                    if !self.show_explicit && item.explicit.is_none() {
                        self.unknown.insert(item.live_item_guid.clone());
                    }
                    self.rows
                        .push(row(item, self.section, self.group, self.followed));
                }
            }
            if self.followed && !removed_page {
                if self.page.has_next_page() {
                    self.page.load_more();
                }
            } else {
                self.page.continue_if(true);
            }
        }
    }
}
#[derive(Debug)]
struct Read {
    probe: bool,
    resumed: bool,
    start: u64,
    unix_secs: i64,
    follows: Vec<String>,
    sections: Vec<SectionRead>,
}
impl Read {
    fn states(&self, requests: &Requests) -> Vec<RequestState> {
        self.sections
            .iter()
            .map(|s| requests.state(&s.page))
            .collect()
    }
    fn waiting(&self) -> bool {
        self.sections.iter().any(|s| s.page.waiting())
    }
}

/// The Live tab with shared request state and no input or output
#[derive(Debug)]
pub struct LiveTabList {
    filter: Option<ListFilter>,
    base_url: String,
    requests: Requests,
    visible: bool,
    follows: Vec<String>,
    last_follows: Option<Vec<String>>,
    reads: [Option<Read>; 3],
    states: [RequestState; 3],
    view: LiveTabView,
    pending: [bool; 3],
    availability: Availability,
    station_feeds: HashSet<String>,
    unknown: HashMap<(LiveSegment, LiveTabSection), HashSet<String>>,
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
            follows: Vec::new(),
            last_follows: None,
            reads: std::array::from_fn(|_| None),
            states: [RequestState::Idle; 3],
            pending: [false; 3],
            availability: Availability::Unknown,
            station_feeds: HashSet::new(),
            unknown: HashMap::new(),
            now_ms: 0,
            unix_secs: 0,
            view: LiveTabView {
                segments: SEGMENTS.to_vec(),
                segment: LiveSegment::Music,
                music: LiveSegmentView::default(),
                podcasts: LiveSegmentView::default(),
                explicit_unknown: false,
                filter: FilterState::Off,
                live_now: vec![],
                starting_soon: vec![],
                recently_live: vec![],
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
                self.unknown.clear();
                self.filter = filter;
                self.reads = std::array::from_fn(|_| None);
                self.last_follows = None;
                self.view.live_now.clear();
                self.view.starting_soon.clear();
                self.view.recently_live.clear();
                self.view.read_at_ms = None;
                self.states = [RequestState::Idle; 3];
                self.view.music = LiveSegmentView::default();
                self.view.podcasts = LiveSegmentView::default();
                self.pending = [false; 3];
                if self.visible && self.reads_segment(self.view.segment) {
                    self.pending[self.view.segment.index()] = true;
                }
            }
            LiveTabEvent::Open {
                feeds,
                now_ms,
                unix_secs,
            }
            | LiveTabEvent::Follows {
                feeds,
                now_ms,
                unix_secs,
            } => {
                wake_again = opens;
                self.visible |= opens;
                self.follows = feeds;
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
                self.resume(now_ms, &mut effects);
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
                let Some(section) = self
                    .reads
                    .iter_mut()
                    .flatten()
                    .flat_map(|read| &mut read.sections)
                    .find(|section| section.page.sending(request))
                else {
                    return effects;
                };
                self.requests
                    .network_failed(&mut section.page, &mut effects);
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
                        self.start(segment, false, &mut effects);
                    } else if wake_again && segment == self.view.segment {
                        self.wake(segment, &mut effects);
                    }
                }
            }
            for segment in SEGMENTS {
                if let Some(read) = &mut self.reads[segment.index()] {
                    let send = segment == self.view.segment || read.probe || read.resumed;
                    for section in &mut read.sections {
                        if send || section.page.repeating_transport() {
                            section.send(&self.base_url, &mut self.requests, &mut effects);
                        }
                    }
                }
            }
        }
        for segment in SEGMENTS {
            self.complete(segment, &mut effects);
        }
        effects
    }
    fn resume(&mut self, now_ms: u64, effects: &mut Vec<ListEffect>) {
        let transport = RequestState::Failed {
            failure: ListFailure::Transport,
        };
        for read in self.reads.iter_mut().flatten() {
            for section in &mut read.sections {
                read.resumed |= section.page.transport_failed();
                section.page.retry_transport();
            }
        }
        self.requests.resume(now_ms, self.waiting(), effects);
        if !self.visible {
            return;
        }
        for segment in SEGMENTS {
            if !self.reads_segment(segment) {
                continue;
            }
            let i = segment.index();
            if self.states[i] == transport && self.reads[i].is_none() {
                self.start(segment, true, effects);
            } else if segment == self.view.segment {
                self.pending[i] |= self.due(segment);
            }
        }
    }

    fn response(&mut self, request: u64, response: Response<'_>, effects: &mut Vec<ListEffect>) {
        let owner = SEGMENTS.into_iter().find(|s| {
            self.reads[s.index()]
                .as_ref()
                .is_some_and(|r| r.sections.iter().any(|s| s.page.sending(request)))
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
        if let Some(section) = self.reads[segment.index()]
            .as_mut()
            .and_then(|read| read.sections.iter_mut().find(|s| s.page.sending(request)))
        {
            section.response(&mut self.requests, response, effects);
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
    fn start(&mut self, segment: LiveSegment, resumed: bool, effects: &mut Vec<ListEffect>) {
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
            resumed,
            start: self.now_ms,
            unix_secs: self.unix_secs,
            follows: self.follows.clone(),
            sections: sections
                .into_iter()
                .map(|s| {
                    SectionRead::new(
                        s,
                        !followed || !self.follows.is_empty(),
                        self.filter.as_ref(),
                        segment,
                    )
                })
                .collect(),
        });
        self.requests.wake(self.waiting(), effects);
    }
    fn publish_sections(&mut self, segment: LiveSegment) {
        let Some(read) = &mut self.reads[segment.index()] else {
            return;
        };
        for section in &mut read.sections {
            if section.published
                || !matches!(self.requests.state(&section.page), RequestState::Idle)
            {
                continue;
            }
            section.published = true;
            self.unknown.insert(
                (segment, section.section),
                std::mem::take(&mut section.unknown),
            );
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
            .any(|s| matches!(s, RequestState::Loading | RequestState::Paused { .. }))
        {
            return;
        }
        let read = self.reads[segment.index()].take().expect("completed read");
        let transport = RequestState::Failed {
            failure: ListFailure::Transport,
        };
        self.states[segment.index()] = if states.contains(&transport) {
            transport
        } else {
            states
                .into_iter()
                .find(|state| matches!(state, RequestState::Failed { .. }))
                .unwrap_or(RequestState::Idle)
        };
        if segment == LiveSegment::MyStations {
            self.view.read_at_ms = Some(read.start);
            self.pending[0] = read.follows != self.follows;
            self.last_follows = Some(read.follows);
        } else {
            let view = if segment == LiveSegment::Music {
                &mut self.view.music
            } else {
                &mut self.view.podcasts
            };
            view.read_at_ms = Some(read.start);
        }
        self.wake(segment, effects);
    }
    /// Gives the rows and state of each segment
    #[must_use]
    pub fn view(&self, language: Language) -> LiveTabView {
        let mut view = self.view.clone();
        view.segments = SEGMENTS.to_vec();
        view.podcasts.note =
            (!self.reads_segment(LiveSegment::Podcasts)).then(|| no_podcasts_text(language));
        view.filter = if self.follows.is_empty() {
            FilterState::unrequested(self.filter.as_ref())
        } else {
            optional_params(self.filter.as_ref(), ListRoute::LiveItems, None).0
        };
        view.music.filter = segment_filter(self.filter.as_ref(), LiveSegment::Music).0;
        view.podcasts.filter = segment_filter(self.filter.as_ref(), LiveSegment::Podcasts).0;
        for rows in [
            &mut view.live_now,
            &mut view.starting_soon,
            &mut view.recently_live,
        ] {
            rows.retain(|r| self.follows.contains(&r.feed_guid));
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
                row.set_lines(language);
            }
        }
        let has_unknown = |segment, rows: &[LiveTabRow]| {
            rows.iter().any(|row| {
                self.unknown
                    .get(&(segment, row.section))
                    .is_some_and(|unknown| unknown.contains(&row.id))
            })
        };
        let stations_unknown = [&view.live_now, &view.starting_soon, &view.recently_live]
            .into_iter()
            .any(|rows| has_unknown(LiveSegment::MyStations, rows));
        for (segment, view) in [
            (LiveSegment::Music, &mut view.music),
            (LiveSegment::Podcasts, &mut view.podcasts),
        ] {
            view.explicit_unknown =
                has_unknown(segment, &view.live_now) || has_unknown(segment, &view.starting_soon);
        }
        view.explicit_unknown = match view.segment {
            LiveSegment::MyStations => stations_unknown,
            LiveSegment::Music => view.music.explicit_unknown,
            LiveSegment::Podcasts => view.podcasts.explicit_unknown,
        };
        for segment in SEGMENTS {
            let state = match segment {
                LiveSegment::MyStations => &mut view.state,
                LiveSegment::Music => &mut view.music.state,
                LiveSegment::Podcasts => &mut view.podcasts.state,
            };
            let current = if let Some(read) = &self.reads[segment.index()] {
                read.states(&self.requests)
                    .into_iter()
                    .find(|s| matches!(s, RequestState::Paused { .. }))
                    .unwrap_or(RequestState::Loading)
            } else if self.pending[segment.index()] && self.visible && segment == self.view.segment
            {
                RequestState::Loading
            } else {
                self.states[segment.index()]
            };
            *state = current.view(language);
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
            explicit_list_param(saved, ListRoute::LiveItems, None)
                .into_iter()
                .collect(),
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
pub(crate) fn feed_live_play_item(
    item: &LiveItemResponse,
    feed: &FeedResponse,
    group: MediumGroup,
    language: Language,
) -> LiveTabRow {
    let mut row = row(
        LiveItemListResponse {
            alternate_enclosures: item.alternate_enclosures.clone(),
            confirming_relay: item.confirming_relay,
            content_link: item.content_link.clone(),
            enclosure_type: item.enclosure_type.clone(),
            enclosure_url: item.enclosure_url.clone(),
            explicit: Some(is_explicit(item.explicit, Some(feed.explicit))),
            feed_guid: feed.feed_guid.clone(),
            feed_image_url: feed.image_url.clone(),
            feed_title: Some(feed.title.clone()),
            in_now_view: item.in_now_view,
            in_upcoming_view: item.in_upcoming_view,
            link: item.link.clone(),
            link_scheme_added: item.link_scheme_added,
            live_item_guid: item.live_item_guid.clone(),
            live_value_protocol: item.live_value_protocol.clone(),
            live_value_uri: item.live_value_uri.clone(),
            live_values: item.live_values.clone(),
            scheduled_end: item.scheduled_end,
            scheduled_start: item.scheduled_start,
            status: item.status.clone(),
            title: item.title.clone(),
        },
        LiveTabSection::LiveNow,
        group,
        true,
    );
    row.set_lines(language);
    row
}

fn row(
    item: LiveItemListResponse,
    section: LiveTabSection,
    group: MediumGroup,
    followed: bool,
) -> LiveTabRow {
    let (candidates, versions) = live_item_media(
        item.enclosure_url.as_deref(),
        item.enclosure_type.as_deref(),
        &item.alternate_enclosures,
    );
    let stream_url = candidates
        .first()
        .and_then(|candidate| candidate.sources.first())
        .cloned();
    LiveTabRow {
        lines: Vec::new(),
        is_explicit: is_explicit(item.explicit, None),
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
        feed_title: item.feed_title.filter(|title| !title.trim().is_empty()),
        image_url: item.feed_image_url.filter(|s| scheme(s)),
        scheduled_start: item.scheduled_start,
        scheduled_end: item.scheduled_end,
        can_play: !candidates.is_empty() && section != LiveTabSection::StartingSoon,
        stream_url,
        candidates,
        versions,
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

impl LiveTabRow {
    fn set_lines(&mut self, language: Language) {
        let facts = RowItem {
            feed_title: self.feed_title.clone().filter(|title| title != &self.title),
            live: if self.shows_live_dot {
                Some(RowLive::Now)
            } else if self.section == LiveTabSection::StartingSoon {
                self.scheduled_start
                    .map(|unix_secs| RowLive::Starts { unix_secs })
            } else {
                None
            },
            ..RowItem::new(RowItemKind::Live)
        };
        self.lines = row_lines(RowList::LiveItems, &facts, language);
    }
}

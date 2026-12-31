//! The newest tracks list of the Tracks browse tab (Rainbrook ADR 0050 items 16
//! to 20, Stophammer ADR 0128).
//!
//! The list reads `GET /v1/recent-tracks` in the sequence of the node. The node
//! limits the tracks of each release across all pages, so the list counts no
//! tracks. A page with no new row continues with no event from the app, because a
//! changed track can move behind the cursor. Each time is in milliseconds on the
//! app clock. The app runs each effect and gives the result as an event.
//!
//! The app opens the list only when [`crate::NodeOptions::recent_tracks`] is
//! `true`.
//!
//! # Examples
//!
//! ```
//! use musicindex_api::{ListEffect, RecentTracksEvent, RecentTracksList};
//!
//! let mut list = RecentTracksList::new("https://node.example");
//! let effects = list.update(RecentTracksEvent::Open);
//! assert!(matches!(&effects[0], ListEffect::Send { request: 1, url, .. }
//!     if url == "https://node.example/v1/recent-tracks?limit=200&max_per_release=2"));
//! ```
use crate::row_lines::{RowItem, RowItemKind, RowLine, RowList, row_lines};
use musicindex_language::Language;
use std::collections::HashSet;

use musicindex_publisher::row_text::track_row_line;
use musicindex_search::saved_filter::ListRoute;

use crate::generated::{ArtistTrackItem, RecentTracksPage};
use crate::list_filter::{is_explicit, optional_params, retain_visible, shows_explicit};
use crate::request::{ListFailure, PagedRequest, Requests, Response, at_edge};
use crate::search_list::track_row_id;
use crate::url::url;
use crate::{FilterState, ListEffect, ListFilter, ListState, RowTarget};

/// The number of rows of one page, which is the maximum of the node.
const PAGE_ROWS: u32 = 200;

/// The maximum number of tracks of one release in the full list (Rainbrook ADR
/// 0050 item 16).
const MAX_PER_RELEASE: u32 = 2;

/// A row of the newest tracks list
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecentTrackRow {
    /// The lines below the title.
    pub lines: Vec<RowLine>,
    /// The row has the explicit mark.
    pub is_explicit: bool,
    /// The stable ID, in the form `track:feed_guid:track_guid`. It is the ID of
    /// the same track in [`crate::SearchList`].
    pub id: String,
    /// The GUID of the feed of the track.
    pub feed_guid: String,
    /// The GUID of the track. Two feeds can have the same track GUID.
    pub track_guid: String,
    /// The title of the track.
    pub title: String,
    /// The second line: the type word and the credit line.
    pub subtitle: String,
    /// `true` when the credit line is the fallback "Unknown artist".
    pub subtitle_is_fallback: bool,
    /// The track image, else the feed image.
    pub image_url: Option<String>,
    /// The duration in seconds, or `None`.
    pub duration_secs: Option<i64>,
    /// The screen that the row opens: the release of the track.
    pub target: RowTarget,
}

/// An event for the newest tracks list
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RecentTracksEvent {
    /// Changes the saved filter and opens the first page again.
    Filter { filter: Option<ListFilter> },
    /// Opens the list, or sends a failed request again.
    Open,
    /// Requests the next page, or sends a failed request again. The list has no
    /// page limit, because the person scrolls it.
    LoadMore,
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

/// The view of the newest tracks list
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecentTracksView {
    /// A row that shows has an unknown explicit flag.
    pub explicit_unknown: bool,
    /// The state of the saved filter.
    pub filter: FilterState,
    /// The rows in the sequence of the node.
    pub rows: Vec<RecentTrackRow>,
    /// The request state.
    pub state: ListState,
    /// The node has more rows.
    pub has_more: bool,
    /// [`RecentTracksEvent::LoadMore`] sends a request.
    pub can_load_more: bool,
}

/// The rows and the request of one open list.
#[derive(Debug)]
struct OpenTracks {
    filter: FilterState,
    filter_params: Vec<(&'static str, String)>,
    page: PagedRequest,
    rows: Vec<ArtistTrackItem>,
    ids: HashSet<String>,
    show_explicit: bool,
}

impl OpenTracks {
    fn new(saved: Option<&ListFilter>) -> Self {
        let (filter, filter_params) = optional_params(saved, ListRoute::RecentTracks, None);
        Self {
            page: PagedRequest::new(!filter.blocks()).with_page_limit(None),
            filter,
            filter_params,
            rows: Vec::new(),
            ids: HashSet::new(),
            show_explicit: shows_explicit(saved),
        }
    }

    fn send(&mut self, base: &str, requests: &mut Requests, effects: &mut Vec<ListEffect>) {
        let mut pairs = vec![
            ("limit", PAGE_ROWS.to_string()),
            ("max_per_release", MAX_PER_RELEASE.to_string()),
        ];
        pairs.extend(self.filter_params.clone());
        requests.send(
            &mut self.page,
            |cursor| {
                if let Some(cursor) = cursor {
                    pairs.push(("cursor", cursor.to_owned()));
                }
                url(base, "/v1/recent-tracks", &pairs)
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
        let Some(mut items) = requests.response::<RecentTracksPage>(
            &mut self.page,
            response,
            ListFailure::Unavailable,
            effects,
        ) else {
            return;
        };
        retain_visible(&mut items, self.show_explicit, |row| row.explicit);
        let known = self.rows.len();
        for row in items {
            if self
                .ids
                .insert(track_row_id(&row.feed_guid, &row.track_guid))
            {
                self.rows.push(row);
            }
        }
        self.page.continue_if(self.rows.len() == known);
    }
}

fn track_row(item: ArtistTrackItem, language: Language) -> RecentTrackRow {
    let line = track_row_line(item.track_artist.as_deref(), language);
    // The node gives an empty text for a feed with no title. The search row of
    // the same track then uses the title of the track.
    let feed_title = if item.feed_title.is_empty() {
        item.title.clone()
    } else {
        item.feed_title
    };
    let facts = RowItem {
        credit: item.track_artist,
        duration_secs: item.duration_secs,
        ..RowItem::new(RowItemKind::Track)
    };
    RecentTrackRow {
        lines: row_lines(RowList::BrowseTracks, &facts, language),
        is_explicit: is_explicit(item.explicit, None),
        id: track_row_id(&item.feed_guid, &item.track_guid),
        target: RowTarget::Release {
            feed_guid: item.feed_guid.clone(),
            title: feed_title,
        },
        feed_guid: item.feed_guid,
        track_guid: item.track_guid,
        title: item.title,
        subtitle: line.text,
        subtitle_is_fallback: line.fallback,
        image_url: item.track_image_url.or(item.feed_image_url),
        duration_secs: item.duration_secs,
    }
}

/// The newest tracks list with its own request state
#[derive(Debug)]
pub struct RecentTracksList {
    filter: Option<ListFilter>,
    base_url: String,
    open: Option<OpenTracks>,
    requests: Requests,
}

impl RecentTracksList {
    /// Makes a list that is not open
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
    pub fn update(&mut self, event: RecentTracksEvent) -> Vec<ListEffect> {
        let mut effects = Vec::new();
        match event {
            RecentTracksEvent::Filter { filter } => {
                self.filter = filter;
                if self.open.is_some() {
                    self.open = Some(OpenTracks::new(self.filter.as_ref()));
                }
                self.requests.wake(self.waiting(), &mut effects);
            }
            RecentTracksEvent::Open => {
                if let Some(open) = &mut self.open {
                    open.page.retry();
                } else {
                    self.open = Some(OpenTracks::new(self.filter.as_ref()));
                }
                self.requests.wake(self.waiting(), &mut effects);
            }
            RecentTracksEvent::LoadMore => {
                if let Some(open) = &mut self.open {
                    open.page.load_more();
                }
            }
            RecentTracksEvent::Response {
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
            RecentTracksEvent::NetworkFailed { request } => {
                if let Some(open) = self.open.as_mut().filter(|open| open.page.sending(request)) {
                    self.requests.network_failed(&mut open.page, &mut effects);
                } else {
                    return effects;
                }
            }
            RecentTracksEvent::Clock { now_ms } => {
                self.requests.clock(now_ms, self.waiting(), &mut effects);
            }
            RecentTracksEvent::Closed => {
                self.open = None;
                return effects;
            }
            RecentTracksEvent::AppPaused => {
                self.requests.pause_app();
                return effects;
            }
            RecentTracksEvent::AppResumed { now_ms } => {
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

    /// Tells if the app sends `LoadMore` at the visible end of the list
    ///
    /// `last_row` is the ID of the last row when the app saw the end, or `None`
    /// for a list with no row. A new row at the end gives `false`. A load, a request
    /// that waits for a 429 pause, a failure and a page that the node repeats also
    /// give `false` (Rainbrook ADR 0050 item 18).
    #[must_use]
    pub fn needs_more(&self, last_row: Option<&str>) -> bool {
        self.open.as_ref().is_some_and(|open| {
            open.page.can_continue()
                && at_edge(
                    open.rows
                        .last()
                        .map(|row| track_row_id(&row.feed_guid, &row.track_guid))
                        .as_deref(),
                    last_row,
                )
        })
    }

    /// Gives the rows and the state of the list
    #[must_use]
    pub fn view(&self, language: Language) -> RecentTracksView {
        self.open.as_ref().map_or_else(
            || RecentTracksView {
                explicit_unknown: false,
                filter: optional_params(self.filter.as_ref(), ListRoute::RecentTracks, None).0,
                rows: Vec::new(),
                state: ListState::Idle,
                has_more: false,
                can_load_more: false,
            },
            |open| RecentTracksView {
                explicit_unknown: !open.show_explicit
                    && open.rows.iter().any(|row| row.explicit.is_none()),
                filter: open.filter.clone(),
                rows: open
                    .rows
                    .iter()
                    .cloned()
                    .map(|item| track_row(item, language))
                    .collect(),
                state: self.requests.state(&open.page).view(language),
                has_more: open.page.has_more,
                can_load_more: open.page.can_load_more(),
            },
        )
    }
}

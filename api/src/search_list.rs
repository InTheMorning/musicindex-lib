//! The search list of the API client (musicindex ADR 0125 R-API-2).
//!
//! One [`SearchList`] holds one search screen: the feed, the track and the
//! publisher request of one text, the scopes Releases, Tracks, Artists and
//! Labels, the scope "All" and the sort of the rows. The app gives each event
//! to [`SearchList::update`], does each effect and shows [`SearchList::view`]
//! (R-VIEW-1).
//!
//! The sources are `BrowserSearch.swift` and `MusicIndexAPI.swift` of Rainbrook
//! at `ad915ba`. The module has no I/O.

use std::cmp::Ordering;
use std::collections::HashSet;

use musicindex_publisher::kind::PublisherRow;
use musicindex_publisher::roles::KnownRole;
use musicindex_publisher::row_text::{
    RowDot, SearchEntity, SearchRow, release_credit_line, search_row_type_word, track_credit_line,
};
use musicindex_search::field_list::Library;
use musicindex_search::name_order::order_key;
use musicindex_search::note::{SearchNote, scope_note, search_note_with};
use musicindex_search::plan::{IndexEntity, IndexSearchPlan, IndexSearchRequest, PlanOptions};
use musicindex_search::query::SearchQuery;
use musicindex_search::request::index_filter_pairs;

use crate::generated::{SearchPage, SearchResponseItem};
use crate::paging::{PAGE_LIMIT, retry_after_secs};
use crate::url::url;

/// The text of a scope with a failed request: a network failure, a status that
/// is not `200`, `400` or `429`, or a body that is not valid. The glossary of
/// musicindex ADR 0087 needs a row for it.
pub const UNAVAILABLE_TEXT: &str = "musicindex is not available";

/// The text of a scope with a `400` response. The glossary of musicindex ADR
/// 0087 needs a row for it.
pub const CANNOT_RUN_TEXT: &str = "musicindex cannot run this search";

/// The options of the node that the app gives to the list.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SearchListOptions {
    /// The options of the search plan (musicindex ADR 0049).
    pub plan: PlanOptions,
    /// `true` when the node states the capability `playlist_links`. The type
    /// word of a publisher row reads it (musicindex ADR 0122 R-CLIENT-4).
    pub playlist_links: bool,
}

/// A scope of the search list, in the sequence of the view.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum SearchScope {
    /// The feed rows.
    Releases,
    /// The track rows.
    Tracks,
    /// The publisher rows with the agreed role `artist`.
    Artists,
    /// The publisher rows with the agreed role `label`.
    Labels,
}

impl SearchScope {
    /// The scopes in the sequence of the view.
    pub const ALL: [SearchScope; 4] = [Self::Releases, Self::Tracks, Self::Artists, Self::Labels];

    /// The request that gives the rows of the scope. Artists and Labels use one
    /// publisher request.
    const fn entity(self) -> IndexEntity {
        match self {
            Self::Releases => IndexEntity::Feed,
            Self::Tracks => IndexEntity::Track,
            Self::Artists | Self::Labels => IndexEntity::Publisher,
        }
    }

    /// The index of [`SearchScope::entity`] in [`OpenSearch::entities`].
    const fn entity_index(self) -> usize {
        match self.entity() {
            IndexEntity::Feed => 0,
            IndexEntity::Track => 1,
            IndexEntity::Publisher => 2,
        }
    }
}

/// The number of rows of each group of the scope "All" (`BrowserSearch.allRowLimit`).
pub const ALL_ROW_LIMIT: usize = 5;

/// The sort of the rows of each scope (`BrowserSearch.Sort` of Rainbrook).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum SearchSort {
    /// The sequence of the node.
    #[default]
    Relevance,
    /// The title from A to Z, by [`order_key`].
    AToZ,
    /// The title from Z to A, by [`order_key`].
    ZToA,
    /// The newest `pub_date` first. A row with no date is last.
    Newest,
    /// The oldest `pub_date` first. A row with no date is last.
    Oldest,
}

impl SearchSort {
    /// The sorts in the sequence of the sort menu.
    pub const ALL: [SearchSort; 5] = [
        Self::Relevance,
        Self::AToZ,
        Self::ZToA,
        Self::Newest,
        Self::Oldest,
    ];

    /// Gives `rows` in this sort. Rows that are equal in the sort keep their
    /// sequence.
    fn sorted(self, mut rows: Vec<SearchListRow>) -> Vec<SearchListRow> {
        match self {
            Self::Relevance => {}
            Self::AToZ | Self::ZToA => {
                let mut keyed: Vec<(String, SearchListRow)> = rows
                    .into_iter()
                    .map(|row| (order_key(&row.title), row))
                    .collect();
                if self == Self::AToZ {
                    keyed.sort_by(|left, right| left.0.cmp(&right.0));
                } else {
                    keyed.sort_by(|left, right| right.0.cmp(&left.0));
                }
                rows = keyed.into_iter().map(|(_, row)| row).collect();
            }
            Self::Newest | Self::Oldest => {
                rows.sort_by(|left, right| match (left.pub_date, right.pub_date) {
                    (Some(left), Some(right)) if self == Self::Newest => right.cmp(&left),
                    (Some(left), Some(right)) => left.cmp(&right),
                    (Some(_), None) => Ordering::Less,
                    (None, Some(_)) => Ordering::Greater,
                    (None, None) => Ordering::Equal,
                });
            }
        }
        rows
    }
}

/// An event that the app gives to [`SearchList::update`]. Each time is the
/// milliseconds of one monotonic clock of the app (R-VIEW-1 item 4).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SearchListEvent {
    /// The person searches for `text`. The same text as the open search sends
    /// again only the requests that failed.
    Open { text: String },
    /// The app is near the end of `scope` and asks for the next page. A scope
    /// that failed sends its failed page again.
    LoadMore { scope: SearchScope },
    /// The HTTP response of the request `request`. `retry_after` is the
    /// `Retry-After` header.
    Response {
        request: u64,
        status: u16,
        retry_after: Option<String>,
        body: Vec<u8>,
        now_ms: u64,
    },
    /// The request `request` gave no HTTP response.
    NetworkFailed { request: u64 },
    /// The time of a [`SearchListEffect::WakeAt`] came.
    Clock { now_ms: u64 },
    /// The screen closed. The list ignores each later response (R-VIEW-3 item 2).
    Closed,
    /// The app went to the background. The list sends no new request until
    /// [`SearchListEvent::AppResumed`] (R-VIEW-3 item 3).
    AppPaused,
    /// The app came back from the background.
    AppResumed { now_ms: u64 },
    /// The person selects `sort` in the sort menu. The sort stays for each
    /// subsequent search of the list.
    Sort { sort: SearchSort },
}

/// An effect that the app does after [`SearchList::update`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SearchListEffect {
    /// Send `GET url`, and give the result as [`SearchListEvent::Response`] or
    /// [`SearchListEvent::NetworkFailed`] with `request`.
    Send { request: u64, url: String },
    /// Give [`SearchListEvent::Clock`] at `at_ms` or later.
    WakeAt { at_ms: u64 },
}

/// The screen that a row opens.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RowTarget {
    /// The release `feed_guid` with the title `title`.
    Release { feed_guid: String, title: String },
    /// The playlist `feed_guid`.
    Playlist { feed_guid: String, title: String },
    /// The curator `feed_guid`.
    Curator { feed_guid: String, name: String },
    /// The artist or label publisher `feed_guid`.
    ArtistPublisher { feed_guid: String, name: String },
}

/// One row of a scope.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SearchListRow {
    /// `entity_type:feed_guid:entity_id`. It is unique in its scope, and it does
    /// not change when a new page comes (R-VIEW-3 item 1).
    pub id: String,
    /// The entity type of the row.
    pub entity: SearchEntity,
    /// The `entity_id` of the row: the feed GUID or the track GUID.
    pub entity_id: String,
    /// The `feed_guid` of the row.
    pub feed_guid: Option<String>,
    /// The `feed_title` of the row.
    pub feed_title: Option<String>,
    /// The title of the row.
    pub title: String,
    /// The type word, or `None` for a row with no type word (R-CLIENT-4).
    pub type_word: Option<String>,
    /// The entity color of the dot.
    pub dot: RowDot,
    /// `true` when the dot is a ring.
    pub hollow: bool,
    /// The credit line, else the release artist.
    pub subtitle: Option<String>,
    /// `true` when the subtitle is the fallback "Unknown artist" (R-CLIENT-3
    /// item 3).
    pub subtitle_is_fallback: bool,
    /// The track image, else the feed image.
    pub image_url: Option<String>,
    /// The `pub_date` of the row, in Unix seconds.
    pub pub_date: Option<i64>,
    /// The duration of a track row, in seconds.
    pub duration_secs: Option<i64>,
    /// The screen that the row opens.
    pub target: RowTarget,
}

/// The load state of a scope.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ScopeState {
    /// No request of the scope is open.
    Idle,
    /// A request of the scope is open, or it waits for the app to resume.
    Loading,
    /// The request of the scope waits for the 429 pause to end at `until_ms`.
    Paused { until_ms: u64 },
    /// The last request of the scope failed. `text` is the text to show.
    Failed { text: String },
}

/// The view of one scope.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SearchScopeView {
    /// The scope.
    pub scope: SearchScope,
    /// The rows in the sort of the list.
    pub rows: Vec<SearchListRow>,
    /// The load state.
    pub state: ScopeState,
    /// `true` when the node has more rows for the request of the scope.
    pub has_more: bool,
    /// `true` when [`SearchListEvent::LoadMore`] sends a request.
    pub can_load_more: bool,
    /// The note of a text or a scope that sends no request (musicindex ADR
    /// 0118 R-QUERY-8).
    pub note: Option<SearchNote>,
}

/// The view of the scope "All": the first rows of each group in the sort of
/// the list (`BrowserSearch.shown(.all)` of Rainbrook).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SearchAllView {
    /// The first [`ALL_ROW_LIMIT`] rows of the scope Releases.
    pub releases: Vec<SearchListRow>,
    /// The first [`ALL_ROW_LIMIT`] rows of the scope Tracks.
    pub tracks: Vec<SearchListRow>,
    /// The first [`ALL_ROW_LIMIT`] publisher rows, also a row with no artist or
    /// label role. The app shows them in the section "Artists and labels".
    pub publishers: Vec<SearchListRow>,
    /// The note of the text (musicindex ADR 0118 R-QUERY-8). A scope note does
    /// not apply to "All".
    pub note: Option<SearchNote>,
}

/// The view of the search list.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SearchListView {
    /// The scopes in the sequence of [`SearchScope::ALL`].
    pub scopes: Vec<SearchScopeView>,
    /// Each publisher row in the sequence of the node, also a row with no
    /// artist or label role.
    pub publishers: Vec<SearchListRow>,
    /// The scope "All".
    pub all: SearchAllView,
    /// The sort of the rows.
    pub sort: SearchSort,
}

/// The state of the request of one entity type.
#[derive(Clone, Debug, Eq, PartialEq)]
enum Load {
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
        text: &'static str,
        cursor: Option<String>,
    },
}

/// The request of one entity type and its rows.
#[derive(Debug)]
struct EntityList {
    entity: IndexEntity,
    /// The request of the entity, or `None` when the plan sends it no request.
    request: Option<IndexSearchRequest>,
    load: Load,
    pages: u32,
    has_more: bool,
    next_cursor: Option<String>,
    rows: Vec<SearchListRow>,
    /// The agreed roles of each row of a publisher request, by index in `rows`.
    roles: Vec<Vec<String>>,
    ids: HashSet<String>,
}

impl EntityList {
    fn new(entity: IndexEntity, request: Option<IndexSearchRequest>) -> Self {
        let load = if request.is_some() {
            Load::Waiting { cursor: None }
        } else {
            Load::Idle
        };
        Self {
            entity,
            request,
            load,
            pages: 0,
            has_more: false,
            next_cursor: None,
            rows: Vec::new(),
            roles: Vec::new(),
            ids: HashSet::new(),
        }
    }

    fn can_load_more(&self) -> bool {
        match self.load {
            Load::Failed { .. } => true,
            Load::Idle => self.has_more && self.next_cursor.is_some() && self.pages < PAGE_LIMIT,
            Load::Sending { .. } | Load::Waiting { .. } => false,
        }
    }

    fn add_page(&mut self, data: Vec<SearchResponseItem>, options: SearchListOptions) {
        for item in data {
            let Some(row) = list_row(&item, options) else {
                continue;
            };
            if self.ids.insert(row.id.clone()) {
                self.roles.push(item.agreed_roles.unwrap_or_default());
                self.rows.push(row);
            }
        }
    }
}

/// The open search.
#[derive(Debug)]
struct OpenSearch {
    text: String,
    /// The note of the text.
    note: Option<SearchNote>,
    /// The note of each scope.
    notes: Vec<(SearchScope, Option<SearchNote>)>,
    entities: [EntityList; 3],
}

/// The search list of one search screen.
#[derive(Debug)]
pub struct SearchList {
    base_url: String,
    options: SearchListOptions,
    search: Option<OpenSearch>,
    next_request: u64,
    /// The end of the 429 pause. It applies to each search of the list.
    paused_until: Option<u64>,
    app_paused: bool,
    sort: SearchSort,
}

impl SearchList {
    /// A list with no open search. `base_url` is the URL of the node, for
    /// example `https://musicindex.org`.
    #[must_use]
    pub fn new(base_url: &str, options: SearchListOptions) -> Self {
        Self {
            base_url: base_url.to_owned(),
            options,
            search: None,
            next_request: 1,
            paused_until: None,
            app_paused: false,
            sort: SearchSort::Relevance,
        }
    }

    /// Changes the state for `event`, and gives the effects for the app to do.
    pub fn update(&mut self, event: SearchListEvent) -> Vec<SearchListEffect> {
        let mut effects = Vec::new();
        match event {
            SearchListEvent::Open { text } => {
                self.open(text);
                // The app can stop its timer when the screen closes, so a new
                // open in a 429 pause gives the wake time again.
                if let Some(until) = self.paused_until.filter(|_| self.has_waiting()) {
                    effects.push(SearchListEffect::WakeAt { at_ms: until });
                }
            }
            SearchListEvent::LoadMore { scope } => self.load_more(scope),
            SearchListEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            } => {
                self.response(
                    request,
                    status,
                    retry_after.as_deref(),
                    &body,
                    now_ms,
                    &mut effects,
                );
                return effects;
            }
            SearchListEvent::NetworkFailed { request } => {
                if let Some(entity) = self.sending(request) {
                    entity.load = Load::Failed {
                        text: UNAVAILABLE_TEXT,
                        cursor: sent_cursor(&entity.load),
                    };
                }
                return effects;
            }
            SearchListEvent::Clock { now_ms } => self.clock(now_ms, &mut effects),
            SearchListEvent::Closed => {
                self.search = None;
                return effects;
            }
            SearchListEvent::AppPaused => {
                self.app_paused = true;
                return effects;
            }
            SearchListEvent::AppResumed { now_ms } => {
                self.app_paused = false;
                self.clock(now_ms, &mut effects);
            }
            SearchListEvent::Sort { sort } => {
                self.sort = sort;
                return effects;
            }
        }
        self.send_waiting(&mut effects);
        effects
    }

    /// Gives the view of the list.
    #[must_use]
    pub fn view(&self) -> SearchListView {
        let scopes: Vec<SearchScopeView> = SearchScope::ALL
            .into_iter()
            .map(|scope| self.scope_view(scope))
            .collect();
        let publishers = self
            .search
            .as_ref()
            .map(|search| search.entities[2].rows.clone())
            .unwrap_or_default();
        let all = self.all_view(&scopes, &publishers);
        SearchListView {
            scopes,
            publishers,
            all,
            sort: self.sort,
        }
    }

    fn all_view(&self, scopes: &[SearchScopeView], publishers: &[SearchListRow]) -> SearchAllView {
        let first = |rows: &[SearchListRow]| rows.iter().take(ALL_ROW_LIMIT).cloned().collect();
        let scope_rows = |scope: SearchScope| {
            scopes
                .iter()
                .find(|view| view.scope == scope)
                .map(|view| first(&view.rows))
                .unwrap_or_default()
        };
        SearchAllView {
            releases: scope_rows(SearchScope::Releases),
            tracks: scope_rows(SearchScope::Tracks),
            publishers: first(&self.sort.sorted(publishers.to_vec())),
            note: self.search.as_ref().and_then(|search| search.note.clone()),
        }
    }

    fn open(&mut self, text: String) {
        if let Some(search) = self.search.as_mut().filter(|search| search.text == text) {
            for entity in &mut search.entities {
                if let Load::Failed { cursor, .. } = &entity.load {
                    entity.load = Load::Waiting {
                        cursor: cursor.clone(),
                    };
                }
            }
            return;
        }
        let query = SearchQuery::parse(&text);
        let plan = IndexSearchPlan::for_query_with(&query, self.options.plan);
        let note = search_note_with(&query, &plan, Library::Absent, self.options.plan);
        let request = |entity| match &plan {
            IndexSearchPlan::Send(request) => request.for_entity(entity),
            IndexSearchPlan::Skip(_) => None,
        };
        let entities = [
            EntityList::new(IndexEntity::Feed, request(IndexEntity::Feed)),
            EntityList::new(IndexEntity::Track, request(IndexEntity::Track)),
            EntityList::new(IndexEntity::Publisher, request(IndexEntity::Publisher)),
        ];
        let notes = SearchScope::ALL
            .into_iter()
            .map(|scope| {
                let entity = scope.entity();
                let sends = entities
                    .iter()
                    .any(|list| list.entity == entity && list.request.is_some());
                let scope_note = match &plan {
                    IndexSearchPlan::Send(_) if !sends => {
                        note.clone().or_else(|| scope_note(&query, &plan, entity))
                    }
                    _ => note.clone(),
                };
                (scope, scope_note)
            })
            .collect();
        self.search = Some(OpenSearch {
            text,
            note,
            notes,
            entities,
        });
    }

    fn load_more(&mut self, scope: SearchScope) {
        let Some(search) = self.search.as_mut() else {
            return;
        };
        let entity = &mut search.entities[scope.entity_index()];
        if !entity.can_load_more() {
            return;
        }
        let cursor = match &entity.load {
            Load::Failed { cursor, .. } => cursor.clone(),
            _ => entity.next_cursor.clone(),
        };
        entity.load = Load::Waiting { cursor };
    }

    fn response(
        &mut self,
        request: u64,
        status: u16,
        retry_after: Option<&str>,
        body: &[u8],
        now_ms: u64,
        effects: &mut Vec<SearchListEffect>,
    ) {
        let options = self.options;
        let Some(entity) = self.sending(request) else {
            return;
        };
        let cursor = sent_cursor(&entity.load);
        match status {
            200 => match serde_json::from_slice::<SearchPage>(body) {
                Ok(SearchPage {
                    data,
                    pagination: Some(pagination),
                    ..
                }) => {
                    entity.add_page(data, options);
                    entity.pages += 1;
                    entity.has_more = pagination.has_more;
                    entity.next_cursor = pagination.cursor;
                    entity.load = Load::Idle;
                }
                _ => {
                    entity.load = Load::Failed {
                        text: UNAVAILABLE_TEXT,
                        cursor,
                    };
                }
            },
            429 => {
                entity.load = Load::Waiting { cursor };
                let until =
                    now_ms.saturating_add(retry_after_secs(retry_after).saturating_mul(1000));
                let until = self
                    .paused_until
                    .map_or(until, |current| current.max(until));
                self.paused_until = Some(until);
                effects.push(SearchListEffect::WakeAt { at_ms: until });
            }
            400 => {
                entity.load = Load::Failed {
                    text: CANNOT_RUN_TEXT,
                    cursor,
                };
            }
            _ => {
                entity.load = Load::Failed {
                    text: UNAVAILABLE_TEXT,
                    cursor,
                };
            }
        }
    }

    /// Ends the 429 pause at or after its time, else gives the wake time again.
    fn clock(&mut self, now_ms: u64, effects: &mut Vec<SearchListEffect>) {
        if let Some(until) = self.paused_until {
            if now_ms >= until {
                self.paused_until = None;
            } else if self.has_waiting() {
                effects.push(SearchListEffect::WakeAt { at_ms: until });
            }
        }
    }

    fn has_waiting(&self) -> bool {
        self.search.as_ref().is_some_and(|search| {
            search
                .entities
                .iter()
                .any(|entity| matches!(entity.load, Load::Waiting { .. }))
        })
    }

    /// Sends each waiting request when no pause applies.
    fn send_waiting(&mut self, effects: &mut Vec<SearchListEffect>) {
        if self.app_paused || self.paused_until.is_some() {
            return;
        }
        let Some(search) = self.search.as_mut() else {
            return;
        };
        for entity in &mut search.entities {
            let Load::Waiting { cursor } = &entity.load else {
                continue;
            };
            let Some(request) = &entity.request else {
                continue;
            };
            let cursor = cursor.clone();
            let id = self.next_request;
            self.next_request += 1;
            effects.push(SearchListEffect::Send {
                request: id,
                url: search_url(&self.base_url, entity.entity, request, cursor.as_deref()),
            });
            entity.load = Load::Sending {
                request: id,
                cursor,
            };
        }
    }

    /// The entity with the open request `request`.
    fn sending(&mut self, request: u64) -> Option<&mut EntityList> {
        self.search.as_mut()?.entities.iter_mut().find(
            |entity| matches!(entity.load, Load::Sending { request: open, .. } if open == request),
        )
    }

    fn scope_view(&self, scope: SearchScope) -> SearchScopeView {
        let Some(search) = &self.search else {
            return SearchScopeView {
                scope,
                rows: Vec::new(),
                state: ScopeState::Idle,
                has_more: false,
                can_load_more: false,
                note: None,
            };
        };
        let entity = &search.entities[scope.entity_index()];
        let role = match scope {
            SearchScope::Artists => Some("artist"),
            SearchScope::Labels => Some("label"),
            SearchScope::Releases | SearchScope::Tracks => None,
        };
        let rows: Vec<SearchListRow> = entity
            .rows
            .iter()
            .zip(&entity.roles)
            .filter(|(_, roles)| role.is_none_or(|role| roles.iter().any(|value| value == role)))
            .map(|(row, _)| row.clone())
            .collect();
        let rows = self.sort.sorted(rows);
        let state = match &entity.load {
            Load::Idle => ScopeState::Idle,
            Load::Sending { .. } => ScopeState::Loading,
            Load::Waiting { .. } => match self.paused_until {
                Some(until_ms) => ScopeState::Paused { until_ms },
                None => ScopeState::Loading,
            },
            Load::Failed { text, .. } => ScopeState::Failed {
                text: (*text).to_owned(),
            },
        };
        let note = search
            .notes
            .iter()
            .find(|(value, _)| *value == scope)
            .and_then(|(_, note)| note.clone());
        SearchScopeView {
            scope,
            rows,
            state,
            has_more: entity.has_more,
            can_load_more: entity.can_load_more(),
            note,
        }
    }
}

/// The cursor of the open request in `load`.
fn sent_cursor(load: &Load) -> Option<String> {
    match load {
        Load::Sending { cursor, .. } => cursor.clone(),
        _ => None,
    }
}

/// The URL of `GET /v1/search` for `entity`, as `MusicIndexRoute.url` of
/// Rainbrook gives it.
fn search_url(
    base: &str,
    entity: IndexEntity,
    request: &IndexSearchRequest,
    cursor: Option<&str>,
) -> String {
    let kind = match entity {
        IndexEntity::Feed => "feed",
        IndexEntity::Track => "track",
        IndexEntity::Publisher => "publisher",
    };
    let mut pairs = vec![("type", kind.to_owned())];
    if let Some(q) = &request.q {
        pairs.push(("q", q.clone()));
    }
    pairs.extend(index_filter_pairs(&request.filters));
    // musicindex ADR 0122 R-CLIENT-4 item 3: the type word of a publisher row
    // needs its link facts (Stophammer ADR 0076 §3).
    if entity == IndexEntity::Publisher {
        pairs.push(("include", "link_facts".to_owned()));
    }
    if let Some(cursor) = cursor {
        pairs.push(("cursor", cursor.to_owned()));
    }
    url(base, "/v1/search", &pairs)
}

/// The row of `item`, or `None` for a row with no title, an unknown entity type
/// or a track with no feed. The source is `BrowserSearch.row` of Rainbrook.
fn list_row(item: &SearchResponseItem, options: SearchListOptions) -> Option<SearchListRow> {
    let title = item.title.clone()?;
    let entity = match item.entity_type.as_str() {
        "feed" => SearchEntity::Feed,
        "track" => SearchEntity::Track,
        "publisher" => SearchEntity::Publisher,
        _ => return None,
    };
    let facts = SearchRow {
        entity,
        medium: item.medium.clone(),
        release_kind: item.release_kind.clone(),
        episode_count: item.episode_count,
        publisher: PublisherRow {
            title: title.clone(),
            release_artist: item.release_artist.clone(),
            release_artist_source: item.release_artist_source.clone(),
            two_way_link_count: item.two_way_link_count,
            two_way_playlist_link_count: item.two_way_playlist_link_count,
            agreed_roles: item.agreed_roles.clone(),
            confirmed_release_artists: item.confirmed_release_artists.clone(),
            first_named_count: item.first_named_count,
        },
    };
    let word = search_row_type_word(&facts, options.playlist_links);
    let feed_guid = item.entity_id.clone();
    let (target, credit) = match entity {
        SearchEntity::Feed if word.dot == RowDot::Playlist => (
            RowTarget::Playlist {
                feed_guid,
                title: title.clone(),
            },
            None,
        ),
        SearchEntity::Feed => (
            RowTarget::Release {
                feed_guid,
                title: title.clone(),
            },
            release_credit_line(
                Some("music"),
                item.release_artist.as_deref(),
                item.release_artist_source.as_deref(),
            ),
        ),
        SearchEntity::Track => (
            RowTarget::Release {
                feed_guid: item.feed_guid.clone()?,
                title: item.feed_title.clone().unwrap_or_else(|| title.clone()),
            },
            track_credit_line(Some("music"), item.track_artist.as_deref()),
        ),
        SearchEntity::Publisher if word.dot == RowDot::Role(KnownRole::Curator) => (
            RowTarget::Curator {
                feed_guid,
                name: title.clone(),
            },
            None,
        ),
        SearchEntity::Publisher => (
            RowTarget::ArtistPublisher {
                feed_guid,
                name: title.clone(),
            },
            None,
        ),
    };
    let is_track = entity == SearchEntity::Track;
    Some(SearchListRow {
        id: format!(
            "{}:{}:{}",
            item.entity_type,
            item.feed_guid.as_deref().unwrap_or_default(),
            item.entity_id
        ),
        entity,
        entity_id: item.entity_id.clone(),
        feed_guid: item.feed_guid.clone(),
        feed_title: item.feed_title.clone(),
        title,
        type_word: word.word,
        dot: word.dot,
        hollow: word.hollow,
        subtitle: credit
            .as_ref()
            .map(|line| line.text.clone())
            .or_else(|| item.release_artist.clone()),
        subtitle_is_fallback: credit.as_ref().is_some_and(|line| line.fallback),
        image_url: item
            .track_image_url
            .clone()
            .or_else(|| item.feed_image_url.clone()),
        pub_date: item.pub_date,
        duration_secs: item.duration_secs.filter(|_| is_track),
        target,
    })
}

//! The search list of the API client (musicindex ADR 0125 R-API-2).
//!
//! One [`SearchList`] holds the requests and the sort of one search screen.
//! The scopes are All, Releases, Tracks, Artists, Backstage and Podcasts.
//! The app gives each event to [`SearchList::update`], does each effect and
//! shows [`SearchList::view`] (R-VIEW-1).
//!
//! The sources are `BrowserSearch.swift` and `MusicIndexAPI.swift` of Rainbrook
//! at `ad915ba`. The module has no I/O.

use crate::is_private_key;
use crate::row_lines::{
    RowItem, RowItemKind, RowLine, RowLineDot, RowList, RowListeningLook, row_lines,
    row_listening_look,
};
use musicindex_language::{Language, Message};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::HashSet;

use musicindex_publisher::kind::{PublisherRow, is_backstage, publisher_scope_roles};
use musicindex_publisher::link_state::LinkState;
use musicindex_publisher::roles::KnownRole;
use musicindex_publisher::row_text::{
    RowDot, SearchEntity, SearchRow, TypeWord, item_type_word, release_credit_line,
    release_type_word, search_row_type_word, track_credit_line,
};
use musicindex_search::field_list::Library;
use musicindex_search::name_order::order_key;
use musicindex_search::note::{SearchNote, scope_note, search_note_with};
use musicindex_search::plan::{IndexEntity, IndexSearchPlan, IndexSearchRequest, PlanOptions};
use musicindex_search::query::SearchQuery;
use musicindex_search::request::index_filter_pairs;

use crate::list_filter::{
    explicit_param, filtered_request, is_explicit, retain_visible, shows_explicit,
};
use crate::{FilterState, ListFilter};

use crate::MediumGroup;
use crate::generated::{SearchPage, SearchResponseItem};
use crate::request::{
    ListEffect, ListFailure, ListState, PagedRequest, Requests, Response, no_podcasts_text,
};
use crate::url::url;

/// Gives the text of a scope with a `400` response
#[must_use]
pub fn cannot_run_text(language: Language) -> String {
    language.text(Message::RequestCannotRunSearch, &[])
}

/// The options of the node that the app gives to the list.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SearchListOptions {
    /// The options of the search plan (musicindex ADR 0049).
    pub plan: PlanOptions,
    /// `true` when the node states the capability `playlist_links`. The type
    /// word of a publisher row reads it (musicindex ADR 0180 R-CLIENT-4).
    pub playlist_links: bool,
    /// `true` when the list sends the podcast request and gives the scope
    /// Podcasts (musicindex ADR 0149). The default is `true`. The node states
    /// no capability for it. After a `404` answer, the scope stays and gives the
    /// note [`no_podcasts_text`] (R-PODSEARCH-2).
    pub podcasts: bool,
    /// The node supports the agreed role filter in publisher search.
    pub search_agreed_role_other_than: bool,
}

impl Default for SearchListOptions {
    fn default() -> Self {
        Self {
            plan: PlanOptions::default(),
            playlist_links: false,
            podcasts: true,
            search_agreed_role_other_than: false,
        }
    }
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
    /// The publisher rows with an agreed role other than `artist`.
    Backstage,
    /// The shows and the episodes of the group `podcast` (musicindex ADR 0149
    /// R-PODSEARCH-1).
    Podcasts,
}

impl SearchScope {
    /// The scopes in the sequence of the view. The view leaves out Podcasts
    /// only when [`SearchListOptions::podcasts`] is `false` (musicindex ADR 0149
    /// R-PODSEARCH-2 item 1).
    pub const ALL: [SearchScope; 5] = [
        Self::Releases,
        Self::Tracks,
        Self::Artists,
        Self::Backstage,
        Self::Podcasts,
    ];

    /// Gives the title of the search scope
    #[must_use]
    pub fn title(self, language: Language) -> String {
        let message = match self {
            Self::Releases => Message::ScopeReleases,
            Self::Tracks => Message::ScopeTracks,
            Self::Artists => Message::ScopeArtists,
            Self::Backstage => Message::ScopeBackstage,
            Self::Podcasts => Message::ScopePodcasts,
        };
        language.text(message, &[])
    }

    /// The index entity that gives the rows of the scope.
    const fn entity(self) -> IndexEntity {
        match self {
            Self::Releases => IndexEntity::Feed,
            Self::Tracks => IndexEntity::Track,
            Self::Artists | Self::Backstage => IndexEntity::Publisher,
            Self::Podcasts => IndexEntity::Podcast,
        }
    }

    /// The index of the list for this scope.
    const fn entity_index(self, separate_backstage: bool) -> usize {
        if matches!(self, Self::Backstage) && separate_backstage {
            return BACKSTAGE_INDEX;
        }
        match self.entity() {
            IndexEntity::Feed => 0,
            IndexEntity::Track => 1,
            IndexEntity::Publisher => 2,
            IndexEntity::Podcast => 3,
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
    fn sorted(self, rows: Vec<SearchListRow>) -> Vec<SearchListRow> {
        self.sorted_by(rows, |row| &row.title, |row| row.pub_date)
    }

    pub(crate) fn sorted_by<T>(
        self,
        mut rows: Vec<T>,
        name: impl Fn(&T) -> &str,
        date: impl Fn(&T) -> Option<i64>,
    ) -> Vec<T> {
        match self {
            Self::Relevance => {}
            Self::AToZ | Self::ZToA => {
                let mut keyed: Vec<_> = rows
                    .into_iter()
                    .map(|row| (order_key(name(&row)), row))
                    .collect();
                keyed.sort_by(|left, right| {
                    if self == Self::AToZ {
                        left.0.cmp(&right.0)
                    } else {
                        right.0.cmp(&left.0)
                    }
                });
                rows = keyed.into_iter().map(|(_, row)| row).collect();
            }
            Self::Newest | Self::Oldest => {
                rows.sort_by(|left, right| match (date(left), date(right)) {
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
    /// Changes the saved filter and opens the first page again.
    Filter { filter: Option<ListFilter> },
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
    /// The time of a [`ListEffect::WakeAt`] came.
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

/// The screen that a row opens.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RowTarget {
    /// The release `feed_guid` with the title `title`.
    Release { feed_guid: String, title: String },
    /// The track `track_guid` of a music release.
    Track {
        feed_guid: String,
        track_guid: String,
        title: String,
    },
    /// The playlist `feed_guid`.
    Playlist { feed_guid: String, title: String },
    /// The curator `feed_guid`.
    Curator { feed_guid: String, name: String },
    /// The artist or label publisher `feed_guid`.
    ArtistPublisher { feed_guid: String, name: String },
    /// The show `feed_guid` in the group `podcast` (musicindex ADR 0149
    /// R-PODSEARCH-1 item 5).
    Show { feed_guid: String, title: String },
    /// The episode `track_guid` of the show `feed_guid` in the group `podcast`
    /// (musicindex ADR 0149 R-PODSEARCH-1 item 5).
    Episode {
        feed_guid: String,
        track_guid: String,
        title: String,
    },
    /// The releases of the artist name `artist_key`, which has no feed.
    ArtistName { artist_key: String, name: String },
    /// A search for `query`. A release credit with no page gives this target
    /// (musicindex ADR 0143 R-LINKSTATE-2 items 4 and 5).
    /// A group of singles with no page also gives this target.
    Search { query: String },
}

impl RowTarget {
    /// Tells if the index has the page. An empty GUID and the key of a private feed have no page.
    pub(crate) fn can_open(&self) -> bool {
        let public = |guid: &str| !guid.is_empty() && !is_private_key(guid);
        match self {
            Self::Release { feed_guid, .. }
            | Self::Playlist { feed_guid, .. }
            | Self::Curator { feed_guid, .. }
            | Self::ArtistPublisher { feed_guid, .. }
            | Self::Show { feed_guid, .. } => public(feed_guid),
            Self::Track {
                feed_guid,
                track_guid,
                ..
            }
            | Self::Episode {
                feed_guid,
                track_guid,
                ..
            } => public(feed_guid) && public(track_guid),
            Self::ArtistName { .. } | Self::Search { .. } => true,
        }
    }
}

/// One row of a scope.
#[derive(Clone, Debug, PartialEq)]
pub struct SearchListRow {
    /// The lines below the title.
    pub lines: Vec<RowLine>,
    /// The played fraction and title color.
    pub listening: RowListeningLook,
    /// The row has the explicit mark.
    pub is_explicit: bool,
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
    /// The entity color of the row
    ///
    /// The app uses this color for the logo shape when the artwork is missing.
    pub dot: RowDot,
    /// `true` when the dot is a ring.
    pub hollow: bool,
    /// The link state of a publisher row (musicindex ADR 0143). `None` on each
    /// other row. With a state, `type_word` is the row text of R-LINKSTATE-2
    /// item 2. A claim has the word "Claim" (R-LINKSTATE-4 item 2).
    pub link_state: Option<LinkState>,
    /// The credit line, else the release artist.
    pub subtitle: Option<String>,
    /// `true` when the subtitle is the fallback "Unknown artist" (R-CLIENT-3
    /// item 3).
    pub subtitle_is_fallback: bool,
    /// The track image, else the feed image.
    pub image_url: Option<String>,
    /// The cover image URLs of the publisher's releases.
    pub cover_image_urls: Vec<String>,
    /// The `pub_date` of the row, in Unix seconds.
    pub pub_date: Option<i64>,
    /// The duration of a track row, in seconds.
    pub duration_secs: Option<i64>,
    /// The screen that the row opens.
    pub target: RowTarget,
}

/// The view of one scope.
#[derive(Clone, Debug, PartialEq)]
pub struct SearchScopeView {
    /// A row that shows has an unknown explicit flag.
    pub explicit_unknown: bool,
    /// The state of the saved filter.
    pub filter: FilterState,
    /// The scope.
    pub scope: SearchScope,
    /// The rows in the sort of the list.
    pub rows: Vec<SearchListRow>,
    /// The load state.
    pub state: ListState,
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
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchAllView {
    /// A row that shows has an unknown explicit flag.
    pub explicit_unknown: bool,
    /// The state of the saved filter.
    pub filter: FilterState,
    /// The first [`ALL_ROW_LIMIT`] rows of the scope Releases.
    pub releases: Vec<SearchListRow>,
    /// The first [`ALL_ROW_LIMIT`] rows of the scope Tracks.
    pub tracks: Vec<SearchListRow>,
    /// The first [`ALL_ROW_LIMIT`] publisher rows, also a row with no artist or
    /// label role. The app shows them in the section "Artists and labels".
    pub publishers: Vec<SearchListRow>,
    /// The first [`ALL_ROW_LIMIT`] rows of the scope Podcasts, for the section
    /// "Podcasts" after the music sections. `None` when the view has no scope
    /// Podcasts or after a `404` answer, so the section does not show (musicindex
    /// ADR 0149 R-PODSEARCH-1 item 3 and R-PODSEARCH-2 item 2).
    pub podcasts: Option<Vec<SearchListRow>>,
    /// The note of the text (musicindex ADR 0118 R-QUERY-8). A scope note does
    /// not apply to "All".
    pub note: Option<SearchNote>,
}

/// The view of the search list.
#[derive(Clone, Debug, PartialEq)]
pub struct SearchListView {
    /// A row that shows has an unknown explicit flag.
    pub explicit_unknown: bool,
    /// The state of the saved filter.
    pub filter: FilterState,
    /// The scopes in the sequence of [`SearchScope::ALL`]. Podcasts is absent
    /// only when [`SearchListOptions::podcasts`] is `false`.
    pub scopes: Vec<SearchScopeView>,
    /// Each publisher row in the sequence of the node, also a row with no
    /// artist or label role.
    pub publishers: Vec<SearchListRow>,
    /// The scope "All".
    pub all: SearchAllView,
    /// The sort of the rows.
    pub sort: SearchSort,
}

#[derive(Debug)]
struct PublisherScopes {
    artists: bool,
    backstage: bool,
}

/// The request of one entity type and its rows.
#[derive(Debug)]
struct EntityList {
    backstage_only: bool,
    filter: FilterState,
    entity: IndexEntity,
    /// The request of the entity, or `None` when the plan sends it no request.
    request: Option<IndexSearchRequest>,
    page: PagedRequest,
    rows: Vec<SearchResponseItem>,
    /// The scope membership of each row of a publisher request, by index in `rows`.
    publisher_scopes: Vec<PublisherScopes>,
    ids: HashSet<String>,
}

impl EntityList {
    fn new(
        entity: IndexEntity,
        request: Option<IndexSearchRequest>,
        saved: Option<&ListFilter>,
    ) -> Self {
        let (filter, request) =
            request.map_or((FilterState::unrequested(saved), None), |mut request| {
                let fields = saved
                    .map(|saved| saved.fields.search_fields(entity))
                    .unwrap_or_default();
                let (state, filters) = filtered_request(&request.filters, saved, &fields);
                (
                    state,
                    filters.map(|filters| {
                        *request.filters = filters;
                        request
                    }),
                )
            });
        Self {
            backstage_only: false,
            filter,
            entity,
            // Only `LoadMore` of the app gets a next page, so no limit applies.
            page: PagedRequest::new(request.is_some()).with_page_limit(None),
            request,
            rows: Vec::new(),
            publisher_scopes: Vec::new(),
            ids: HashSet::new(),
        }
    }

    fn add_page(&mut self, data: Vec<SearchResponseItem>, options: SearchListOptions) {
        for item in data {
            let Some(title) = item.title.as_deref() else {
                continue;
            };
            match item.entity_type.as_str() {
                "feed" => {}
                "track" if item.feed_guid.is_some() => {}
                "publisher" if self.entity != IndexEntity::Podcast => {}
                _ => continue,
            }
            let id = search_item_id(&item);
            if self.ids.contains(&id) {
                continue;
            }
            if self.entity == IndexEntity::Publisher {
                let facts = publisher_facts(&item, title);
                let backstage = is_backstage(&facts);
                if self.backstage_only {
                    if !backstage {
                        continue;
                    }
                } else {
                    self.publisher_scopes.push(PublisherScopes {
                        artists: publisher_scope_roles(&facts, options.playlist_links)
                            .contains(&KnownRole::Artist),
                        backstage,
                    });
                }
            }
            self.ids.insert(id);
            self.rows.push(item);
        }
    }
}

const BACKSTAGE_INDEX: usize = 4;

/// The open search.
#[derive(Debug)]
struct OpenSearch {
    text: String,
    /// The plan of the text. Two texts with one plan have the same requests.
    plan: IndexSearchPlan,
    entities: [EntityList; 5],
}

/// The search list of one search screen.
#[derive(Debug)]
pub struct SearchList {
    filter: Option<ListFilter>,
    base_url: String,
    options: SearchListOptions,
    search: Option<OpenSearch>,
    requests: Requests,
    sort: SearchSort,
    /// `true` after a `404` answer to the podcast request: the node has no
    /// group `podcast` (musicindex ADR 0149 R-PODSEARCH-2 item 1).
    no_podcasts: bool,
}

impl SearchList {
    /// A list with no open search. `base_url` is the URL of the node, for
    /// example `https://musicindex.org`.
    #[must_use]
    pub fn new(base_url: &str, options: SearchListOptions) -> Self {
        Self {
            filter: None,
            base_url: base_url.to_owned(),
            options,
            search: None,
            requests: Requests::default(),
            sort: SearchSort::Relevance,
            no_podcasts: false,
        }
    }

    /// `true` when the list sends the podcast request and shows the scope
    /// Podcasts.
    fn shows_podcasts(&self) -> bool {
        self.options.podcasts && !self.no_podcasts
    }

    /// Changes the state for `event`, and gives the effects for the app to do.
    pub fn update(&mut self, event: SearchListEvent) -> Vec<ListEffect> {
        let mut effects = Vec::new();
        match event {
            SearchListEvent::Filter { filter } => {
                self.filter = filter;
                if let Some(search) = self.search.take() {
                    self.open(search.text);
                }
                self.requests.wake(self.has_waiting(), &mut effects);
            }
            SearchListEvent::Open { text } => {
                self.open(text);
                // The app can stop its timer when the screen closes, so a new
                // open in a 429 pause gives the wake time again.
                self.requests.wake(self.has_waiting(), &mut effects);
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
            }
            SearchListEvent::NetworkFailed { request } => {
                if let Some(search) = &mut self.search
                    && let Some(entity) = search
                        .entities
                        .iter_mut()
                        .find(|entity| entity.page.sending(request))
                {
                    self.requests.network_failed(&mut entity.page, &mut effects);
                } else {
                    return effects;
                }
            }
            SearchListEvent::Clock { now_ms } => {
                self.requests
                    .clock(now_ms, self.has_waiting(), &mut effects);
            }
            SearchListEvent::Closed => {
                self.search = None;
                return effects;
            }
            SearchListEvent::AppPaused => {
                self.requests.pause_app();
                return effects;
            }
            SearchListEvent::AppResumed { now_ms } => {
                if let Some(search) = &mut self.search {
                    for entity in &mut search.entities {
                        entity.page.retry_transport();
                    }
                }
                self.requests
                    .resume(now_ms, self.has_waiting(), &mut effects);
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
    pub fn view(&self, language: Language) -> SearchListView {
        let query = self
            .search
            .as_ref()
            .map(|search| SearchQuery::parse(&search.text));
        let scopes: Vec<SearchScopeView> = SearchScope::ALL
            .into_iter()
            .filter(|scope| *scope != SearchScope::Podcasts || self.options.podcasts)
            .map(|scope| self.scope_view(scope, query.as_ref(), language))
            .collect();
        let publishers: Vec<_> = self
            .search
            .as_ref()
            .map(|search| {
                search.entities[2]
                    .rows
                    .iter()
                    .filter_map(|item| {
                        list_row(item, RowList::SearchArtists, self.options, language)
                    })
                    .collect()
            })
            .unwrap_or_default();
        let all = self.all_view(&scopes, &publishers, query.as_ref(), language);
        SearchListView {
            explicit_unknown: scopes.iter().any(|scope| scope.explicit_unknown)
                || self.unknown_rows(2, &publishers),
            filter: all.filter.clone(),
            scopes,
            publishers,
            all,
            sort: self.sort,
        }
    }

    fn all_view(
        &self,
        scopes: &[SearchScopeView],
        publishers: &[SearchListRow],
        query: Option<&SearchQuery>,
        language: Language,
    ) -> SearchAllView {
        let first =
            |rows: &[SearchListRow]| rows.iter().take(ALL_ROW_LIMIT).cloned().collect::<Vec<_>>();
        let scope_rows = |scope: SearchScope| {
            scopes
                .iter()
                .find(|view| view.scope == scope)
                .map(|view| first(&view.rows))
                .unwrap_or_default()
        };
        let shown =
            |view: &&SearchScopeView| view.scope != SearchScope::Podcasts || self.shows_podcasts();
        let releases = scope_rows(SearchScope::Releases);
        let tracks = scope_rows(SearchScope::Tracks);
        let publishers = first(&self.sort.sorted(publishers.to_vec()));
        let podcasts = self
            .shows_podcasts()
            .then(|| scope_rows(SearchScope::Podcasts));
        SearchAllView {
            explicit_unknown: self.unknown_rows(0, &releases)
                || self.unknown_rows(1, &tracks)
                || self.unknown_rows(2, &publishers)
                || podcasts
                    .as_ref()
                    .is_some_and(|rows| self.unknown_rows(3, rows)),
            filter: FilterState::worst(
                scopes
                    .iter()
                    .filter(shown)
                    .filter(|view| view.scope != SearchScope::Backstage)
                    .map(|scope| scope.filter.clone()),
            )
            .unwrap_or_default(),
            releases,
            tracks,
            publishers,
            podcasts,
            note: self.search.as_ref().zip(query).and_then(|(search, query)| {
                search_note_with(
                    query,
                    &search.plan,
                    Library::Absent,
                    self.options.plan,
                    language,
                )
            }),
        }
    }

    fn unknown_rows(&self, index: usize, shown: &[SearchListRow]) -> bool {
        !shows_explicit(self.filter.as_ref())
            && !shown.is_empty()
            && self.search.as_ref().is_some_and(|search| {
                search.entities[index]
                    .rows
                    .iter()
                    .filter(|row| row.explicit.is_none())
                    .map(search_item_id)
                    .any(|id| shown.iter().any(|shown| shown.id == id))
            })
    }

    fn open(&mut self, text: String) {
        let query = SearchQuery::parse(&text);
        let plan = IndexSearchPlan::for_query_with(&query, self.options.plan);
        let request = |entity| match &plan {
            IndexSearchPlan::Send(request) => request.for_entity(entity),
            IndexSearchPlan::Skip(_) => None,
        };
        let publisher = request(IndexEntity::Publisher);
        let mut backstage = EntityList::new(
            IndexEntity::Publisher,
            publisher
                .clone()
                .filter(|_| self.options.search_agreed_role_other_than),
            self.filter.as_ref(),
        );
        backstage.backstage_only = true;
        let entities = [
            EntityList::new(
                IndexEntity::Feed,
                request(IndexEntity::Feed),
                self.filter.as_ref(),
            ),
            EntityList::new(
                IndexEntity::Track,
                request(IndexEntity::Track),
                self.filter.as_ref(),
            ),
            EntityList::new(IndexEntity::Publisher, publisher, self.filter.as_ref()),
            EntityList::new(
                IndexEntity::Podcast,
                request(IndexEntity::Podcast).filter(|_| self.shows_podcasts()),
                self.filter.as_ref(),
            ),
            backstage,
        ];
        // A text with the same plan joins the open requests, for example after
        // a second space (musicindex ADR 0125 R-API-1 item 2).
        let entities = match self.search.take() {
            Some(mut open) if open.plan == plan => {
                for entity in &mut open.entities {
                    entity.page.retry();
                }
                open.entities
            }
            _ => entities,
        };
        self.search = Some(OpenSearch {
            text,
            plan,
            entities,
        });
    }

    fn load_more(&mut self, scope: SearchScope) {
        let Some(search) = self.search.as_mut() else {
            return;
        };
        let entity =
            &mut search.entities[scope.entity_index(self.options.search_agreed_role_other_than)];
        entity.page.load_more();
    }

    fn response(
        &mut self,
        request: u64,
        status: u16,
        retry_after: Option<&str>,
        body: &[u8],
        now_ms: u64,
        effects: &mut Vec<ListEffect>,
    ) {
        let Some(search) = &mut self.search else {
            return;
        };
        let Some(entity) = search
            .entities
            .iter_mut()
            .find(|entity| entity.page.sending(request))
        else {
            return;
        };
        // musicindex ADR 0149 R-PODSEARCH-2 item 2: the node has no group
        // `podcast`. The scope gives a note, and no later search sends the request.
        if entity.entity == IndexEntity::Podcast && status == 404 {
            self.no_podcasts = true;
            *entity = EntityList::new(IndexEntity::Podcast, None, self.filter.as_ref());
            return;
        }
        if let Some(mut rows) = self.requests.response::<SearchPage>(
            &mut entity.page,
            Response {
                status,
                retry_after,
                body,
                now_ms,
            },
            ListFailure::CannotRunSearch,
            effects,
        ) {
            let empty = retain_visible(&mut rows, shows_explicit(self.filter.as_ref()), |row| {
                row.explicit
            });
            entity.page.continue_if(empty);
            entity.add_page(rows, self.options);
        }
    }

    fn has_waiting(&self) -> bool {
        self.search
            .as_ref()
            .is_some_and(|search| search.entities.iter().any(|entity| entity.page.waiting()))
    }

    fn send_waiting(&mut self, effects: &mut Vec<ListEffect>) {
        let Some(search) = &mut self.search else {
            return;
        };
        for entity in &mut search.entities {
            if let Some(request) = &entity.request {
                self.requests.send(
                    &mut entity.page,
                    |cursor| {
                        search_url(
                            &self.base_url,
                            self.filter.as_ref(),
                            entity.entity,
                            request,
                            entity.backstage_only,
                            cursor,
                        )
                    },
                    effects,
                );
            }
        }
    }

    /// Tells if the app sends `LoadMore` at the visible end of `scope`
    ///
    /// `last_row` is the ID of the last row and `rows` is the number of rows when the
    /// app saw the end. A sort can put a new row above the last row, so the number
    /// also counts. A new row, a load, a failure and a page that the node repeats give
    /// `false`. A request of this scope that waits for a 429 pause also gives `false`.
    /// In the pause of a different scope, `LoadMore` waits for the end of the pause
    /// (Rainbrook ADR 0050 item 18).
    #[must_use]
    pub fn needs_more(&self, scope: SearchScope, last_row: Option<&str>, rows: u32) -> bool {
        let Some(search) = &self.search else {
            return false;
        };
        let entity =
            &search.entities[scope.entity_index(self.options.search_agreed_role_other_than)];
        if !entity.page.can_continue() {
            return false;
        }
        let shown = self.scope_rows(scope, entity);
        shown.is_empty()
            || (shown.len() == rows as usize
                && shown.last().map(|row| search_item_id(row)).as_deref() == last_row)
    }

    fn scope_rows<'a>(
        &self,
        scope: SearchScope,
        entity: &'a EntityList,
    ) -> Vec<&'a SearchResponseItem> {
        let rows = entity
            .rows
            .iter()
            .enumerate()
            .filter(|(index, _)| match scope {
                SearchScope::Artists => entity.publisher_scopes[*index].artists,
                SearchScope::Backstage => {
                    entity.backstage_only || entity.publisher_scopes[*index].backstage
                }
                SearchScope::Releases | SearchScope::Tracks | SearchScope::Podcasts => true,
            })
            .map(|(_, row)| row)
            .collect();
        self.sort.sorted_by(
            rows,
            |row| row.title.as_deref().unwrap_or_default(),
            |row| row.pub_date,
        )
    }

    fn scope_view(
        &self,
        scope: SearchScope,
        query: Option<&SearchQuery>,
        language: Language,
    ) -> SearchScopeView {
        if scope == SearchScope::Podcasts && self.no_podcasts {
            return SearchScopeView {
                explicit_unknown: false,
                filter: FilterState::unrequested(self.filter.as_ref()),
                scope,
                rows: Vec::new(),
                state: ListState::Idle,
                has_more: false,
                can_load_more: false,
                note: Some(SearchNote {
                    title: no_podcasts_text(language),
                    text: String::new(),
                }),
            };
        }
        let Some((search, query)) = self.search.as_ref().zip(query) else {
            return SearchScopeView {
                explicit_unknown: false,
                filter: FilterState::unrequested(self.filter.as_ref()),
                scope,
                rows: Vec::new(),
                state: ListState::Idle,
                has_more: false,
                can_load_more: false,
                note: None,
            };
        };
        let entity =
            &search.entities[scope.entity_index(self.options.search_agreed_role_other_than)];
        let mut unknown = false;
        let rows = self
            .scope_rows(scope, entity)
            .into_iter()
            .filter_map(|item| {
                let row = if entity.entity == IndexEntity::Podcast {
                    podcast_row(item, language)
                } else {
                    list_row(
                        item,
                        match scope {
                            SearchScope::Releases => RowList::SearchReleases,
                            SearchScope::Tracks => RowList::SearchTracks,
                            SearchScope::Artists => RowList::SearchArtists,
                            SearchScope::Backstage => RowList::SearchBackstage,
                            SearchScope::Podcasts => RowList::SearchPodcasts,
                        },
                        self.options,
                        language,
                    )
                };
                unknown |= row.is_some() && item.explicit.is_none();
                row
            })
            .collect();
        let state = self.requests.state(&entity.page).view(language);
        let note = search_note_with(
            query,
            &search.plan,
            Library::Absent,
            self.options.plan,
            language,
        )
        .or_else(|| {
            (matches!(search.plan, IndexSearchPlan::Send(_)) && entity.request.is_none())
                .then(|| scope_note(query, &search.plan, scope.entity(), language))
                .flatten()
        });
        SearchScopeView {
            explicit_unknown: !shows_explicit(self.filter.as_ref()) && unknown,
            filter: entity.filter.clone(),
            scope,
            rows,
            state,
            has_more: entity.page.has_more,
            can_load_more: entity.page.can_load_more(),
            note,
        }
    }
}

/// The URL of `GET /v1/search` for `entity`, as `MusicIndexRoute.url` of
/// Rainbrook gives it. The podcast request is `GET /podcast/v1/search` with no
/// `type`, so one request gives the shows and the episodes (musicindex ADR 0149
/// R-PODSEARCH-1 item 2).
fn search_url(
    base: &str,
    filter: Option<&ListFilter>,
    entity: IndexEntity,
    request: &IndexSearchRequest,
    backstage_only: bool,
    cursor: Option<&str>,
) -> String {
    let kind = match entity {
        IndexEntity::Feed => Some("feed"),
        IndexEntity::Track => Some("track"),
        IndexEntity::Publisher => Some("publisher"),
        IndexEntity::Podcast => None,
    };
    let mut pairs: Vec<(&str, String)> = kind
        .map(|kind| ("type", kind.to_owned()))
        .into_iter()
        .collect();
    if let Some(q) = &request.q {
        pairs.push(("q", q.clone()));
    }
    pairs.extend(index_filter_pairs(&request.filters));
    pairs.extend(explicit_param(filter, |fields, field| {
        fields.search_fields(entity).contains(field)
    }));
    // musicindex ADR 0180 R-CLIENT-4 item 3: the type word of a publisher row
    // needs its link facts (Stophammer ADR 0076 §3).
    if entity == IndexEntity::Publisher {
        pairs.push(("include", "link_facts".to_owned()));
    }
    if backstage_only {
        pairs.push(("agreed_role_other_than", "artist".to_owned()));
    }
    if let Some(cursor) = cursor {
        pairs.push(("cursor", cursor.to_owned()));
    }
    let group = if entity == IndexEntity::Podcast {
        MediumGroup::Podcast
    } else {
        MediumGroup::Music
    };
    url(base, &format!("{}/search", group.path()), &pairs)
}

/// The link facts of `item` with the title `title` (Stophammer ADR 0076 §3).
fn publisher_facts(item: &SearchResponseItem, title: &str) -> PublisherRow {
    PublisherRow {
        title: title.to_owned(),
        release_artist: item.release_artist.clone(),
        release_artist_source: item.release_artist_source.clone(),
        two_way_link_count: item.two_way_link_count,
        two_way_playlist_link_count: item.two_way_playlist_link_count,
        one_way_link_count: item.one_way_link_count,
        agreed_roles: item.agreed_roles.clone(),
        confirmed_release_artists: item.confirmed_release_artists.clone(),
        first_named_count: item.first_named_count,
    }
}

/// The ID of a row, in the form `entity_type:feed_guid:entity_id`.
fn row_id(entity_type: &str, feed_guid: &str, entity_id: &str) -> String {
    format!("{entity_type}:{feed_guid}:{entity_id}")
}

fn search_item_id(item: &SearchResponseItem) -> String {
    row_id(
        &item.entity_type,
        item.feed_guid.as_deref().unwrap_or_default(),
        &item.entity_id,
    )
}

/// The ID of a track row. The same track has one ID in each list.
pub(crate) fn track_row_id(feed_guid: &str, track_guid: &str) -> String {
    row_id("track", feed_guid, track_guid)
}

/// Gives the credit line of a playlist row or a publisher row. Such a row is
/// not a release row, so it gets no "Unknown artist" fallback (musicindex ADR
/// 0180 R-CLIENT-3 item 2). The line is the release artist of the node only
/// when it is a name: an empty text or the source `placeholder` gives no line
/// (ADR 0067 item 78).
pub(crate) fn named_artist_line(
    release_artist: Option<&str>,
    release_artist_source: Option<&str>,
) -> Option<musicindex_publisher::row_text::CreditLine> {
    release_artist
        .filter(|artist| !artist.is_empty())
        .filter(|_| release_artist_source != Some("placeholder"))
        .map(|artist| musicindex_publisher::row_text::CreditLine {
            text: artist.to_owned(),
            fallback: false,
        })
}

/// The row of `item`, or `None` for a row with no title, an unknown entity type
/// or a track with no feed. The source is `BrowserSearch.row` of Rainbrook.
fn list_row(
    item: &SearchResponseItem,
    list: RowList,
    options: SearchListOptions,
    language: Language,
) -> Option<SearchListRow> {
    let title = item.title.clone()?;
    let entity = match item.entity_type.as_str() {
        "feed" => SearchEntity::Feed,
        "track" => SearchEntity::Track,
        "publisher" => SearchEntity::Publisher,
        _ => return None,
    };
    let word = list_type_word(item, entity, &title, options, language);
    let feed_guid = item.entity_id.clone();
    let named_credit = || {
        named_artist_line(
            item.release_artist.as_deref(),
            item.release_artist_source.as_deref(),
        )
    };
    let (target, credit) = match entity {
        SearchEntity::Feed if word.dot == RowDot::Playlist => (
            RowTarget::Playlist {
                feed_guid,
                title: title.clone(),
            },
            named_credit(),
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
                language,
            ),
        ),
        SearchEntity::Track => (
            RowTarget::Release {
                feed_guid: item.feed_guid.clone()?,
                title: item.feed_title.clone().unwrap_or_else(|| title.clone()),
            },
            track_credit_line(Some("music"), item.track_artist.as_deref(), language),
        ),
        SearchEntity::Publisher => (
            publisher_target(word.dot, feed_guid, title.clone()),
            named_credit(),
        ),
    };
    let is_track = entity == SearchEntity::Track;
    let facts = RowItem {
        type_word: word.role_word,
        dot: Some(RowLineDot {
            color: word.dot,
            hollow: word.hollow,
        }),
        link_state: word.state,
        credit: credit
            .as_ref()
            .filter(|line| !line.fallback)
            .map(|line| line.text.clone()),
        count: item
            .two_way_link_count
            .and_then(|count| u64::try_from(count).ok()),
        duration_secs: item.duration_secs.filter(|_| is_track),
        ..RowItem::new(match entity {
            SearchEntity::Feed if word.dot == RowDot::Playlist => RowItemKind::Playlist,
            SearchEntity::Feed => RowItemKind::Release,
            SearchEntity::Track => RowItemKind::Track,
            SearchEntity::Publisher => RowItemKind::Publisher,
        })
    };
    Some(SearchListRow {
        lines: row_lines(list, &facts, language),
        listening: row_listening_look(&facts),
        is_explicit: is_explicit(item.explicit, None),
        id: search_item_id(item),
        entity,
        entity_id: item.entity_id.clone(),
        feed_guid: item.feed_guid.clone(),
        feed_title: item.feed_title.clone(),
        title,
        type_word: word.word,
        dot: word.dot,
        hollow: word.hollow,
        link_state: word.state,
        subtitle: credit.as_ref().map(|line| line.text.clone()),
        subtitle_is_fallback: credit.as_ref().is_some_and(|line| line.fallback),
        image_url: item
            .track_image_url
            .clone()
            .or_else(|| item.feed_image_url.clone()),
        cover_image_urls: if entity == SearchEntity::Publisher {
            item.cover_image_urls.clone().unwrap_or_default()
        } else {
            Vec::new()
        },
        pub_date: item.pub_date,
        duration_secs: item.duration_secs.filter(|_| is_track),
        target,
    })
}

fn list_type_word(
    item: &SearchResponseItem,
    entity: SearchEntity,
    title: &str,
    options: SearchListOptions,
    language: Language,
) -> TypeWord {
    let facts = SearchRow {
        entity,
        medium: item.medium.clone(),
        release_kind: item.release_kind.clone(),
        episode_count: item.episode_count,
        publisher: publisher_facts(item, title),
    };
    search_row_type_word(&facts, options.playlist_links, language)
}

pub(crate) fn publisher_target(dot: RowDot, feed_guid: String, name: String) -> RowTarget {
    if dot == RowDot::Role(KnownRole::Curator) {
        RowTarget::Curator { feed_guid, name }
    } else {
        RowTarget::ArtistPublisher { feed_guid, name }
    }
}

/// The row of `item` of the podcast request: a show or an episode (musicindex
/// ADR 0149 R-PODSEARCH-1 items 5 and 6). It is `None` for a row with no title,
/// a row that is not a feed or a track, or an episode with no feed. The rows use
/// the words "Show" and "Episode" and the author line of a podcast (musicindex
/// ADR 0124 R-PRIVATE-4).
fn podcast_row(item: &SearchResponseItem, language: Language) -> Option<SearchListRow> {
    let title = item.title.clone()?;
    let medium = Some(item.medium.as_deref().unwrap_or("podcast"));
    let (entity, word, dot, target, credit) = match item.entity_type.as_str() {
        "feed" => (
            SearchEntity::Feed,
            release_type_word(medium, None, None, language),
            RowDot::Feed,
            RowTarget::Show {
                feed_guid: item.entity_id.clone(),
                title: title.clone(),
            },
            release_credit_line(
                medium,
                item.release_artist.as_deref(),
                item.release_artist_source.as_deref(),
                language,
            ),
        ),
        "track" => (
            SearchEntity::Track,
            Some(item_type_word(medium, language)),
            RowDot::Track,
            RowTarget::Episode {
                feed_guid: item.feed_guid.clone()?,
                track_guid: item.entity_id.clone(),
                title: title.clone(),
            },
            track_credit_line(medium, item.track_artist.as_deref(), language),
        ),
        _ => return None,
    };
    let is_track = entity == SearchEntity::Track;
    let facts = RowItem {
        feed_title: item.feed_title.clone(),
        credit: credit
            .as_ref()
            .filter(|line| !line.fallback)
            .map(|line| line.text.clone()),
        date: item.pub_date,
        duration_secs: item.duration_secs.filter(|_| is_track),
        ..RowItem::new(if is_track {
            RowItemKind::Episode
        } else {
            RowItemKind::Show
        })
    };
    Some(SearchListRow {
        lines: row_lines(RowList::SearchPodcasts, &facts, language),
        listening: row_listening_look(&facts),
        is_explicit: is_explicit(item.explicit, None),
        id: search_item_id(item),
        entity,
        entity_id: item.entity_id.clone(),
        feed_guid: item.feed_guid.clone(),
        feed_title: item.feed_title.clone(),
        title,
        type_word: word,
        dot,
        hollow: false,
        link_state: None,
        subtitle: credit.as_ref().map(|line| line.text.clone()),
        subtitle_is_fallback: credit.as_ref().is_some_and(|line| line.fallback),
        image_url: item
            .track_image_url
            .clone()
            .or_else(|| item.feed_image_url.clone()),
        cover_image_urls: Vec::new(),
        pub_date: item.pub_date,
        duration_secs: item.duration_secs.filter(|_| is_track),
        target,
    })
}

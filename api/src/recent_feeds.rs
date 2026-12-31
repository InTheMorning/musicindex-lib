//! The recent feeds list (musicindex ADR 0125 R-VIEW-1).
//!
//! The list keeps the first row of each feed GUID in the sequence of the node.
//! A private artist key gives an empty, idle list. The group `podcast` gives the
//! shows of the browse tab "Podcasts" from `/podcast/v1/feeds/recent`, and a
//! `404` answer gives the note [`no_podcasts_text`] (musicindex ADR 0149
//! R-PODSEARCH-4). Each time is in milliseconds
//! on the app clock. The app runs each effect and gives the result as an event.
//!
//! # Examples
//!
//! ```
//! use musicindex_api::{ListEffect, RecentFeedsEvent, RecentFeedsList, RecentFeedsQuery};
//!
//! let mut list = RecentFeedsList::new("https://node.example");
//! let effects = list.update(RecentFeedsEvent::Open { query: RecentFeedsQuery::default() });
//! assert!(matches!(&effects[0], ListEffect::Send { request: 1, url, .. }
//!     if url == "https://node.example/v1/feeds/recent"));
//! ```
use crate::library::ListSort;
use crate::list_filter::{
    explicit_list_param, is_explicit, optional_params, retain_visible, shows_explicit,
};
use crate::row_lines::{RowItem, RowItemKind, RowLine, RowList, row_lines};
use crate::{FilterState, ListFilter, NodeOptions};
use musicindex_language::{Language, Message};
use musicindex_search::{
    plan::{INDEX_EXCLUSION_MAX, IndexFilters},
    query::KindValue,
    request::index_filter_pairs,
    saved_filter::ListRoute,
    window_groups::{EXTRA_PAGE_CAP, WindowItem},
};

use crate::generated::{ConfirmedPublisher, FeedResponse, RecentFeedsPage, UnconfirmedPublisher};
use crate::paging::PAGE_LIMIT;
use crate::phone_list::{ListLayout, ListMenu, ListRowFacts, ListSelections, PhoneList, list_menu};
use crate::release_sections::{ReleaseSection, release_sections};
use crate::request::{ListFailure, PagedRequest, RequestState, Requests, Response, at_edge};
use crate::singles_group::{RecentFeedItem, SinglesGroup, SinglesPage, groups, row_index};
use crate::url::url;
use crate::{ListEffect, ListState, MediumGroup, no_podcasts_text};
use musicindex_publisher::row_text::{
    release_credit_line, release_type_word, resolve_release_kind,
};
use musicindex_search::kind::{ReleaseKind, not_single_pairs};
use std::collections::HashSet;
use stophammer_parser::medium_group::{MediumClass, MediumGroup as FeedGroup, classify};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FeedRowKind {
    MusicRelease,
    Playlist,
    Publisher,
    Podcast,
    Other,
}

impl FeedRowKind {
    pub(crate) fn of(raw_medium: Option<&str>) -> Self {
        match classify(raw_medium) {
            MediumClass::Group(FeedGroup::Music) => {
                if raw_medium.is_some_and(|medium| medium.trim().eq_ignore_ascii_case("musicL")) {
                    Self::Playlist
                } else {
                    Self::MusicRelease
                }
            }
            MediumClass::Absent => Self::MusicRelease,
            MediumClass::Publisher => Self::Publisher,
            MediumClass::Group(FeedGroup::Podcast) => Self::Podcast,
            MediumClass::Person | MediumClass::NoGroup => Self::Other,
        }
    }
}

/// The parameters of a recent feeds list
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RecentFeedsQuery {
    /// The artist key, or `None`.
    pub artist_key: Option<String>,
    /// The medium filter, or `None`.
    pub medium: Option<String>,
    /// The number of rows per page, or `None`.
    pub limit: Option<u32>,
    /// The route group. The group `podcast` gives the shows of the node.
    pub group: MediumGroup,
    /// The release filter for Browse Releases, or `None` for other lists.
    pub releases: Option<ReleaseFilter>,
}

impl RecentFeedsQuery {
    fn phone_list(&self) -> Option<PhoneList> {
        if self.release_filter().is_some() {
            Some(PhoneList::BrowseReleases)
        } else if self.group == MediumGroup::Podcast && self.artist_key.is_none() {
            Some(PhoneList::BrowsePodcasts)
        } else {
            None
        }
    }

    fn release_filter(&self) -> Option<ReleaseFilter> {
        if self.group == MediumGroup::Music && self.artist_key.is_none() {
            self.releases
        } else {
            None
        }
    }
}

/// The release filter in Browse Releases
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ReleaseFilter {
    /// All releases.
    #[default]
    All,
    /// Albums and EPs.
    AlbumsAndEps,
    /// Singles.
    Singles,
}

/// One selection for the release filter
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReleaseFilterOption {
    /// The release filter.
    pub filter: ReleaseFilter,
    /// The label in the selected language.
    pub label: String,
    /// The filter is selected.
    pub selected: bool,
}

impl ReleaseFilter {
    fn kinds(self) -> Vec<KindValue> {
        match self {
            Self::All => Vec::new(),
            Self::AlbumsAndEps => vec![KindValue::Album, KindValue::Ep],
            Self::Singles => vec![KindValue::Single],
        }
    }

    fn options(self, language: Language) -> Vec<ReleaseFilterOption> {
        [
            (Self::All, Message::ReleaseFilterAll),
            (Self::AlbumsAndEps, Message::ReleaseSectionAlbums),
            (Self::Singles, Message::ReleaseSectionSingles),
        ]
        .into_iter()
        .map(|(filter, message)| ReleaseFilterOption {
            filter,
            label: language.text(message, &[]),
            selected: self == filter,
        })
        .collect()
    }
}

/// A recent feed row with its credit line
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecentFeedRow {
    /// The lines below the title.
    pub lines: Vec<RowLine>,
    /// The row has the explicit mark.
    pub is_explicit: bool,
    /// The stable feed GUID.
    pub id: String,
    /// The feed GUID.
    pub feed_guid: String,
    /// The feed title.
    pub title: String,
    /// The feed image URL.
    pub image_url: Option<String>,
    /// The release date in Unix seconds.
    pub release_date: Option<i64>,
    /// The time of the newest item from the node, in Unix seconds.
    pub newest_item_at: Option<i64>,
    /// The release type.
    pub kind: Option<ReleaseKind>,
    /// The credit line, or `None` when the row has no credit line.
    pub subtitle: Option<String>,
    /// The credit line is a fallback.
    pub subtitle_is_fallback: bool,
    /// The publisher feed that confirms the link of this feed, or `None`.
    pub confirmed_publisher: Option<PublisherLink>,
    /// The publisher feed that this feed names with no confirmation, or `None`.
    pub unconfirmed_publisher: Option<PublisherLink>,
    /// The type word of the release, for example "Album", or `None` (musicindex ADR 0122 R-CLIENT-2 and ADR 0080
    /// R-WORD-1). A playlist row and a publisher row are not release rows, so they get `None`. Each other row of the
    /// group podcast gets the word of a show (ADR 0124 R-PRIVATE-4 item 3).
    pub type_word: Option<String>,
}

/// A link from a feed to a publisher feed (musicindex ADR 0125 R-API-2)
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PublisherLink {
    /// The publisher link has the explicit mark.
    pub is_explicit: bool,
    /// The GUID of the publisher feed.
    pub feed_guid: String,
    /// The title of the publisher feed, or `None`.
    pub title: Option<String>,
    /// The role of the link, or `None`.
    pub role: Option<String>,
    /// The role agreement of the two feeds, or `None`.
    pub role_agreement: Option<String>,
}
impl From<ConfirmedPublisher> for PublisherLink {
    fn from(value: ConfirmedPublisher) -> Self {
        Self {
            is_explicit: is_explicit(value.explicit, None),
            feed_guid: value.feed_guid,
            title: value.title,
            role: value.role,
            role_agreement: value.role_agreement,
        }
    }
}
impl From<UnconfirmedPublisher> for PublisherLink {
    fn from(value: UnconfirmedPublisher) -> Self {
        Self {
            is_explicit: is_explicit(value.explicit, None),
            feed_guid: value.feed_guid,
            title: value.title,
            role: None,
            role_agreement: None,
        }
    }
}

/// An event for the recent feeds list
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RecentFeedsEvent {
    /// Sets the saved list selections.
    Lists { selections: ListSelections },
    /// Sets the node capabilities and starts a read if the sort changes
    NodeOptions { options: NodeOptions },
    /// Changes the saved filter and opens the first page again.
    Filter { filter: Option<ListFilter> },
    /// Opens the list, or retries a failed request with the same parameters.
    Open { query: RecentFeedsQuery },
    /// Requests the next page, or retries a failed request. The list has no page
    /// limit, because the person scrolls it.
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

/// The view of the recent feeds list
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecentFeedsView {
    /// A row that shows has an unknown explicit flag.
    pub explicit_unknown: bool,
    /// The state of the saved filter.
    pub filter: FilterState,
    /// The rows in the sequence of the node.
    pub rows: Vec<RecentFeedRow>,
    /// The release sections of an artist name page, with indexes in `rows`.
    pub sections: Vec<ReleaseSection>,
    /// The available release filters in Browse Releases.
    pub release_filters: Vec<ReleaseFilterOption>,
    /// The releases and singles groups in Browse Releases.
    pub items: Vec<RecentFeedItem>,
    /// The layout of the list.
    pub layout: ListLayout,
    /// The sort and layout menu.
    pub menu: Option<ListMenu>,
    /// The request state.
    pub state: ListState,
    /// The node has more rows.
    pub has_more: bool,
    /// A load event can get the next page.
    pub can_load_more: bool,
    /// The note to show in place of the rows, or `None`.
    pub note: Option<String>,
}

/// The rows and request of one open recent feeds query.
#[derive(Debug)]
pub(crate) struct RecentFeedsQueryState {
    phone_list: Option<PhoneList>,
    sorts: &'static [ListSort],
    sort: ListSort,
    route: ListRoute,
    keep_menu: bool,
    filter: FilterState,
    filter_params: Vec<(&'static str, String)>,
    release_filter: Option<ReleaseFilter>,
    extra_pages: usize,
    query: RecentFeedsQuery,
    pub(crate) page: PagedRequest,
    rows: Vec<FeedResponse>,
    show_explicit: bool,
    ids: HashSet<String>,
    /// `true` after a `404` answer in the group `podcast`.
    no_podcasts: bool,
}
impl RecentFeedsQueryState {
    /// Sets the maximum count of pages of the query.
    fn with_page_limit(mut self, page_limit: Option<u32>) -> Self {
        self.page = self.page.with_page_limit(page_limit);
        self
    }
    fn new(
        query: RecentFeedsQuery,
        saved: Option<&ListFilter>,
        phone_list: Option<PhoneList>,
        selections: &ListSelections,
        node_sorts: bool,
    ) -> Self {
        let medium = query.medium.as_deref();
        let kind_fields = ["kind", "tracks", "min_tracks"];
        let recent_fields = saved.map_or_else(Default::default, |saved| {
            saved.fields.list_fields(ListRoute::FeedsRecent, medium)
        });
        let release_filter = query.release_filter().filter(|_| {
            kind_fields
                .iter()
                .all(|field| recent_fields.contains(field))
        });
        let sorts = phone_list.map_or(&[][..], |list| {
            let all = list.sorts(false);
            if !node_sorts {
                &all[..1]
            } else if release_filter.is_some()
                && saved.is_some_and(|saved| {
                    let by_name = saved.fields.list_fields(ListRoute::FeedsByName, medium);
                    !kind_fields.iter().all(|field| by_name.contains(field))
                        || (recent_fields.contains("not_tracks") && !by_name.contains("not_tracks"))
                })
            {
                &all[..2]
            } else {
                all
            }
        });
        let sort = phone_list.map_or(ListSort::Newest, |list| {
            selections.available_sort(list, sorts)
        });
        let route = if sort.by_name() {
            ListRoute::FeedsByName
        } else {
            ListRoute::FeedsRecent
        };
        let (filter, filter_params) = match query.group {
            MediumGroup::Music => {
                if let (Some(choice), Some(saved)) = (release_filter, saved) {
                    let request = IndexFilters {
                        kinds: choice.kinds(),
                        ..IndexFilters::default()
                    };
                    let (state, filters) = crate::filtered_request(
                        &request,
                        Some(saved),
                        &saved.fields.list_fields(route, medium),
                    );
                    // musicindex ADR 0169 R-SINGLES-4 item 10. `not_tracks` is one
                    // more exclusion, so a filter with the maximum keeps the
                    // request of an older node.
                    let can_exclude_singles = choice == ReleaseFilter::AlbumsAndEps
                        && saved.saved.filters().kinds.is_empty()
                        && recent_fields.contains("not_tracks");
                    let mut pairs = filters.map_or_else(Vec::new, |mut filters| {
                        if can_exclude_singles && filters.exclusion_count() < INDEX_EXCLUSION_MAX {
                            filters.kinds.clear();
                            let mut pairs = index_filter_pairs(&filters);
                            pairs.extend(not_single_pairs());
                            pairs
                        } else {
                            index_filter_pairs(&filters)
                        }
                    });
                    pairs.extend(explicit_list_param(Some(saved), route, medium));
                    (state, pairs)
                } else {
                    optional_params(saved, route, medium)
                }
            }
            // The saved filter sends no parameter on the podcast path, as on the
            // podcast live items (musicindex ADR 0140 R-LIVETAB-2 item 5).
            MediumGroup::Podcast => (
                crate::filtered_request(
                    &musicindex_search::plan::IndexFilters::default(),
                    saved,
                    &std::collections::BTreeSet::new(),
                )
                .0,
                explicit_list_param(saved, route, medium)
                    .into_iter()
                    .collect(),
            ),
        };
        let enabled = !query
            .artist_key
            .as_deref()
            .is_some_and(crate::url::is_private_key);
        Self {
            phone_list,
            sorts,
            sort,
            route,
            keep_menu: false,
            filter: filter.clone(),
            filter_params,
            release_filter,
            extra_pages: 0,
            query,
            page: PagedRequest::new(enabled && !filter.blocks()),
            rows: Vec::new(),
            ids: HashSet::new(),
            no_podcasts: false,
            show_explicit: shows_explicit(saved),
        }
    }
    pub(crate) fn send(
        &mut self,
        base: &str,
        requests: &mut Requests,
        effects: &mut Vec<ListEffect>,
    ) {
        let mut pairs = Vec::new();
        if let Some(value) = &self.query.artist_key {
            pairs.push(("artist_key", value.clone()));
        }
        if let Some(value) = &self.query.medium {
            pairs.push(("medium", value.clone()));
        }
        if let Some(value) = self.query.limit {
            pairs.push(("limit", value.to_string()));
        }
        if self.query.release_filter().is_some() {
            pairs.push(("include", "named_feeds".to_owned()));
        }
        if self.sort.reversed() {
            pairs.push(("reverse", "true".to_owned()));
        }
        pairs.extend(self.filter_params.clone());
        requests.send(
            &mut self.page,
            |cursor| {
                if let Some(cursor) = cursor {
                    pairs.push(("cursor", cursor.to_owned()));
                }
                url(
                    base,
                    &format!("{}/{}", self.query.group.path(), self.route.key()),
                    &pairs,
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
        if self.query.group == MediumGroup::Podcast && response.status == 404 && !self.keep_menu {
            self.no_podcasts = true;
            self.page = PagedRequest::new(false);
            self.rows.clear();
            self.ids.clear();
            return;
        }
        if let Some(mut rows) = requests.response::<RecentFeedsPage>(
            &mut self.page,
            response,
            ListFailure::Unavailable,
            effects,
        ) {
            let empty = retain_visible(&mut rows, self.show_explicit, |row| Some(row.explicit));
            for item in rows {
                if !self.ids.insert(item.feed_guid.clone()) {
                    continue;
                }
                self.rows.push(item);
            }
            if !self.rows.is_empty() || self.page.ended() {
                self.keep_menu = false;
            }
            if !self.page.can_continue() {
                return;
            }
            // The limit of an open window also applies to a page with only
            // hidden rows (musicindex ADR 0169 R-SINGLES-4 item 8).
            if self.groups_singles() && groups(&self.rows, false).1.any_open {
                if self.extra_pages < EXTRA_PAGE_CAP {
                    self.extra_pages += 1;
                    self.page.continue_if(true);
                }
            } else {
                self.page.continue_if(empty);
            }
        }
    }

    fn groups_singles(&self) -> bool {
        self.sort == ListSort::Newest
            && self.query.release_filter().is_some()
            && self.release_filter != Some(ReleaseFilter::AlbumsAndEps)
    }

    fn items(&self, language: Language) -> Vec<RecentFeedItem> {
        if self.query.release_filter().is_none() {
            return Vec::new();
        }
        if !self.groups_singles() {
            return (0..self.rows.len())
                .map(|index| RecentFeedItem::Release {
                    row: row_index(index),
                })
                .collect();
        }
        let (entries, groups) = groups(&self.rows, self.page.ended());
        groups
            .items
            .into_iter()
            .map(|item| match item {
                WindowItem::Plain(index) => RecentFeedItem::Release {
                    row: row_index(index),
                },
                WindowItem::Group(window) => {
                    let key = entries[window.anchor()]
                        .group_key
                        .as_ref()
                        .expect("each group has an artist key");
                    RecentFeedItem::Singles {
                        group: SinglesGroup::from_window(&window, key, &self.rows, language),
                    }
                }
            })
            .collect()
    }

    fn shows_menu(&self) -> bool {
        (self.keep_menu && !self.filter.blocks())
            || self.rows.len() >= 2
            || (!self.rows.is_empty() && self.page.has_more)
    }

    pub(crate) fn view(
        &self,
        requests: &Requests,
        selections: &ListSelections,
        language: Language,
    ) -> RecentFeedsView {
        let list = match self.query.group {
            MediumGroup::Music if self.query.artist_key.is_some() => RowList::EntityPageReleases,
            MediumGroup::Music => RowList::BrowseReleases {
                singles_only: self.release_filter == Some(ReleaseFilter::Singles),
            },
            MediumGroup::Podcast => RowList::BrowsePodcasts,
        };
        let rows: Vec<_> = self
            .rows
            .iter()
            .cloned()
            .map(|item| feed_row(item, self.query.group, list, language, self.show_explicit))
            .collect();
        let sections = if self.query.group == MediumGroup::Music && self.query.artist_key.is_some()
        {
            release_sections(
                rows.iter().map(|row| {
                    (
                        row.kind,
                        ListRowFacts {
                            name: row.title.clone(),
                            date: row.newest_item_at,
                        },
                        false,
                    )
                }),
                self.page.ended() && !self.page.has_more,
                selections,
                language,
            )
        } else {
            Vec::new()
        };
        let layout = self
            .phone_list
            .map_or_else(ListLayout::default, |list| selections.layout(list));
        let menu = self
            .phone_list
            .filter(|_| self.shows_menu())
            .and_then(|list| list_menu(self.sorts, list.layouts(), self.sort, layout, language));
        RecentFeedsView {
            explicit_unknown: false,
            filter: self.filter.clone(),
            rows,
            sections,
            release_filters: self
                .release_filter
                .map_or_else(Vec::new, |filter| filter.options(language)),
            items: self.items(language),
            layout,
            menu,
            state: requests.state(&self.page).view(language),
            has_more: self.page.has_more,
            can_load_more: self.page.can_load_more(),
            note: self.no_podcasts.then(|| no_podcasts_text(language)),
        }
    }
}

pub(crate) fn feed_kind(item: &FeedResponse, group: MediumGroup) -> Option<ReleaseKind> {
    let medium = item.raw_medium.as_deref();
    if group == MediumGroup::Podcast
        || matches!(
            FeedRowKind::of(medium),
            FeedRowKind::Playlist | FeedRowKind::Publisher
        )
    {
        return None;
    }
    resolve_release_kind(medium, item.release_kind.as_deref(), item.episode_count)
}

fn feed_row(
    item: FeedResponse,
    group: MediumGroup,
    list: RowList,
    language: Language,
    show_explicit: bool,
) -> RecentFeedRow {
    // A playlist feed or a publisher feed is not a release row
    // (musicindex ADR 0122 R-CLIENT-3 item 2).
    let not_release = matches!(
        FeedRowKind::of(item.raw_medium.as_deref()),
        FeedRowKind::Playlist | FeedRowKind::Publisher
    );
    // Each release row on the podcast path uses the show word.
    let medium = match group {
        MediumGroup::Music => item.raw_medium.as_deref(),
        MediumGroup::Podcast => Some(MediumGroup::Podcast.medium()),
    };
    let type_word = if not_release {
        None
    } else {
        release_type_word(
            medium,
            item.release_kind.as_deref(),
            item.episode_count,
            language,
        )
    };
    let kind = feed_kind(&item, group);
    let credit = if not_release {
        crate::search_list::named_artist_line(
            item.release_artist.as_deref(),
            item.release_artist_source.as_deref(),
        )
    } else {
        release_credit_line(
            item.raw_medium.as_deref(),
            item.release_artist.as_deref(),
            item.release_artist_source.as_deref(),
            language,
        )
    };
    let facts = RowItem {
        type_word: type_word.clone(),
        credit: credit
            .as_ref()
            .filter(|line| !line.fallback)
            .map(|line| line.text.clone()),
        date: item.newest_item_at,
        ..RowItem::new(match FeedRowKind::of(item.raw_medium.as_deref()) {
            FeedRowKind::Playlist => RowItemKind::Playlist,
            FeedRowKind::Publisher => RowItemKind::Publisher,
            _ if group == MediumGroup::Podcast => RowItemKind::Show,
            FeedRowKind::MusicRelease => RowItemKind::Release,
            FeedRowKind::Podcast | FeedRowKind::Other => RowItemKind::Show,
        })
    };
    RecentFeedRow {
        lines: row_lines(list, &facts, language),
        is_explicit: is_explicit(Some(item.explicit), None),
        id: item.feed_guid.clone(),
        feed_guid: item.feed_guid,
        title: item.title,
        image_url: item.image_url,
        release_date: item.release_date,
        newest_item_at: item.newest_item_at,
        kind,
        subtitle_is_fallback: credit.as_ref().is_some_and(|line| line.fallback),
        subtitle: credit.map(|line| line.text),
        confirmed_publisher: item
            .confirmed_publisher
            .map(PublisherLink::from)
            .filter(|link| show_explicit || !link.is_explicit),
        unconfirmed_publisher: item
            .unconfirmed_publisher
            .map(PublisherLink::from)
            .filter(|link| show_explicit || !link.is_explicit),
        type_word,
    }
}

/// One recent feeds list with its own request state
#[derive(Debug)]
pub struct RecentFeedsList {
    node_sorts: bool,
    selections: ListSelections,
    filter: Option<ListFilter>,
    base_url: String,
    /// The maximum count of pages, or `None` for a list that the person scrolls.
    page_limit: Option<u32>,
    open: Option<RecentFeedsQueryState>,
    requests: Requests,
}
impl RecentFeedsList {
    fn open_query(&self, query: RecentFeedsQuery) -> RecentFeedsQueryState {
        let phone_list = self
            .page_limit
            .is_none()
            .then(|| query.phone_list())
            .flatten();
        RecentFeedsQueryState::new(
            query,
            self.filter.as_ref(),
            phone_list,
            &self.selections,
            self.node_sorts,
        )
        .with_page_limit(self.page_limit)
    }

    fn update_sort(&mut self, effects: &mut Vec<ListEffect>) {
        let Some(open) = self.open.as_ref().filter(|open| open.phone_list.is_some()) else {
            return;
        };
        let mut next = self.open_query(open.query.clone());
        if next.sort == open.sort {
            self.open.as_mut().expect("the query is open").sorts = next.sorts;
            return;
        }
        next.keep_menu = open.shows_menu();
        self.open = Some(next);
        self.requests.wake(self.waiting(), effects);
    }

    pub(crate) fn requests_mut(&mut self) -> &mut Requests {
        &mut self.requests
    }

    /// Makes a list that a model of the crate continues with no action by the person
    pub(crate) fn automatic(base_url: &str) -> Self {
        Self {
            page_limit: Some(PAGE_LIMIT),
            ..Self::new(base_url)
        }
    }

    /// Makes a list with no open query
    #[must_use]
    pub fn new(base_url: &str) -> Self {
        Self {
            filter: None,
            node_sorts: false,
            selections: ListSelections::default(),
            base_url: base_url.to_owned(),
            page_limit: None,
            open: None,
            requests: Requests::default(),
        }
    }

    /// Applies one event and gives the effects for the app
    pub fn update(&mut self, event: RecentFeedsEvent) -> Vec<ListEffect> {
        let mut effects = Vec::new();
        match event {
            RecentFeedsEvent::Lists { selections } => {
                self.selections = selections;
                self.update_sort(&mut effects);
            }
            RecentFeedsEvent::NodeOptions { options } => {
                if self.node_sorts != options.sort {
                    self.node_sorts = options.sort;
                    self.update_sort(&mut effects);
                }
            }
            RecentFeedsEvent::Filter { filter } => {
                self.filter = filter;
                if let Some(open) = self.open.take() {
                    let showed_menu = open.shows_menu();
                    let mut next = self.open_query(open.query);
                    next.keep_menu = (open.keep_menu && !open.filter.blocks())
                        || (next.sort != open.sort && showed_menu);
                    self.open = Some(next);
                }
                self.requests.wake(self.waiting(), &mut effects);
            }
            RecentFeedsEvent::Open { mut query } => {
                query.releases = query.release_filter();
                if let Some(open) = self.open.as_mut().filter(|open| open.query == query) {
                    if open.page.can_load_more() {
                        open.extra_pages = 0;
                    }
                    open.page.retry();
                } else {
                    self.open = Some(self.open_query(query));
                }
                self.requests.wake(self.waiting(), &mut effects);
            }
            RecentFeedsEvent::LoadMore => {
                if let Some(open) = &mut self.open {
                    if open.page.can_load_more() {
                        open.extra_pages = 0;
                    }
                    open.page.load_more();
                }
            }
            RecentFeedsEvent::Response {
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
            RecentFeedsEvent::NetworkFailed { request } => {
                if let Some(open) = self.open.as_mut().filter(|open| open.page.sending(request)) {
                    self.requests.network_failed(&mut open.page, &mut effects);
                } else {
                    return effects;
                }
            }
            RecentFeedsEvent::Clock { now_ms } => {
                self.requests.clock(now_ms, self.waiting(), &mut effects);
            }
            RecentFeedsEvent::Closed => {
                self.open = None;
                return effects;
            }
            RecentFeedsEvent::AppPaused => {
                self.requests.pause_app();
                return effects;
            }
            RecentFeedsEvent::AppResumed { now_ms } => {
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
                && at_edge(open.rows.last().map(|row| row.feed_guid.as_str()), last_row)
        })
    }

    pub(crate) fn read(&self) -> Option<(RequestState, bool)> {
        let open = self.open.as_ref()?;
        Some((self.requests.state(&open.page), open.page.can_continue()))
    }

    pub(crate) fn take_rows(&mut self) -> (Vec<FeedResponse>, FilterState) {
        self.open.as_mut().map_or_else(Default::default, |open| {
            (std::mem::take(&mut open.rows), open.filter.clone())
        })
    }

    /// Gives a copy of the selected singles group
    ///
    /// The app can keep the result when the list reads more pages.
    #[must_use]
    pub fn singles_page(
        &self,
        group_id: &str,
        all_count: Option<u32>,
        language: Language,
    ) -> Option<SinglesPage> {
        let open = self.open.as_ref()?;
        let group = open
            .items(language)
            .into_iter()
            .find_map(|item| match item {
                RecentFeedItem::Singles { group } if group.id == group_id => Some(group),
                _ => None,
            })?;
        let rows = group
            .rows
            .iter()
            .map(|&row| {
                feed_row(
                    open.rows[row as usize].clone(),
                    open.query.group,
                    RowList::SinglesPage,
                    language,
                    open.show_explicit,
                )
            })
            .collect();
        Some(group.page(rows, all_count, language))
    }

    /// Gives the rows and state of the list
    #[must_use]
    pub fn view(&self, language: Language) -> RecentFeedsView {
        self.open.as_ref().map_or_else(
            || RecentFeedsView {
                explicit_unknown: false,
                filter: optional_params(self.filter.as_ref(), ListRoute::FeedsRecent, None).0,
                rows: Vec::new(),
                sections: Vec::new(),
                release_filters: Vec::new(),
                items: Vec::new(),
                layout: ListLayout::Rows,
                menu: None,
                state: ListState::Idle,
                has_more: false,
                can_load_more: false,
                note: None,
            },
            |open| open.view(&self.requests, &self.selections, language),
        )
    }
}

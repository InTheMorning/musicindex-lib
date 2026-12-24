//! The Artists and Backstage browse lists (musicindex ADR 0138 and ADR 0158).
//!
//! Artists includes stated artists, inferred artists and artist names with no feed.
//! Backstage includes publisher feeds with an agreed role other than `artist`.
//! Backstage uses `GET /v1/feeds/by-name` for A to Z.
//! The other lists use `GET /v1/artist-names`. Each list keeps the sequence of the node.
//!
//! The rows are always one part of the full list with no gap. A letter jump keeps
//! the rows when they hold the position of the letter. Else it reads the list
//! again from the letter, and [`ArtistBrowseEvent::LoadEarlier`] gives the rows
//! before the first row. A page with no visible row continues with no event from
//! the app. Each time is in milliseconds on the app clock.
//!
//! # Examples
//!
//! ```
//! use musicindex_api::{ArtistBrowseEvent, ArtistBrowseList, ListEffect};
//!
//! let mut list = ArtistBrowseList::new("https://node.example", false);
//! let effects = list.update(ArtistBrowseEvent::Open);
//! assert!(matches!(&effects[0], ListEffect::Send { url, .. }
//!     if url.ends_with("/v1/artist-names?limit=200&include=link_facts")));
//! ```
use musicindex_language::Language;
use std::collections::{HashMap, HashSet};

use musicindex_publisher::kind::{
    ArtistGroup, ArtistRowKind, PublisherRow, artist_group, is_backstage,
};
use musicindex_publisher::link_state::LinkState;
use musicindex_publisher::row_text::{
    RowDot, SearchEntity, SearchRow, artist_row_line, artist_row_type_word, search_row_type_word,
};
use musicindex_search::name_order::{ORDER_KEY_OTHER_GROUP, heading_letter, order_key};
use musicindex_search::saved_filter::ListRoute;

use crate::artist_names::row_id;
use crate::generated::{ArtistNameRow, ArtistNamesPage, FeedResponse, RecentFeedsPage};
use crate::list_filter::{
    NOT_EXPLICIT, is_explicit, optional_params, retain_visible, shows_explicit,
};
use crate::request::{ListFailure, PagedRequest, Requests, Response, at_edge};
use crate::search_list::publisher_target;
use crate::url::url;
use crate::{FilterState, ListEffect, ListFilter, ListState, RowTarget};

/// The number of rows of one page, which is the maximum of the node.
const PAGE_ROWS: u32 = 200;

/// The group of rows to show in the publisher browse list
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PublisherBrowseGroup {
    /// Stated artists, inferred artists and artist names.
    Artists,
    /// Publisher feeds with an agreed role other than `artist`.
    Backstage,
}

/// The sort of the artist browse list
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum ArtistBrowseSort {
    /// The name from A to Z. Each row has a heading letter.
    #[default]
    AToZ,
    /// The newest release first. A row has no heading letter.
    Newest,
}

/// An event for the artist browse list
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ArtistBrowseEvent {
    /// Changes the saved filter and opens the first page again.
    Filter { filter: Option<ListFilter> },
    /// Opens the list, or sends each failed request again.
    Open,
    /// Changes the sort and opens the first page again. The sort stays after
    /// `Closed`. A sort that [`ArtistBrowseView::sorts`] does not give has no effect.
    Sort { sort: ArtistBrowseSort },
    /// Goes to the first row of `letter`, else to the next row, else to the last
    /// row. `letter` is `A` to `Z` or `#`. It has an effect only with
    /// [`ArtistBrowseSort::AToZ`].
    Jump { letter: String },
    /// Requests the rows after the last row, or sends the failed request again.
    LoadMore,
    /// Requests the rows before the first row, or sends the failed request again.
    LoadEarlier,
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

/// A row of the artist browse list
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArtistBrowseRow {
    /// The row has the explicit mark.
    pub is_explicit: bool,
    /// The stable ID, in the form `kind:key`.
    pub id: String,
    /// The artist name.
    pub name: String,
    /// The image URL of the publisher feed, or `None`.
    pub image_url: Option<String>,
    /// The cover image URLs of the releases of this row.
    pub cover_image_urls: Vec<String>,
    /// The entity color of the dot.
    pub dot: RowDot,
    /// `true` when the dot is a ring. A row with the link state `Name` has no
    /// dot and no ring (musicindex ADR 0143 R-LINKSTATE-3).
    pub hollow: bool,
    /// The link state of the row (musicindex ADR 0143).
    /// A Backstage row can have no link state, as in publisher search.
    pub link_state: Option<LinkState>,
    /// The second line: the type word and the number of releases.
    pub subtitle: String,
    /// The heading letter, `A` to `Z` or `#`. `None` is a row of
    /// [`ArtistBrowseSort::Newest`].
    pub heading: Option<String>,
    /// The screen that the row opens.
    pub target: RowTarget,
}

/// The result of the last letter jump
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArtistBrowseJump {
    /// The number of the jump. Each jump event gives a new number, so the app
    /// scrolls one time for each number.
    pub number: u64,
    /// The ID of the row that the app scrolls to the top.
    pub row_id: String,
}

/// The rows below one letter heading (Rainbrook ADR 0050 item 21)
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArtistBrowseGroup {
    /// The ID of the group. No other group of the view has it, also when the letter
    /// occurs again. It stays the same while the list gets rows at its two ends.
    pub id: String,
    /// The heading letter.
    pub letter: String,
    /// The index of the first row in [`ArtistBrowseView::rows`].
    pub first_row: u32,
    /// The number of rows.
    pub rows: u32,
}

/// The view of the artist browse list
#[derive(Clone, Debug, Eq, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Each field answers one question of the screen for one end of the list."
)]
pub struct ArtistBrowseView {
    /// A row that shows has an unknown explicit flag.
    pub explicit_unknown: bool,
    /// The state of the saved filter.
    pub filter: FilterState,
    /// The sort of the rows.
    pub sort: ArtistBrowseSort,
    /// The sorts that the node can give. With one sort, the app shows no sort
    /// menu.
    pub sorts: Vec<ArtistBrowseSort>,
    /// The rows in the sequence of the node.
    pub rows: Vec<ArtistBrowseRow>,
    /// The state of the request for the rows after the last row. With no rows, it
    /// is the state of the request that can give the first one.
    pub state: ListState,
    /// The node has more rows after the last row.
    pub has_more: bool,
    /// [`ArtistBrowseEvent::LoadMore`] sends a request.
    pub can_load_more: bool,
    /// The state of the request for the rows before the first row.
    pub earlier_state: ListState,
    /// The node can have more rows before the first row.
    pub has_earlier: bool,
    /// [`ArtistBrowseEvent::LoadEarlier`] sends a request.
    pub can_load_earlier: bool,
    /// The last letter jump, or `None` while its row is not known.
    pub jump: Option<ArtistBrowseJump>,
    /// The groups of `rows` in their sequence. [`ArtistBrowseSort::Newest`] gives no
    /// group.
    pub groups: Vec<ArtistBrowseGroup>,
    /// The app shows the letter rail (Rainbrook ADR 0050 item 21).
    pub shows_letter_rail: bool,
}

/// The place of a page in the list.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Side {
    Later,
    Earlier,
}

/// The rows and the two requests of one open list.
#[derive(Debug)]
struct OpenBrowse {
    group: PublisherBrowseGroup,
    route: ListRoute,
    browse_agreed_role_other_than: bool,
    filter: FilterState,
    show_explicit: bool,
    filter_params: Vec<(&'static str, String)>,
    sort: ArtistBrowseSort,
    /// The letter of the first request, or `None` for the start of the list.
    start: Option<char>,
    later: PagedRequest,
    /// The request for the rows before `start`, or `None` before its first page.
    earlier: Option<PagedRequest>,
    rows: Vec<BrowseRow>,
    groups: Vec<ArtistBrowseGroup>,
    /// The number of groups that the list made for each letter.
    group_counts: HashMap<String, u32>,
    /// The ID of each row that the node gave, also of a row that the list hides.
    ids: HashSet<String>,
    /// The number and the letter of the last jump.
    jump: Option<(u64, char)>,
}

impl OpenBrowse {
    fn new(
        group: PublisherBrowseGroup,
        sort: ArtistBrowseSort,
        browse_agreed_role_other_than: bool,
        start: Option<char>,
        saved: Option<&ListFilter>,
    ) -> Self {
        let route = browse_route(group, sort);
        let (filter, filter_params) = optional_params(saved, route, browse_medium(route));
        Self {
            group,
            route,
            browse_agreed_role_other_than,
            later: PagedRequest::new(!filter.blocks()).with_page_limit(None),
            filter,
            filter_params,
            show_explicit: shows_explicit(saved),
            sort,
            start,
            earlier: None,
            rows: Vec::new(),
            groups: Vec::new(),
            group_counts: HashMap::new(),
            ids: HashSet::new(),
            jump: None,
        }
    }

    /// `true` when the rows hold the position of `letter`, so that a jump needs no
    /// request.
    fn holds(&self, letter: char) -> bool {
        let after_start = self.start.is_none_or(|start| start <= letter)
            || self.earlier.as_ref().is_some_and(PagedRequest::ended)
            || self.headings().next().is_some_and(|first| first < letter);
        let before_end = self.later.ended()
            || self
                .headings()
                .next_back()
                .is_some_and(|last| last >= letter);
        after_start && before_end
    }

    fn headings(&self) -> impl DoubleEndedIterator<Item = char> {
        self.rows.iter().filter_map(BrowseRow::letter)
    }

    fn has_earlier(&self) -> bool {
        self.start.is_some()
            && !self.filter.blocks()
            && !self.earlier.as_ref().is_some_and(PagedRequest::ended)
    }

    /// `true` when the list can read the rows before the first row. The first page
    /// of the later rows comes first, so that a jump shows its letter first.
    fn can_load_earlier(&self) -> bool {
        self.has_earlier()
            && (!self.rows.is_empty() || self.later.ended())
            && self
                .earlier
                .as_ref()
                .is_none_or(PagedRequest::can_load_more)
    }

    fn load_earlier(&mut self) {
        if !self.can_load_earlier() {
            return;
        }
        match &mut self.earlier {
            Some(page) => page.load_more(),
            None => self.earlier = Some(PagedRequest::new(true).with_page_limit(None)),
        }
    }

    fn retry(&mut self) {
        self.later.retry();
        if let Some(page) = &mut self.earlier {
            page.retry();
        }
    }

    fn waiting(&self) -> bool {
        self.later.waiting() || self.earlier.as_ref().is_some_and(PagedRequest::waiting)
    }

    fn side(&self, request: u64) -> Option<Side> {
        if self.later.sending(request) {
            Some(Side::Later)
        } else if self
            .earlier
            .as_ref()
            .is_some_and(|page| page.sending(request))
        {
            Some(Side::Earlier)
        } else {
            None
        }
    }

    fn page(&mut self, side: Side) -> Option<&mut PagedRequest> {
        match side {
            Side::Later => Some(&mut self.later),
            Side::Earlier => self.earlier.as_mut(),
        }
    }

    fn send(&mut self, base: &str, requests: &mut Requests, effects: &mut Vec<ListEffect>) {
        let path = match self.route {
            ListRoute::FeedsByName => "/v1/feeds/by-name",
            _ => "/v1/artist-names",
        };
        for side in [Side::Later, Side::Earlier] {
            let mut pairs = vec![
                ("limit", PAGE_ROWS.to_string()),
                ("include", "link_facts".to_owned()),
            ];
            if let Some(medium) = browse_medium(self.route) {
                pairs.push(("medium", medium.to_owned()));
                if self.browse_agreed_role_other_than {
                    pairs.push(("agreed_role_other_than", "artist".to_owned()));
                }
            }
            if self.sort == ArtistBrowseSort::Newest {
                pairs.push(("sort", "date".to_owned()));
            }
            if side == Side::Earlier {
                pairs.push(("reverse", "true".to_owned()));
            }
            if let Some(start) = self.start {
                let letter = match side {
                    Side::Later => start,
                    Side::Earlier => letter_before(start),
                };
                pairs.push(("from", letter.to_ascii_lowercase().to_string()));
            }
            pairs.extend(self.filter_params.clone());
            let Some(page) = self.page(side) else {
                continue;
            };
            requests.send(
                page,
                |cursor| {
                    if let Some(cursor) = cursor {
                        pairs.push(("cursor", cursor.to_owned()));
                    }
                    url(base, path, &pairs)
                },
                effects,
            );
        }
    }

    /// Adds `row` to the group at `side`, or makes a new group. A list gives each ID
    /// only one time, because it removes no group.
    fn add_group_row(&mut self, row: &BrowseRow, side: Side) {
        let Some(letter) = &row.heading else {
            return;
        };
        let edge = match side {
            Side::Later => self.groups.last_mut(),
            Side::Earlier => self.groups.first_mut(),
        };
        if let Some(group) = edge.filter(|group| &group.letter == letter) {
            group.rows += 1;
            return;
        }
        let count = self.group_counts.entry(letter.clone()).or_default();
        *count += 1;
        let group = ArtistBrowseGroup {
            id: if *count == 1 {
                letter.clone()
            } else {
                format!("{letter}-{count}")
            },
            letter: letter.clone(),
            first_row: 0,
            rows: 1,
        };
        match side {
            Side::Later => self.groups.push(group),
            Side::Earlier => self.groups.insert(0, group),
        }
    }

    fn response(
        &mut self,
        side: Side,
        requests: &mut Requests,
        response: Response<'_>,
        effects: &mut Vec<ListEffect>,
    ) {
        let by_name = self.route == ListRoute::FeedsByName;
        let show_explicit = self.show_explicit;
        let Some(page) = self.page(side) else {
            return;
        };
        let items: Option<Vec<_>> = if by_name {
            requests
                .response::<RecentFeedsPage>(page, response, ListFailure::Unavailable, effects)
                .map(|mut feeds| {
                    retain_visible(&mut feeds, show_explicit, |feed| Some(feed.explicit));
                    feeds
                        .into_iter()
                        .map(|feed| {
                            let explicit = Some(feed.explicit);
                            (publisher_name_row(feed), explicit)
                        })
                        .collect()
                })
        } else {
            requests
                .response::<ArtistNamesPage>(page, response, ListFailure::Unavailable, effects)
                .map(|rows| rows.into_iter().map(|row| (row, None)).collect())
        };
        let Some(items) = items else {
            return;
        };
        let empty_by_name_page = by_name && items.is_empty();
        let known = self.ids.len();
        let mut rows: Vec<_> = items
            .into_iter()
            .filter(|(item, _)| self.ids.insert(row_id(item)))
            .filter_map(|(item, explicit)| BrowseRow::new(item, explicit, self.sort, self.group))
            .collect();
        let visible = !rows.is_empty();
        // An empty page can give the cursor of the next page.
        // Stop at a cursor the list read before.
        let progress = self.ids.len() > known || empty_by_name_page;
        for row in &rows {
            self.add_group_row(row, side);
        }
        let mut first_row = 0;
        for group in &mut self.groups {
            group.first_row = first_row;
            first_row += group.rows;
        }
        match side {
            Side::Later => self.rows.append(&mut rows),
            Side::Earlier => {
                rows.reverse();
                self.rows.splice(0..0, rows);
            }
        }
        if let Some(page) = self.page(side) {
            page.continue_if(!visible && progress);
        }
        // No artist follows the letter of the jump, so the list shows its end.
        if self.rows.is_empty() && self.later.ended() && self.earlier.is_none() {
            self.load_earlier();
        }
    }

    /// The row of the last jump: the first row at the letter or after it, else the
    /// last row.
    fn jump_view(&self) -> Option<ArtistBrowseJump> {
        let (number, letter) = self.jump?;
        if !self.holds(letter) {
            return None;
        }
        let row = self
            .rows
            .iter()
            .find(|row| row.letter().is_some_and(|heading| heading >= letter))
            .or(self.rows.last())?;
        Some(ArtistBrowseJump {
            number,
            row_id: row.id.clone(),
        })
    }
}

impl BrowseRow {
    fn letter(&self) -> Option<char> {
        self.heading.as_ref()?.chars().next()
    }
}

/// The letter before `letter` in the sequence `#`, `A` to `Z`.
fn letter_before(letter: char) -> char {
    ('A'..='Z')
        .take_while(|before| *before < letter)
        .last()
        .unwrap_or(ORDER_KEY_OTHER_GROUP)
}

fn browse_route(group: PublisherBrowseGroup, sort: ArtistBrowseSort) -> ListRoute {
    if group == PublisherBrowseGroup::Backstage && sort == ArtistBrowseSort::AToZ {
        ListRoute::FeedsByName
    } else {
        ListRoute::ArtistNames
    }
}

fn browse_medium(route: ListRoute) -> Option<&'static str> {
    (route == ListRoute::FeedsByName).then_some("publisher")
}

/// Maps a publisher feed to the fields of a publisher name row.
fn publisher_name_row(feed: FeedResponse) -> ArtistNameRow {
    ArtistNameRow {
        kind: "publisher".to_owned(),
        key: feed.feed_guid.clone(),
        feed_guid: Some(feed.feed_guid),
        sort_name: feed.sort_name.unwrap_or_else(|| order_key(&feed.title)),
        name: feed.title,
        image_url: feed.image_url,
        cover_image_urls: feed.cover_image_urls,
        release_artist: feed.release_artist,
        release_artist_source: feed.release_artist_source,
        two_way_link_count: feed.two_way_link_count,
        two_way_playlist_link_count: feed.two_way_playlist_link_count,
        one_way_link_count: feed.one_way_link_count,
        agreed_roles: feed.agreed_roles,
        confirmed_release_artists: feed.confirmed_release_artists,
        first_named_count: feed.first_named_count,
        stated_rels: feed.stated_rels,
        release_track_counts: feed.release_track_counts,
        newest_release_at: None,
        release_count: None,
    }
}

/// Gives the row if the browse group includes it.
#[derive(Debug)]
struct BrowseRow {
    item: ArtistNameRow,
    explicit: Option<bool>,
    id: String,
    heading: Option<String>,
    group: BrowseRowGroup,
}

#[derive(Debug)]
enum BrowseRowGroup {
    Artist(ArtistGroup),
    Backstage(PublisherRow),
}

impl BrowseRow {
    fn new(
        item: ArtistNameRow,
        explicit: Option<bool>,
        sort: ArtistBrowseSort,
        group: PublisherBrowseGroup,
    ) -> Option<Self> {
        let kind = match item.kind.as_str() {
            "name" => ArtistRowKind::Name,
            "publisher" => ArtistRowKind::Publisher,
            _ => ArtistRowKind::Other,
        };
        let facts = PublisherRow {
            title: item.name.clone(),
            release_artist: item.release_artist.clone(),
            release_artist_source: item.release_artist_source.clone(),
            two_way_link_count: item.two_way_link_count,
            two_way_playlist_link_count: item.two_way_playlist_link_count,
            one_way_link_count: item.one_way_link_count,
            agreed_roles: item.agreed_roles.clone(),
            confirmed_release_artists: item.confirmed_release_artists.clone(),
            first_named_count: item.first_named_count,
        };
        let group = match group {
            PublisherBrowseGroup::Artists => {
                BrowseRowGroup::Artist(artist_group(kind, &facts, false)?)
            }
            PublisherBrowseGroup::Backstage
                if kind == ArtistRowKind::Publisher && is_backstage(&facts) =>
            {
                BrowseRowGroup::Backstage(facts)
            }
            PublisherBrowseGroup::Backstage => return None,
        };
        let id = row_id(&item);
        let heading =
            (sort == ArtistBrowseSort::AToZ).then(|| heading_letter(&item.sort_name).to_string());
        Some(Self {
            item,
            explicit,
            id,
            heading,
            group,
        })
    }

    fn view(&self, language: Language) -> ArtistBrowseRow {
        let item = &self.item;
        let word = match &self.group {
            BrowseRowGroup::Artist(group) => artist_row_type_word(*group, language),
            BrowseRowGroup::Backstage(facts) => search_row_type_word(
                &SearchRow {
                    entity: SearchEntity::Publisher,
                    medium: None,
                    release_kind: None,
                    episode_count: None,
                    publisher: facts.clone(),
                },
                facts.two_way_playlist_link_count.is_some(),
                language,
            ),
        };
        let (releases, target) = if matches!(self.group, BrowseRowGroup::Artist(ArtistGroup::Names))
        {
            (
                item.release_count,
                RowTarget::ArtistName {
                    artist_key: item.key.clone(),
                    name: item.name.clone(),
                },
            )
        } else {
            (
                item.two_way_link_count,
                publisher_target(
                    word.dot,
                    item.feed_guid.clone().unwrap_or_else(|| item.key.clone()),
                    item.name.clone(),
                ),
            )
        };
        ArtistBrowseRow {
            is_explicit: is_explicit(self.explicit, None),
            id: self.id.clone(),
            name: item.name.clone(),
            image_url: item.image_url.clone(),
            cover_image_urls: item.cover_image_urls.clone().unwrap_or_default(),
            dot: word.dot,
            hollow: word.hollow,
            link_state: word.state,
            subtitle: artist_row_line(word.word.as_deref().unwrap_or_default(), releases, language),
            heading: self.heading.clone(),
            target,
        }
    }
}

/// One artist browse list with its own request state
#[derive(Debug)]
pub struct ArtistBrowseList {
    group: PublisherBrowseGroup,
    filter: Option<ListFilter>,
    base_url: String,
    newest: bool,
    browse_agreed_role_other_than: bool,
    sort: ArtistBrowseSort,
    jumps: u64,
    open: Option<OpenBrowse>,
    requests: Requests,
}

impl ArtistBrowseList {
    /// Makes a closed Artists list
    ///
    /// `artist_newest` is [`crate::NodeOptions::artist_newest`]. Without it, the
    /// list does not offer [`ArtistBrowseSort::Newest`] (musicindex ADR 0050
    /// R-SITE-9).
    #[must_use]
    pub fn new(base_url: &str, artist_newest: bool) -> Self {
        Self::with_group(
            base_url,
            artist_newest,
            PublisherBrowseGroup::Artists,
            false,
        )
    }

    /// Makes a closed Backstage list
    ///
    /// The list uses the same sort options as [`Self::new`].
    #[must_use]
    pub fn backstage(
        base_url: &str,
        artist_newest: bool,
        browse_agreed_role_other_than: bool,
    ) -> Self {
        Self::with_group(
            base_url,
            artist_newest,
            PublisherBrowseGroup::Backstage,
            browse_agreed_role_other_than,
        )
    }

    fn with_group(
        base_url: &str,
        artist_newest: bool,
        group: PublisherBrowseGroup,
        browse_agreed_role_other_than: bool,
    ) -> Self {
        Self {
            group,
            filter: None,
            base_url: base_url.to_owned(),
            newest: artist_newest,
            browse_agreed_role_other_than,
            sort: ArtistBrowseSort::AToZ,
            jumps: 0,
            open: None,
            requests: Requests::default(),
        }
    }

    /// Applies one event and gives the effects for the app
    pub fn update(&mut self, event: ArtistBrowseEvent) -> Vec<ListEffect> {
        let mut effects = Vec::new();
        match event {
            ArtistBrowseEvent::Filter { filter } => {
                self.filter = filter;
                if self.open.is_some() {
                    self.open_at(None);
                }
                self.requests.wake(self.waiting(), &mut effects);
            }
            ArtistBrowseEvent::Open => {
                match &mut self.open {
                    Some(open) => open.retry(),
                    None => self.open_at(None),
                }
                self.requests.wake(self.waiting(), &mut effects);
            }
            ArtistBrowseEvent::Sort { sort } => {
                if sort != self.sort && self.sorts().contains(&sort) {
                    self.sort = sort;
                    if self.open.is_some() {
                        self.open_at(None);
                    }
                    self.requests.wake(self.waiting(), &mut effects);
                }
            }
            ArtistBrowseEvent::Jump { letter } => {
                self.jump(heading_letter(&order_key(&letter)));
                self.requests.wake(self.waiting(), &mut effects);
            }
            ArtistBrowseEvent::LoadMore => {
                if let Some(open) = &mut self.open {
                    open.later.load_more();
                }
            }
            ArtistBrowseEvent::LoadEarlier => {
                if let Some(open) = &mut self.open {
                    open.load_earlier();
                }
            }
            ArtistBrowseEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            } => {
                if let Some((open, side)) = self
                    .open
                    .as_mut()
                    .and_then(|open| open.side(request).map(|side| (open, side)))
                {
                    let response = Response {
                        status,
                        retry_after: retry_after.as_deref(),
                        body: &body,
                        now_ms,
                    };
                    open.response(side, &mut self.requests, response, &mut effects);
                }
            }
            ArtistBrowseEvent::NetworkFailed { request } => {
                if let Some(open) = &mut self.open
                    && let Some(side) = open.side(request)
                    && let Some(page) = open.page(side)
                {
                    page.fail(ListFailure::Unavailable);
                }
            }
            ArtistBrowseEvent::Clock { now_ms } => {
                self.requests.clock(now_ms, self.waiting(), &mut effects);
            }
            ArtistBrowseEvent::Closed => self.open = None,
            ArtistBrowseEvent::AppPaused => self.requests.pause_app(),
            ArtistBrowseEvent::AppResumed { now_ms } => {
                self.requests.resume(now_ms, self.waiting(), &mut effects);
            }
        }
        if let Some(open) = &mut self.open {
            open.send(&self.base_url, &mut self.requests, &mut effects);
        }
        effects
    }

    /// Opens the list at `start`. A response of the list before it has no effect.
    fn open_at(&mut self, start: Option<char>) {
        self.open = Some(OpenBrowse::new(
            self.group,
            self.sort,
            self.browse_agreed_role_other_than,
            start,
            self.filter.as_ref(),
        ));
    }

    fn jump(&mut self, letter: char) {
        let Some(open) = self
            .open
            .as_mut()
            .filter(|open| open.sort == ArtistBrowseSort::AToZ)
        else {
            return;
        };
        let start = Some(letter).filter(|letter| *letter != ORDER_KEY_OTHER_GROUP);
        let holds = open.holds(letter);
        if open.rows.is_empty() && (holds || open.start == start) {
            // The request for the row of this letter is open, or it failed.
            open.retry();
        } else if !holds {
            self.open_at(start);
        }
        self.jumps = self.jumps.saturating_add(1);
        if let Some(open) = &mut self.open {
            open.jump = Some((self.jumps, letter));
        }
    }

    fn waiting(&self) -> bool {
        self.open.as_ref().is_some_and(OpenBrowse::waiting)
    }

    fn sorts(&self) -> Vec<ArtistBrowseSort> {
        if self.newest {
            vec![ArtistBrowseSort::AToZ, ArtistBrowseSort::Newest]
        } else {
            vec![ArtistBrowseSort::AToZ]
        }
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
            open.later.can_continue()
                && at_edge(open.rows.last().map(|row| row.id.as_str()), last_row)
        })
    }

    /// Tells if the app sends `LoadEarlier` at the visible start of the list
    ///
    /// `first_row` is the ID of the first row when the app saw the start. The other
    /// rules are the rules of `needs_more` (Rainbrook ADR 0050 items 18 and 24).
    #[must_use]
    pub fn needs_earlier(&self, first_row: Option<&str>) -> bool {
        self.open.as_ref().is_some_and(|open| {
            open.earlier
                .as_ref()
                .map_or_else(|| open.can_load_earlier(), PagedRequest::can_continue)
                && at_edge(open.rows.first().map(|row| row.id.as_str()), first_row)
        })
    }

    /// Gives the rows and the state of the list
    #[must_use]
    pub fn view(&self, language: Language) -> ArtistBrowseView {
        let mut view = ArtistBrowseView {
            explicit_unknown: false,
            filter: FilterState::Off,
            sort: self.sort,
            sorts: self.sorts(),
            rows: Vec::new(),
            state: ListState::Idle,
            has_more: false,
            can_load_more: false,
            earlier_state: ListState::Idle,
            has_earlier: false,
            can_load_earlier: false,
            jump: None,
            groups: Vec::new(),
            shows_letter_rail: false,
        };
        let Some(open) = &self.open else {
            let route = browse_route(self.group, self.sort);
            view.filter = optional_params(self.filter.as_ref(), route, browse_medium(route)).0;
            return view;
        };
        view.filter = open.filter.clone();
        view.explicit_unknown = !open.show_explicit
            && !open
                .filter_params
                .iter()
                .any(|(key, _)| *key == NOT_EXPLICIT)
            && open.rows.iter().any(|row| row.explicit.is_none());
        view.rows = open.rows.iter().map(|row| row.view(language)).collect();
        view.state = self.requests.state(&open.later).view(language);
        view.has_more = open.later.has_more;
        view.can_load_more = open.later.can_load_more();
        if let Some(page) = &open.earlier {
            view.earlier_state = self.requests.state(page).view(language);
            if open.rows.is_empty() && open.later.ended() {
                view.state = view.earlier_state.clone();
            }
        }
        view.has_earlier = open.has_earlier();
        view.can_load_earlier = open.can_load_earlier();
        view.jump = open.jump_view();
        view.groups.clone_from(&open.groups);
        view.shows_letter_rail =
            open.sort == ArtistBrowseSort::AToZ && (!open.rows.is_empty() || open.jump.is_some());
        view
    }
}

//! The search list of the API client (musicindex ADR 0125 R-API-2). The crate
//! `musicindex-api` holds each rule. This module only changes the types.

use musicindex_language::Language;
use std::sync::Mutex;

use musicindex_api as api;

use crate::download::LibraryItemState;
use crate::library::LibraryArtistRoute;
use crate::library::ListSort;
use crate::phone_list::{ListArrangement, ListLayout, ListMenu, ListSelections};
use crate::publisher::{RowDotColor, SearchRowEntity};
use crate::row_lines::{RowLine, RowListeningLook};
use crate::search::{ReleaseKind, SearchNote, SearchPlanOptions};

/// The artwork of an entity.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum EntityArtwork {
    /// One image in a square with rounded corners.
    Image {
        /// The image URL.
        url: String,
    },
    /// Four images in the logo shape.
    Mosaic {
        /// The URLs in row sequence, from left to right in each row.
        cells: Vec<String>,
    },
    /// The logo shape with the entity color.
    Placeholder,
}

impl From<api::EntityArtwork> for EntityArtwork {
    fn from(artwork: api::EntityArtwork) -> Self {
        match artwork {
            api::EntityArtwork::Image { url } => Self::Image { url },
            api::EntityArtwork::Mosaic { cells } => Self::Mosaic {
                cells: Vec::from(cells),
            },
            api::EntityArtwork::Placeholder => Self::Placeholder,
        }
    }
}

/// Selects the artwork from the entity image and the cover URLs.
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn entity_artwork(own_image: Option<String>, covers: Vec<Option<String>>) -> EntityArtwork {
    api::entity_artwork(own_image.as_deref(), &covers).into()
}

/// The options of the node that the app gives to the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SearchListOptions {
    /// The options of the search plan.
    pub plan: SearchPlanOptions,
    /// `true` when the node states the capability `playlist_links`.
    pub playlist_links: bool,
    /// `true` when the list sends the podcast request and gives the scope
    /// Podcasts (musicindex ADR 0149). `node_options` gives `true`.
    #[uniffi(default = true)]
    pub podcasts: bool,
    /// The node supports the agreed role filter in publisher search.
    #[uniffi(default = false)]
    pub search_agreed_role_other_than: bool,
}

impl Default for SearchListOptions {
    fn default() -> Self {
        api::SearchListOptions::default().into()
    }
}

impl From<SearchListOptions> for api::SearchListOptions {
    fn from(options: SearchListOptions) -> Self {
        Self {
            plan: options.plan.into(),
            playlist_links: options.playlist_links,
            podcasts: options.podcasts,
            search_agreed_role_other_than: options.search_agreed_role_other_than,
        }
    }
}

/// A scope of the search list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SearchListScope {
    /// The feed rows.
    Releases,
    /// The track rows.
    Tracks,
    /// The publisher rows with the agreed role `artist`.
    Artists,
    /// The publisher rows with an agreed role other than `artist`.
    Backstage,
    /// The shows and the episodes of the group `podcast` (musicindex ADR 0149).
    Podcasts,
}

impl From<SearchListScope> for api::SearchScope {
    fn from(scope: SearchListScope) -> Self {
        match scope {
            SearchListScope::Releases => Self::Releases,
            SearchListScope::Tracks => Self::Tracks,
            SearchListScope::Artists => Self::Artists,
            SearchListScope::Backstage => Self::Backstage,
            SearchListScope::Podcasts => Self::Podcasts,
        }
    }
}

impl From<api::SearchScope> for SearchListScope {
    fn from(scope: api::SearchScope) -> Self {
        match scope {
            api::SearchScope::Releases => Self::Releases,
            api::SearchScope::Tracks => Self::Tracks,
            api::SearchScope::Artists => Self::Artists,
            api::SearchScope::Backstage => Self::Backstage,
            api::SearchScope::Podcasts => Self::Podcasts,
        }
    }
}

/// Gives the title of the search scope
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn search_scope_title(scope: SearchListScope, language: String) -> String {
    api::SearchScope::from(scope).title(Language::from_tag(&language))
}

/// The sort of the rows of each scope.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SearchListSort {
    /// The sequence of the node.
    Relevance,
    /// The title from A to Z.
    AToZ,
    /// The title from Z to A.
    ZToA,
    /// The newest date first. A row with no date is last.
    Newest,
    /// The oldest date first. A row with no date is last.
    Oldest,
}

impl From<SearchListSort> for api::SearchSort {
    fn from(sort: SearchListSort) -> Self {
        match sort {
            SearchListSort::Relevance => Self::Relevance,
            SearchListSort::AToZ => Self::AToZ,
            SearchListSort::ZToA => Self::ZToA,
            SearchListSort::Newest => Self::Newest,
            SearchListSort::Oldest => Self::Oldest,
        }
    }
}

impl From<api::SearchSort> for SearchListSort {
    fn from(sort: api::SearchSort) -> Self {
        match sort {
            api::SearchSort::Relevance => Self::Relevance,
            api::SearchSort::AToZ => Self::AToZ,
            api::SearchSort::ZToA => Self::ZToA,
            api::SearchSort::Newest => Self::Newest,
            api::SearchSort::Oldest => Self::Oldest,
        }
    }
}

/// An event that the app gives to [`SearchList::update`]. Each time is the
/// milliseconds of one monotonic clock of the app.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SearchListEvent {
    /// Changes the saved filter.
    Filter { filter: Option<ListFilter> },
    /// The person searches for `text`.
    Open { text: String },
    /// The app is near the end of `scope` and asks for the next page.
    LoadMore { scope: SearchListScope },
    /// The HTTP response of the request `request`.
    Response {
        request: u64,
        status: u16,
        retry_after: Option<String>,
        body: Vec<u8>,
        now_ms: u64,
    },
    /// The request `request` gave no HTTP response.
    NetworkFailed { request: u64 },
    /// The time of a wake effect came.
    Clock { now_ms: u64 },
    /// The screen closed.
    Closed,
    /// The app went to the background.
    AppPaused,
    /// The app came back from the background.
    AppResumed { now_ms: u64 },
    /// The person selects `sort`. The sort stays for each later search.
    Sort { sort: SearchListSort },
}

impl From<SearchListEvent> for api::SearchListEvent {
    fn from(event: SearchListEvent) -> Self {
        match event {
            SearchListEvent::Filter { filter } => Self::Filter {
                filter: filter.map(ListFilter::into_core),
            },
            SearchListEvent::Open { text } => Self::Open { text },
            SearchListEvent::LoadMore { scope } => Self::LoadMore {
                scope: scope.into(),
            },
            SearchListEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            } => Self::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            },
            SearchListEvent::NetworkFailed { request } => Self::NetworkFailed { request },
            SearchListEvent::Clock { now_ms } => Self::Clock { now_ms },
            SearchListEvent::Closed => Self::Closed,
            SearchListEvent::AppPaused => Self::AppPaused,
            SearchListEvent::AppResumed { now_ms } => Self::AppResumed { now_ms },
            SearchListEvent::Sort { sort } => Self::Sort { sort: sort.into() },
        }
    }
}

/// An effect that the app does after [`SearchList::update`].
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum ListEffect {
    /// Send GET with no body, or POST with a JSON body.
    /// For POST, set `Content-Type: application/json`.
    Send {
        request: u64,
        url: String,
        body: Option<String>,
    },
    /// Give the clock event at `at_ms` or later.
    WakeAt { at_ms: u64 },
}

impl From<api::ListEffect> for ListEffect {
    fn from(effect: api::ListEffect) -> Self {
        match effect {
            api::ListEffect::Send { request, url, body } => Self::Send { request, url, body },
            api::ListEffect::WakeAt { at_ms } => Self::WakeAt { at_ms },
        }
    }
}

/// The screen that a row opens.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SearchListRowTarget {
    /// The release `feed_guid`.
    Release { feed_guid: String, title: String },
    /// The track of a music release.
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
    /// The show `feed_guid` in the group `podcast` (musicindex ADR 0149).
    Show { feed_guid: String, title: String },
    /// The episode `track_guid` of the show `feed_guid` in the group `podcast`
    /// (musicindex ADR 0149).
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

impl From<SearchListRowTarget> for api::RowTarget {
    fn from(target: SearchListRowTarget) -> Self {
        match target {
            SearchListRowTarget::Release { feed_guid, title } => Self::Release { feed_guid, title },
            SearchListRowTarget::Playlist { feed_guid, title } => {
                Self::Playlist { feed_guid, title }
            }
            SearchListRowTarget::Curator { feed_guid, name } => Self::Curator { feed_guid, name },
            SearchListRowTarget::ArtistPublisher { feed_guid, name } => {
                Self::ArtistPublisher { feed_guid, name }
            }
            SearchListRowTarget::Show { feed_guid, title } => Self::Show { feed_guid, title },
            SearchListRowTarget::Track {
                feed_guid,
                track_guid,
                title,
            } => Self::Track {
                feed_guid,
                track_guid,
                title,
            },
            SearchListRowTarget::Episode {
                feed_guid,
                track_guid,
                title,
            } => Self::Episode {
                feed_guid,
                track_guid,
                title,
            },
            SearchListRowTarget::ArtistName { artist_key, name } => {
                Self::ArtistName { artist_key, name }
            }
            SearchListRowTarget::Search { query } => Self::Search { query },
        }
    }
}

/// Gives the event that opens the page of a row target, or `None` when the
/// target has no feed page (musicindex ADR 0149 R-PODSEARCH-1 item 5)
#[uniffi::export]
#[must_use]
pub fn row_target_page_open(target: SearchListRowTarget) -> Option<FeedPageEvent> {
    open_event(api::RowTarget::from(target).page_open()?)
}

/// Gives the binding form of an open event of the crate, with its group.
pub(crate) fn open_event(event: api::FeedPageEvent) -> Option<FeedPageEvent> {
    match event {
        api::FeedPageEvent::Open {
            kind,
            feed_guid,
            track_guid,
            group,
        } => Some(FeedPageEvent::Open {
            kind: kind.into(),
            feed_guid,
            track_guid,
            group: group.into(),
        }),
        _ => None,
    }
}

impl From<api::RowTarget> for SearchListRowTarget {
    fn from(target: api::RowTarget) -> Self {
        match target {
            api::RowTarget::Release { feed_guid, title } => Self::Release { feed_guid, title },
            api::RowTarget::Playlist { feed_guid, title } => Self::Playlist { feed_guid, title },
            api::RowTarget::Curator { feed_guid, name } => Self::Curator { feed_guid, name },
            api::RowTarget::ArtistPublisher { feed_guid, name } => {
                Self::ArtistPublisher { feed_guid, name }
            }
            api::RowTarget::Show { feed_guid, title } => Self::Show { feed_guid, title },
            api::RowTarget::Track {
                feed_guid,
                track_guid,
                title,
            } => Self::Track {
                feed_guid,
                track_guid,
                title,
            },
            api::RowTarget::Episode {
                feed_guid,
                track_guid,
                title,
            } => Self::Episode {
                feed_guid,
                track_guid,
                title,
            },
            api::RowTarget::ArtistName { artist_key, name } => {
                Self::ArtistName { artist_key, name }
            }
            api::RowTarget::Search { query } => Self::Search { query },
        }
    }
}

/// One row of a scope.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct SearchListRow {
    /// The row has the explicit mark.
    pub is_explicit: bool,
    /// `entity_type:feed_guid:entity_id`, stable after a new page.
    pub id: String,
    /// The entity type of the row.
    pub entity: SearchRowEntity,
    /// The `entity_id` of the row.
    pub entity_id: String,
    /// The `feed_guid` of the row.
    pub feed_guid: Option<String>,
    /// The `feed_title` of the row.
    pub feed_title: Option<String>,
    /// The title of the row.
    pub title: String,
    /// The type word, or `None` for a row with no type word.
    pub type_word: Option<String>,
    /// The entity color of the row
    ///
    /// The app uses this color for the logo shape when the artwork is missing.
    pub dot: RowDotColor,
    /// `true` when the dot is a ring.
    pub hollow: bool,
    /// The link state of a publisher row (musicindex ADR 0143). `None` on each
    /// other row. With a state, `type_word` is the row text of R-LINKSTATE-2
    /// item 2. A claim has the word "Claim" (R-LINKSTATE-4 item 2).
    #[uniffi(default = None)]
    pub link_state: Option<crate::publisher::LinkState>,
    /// The credit line, else the release artist.
    pub subtitle: Option<String>,
    /// `true` when the subtitle is the fallback "Unknown artist".
    pub subtitle_is_fallback: bool,
    /// The track image, else the feed image.
    pub image_url: Option<String>,
    /// The `pub_date` of the row, in Unix seconds.
    pub pub_date: Option<i64>,
    /// The duration of a track row, in seconds.
    pub duration_secs: Option<i64>,
    /// The screen that the row opens.
    pub target: SearchListRowTarget,
    /// The cover image URLs of the releases of this row.
    #[uniffi(default = [])]
    pub cover_image_urls: Vec<String>,
    /// The lines below the title.
    #[uniffi(default = [])]
    pub lines: Vec<RowLine>,
    /// The played fraction and title color.
    #[uniffi(default)]
    pub listening: RowListeningLook,
}

impl From<api::SearchListRow> for SearchListRow {
    fn from(row: api::SearchListRow) -> Self {
        Self {
            lines: row.lines.into_iter().map(Into::into).collect(),
            listening: row.listening.into(),
            is_explicit: row.is_explicit,
            id: row.id,
            entity: row.entity.into(),
            entity_id: row.entity_id,
            feed_guid: row.feed_guid,
            feed_title: row.feed_title,
            title: row.title,
            type_word: row.type_word,
            dot: row.dot.into(),
            hollow: row.hollow,
            link_state: row.link_state.map(Into::into),
            subtitle: row.subtitle,
            subtitle_is_fallback: row.subtitle_is_fallback,
            image_url: row.image_url,
            cover_image_urls: row.cover_image_urls,
            pub_date: row.pub_date,
            duration_secs: row.duration_secs,
            target: row.target.into(),
        }
    }
}

/// The cause of the read error
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum ReadFailure {
    /// The read got no HTTP status, also after one repeat.
    Transport,
    /// The node gave an answer that the model cannot use.
    Answer,
}

impl From<api::ReadFailure> for ReadFailure {
    fn from(failure: api::ReadFailure) -> Self {
        match failure {
            api::ReadFailure::Transport => Self::Transport,
            api::ReadFailure::Answer => Self::Answer,
        }
    }
}

impl From<ReadFailure> for api::ReadFailure {
    fn from(failure: ReadFailure) -> Self {
        match failure {
            ReadFailure::Transport => Self::Transport,
            ReadFailure::Answer => Self::Answer,
        }
    }
}

/// The load state of a scope.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum ListState {
    /// No request of the scope is open.
    Idle,
    /// A request of the scope is open, or it waits for the app to resume.
    Loading,
    /// The request waits for the 429 pause to end at `until_ms`.
    Paused { until_ms: u64 },
    /// The last request failed. `text` is the text to show.
    Failed { text: String, failure: ReadFailure },
}

impl From<api::ListState> for ListState {
    fn from(state: api::ListState) -> Self {
        match state {
            api::ListState::Idle => Self::Idle,
            api::ListState::Loading => Self::Loading,
            api::ListState::Paused { until_ms } => Self::Paused { until_ms },
            api::ListState::Failed { text, failure } => Self::Failed {
                text,
                failure: failure.into(),
            },
        }
    }
}

/// The view of one scope.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct SearchListScopeView {
    /// A row that shows has an unknown explicit flag.
    pub explicit_unknown: bool,
    /// The state of the saved filter.
    pub filter: FilterState,
    /// The scope.
    pub scope: SearchListScope,
    /// The rows in the sort of the list.
    pub rows: Vec<SearchListRow>,
    /// The load state.
    pub state: ListState,
    /// `true` when the node has more rows for the request of the scope.
    pub has_more: bool,
    /// `true` when a load event sends a request.
    pub can_load_more: bool,
    /// The note of a text or a scope that sends no request.
    pub note: Option<SearchNote>,
}

/// The view of the scope "All": the first five rows of each group in the sort.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct SearchListAllView {
    /// A row that shows has an unknown explicit flag.
    pub explicit_unknown: bool,
    /// The state of the saved filter.
    pub filter: FilterState,
    /// The first rows of the scope Releases.
    pub releases: Vec<SearchListRow>,
    /// The first rows of the scope Tracks.
    pub tracks: Vec<SearchListRow>,
    /// The first publisher rows, for the section "Artists and labels".
    pub publishers: Vec<SearchListRow>,
    /// The first rows of the scope Podcasts, for the section "Podcasts". `None`
    /// when the view has no scope Podcasts or after a 404 answer.
    pub podcasts: Option<Vec<SearchListRow>>,
    /// The note of the text.
    pub note: Option<SearchNote>,
}

impl SearchListAllView {
    fn from_core(view: api::SearchAllView, language: Language) -> Self {
        Self {
            explicit_unknown: view.explicit_unknown,
            filter: FilterState::from_core(view.filter, language),
            releases: view.releases.into_iter().map(Into::into).collect(),
            tracks: view.tracks.into_iter().map(Into::into).collect(),
            publishers: view.publishers.into_iter().map(Into::into).collect(),
            podcasts: view
                .podcasts
                .map(|rows| rows.into_iter().map(Into::into).collect()),
            note: view.note.map(Into::into),
        }
    }
}

/// The view of the search list.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct SearchListView {
    /// A row that shows has an unknown explicit flag.
    pub explicit_unknown: bool,
    /// The state of the saved filter.
    pub filter: FilterState,
    /// The scopes are Releases, Tracks, Artists, Backstage and Podcasts, in this sequence.
    /// The view omits Podcasts when `podcasts` is `false`.
    pub scopes: Vec<SearchListScopeView>,
    /// Each publisher row in the sequence of the node.
    pub publishers: Vec<SearchListRow>,
    /// The scope "All".
    pub all: SearchListAllView,
    /// The sort of the rows.
    pub sort: SearchListSort,
}

impl SearchListView {
    fn from_core(view: api::SearchListView, language: Language) -> Self {
        Self {
            explicit_unknown: view.explicit_unknown,
            filter: FilterState::from_core(view.filter, language),
            scopes: view
                .scopes
                .into_iter()
                .map(|scope| SearchListScopeView {
                    explicit_unknown: scope.explicit_unknown,
                    filter: FilterState::from_core(scope.filter, language),
                    scope: scope.scope.into(),
                    rows: scope.rows.into_iter().map(Into::into).collect(),
                    state: scope.state.into(),
                    has_more: scope.has_more,
                    can_load_more: scope.can_load_more,
                    note: scope.note.map(Into::into),
                })
                .collect(),
            publishers: view.publishers.into_iter().map(Into::into).collect(),
            all: SearchListAllView::from_core(view.all, language),
            sort: view.sort.into(),
        }
    }
}

/// The search list of one search screen (musicindex ADR 0125 R-VIEW-1).
#[derive(Debug, uniffi::Object)]
pub struct SearchList {
    list: Mutex<api::SearchList>,
}

#[uniffi::export]
impl SearchList {
    /// Makes a list with no open search. `base_url` is the URL of the node.
    #[uniffi::constructor]
    #[must_use]
    pub fn new(base_url: &str, options: SearchListOptions) -> Self {
        Self {
            list: Mutex::new(api::SearchList::new(base_url, options.into())),
        }
    }

    /// Changes the state for `event`, and gives the effects for the app to do.
    pub fn update(&self, event: SearchListEvent) -> Vec<ListEffect> {
        crate::lock(&self.list)
            .update(event.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    /// Gives the view of the list.
    #[must_use]
    #[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
    pub fn view(&self, language: String) -> SearchListView {
        let language = Language::from_tag(&language);
        SearchListView::from_core(crate::lock(&self.list).view(language), language)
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
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI requires an owned optional string."
    )]
    pub fn needs_more(&self, scope: SearchListScope, last_row: Option<String>, rows: u32) -> bool {
        crate::lock(&self.list).needs_more(scope.into(), last_row.as_deref(), rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_poisoned_lock_gives_its_value() {
        let list = SearchList::new("https://node.example", SearchListOptions::default());
        crate::test_support::poison(&list.list);
        let effects = list.update(SearchListEvent::Open {
            text: "rain".to_owned(),
        });
        assert_eq!(effects.len(), 4);
        assert_eq!(list.view("en".into()).scopes.len(), 5);
    }
}

impl From<api::SearchListOptions> for SearchListOptions {
    fn from(value: api::SearchListOptions) -> Self {
        Self {
            plan: SearchPlanOptions {
                send_exclusions_only: value.plan.send_exclusions_only,
                search_medium: value.plan.search_medium,
                search_role_filter: value.plan.search_role_filter,
            },
            playlist_links: value.playlist_links,
            podcasts: value.podcasts,
            search_agreed_role_other_than: value.search_agreed_role_other_than,
        }
    }
}

/// The binding form of `musicindex_api::NodeOptions`.
#[derive(Clone, Debug, Default, PartialEq, Eq, uniffi::Record)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "The fields are the fields of musicindex_api::NodeOptions."
)]
pub struct NodeOptions {
    /// The options of the lists.
    pub list: SearchListOptions,
    /// The node supports feed list link facts.
    pub link_facts: bool,
    /// The node supports grouped track reads.
    pub track_batch: bool,
    /// The node gives the artist list with the newest release first.
    pub artist_newest: bool,
    /// The node can sort Browse lists
    #[uniffi(default = false)]
    pub sort: bool,
    /// The node gives the list of the newest tracks.
    pub recent_tracks: bool,
    pub filter_fields: FilterFields,
    /// The node supports the agreed role filter in the publisher name list.
    #[uniffi(default = false)]
    pub browse_agreed_role_other_than: bool,
    /// The node gives the hosts for the rows after `host:`.
    #[uniffi(default = false)]
    pub host_list: bool,
}
impl From<api::NodeOptions> for NodeOptions {
    fn from(value: api::NodeOptions) -> Self {
        Self {
            list: value.list.into(),
            link_facts: value.link_facts,
            track_batch: value.track_batch,
            artist_newest: value.artist_newest,
            sort: value.sort,
            browse_agreed_role_other_than: value.browse_agreed_role_other_than,
            recent_tracks: value.recent_tracks,
            host_list: value.host_list,
            filter_fields: value.filter_fields.into(),
        }
    }
}

impl From<NodeOptions> for api::NodeOptions {
    fn from(value: NodeOptions) -> Self {
        Self {
            list: value.list.into(),
            link_facts: value.link_facts,
            track_batch: value.track_batch,
            artist_newest: value.artist_newest,
            sort: value.sort,
            browse_agreed_role_other_than: value.browse_agreed_role_other_than,
            recent_tracks: value.recent_tracks,
            host_list: value.host_list,
            filter_fields: value.filter_fields.into(),
        }
    }
}

/// The binding form of `musicindex_api::RecentFeedsQuery`.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct RecentFeedsQuery {
    /// The artist key, or `None`.
    pub artist_key: Option<String>,
    /// The medium filter, or `None`.
    pub medium: Option<String>,
    /// The number of rows per page, or `None`.
    pub limit: Option<u32>,
    /// The route group. `None` is the group music. The group podcast gives the
    /// shows of the browse tab "Podcasts" (musicindex ADR 0149 R-PODSEARCH-4).
    #[uniffi(default = None)]
    pub group: Option<crate::station::MediumGroup>,
    /// The release filter for Browse Releases, or `None` for other lists.
    #[uniffi(default = None)]
    pub releases: Option<ReleaseFilter>,
}
impl From<api::RecentFeedsQuery> for RecentFeedsQuery {
    fn from(value: api::RecentFeedsQuery) -> Self {
        Self {
            artist_key: value.artist_key,
            medium: value.medium,
            limit: value.limit,
            group: Some(value.group.into()),
            releases: value.releases.map(Into::into),
        }
    }
}
impl From<RecentFeedsQuery> for api::RecentFeedsQuery {
    fn from(value: RecentFeedsQuery) -> Self {
        Self {
            artist_key: value.artist_key,
            medium: value.medium,
            limit: value.limit,
            group: value.group.map(Into::into).unwrap_or_default(),
            releases: value.releases.map(Into::into),
        }
    }
}

/// The binding form of `musicindex_api::RecentFeedRow`.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct RecentFeedRow {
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
    /// The credit line, or `None` when the row has no credit line.
    pub subtitle: Option<String>,
    /// The credit line is a fallback.
    pub subtitle_is_fallback: bool,
    /// The publisher feed that confirms the link of this feed, or `None`.
    pub confirmed_publisher: Option<PublisherLink>,
    /// The publisher feed that this feed names with no confirmation, or `None`.
    pub unconfirmed_publisher: Option<PublisherLink>,
    /// The type word of the release, for example "Album", or `None` (musicindex ADR 0180 R-CLIENT-2).
    #[uniffi(default = None)]
    pub type_word: Option<String>,
    /// The time of the newest item from the node, in Unix seconds.
    #[uniffi(default = None)]
    pub newest_item_at: Option<i64>,
    /// The release type.
    #[uniffi(default = None)]
    pub kind: Option<ReleaseKind>,
    /// The lines below the title.
    #[uniffi(default = [])]
    pub lines: Vec<RowLine>,
}

/// The binding form of `musicindex_api::PublisherLink`.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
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
impl From<api::PublisherLink> for PublisherLink {
    fn from(value: api::PublisherLink) -> Self {
        Self {
            is_explicit: value.is_explicit,
            feed_guid: value.feed_guid,
            title: value.title,
            role: value.role,
            role_agreement: value.role_agreement,
        }
    }
}
impl From<api::RecentFeedRow> for RecentFeedRow {
    fn from(value: api::RecentFeedRow) -> Self {
        Self {
            lines: value.lines.into_iter().map(Into::into).collect(),
            is_explicit: value.is_explicit,
            id: value.id,
            feed_guid: value.feed_guid,
            title: value.title,
            image_url: value.image_url,
            release_date: value.release_date,
            subtitle: value.subtitle,
            subtitle_is_fallback: value.subtitle_is_fallback,
            confirmed_publisher: value.confirmed_publisher.map(PublisherLink::from),
            unconfirmed_publisher: value.unconfirmed_publisher.map(PublisherLink::from),
            type_word: value.type_word,
            newest_item_at: value.newest_item_at,
            kind: value.kind.map(Into::into),
        }
    }
}

/// The binding type for `musicindex_api::ReleaseFilter`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, uniffi::Enum)]
pub enum ReleaseFilter {
    /// All releases.
    #[default]
    All,
    /// Albums and EPs.
    AlbumsAndEps,
    /// Singles.
    Singles,
}

impl From<api::ReleaseFilter> for ReleaseFilter {
    fn from(value: api::ReleaseFilter) -> Self {
        match value {
            api::ReleaseFilter::All => Self::All,
            api::ReleaseFilter::AlbumsAndEps => Self::AlbumsAndEps,
            api::ReleaseFilter::Singles => Self::Singles,
        }
    }
}

impl From<ReleaseFilter> for api::ReleaseFilter {
    fn from(value: ReleaseFilter) -> Self {
        match value {
            ReleaseFilter::All => Self::All,
            ReleaseFilter::AlbumsAndEps => Self::AlbumsAndEps,
            ReleaseFilter::Singles => Self::Singles,
        }
    }
}

/// One choice in the kind row
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct ReleaseFilterOption {
    /// The release filter.
    pub filter: ReleaseFilter,
    /// The label in the selected language.
    pub label: String,
    /// The filter is selected.
    pub selected: bool,
}

impl From<api::ReleaseFilterOption> for ReleaseFilterOption {
    fn from(value: api::ReleaseFilterOption) -> Self {
        Self {
            filter: value.filter.into(),
            label: value.label,
            selected: value.selected,
        }
    }
}

/// The display state of a group of singles
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct SinglesGroup {
    /// The group ID from the feed GUID of the anchor.
    pub id: String,
    /// The artist name to show.
    pub artist: String,
    /// The indexes in the list rows, with the newest single first.
    pub rows: Vec<u32>,
    /// The date of the newest single in Unix seconds.
    pub newest_date: i64,
    /// The date of the oldest single in Unix seconds.
    pub oldest_date: i64,
    /// This group can include more singles.
    pub open: bool,
    /// The count in the selected language.
    pub count_text: String,
    /// A maximum of four different cover URLs in the sequence of the singles.
    pub cover_image_urls: Vec<String>,
    /// The artist page or the search for the link to all singles.
    pub target: SearchListRowTarget,
    /// The lines below the title.
    #[uniffi(default = [])]
    pub lines: Vec<RowLine>,
}

impl From<api::SinglesGroup> for SinglesGroup {
    fn from(value: api::SinglesGroup) -> Self {
        Self {
            lines: value.lines.into_iter().map(Into::into).collect(),
            id: value.id,
            artist: value.artist,
            rows: value.rows,
            newest_date: value.newest_date,
            oldest_date: value.oldest_date,
            open: value.open,
            count_text: value.count_text,
            cover_image_urls: value.cover_image_urls,
            target: value.target.into(),
        }
    }
}

impl From<SinglesGroup> for api::SinglesGroup {
    fn from(value: SinglesGroup) -> Self {
        Self {
            lines: value.lines.into_iter().map(Into::into).collect(),
            id: value.id,
            artist: value.artist,
            rows: value.rows,
            newest_date: value.newest_date,
            oldest_date: value.oldest_date,
            open: value.open,
            count_text: value.count_text,
            cover_image_urls: value.cover_image_urls,
            target: value.target.into(),
        }
    }
}

/// A copy of the group page at the time it opens
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct SinglesPage {
    /// The artist name to show.
    pub artist: String,
    /// The date of the newest single in Unix seconds.
    pub newest_date: i64,
    /// The date of the oldest single in Unix seconds.
    pub oldest_date: i64,
    /// The singles of the group, with the newest first.
    pub rows: Vec<RecentFeedRow>,
    /// The label of the play button.
    pub play_label: String,
    /// The label of the link to all singles.
    pub all_label: String,
    /// The artist page or the search for the link to all singles.
    pub all_target: SearchListRowTarget,
}

impl From<api::SinglesPage> for SinglesPage {
    fn from(value: api::SinglesPage) -> Self {
        Self {
            artist: value.artist,
            newest_date: value.newest_date,
            oldest_date: value.oldest_date,
            rows: value.rows.into_iter().map(Into::into).collect(),
            play_label: value.play_label,
            all_label: value.all_label,
            all_target: value.all_target.into(),
        }
    }
}

/// A local day and its date texts from the app
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct SpanDay {
    /// The local year.
    pub year: i32,
    /// The local month.
    pub month: u32,
    /// The local day of the month.
    pub day: u32,
    /// The text with the month and day.
    pub month_day_text: String,
    /// The text with the year, month and day.
    pub date_text: String,
}

impl From<SpanDay> for api::SpanDay {
    fn from(value: SpanDay) -> Self {
        Self {
            year: value.year,
            month: value.month,
            day: value.day,
            month_day_text: value.month_day_text,
            date_text: value.date_text,
        }
    }
}

/// The binding type for `musicindex_api::RecentFeedItem`.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
#[expect(
    clippy::large_enum_variant,
    reason = "The list API specifies a group value."
)]
pub enum RecentFeedItem {
    /// One release by its index in the list rows.
    Release { row: u32 },
    /// Two or more singles of one artist in one window.
    Singles { group: SinglesGroup },
}

impl From<api::RecentFeedItem> for RecentFeedItem {
    fn from(value: api::RecentFeedItem) -> Self {
        match value {
            api::RecentFeedItem::Release { row } => Self::Release { row },
            api::RecentFeedItem::Singles { group } => Self::Singles {
                group: group.into(),
            },
        }
    }
}

/// Gives the date range from two local days
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn singles_span_text(oldest: SpanDay, newest: SpanDay, language: String) -> String {
    api::singles_span_text(
        &oldest.into(),
        &newest.into(),
        Language::from_tag(&language),
    )
}

/// Gives the group label for a screen reader
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn singles_group_label(group: SinglesGroup, dates: String, language: String) -> String {
    api::singles_group_label(&group.into(), &dates, Language::from_tag(&language))
}

/// The binding form of `musicindex_api::RecentFeedsView`.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct RecentFeedsView {
    /// A row that shows has an unknown explicit flag.
    pub explicit_unknown: bool,
    /// The state of the saved filter.
    pub filter: FilterState,
    /// The rows in the sequence of the node.
    pub rows: Vec<RecentFeedRow>,
    /// The request state.
    pub state: ListState,
    /// The node has more rows.
    pub has_more: bool,
    /// A load event can get the next page.
    pub can_load_more: bool,
    /// The note to show in place of the rows, or `None`. The group podcast
    /// gives "This index has no podcasts." after a 404 answer.
    #[uniffi(default = None)]
    pub note: Option<String>,
    /// The release sections of an artist name page, with indexes in `rows`.
    #[uniffi(default = [])]
    pub sections: Vec<ReleaseSection>,
    /// The available release filters in Browse Releases.
    #[uniffi(default = [])]
    pub release_filters: Vec<ReleaseFilterOption>,
    /// The releases and singles groups in Browse Releases.
    #[uniffi(default = [])]
    pub items: Vec<RecentFeedItem>,
    /// The layout of the list.
    pub layout: ListLayout,
    /// The sort and layout menu.
    pub menu: Option<ListMenu>,
}
impl RecentFeedsView {
    fn from_core(value: api::RecentFeedsView, language: Language) -> Self {
        Self {
            explicit_unknown: value.explicit_unknown,
            filter: FilterState::from_core(value.filter, language),
            rows: value.rows.into_iter().map(Into::into).collect(),
            state: value.state.into(),
            has_more: value.has_more,
            can_load_more: value.can_load_more,
            note: value.note,
            sections: value.sections.into_iter().map(Into::into).collect(),
            release_filters: value.release_filters.into_iter().map(Into::into).collect(),
            items: value.items.into_iter().map(Into::into).collect(),
            layout: value.layout.into(),
            menu: value.menu.map(Into::into),
        }
    }
}

/// An event for the recent feeds binding.
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum RecentFeedsEvent {
    /// Sets the node capabilities
    NodeOptions { options: NodeOptions },
    /// Sets the saved list selections.
    Lists { selections: ListSelections },
    /// Changes the saved filter.
    Filter { filter: Option<ListFilter> },
    /// Opens the list, or retries a failed request with the same parameters.
    Open { query: RecentFeedsQuery },
    /// Requests the next page, or retries a failed request.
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
impl From<RecentFeedsEvent> for api::RecentFeedsEvent {
    fn from(event: RecentFeedsEvent) -> Self {
        match event {
            RecentFeedsEvent::NodeOptions { options } => Self::NodeOptions {
                options: options.into(),
            },
            RecentFeedsEvent::Lists { selections } => Self::Lists {
                selections: selections.core(),
            },
            RecentFeedsEvent::Filter { filter } => Self::Filter {
                filter: filter.map(ListFilter::into_core),
            },
            RecentFeedsEvent::Open { query } => Self::Open {
                query: query.into(),
            },
            RecentFeedsEvent::LoadMore => Self::LoadMore,
            RecentFeedsEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            } => Self::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            },
            RecentFeedsEvent::NetworkFailed { request } => Self::NetworkFailed { request },
            RecentFeedsEvent::Clock { now_ms } => Self::Clock { now_ms },
            RecentFeedsEvent::AppResumed { now_ms } => Self::AppResumed { now_ms },
            RecentFeedsEvent::Closed => Self::Closed,
            RecentFeedsEvent::AppPaused => Self::AppPaused,
        }
    }
}

/// The binding of the recent feeds list
#[derive(Debug, uniffi::Object)]
pub struct RecentFeedsList {
    list: Mutex<api::RecentFeedsList>,
}
#[uniffi::export]
impl RecentFeedsList {
    /// Makes a list with no open query
    #[uniffi::constructor]
    #[must_use]
    pub fn new(base_url: &str) -> Self {
        Self {
            list: Mutex::new(api::RecentFeedsList::new(base_url)),
        }
    }
    /// Applies one event and gives the effects for the app
    pub fn update(&self, event: RecentFeedsEvent) -> Vec<ListEffect> {
        crate::lock(&self.list)
            .update(event.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }
    /// Gives the rows and state of the list
    #[must_use]
    #[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
    pub fn view(&self, language: String) -> RecentFeedsView {
        let language = Language::from_tag(&language);
        RecentFeedsView::from_core(crate::lock(&self.list).view(language), language)
    }
    /// Gives a copy of the selected singles group
    #[must_use]
    #[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
    pub fn singles_page(
        &self,
        group_id: String,
        all_count: Option<u32>,
        language: String,
    ) -> Option<SinglesPage> {
        crate::lock(&self.list)
            .singles_page(&group_id, all_count, Language::from_tag(&language))
            .map(Into::into)
    }

    /// Tells if the app sends `LoadMore` at the visible end of the list
    ///
    /// `last_row` is the ID of the last row when the app saw the end, or `None`
    /// for a list with no row. A new row at the end gives `false`. A load, a request
    /// that waits for a 429 pause, a failure and a page that the node repeats also
    /// give `false` (Rainbrook ADR 0050 item 18).
    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI requires an owned optional string."
    )]
    pub fn needs_more(&self, last_row: Option<String>) -> bool {
        crate::lock(&self.list).needs_more(last_row.as_deref())
    }
}

/// The binding form of `musicindex_api::ArtistNameListRow`.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ArtistNameListRow {
    /// The row has the explicit mark.
    pub is_explicit: bool,
    /// The stable ID, in the form `kind:key`.
    pub id: String,
    /// The artist name.
    pub name: String,
    /// The publisher feed GUID, or `None`.
    pub feed_guid: Option<String>,
    /// The publisher image URL, or `None`.
    pub image_url: Option<String>,
}
impl From<api::ArtistNameListRow> for ArtistNameListRow {
    fn from(value: api::ArtistNameListRow) -> Self {
        Self {
            is_explicit: value.is_explicit,
            id: value.id,
            name: value.name,
            feed_guid: value.feed_guid,
            image_url: value.image_url,
        }
    }
}

/// The binding form of `musicindex_api::ArtistNamesView`.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ArtistNamesView {
    /// A row that shows has an unknown explicit flag.
    pub explicit_unknown: bool,
    /// The state of the saved filter.
    pub filter: FilterState,
    /// The rows in the sequence of the node.
    pub rows: Vec<ArtistNameListRow>,
    /// The request state.
    pub state: ListState,
}
impl ArtistNamesView {
    fn from_core(value: api::ArtistNamesView, language: Language) -> Self {
        Self {
            explicit_unknown: value.explicit_unknown,
            filter: FilterState::from_core(value.filter, language),
            rows: value.rows.into_iter().map(Into::into).collect(),
            state: value.state.into(),
        }
    }
}

/// An event for the artist names binding.
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum ArtistNamesEvent {
    /// Changes the saved filter.
    Filter { filter: Option<ListFilter> },
    /// Opens the list, or retries a failed request with the same parameters.
    Open { prefix: String },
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
impl From<ArtistNamesEvent> for api::ArtistNamesEvent {
    fn from(event: ArtistNamesEvent) -> Self {
        match event {
            ArtistNamesEvent::Filter { filter } => Self::Filter {
                filter: filter.map(ListFilter::into_core),
            },
            ArtistNamesEvent::Open { prefix } => Self::Open { prefix },
            ArtistNamesEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            } => Self::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            },
            ArtistNamesEvent::NetworkFailed { request } => Self::NetworkFailed { request },
            ArtistNamesEvent::Clock { now_ms } => Self::Clock { now_ms },
            ArtistNamesEvent::AppResumed { now_ms } => Self::AppResumed { now_ms },
            ArtistNamesEvent::Closed => Self::Closed,
            ArtistNamesEvent::AppPaused => Self::AppPaused,
        }
    }
}

/// The binding of the artist names list
#[derive(Debug, uniffi::Object)]
pub struct ArtistNamesList {
    list: Mutex<api::ArtistNamesList>,
}
#[uniffi::export]
impl ArtistNamesList {
    /// Makes a list with no open query
    #[uniffi::constructor]
    #[must_use]
    pub fn new(base_url: &str) -> Self {
        Self {
            list: Mutex::new(api::ArtistNamesList::new(base_url)),
        }
    }
    /// Makes a list of the release titles after `release:` (musicindex ADR 0112
    /// R-QUERY-19)
    #[uniffi::constructor]
    #[must_use]
    pub fn releases(base_url: &str) -> Self {
        Self {
            list: Mutex::new(api::ArtistNamesList::releases(base_url)),
        }
    }
    /// Makes a list of the hosts after `host:` (musicindex ADR 0112 R-QUERY-20).
    /// The app opens it only when `NodeOptions.host_list` is `true`.
    #[uniffi::constructor]
    #[must_use]
    pub fn hosts(base_url: &str) -> Self {
        Self {
            list: Mutex::new(api::ArtistNamesList::hosts(base_url)),
        }
    }
    /// Applies one event and gives the effects for the app
    pub fn update(&self, event: ArtistNamesEvent) -> Vec<ListEffect> {
        crate::lock(&self.list)
            .update(event.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }
    /// Gives the rows and state of the list
    #[must_use]
    #[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
    pub fn view(&self, language: String) -> ArtistNamesView {
        let language = Language::from_tag(&language);
        ArtistNamesView::from_core(crate::lock(&self.list).view(language), language)
    }
}

/// A tab in the browse view
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BrowseTab {
    /// The recent releases.
    Releases,
    /// The artists.
    Artists,
    /// The recent tracks.
    Tracks,
    /// The podcasts.
    Podcasts,
    /// The Backstage publishers.
    Backstage,
}

impl From<api::BrowseTab> for BrowseTab {
    fn from(tab: api::BrowseTab) -> Self {
        match tab {
            api::BrowseTab::Releases => Self::Releases,
            api::BrowseTab::Artists => Self::Artists,
            api::BrowseTab::Tracks => Self::Tracks,
            api::BrowseTab::Podcasts => Self::Podcasts,
            api::BrowseTab::Backstage => Self::Backstage,
        }
    }
}

impl From<BrowseTab> for api::BrowseTab {
    fn from(tab: BrowseTab) -> Self {
        match tab {
            BrowseTab::Releases => Self::Releases,
            BrowseTab::Artists => Self::Artists,
            BrowseTab::Tracks => Self::Tracks,
            BrowseTab::Podcasts => Self::Podcasts,
            BrowseTab::Backstage => Self::Backstage,
        }
    }
}

/// Gives the tabs in the sequence of the browse view
#[uniffi::export]
#[must_use]
pub fn browse_tabs() -> Vec<BrowseTab> {
    api::BrowseTab::ALL.into_iter().map(Into::into).collect()
}

/// Gives the title of the browse tab
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn browse_tab_title(tab: BrowseTab, language: String) -> String {
    api::BrowseTab::from(tab).title(Language::from_tag(&language))
}

/// A row of the Artists or Backstage browse list
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct ArtistBrowseRow {
    /// The row has the explicit mark.
    pub is_explicit: bool,
    /// The stable ID, in the form `kind:key`.
    pub id: String,
    /// The artist name.
    pub name: String,
    /// The image URL of the publisher feed, or `None`.
    pub image_url: Option<String>,
    /// The entity color of the row
    ///
    /// The app uses this color for the logo shape when the artwork is missing.
    pub dot: RowDotColor,
    /// `true` when the dot is a ring. A row with the link state `Name` has no
    /// dot and no ring (musicindex ADR 0143 R-LINKSTATE-3).
    pub hollow: bool,
    /// The link state of the row (musicindex ADR 0143).
    /// A Backstage row can have no link state, as in publisher search.
    pub link_state: Option<crate::publisher::LinkState>,
    /// The second line: the type word and the number of releases.
    pub subtitle: String,
    /// The heading letter, `A` to `Z` or `#`. A date sort gives `None`.
    pub heading: Option<String>,
    /// The screen that the row opens.
    pub target: SearchListRowTarget,
    /// The cover image URLs of the releases of this row.
    #[uniffi(default = [])]
    pub cover_image_urls: Vec<String>,
    /// The lines below the title.
    #[uniffi(default = [])]
    pub lines: Vec<RowLine>,
}
impl From<api::ArtistBrowseRow> for ArtistBrowseRow {
    fn from(value: api::ArtistBrowseRow) -> Self {
        Self {
            lines: value.lines.into_iter().map(Into::into).collect(),
            is_explicit: value.is_explicit,
            id: value.id,
            name: value.name,
            image_url: value.image_url,
            cover_image_urls: value.cover_image_urls,
            dot: value.dot.into(),
            hollow: value.hollow,
            link_state: value.link_state.map(Into::into),
            subtitle: value.subtitle,
            heading: value.heading,
            target: value.target.into(),
        }
    }
}

/// The result of the last letter jump.
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct ArtistBrowseJump {
    /// The number of the jump. Each jump event gives a new number, so the app
    /// scrolls one time for each number.
    pub number: u64,
    /// The ID of the row that the app scrolls to the top.
    pub row_id: String,
}

/// The rows below one letter heading (Rainbrook ADR 0050 item 21)
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct ArtistBrowseGroup {
    /// The ID of the group. No other group of the view has it, also when the letter
    /// occurs again. It stays the same while the list gets rows at its two ends.
    pub id: String,
    /// The heading letter.
    pub letter: String,
    /// The index of the first row in `rows` of the view.
    pub first_row: u32,
    /// The number of rows.
    pub rows: u32,
}

/// The binding form of `musicindex_api::ArtistBrowseView`.
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "The fields are the fields of musicindex_api::ArtistBrowseView."
)]
pub struct ArtistBrowseView {
    /// A row that shows has an unknown explicit flag.
    pub explicit_unknown: bool,
    /// The state of the saved filter.
    pub filter: FilterState,
    /// The sort of the rows.
    pub sort: ListSort,
    /// The layout of the list.
    pub layout: ListLayout,
    /// The sort and layout menu.
    pub menu: Option<ListMenu>,
    /// The rows in the sequence of the node.
    pub rows: Vec<ArtistBrowseRow>,
    /// The state of the request for the rows after the last row. With no rows, it
    /// is the state of the request that can give the first one.
    pub state: ListState,
    /// The node has more rows after the last row.
    pub has_more: bool,
    /// `LoadMore` sends a request.
    pub can_load_more: bool,
    /// The state of the request for the rows before the first row.
    pub earlier_state: ListState,
    /// The node can have more rows before the first row.
    pub has_earlier: bool,
    /// `LoadEarlier` sends a request.
    pub can_load_earlier: bool,
    /// The last letter jump, or `None` while its row is not known.
    pub jump: Option<ArtistBrowseJump>,
    /// The letter groups of `rows` in their sequence.
    #[uniffi(default = [])]
    pub groups: Vec<ArtistBrowseGroup>,
    /// The app shows the letter rail (Rainbrook ADR 0050 item 21).
    #[uniffi(default = false)]
    pub shows_letter_rail: bool,
}
impl ArtistBrowseView {
    fn from_core(value: api::ArtistBrowseView, language: Language) -> Self {
        Self {
            explicit_unknown: value.explicit_unknown,
            filter: FilterState::from_core(value.filter, language),
            sort: value.sort.into(),
            layout: value.layout.into(),
            menu: value.menu.map(Into::into),
            rows: value.rows.into_iter().map(Into::into).collect(),
            state: value.state.into(),
            has_more: value.has_more,
            can_load_more: value.can_load_more,
            earlier_state: value.earlier_state.into(),
            has_earlier: value.has_earlier,
            can_load_earlier: value.can_load_earlier,
            groups: value
                .groups
                .into_iter()
                .map(|group| ArtistBrowseGroup {
                    id: group.id,
                    letter: group.letter,
                    first_row: group.first_row,
                    rows: group.rows,
                })
                .collect(),
            shows_letter_rail: value.shows_letter_rail,
            jump: value.jump.map(|jump| ArtistBrowseJump {
                number: jump.number,
                row_id: jump.row_id,
            }),
        }
    }
}

/// An event for the artist browse binding.
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum ArtistBrowseEvent {
    /// Changes the saved filter and opens the first page again.
    Filter { filter: Option<ListFilter> },
    /// Opens the list, or sends each failed request again.
    Open,
    /// Sets the saved list selections and opens the first page if the sort changes.
    Lists { selections: ListSelections },
    /// Goes to the first row of `letter`, else to the next row, else to the last
    /// row. `letter` is `A` to `Z` or `#`. A name sort must be active.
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
impl From<ArtistBrowseEvent> for api::ArtistBrowseEvent {
    fn from(event: ArtistBrowseEvent) -> Self {
        match event {
            ArtistBrowseEvent::Filter { filter } => Self::Filter {
                filter: filter.map(ListFilter::into_core),
            },
            ArtistBrowseEvent::Open => Self::Open,
            ArtistBrowseEvent::Lists { selections } => Self::Lists {
                selections: selections.core(),
            },
            ArtistBrowseEvent::Jump { letter } => Self::Jump { letter },
            ArtistBrowseEvent::LoadMore => Self::LoadMore,
            ArtistBrowseEvent::LoadEarlier => Self::LoadEarlier,
            ArtistBrowseEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            } => Self::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            },
            ArtistBrowseEvent::NetworkFailed { request } => Self::NetworkFailed { request },
            ArtistBrowseEvent::Clock { now_ms } => Self::Clock { now_ms },
            ArtistBrowseEvent::Closed => Self::Closed,
            ArtistBrowseEvent::AppPaused => Self::AppPaused,
            ArtistBrowseEvent::AppResumed { now_ms } => Self::AppResumed { now_ms },
        }
    }
}

/// The binding of the artist browse list
#[derive(Debug, uniffi::Object)]
pub struct ArtistBrowseList {
    list: Mutex<api::ArtistBrowseList>,
}
#[uniffi::export]
impl ArtistBrowseList {
    /// Makes a closed Artists list
    #[uniffi::constructor]
    #[must_use]
    pub fn new(base_url: &str, options: NodeOptions) -> Self {
        Self {
            list: Mutex::new(api::ArtistBrowseList::new(base_url, &options.into())),
        }
    }
    /// Makes a closed Backstage list
    #[uniffi::constructor]
    #[must_use]
    pub fn backstage(base_url: &str, options: NodeOptions) -> Self {
        Self {
            list: Mutex::new(api::ArtistBrowseList::backstage(base_url, &options.into())),
        }
    }

    /// Applies one event and gives the effects for the app
    pub fn update(&self, event: ArtistBrowseEvent) -> Vec<ListEffect> {
        crate::lock(&self.list)
            .update(event.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }
    /// Gives the rows and the state of the list
    #[must_use]
    #[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
    pub fn view(&self, language: String) -> ArtistBrowseView {
        let language = Language::from_tag(&language);
        ArtistBrowseView::from_core(crate::lock(&self.list).view(language), language)
    }
    /// Tells if the app sends `LoadMore` at the visible end of the list
    ///
    /// `last_row` is the ID of the last row when the app saw the end, or `None`
    /// for a list with no row. A new row at the end gives `false`. A load, a request
    /// that waits for a 429 pause, a failure and a page that the node repeats also
    /// give `false` (Rainbrook ADR 0050 item 18).
    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI requires an owned optional string."
    )]
    pub fn needs_more(&self, last_row: Option<String>) -> bool {
        crate::lock(&self.list).needs_more(last_row.as_deref())
    }
    /// Tells if the app sends `LoadEarlier` at the visible start of the list
    ///
    /// `first_row` is the ID of the first row when the app saw the start. The other
    /// rules are the rules of `needs_more` (Rainbrook ADR 0050 items 18 and 24).
    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI requires an owned optional string."
    )]
    pub fn needs_earlier(&self, first_row: Option<String>) -> bool {
        crate::lock(&self.list).needs_earlier(first_row.as_deref())
    }
}

/// The binding form of `musicindex_api::RecentTrackRow`.
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct RecentTrackRow {
    /// The row has the explicit mark.
    pub is_explicit: bool,
    /// `track:feed_guid:track_guid`, the ID of the same track in `SearchList`.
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
    pub target: SearchListRowTarget,
    /// The lines below the title.
    #[uniffi(default = [])]
    pub lines: Vec<RowLine>,
}
impl From<api::RecentTrackRow> for RecentTrackRow {
    fn from(value: api::RecentTrackRow) -> Self {
        Self {
            lines: value.lines.into_iter().map(Into::into).collect(),
            is_explicit: value.is_explicit,
            id: value.id,
            feed_guid: value.feed_guid,
            track_guid: value.track_guid,
            title: value.title,
            subtitle: value.subtitle,
            subtitle_is_fallback: value.subtitle_is_fallback,
            image_url: value.image_url,
            duration_secs: value.duration_secs,
            target: value.target.into(),
        }
    }
}

/// The binding form of `musicindex_api::RecentTracksView`.
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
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
    /// `LoadMore` sends a request.
    pub can_load_more: bool,
}
impl RecentTracksView {
    fn from_core(value: api::RecentTracksView, language: Language) -> Self {
        Self {
            explicit_unknown: value.explicit_unknown,
            filter: FilterState::from_core(value.filter, language),
            rows: value.rows.into_iter().map(Into::into).collect(),
            state: value.state.into(),
            has_more: value.has_more,
            can_load_more: value.can_load_more,
        }
    }
}

/// An event for the newest tracks binding.
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum RecentTracksEvent {
    /// Changes the saved filter and opens the first page again.
    Filter { filter: Option<ListFilter> },
    /// Opens the list, or sends a failed request again.
    Open,
    /// Requests the next page, or sends a failed request again.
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
impl From<RecentTracksEvent> for api::RecentTracksEvent {
    fn from(event: RecentTracksEvent) -> Self {
        match event {
            RecentTracksEvent::Filter { filter } => Self::Filter {
                filter: filter.map(ListFilter::into_core),
            },
            RecentTracksEvent::Open => Self::Open,
            RecentTracksEvent::LoadMore => Self::LoadMore,
            RecentTracksEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            } => Self::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            },
            RecentTracksEvent::NetworkFailed { request } => Self::NetworkFailed { request },
            RecentTracksEvent::Clock { now_ms } => Self::Clock { now_ms },
            RecentTracksEvent::Closed => Self::Closed,
            RecentTracksEvent::AppPaused => Self::AppPaused,
            RecentTracksEvent::AppResumed { now_ms } => Self::AppResumed { now_ms },
        }
    }
}

/// The binding of the newest tracks list
#[derive(Debug, uniffi::Object)]
pub struct RecentTracksList {
    list: Mutex<api::RecentTracksList>,
}
#[uniffi::export]
impl RecentTracksList {
    /// Makes a list that is not open. The app opens it only when `recent_tracks`
    /// of `NodeOptions` is `true`.
    #[uniffi::constructor]
    #[must_use]
    pub fn new(base_url: &str) -> Self {
        Self {
            list: Mutex::new(api::RecentTracksList::new(base_url)),
        }
    }
    /// Applies one event and gives the effects for the app
    pub fn update(&self, event: RecentTracksEvent) -> Vec<ListEffect> {
        crate::lock(&self.list)
            .update(event.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }
    /// Gives the rows and the state of the list
    #[must_use]
    #[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
    pub fn view(&self, language: String) -> RecentTracksView {
        let language = Language::from_tag(&language);
        RecentTracksView::from_core(crate::lock(&self.list).view(language), language)
    }
    /// Tells if the app sends `LoadMore` at the visible end of the list
    ///
    /// `last_row` is the ID of the last row when the app saw the end, or `None`
    /// for a list with no row. A new row at the end gives `false`. A load, a request
    /// that waits for a 429 pause, a failure and a page that the node repeats also
    /// give `false` (Rainbrook ADR 0050 item 18).
    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI requires an owned optional string."
    )]
    pub fn needs_more(&self, last_row: Option<String>) -> bool {
        crate::lock(&self.list).needs_more(last_row.as_deref())
    }
}

/// Tells if a feed or track key is the local key of a private feed
#[uniffi::export]
#[must_use]
pub fn is_private_key(key: &str) -> bool {
    api::is_private_key(key)
}

/// Gives the capabilities URL of the node
#[uniffi::export]
#[must_use]
pub fn node_options_url(base_url: &str) -> String {
    api::node_options_url(base_url)
}

/// Reads node options, or gives the default after a failure
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned bytes")]
pub fn node_options(status: u16, body: Vec<u8>) -> NodeOptions {
    api::node_options(status, &body).into()
}

/// An event for the node options read
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum NodeOptionsEvent {
    Open,
    Refresh,
    Response {
        request: u64,
        status: u16,
        retry_after: Option<String>,
        body: Vec<u8>,
        now_ms: u64,
    },
    NetworkFailed {
        request: u64,
    },
    Clock {
        now_ms: u64,
    },
    AppPaused,
    AppResumed {
        now_ms: u64,
    },
    Closed,
}

impl From<NodeOptionsEvent> for api::NodeOptionsEvent {
    fn from(event: NodeOptionsEvent) -> Self {
        match event {
            NodeOptionsEvent::Open => Self::Open,
            NodeOptionsEvent::Refresh => Self::Refresh,
            NodeOptionsEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            } => Self::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            },
            NodeOptionsEvent::NetworkFailed { request } => Self::NetworkFailed { request },
            NodeOptionsEvent::Clock { now_ms } => Self::Clock { now_ms },
            NodeOptionsEvent::AppPaused => Self::AppPaused,
            NodeOptionsEvent::AppResumed { now_ms } => Self::AppResumed { now_ms },
            NodeOptionsEvent::Closed => Self::Closed,
        }
    }
}

/// The state of the node options
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum NodeOptionsState {
    Idle,
    Loading,
    Known,
    Failed { text: String, failure: ReadFailure },
}

impl From<api::NodeOptionsState> for NodeOptionsState {
    fn from(state: api::NodeOptionsState) -> Self {
        match state {
            api::NodeOptionsState::Idle => Self::Idle,
            api::NodeOptionsState::Loading => Self::Loading,
            api::NodeOptionsState::Known => Self::Known,
            api::NodeOptionsState::Failed { text, failure } => Self::Failed {
                text,
                failure: failure.into(),
            },
        }
    }
}

/// The options and state of the read
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct NodeOptionsView {
    /// The options from the last response that the model could use.
    pub options: Option<NodeOptions>,
    /// The state of the node options.
    pub state: NodeOptionsState,
    /// A read is open or waits, also during a refresh.
    pub is_reading: bool,
}

impl From<api::NodeOptionsView> for NodeOptionsView {
    fn from(view: api::NodeOptionsView) -> Self {
        Self {
            options: view.options.map(Into::into),
            state: view.state.into(),
            is_reading: view.is_reading,
        }
    }
}

/// The binding of the node options read
#[derive(Debug, uniffi::Object)]
pub struct NodeOptionsRead {
    read: Mutex<api::NodeOptionsRead>,
}

#[uniffi::export]
impl NodeOptionsRead {
    /// Makes a model with no known options and no open read
    #[uniffi::constructor]
    #[must_use]
    pub fn new(base_url: &str) -> Self {
        Self {
            read: Mutex::new(api::NodeOptionsRead::new(base_url)),
        }
    }

    /// Applies one event and gives the effects for the app
    pub fn update(&self, event: NodeOptionsEvent) -> Vec<ListEffect> {
        crate::lock(&self.read)
            .update(event.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    /// Gives the options and state of the read
    #[must_use]
    #[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
    pub fn view(&self, language: String) -> NodeOptionsView {
        crate::lock(&self.read)
            .view(Language::from_tag(&language))
            .into()
    }
}

/// The fields of the feed answer of the play feed read.
///
/// Each field is `None` when its value is absent or has a wrong type.
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct PlayFeed {
    /// `data.title`.
    pub title: Option<String>,
    /// The `url` of the first `website` row of `data.source_links`, by position.
    pub website_url: Option<String>,
    /// The `value` of the first `nostr_npub` row of `data.source_ids`, by position.
    pub npub: Option<String>,
    /// `data.feed_url`, the RSS URL of the feed.
    pub feed_url: Option<String>,
    /// `data.feed_guid`.
    #[uniffi(default = None)]
    pub feed_guid: Option<String>,
    /// The artist of the release when the answer gives one artist.
    #[uniffi(default = None)]
    pub artist: Option<PlayFeedArtist>,
}

/// The route and names of one release artist.
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct PlayFeedArtist {
    /// The artist page to open.
    pub route: LibraryArtistRoute,
    /// The names of this artist.
    pub names: Vec<String>,
}

impl From<PlayFeed> for api::PlayFeed {
    fn from(v: PlayFeed) -> Self {
        Self {
            title: v.title,
            website_url: v.website_url,
            npub: v.npub,
            feed_url: v.feed_url,
            feed_guid: v.feed_guid,
            artist: v.artist.map(|artist| api::PlayFeedArtist {
                route: artist.route.into(),
                names: artist.names,
            }),
        }
    }
}

/// Gives the URL of the feed read of the play, in the medium group of the
/// record, or none for a local key (musicindex ADR 0149 R-PODSEARCH-5 item 4).
///
/// It is for the value read of an on-demand play and the track information read.
#[uniffi::export]
#[must_use]
pub fn play_feed_url(
    base_url: &str,
    feed_guid: &str,
    group: crate::station::MediumGroup,
) -> Option<String> {
    api::play_feed_url(base_url, feed_guid, group.into())
}

/// Reads the body of the feed read of `play_feed_url`.
///
/// It is for the value read of an on-demand play and the track information read.
/// `None` means that the body has no `data` object. Examples are a malformed
/// or empty body, `data` as `null` or not an object, and an error body. The
/// app keeps its HTTP status 200 check. The value read gives the payload of
/// the play only when the status is 200 and the result is `Some`. The app
/// decodes no part of the body itself (musicindex ADR 0117 R-CORE-1).
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned bytes")]
pub fn read_play_feed(body: Vec<u8>) -> Option<PlayFeed> {
    api::read_play_feed(&body).map(|feed| PlayFeed {
        title: feed.title,
        website_url: feed.website_url,
        npub: feed.npub,
        feed_url: feed.feed_url,
        feed_guid: feed.feed_guid,
        artist: feed.artist.map(|artist| PlayFeedArtist {
            route: artist.route.into(),
            names: artist.names,
        }),
    })
}

/// The song that plays, with its song identity (Rainbrook ADR 0048 item 51).
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct TrackSong {
    /// The feed GUID. It is not empty.
    pub feed_guid: String,
    /// The item GUID. It is not empty.
    pub item_guid: String,
    /// The title of the song.
    pub title: String,
    /// The medium group of the feed. The song opens its page in this group.
    pub group: crate::station::MediumGroup,
}

impl From<api::TrackSong> for TrackSong {
    fn from(value: api::TrackSong) -> Self {
        Self {
            feed_guid: value.feed_guid,
            item_guid: value.item_guid,
            title: value.title,
            group: value.group.into(),
        }
    }
}

impl From<TrackSong> for api::TrackSong {
    fn from(value: TrackSong) -> Self {
        Self {
            feed_guid: value.feed_guid,
            item_guid: value.item_guid,
            title: value.title,
            group: value.group.into(),
        }
    }
}

/// Selects the song that plays (Rainbrook ADR 0048 item 51).
///
/// The queue item applies first, with its title and its group. Without a queue item, the value payload applies
/// when it is not a dead block, with `title` and the group of the payload (musicindex ADR 0149 R-PODSEARCH-5
/// item 5). The payload key `group` with the value `podcast` gives the group podcast. No key or each other value
/// gives the group music. A song needs a feed GUID and an item GUID that are not empty.
#[uniffi::export]
#[must_use]
pub fn track_song_select(
    queue: Option<crate::player::QueueItem>,
    title: &str,
    payload: Option<crate::relay::RelayValuePayload>,
) -> Option<TrackSong> {
    let queue = queue.map(api::player::QueueItem::from);
    let payload = payload.map(musicindex_relay_client::live_value::LiveValuePayload::from);
    api::track_song_select(queue.as_ref(), title, payload.as_ref()).map(Into::into)
}

/// Gives the medium group of a relay value payload (musicindex ADR 0149 R-PODSEARCH-5 item 5).
///
/// The key `group` with the value `podcast` gives the group podcast. No key or each other value gives the group
/// music. The rule applies also to a dead block and to a payload with no item GUID. An example is the feed title
/// read of a boost song (musicindex ADR 0146 R-BOOSTSONG-3 item 2).
#[uniffi::export]
#[must_use]
pub fn relay_payload_group(
    payload: crate::relay::RelayValuePayload,
) -> crate::station::MediumGroup {
    api::payload_group(&payload.into()).into()
}

/// Selects the support links of the info menu (Rainbrook ADR 0031 items 17 and 18, ADR 0048 item 49).
///
/// A queue play gives no links. A relay track with a value that ended gives no links (Rainbrook ADR 0028). Else the links
/// are the funding links of the relay track that plays, in their sequence. No relay track gives no links. The app
/// gives the result to `InfoMenuInput::support_links`.
#[uniffi::export]
#[must_use]
pub fn info_menu_support_links(
    queue_play: bool,
    track: Option<crate::relay::RelayTrackDisplay>,
    value_ended: bool,
) -> Vec<crate::relay::RelaySupportLink> {
    let track = track.map(musicindex_relay_client::track_display::TrackDisplay::from);
    api::info_menu_support_links(queue_play, track.as_ref(), value_ended)
        .into_iter()
        .map(Into::into)
        .collect()
}

/// The station that plays, for the info menu.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct InfoMenuStation {
    /// The name of the station.
    pub name: String,
    /// The kind of the station row. Only a typed station has the group Station.
    pub kind: crate::station::StationKind,
    /// The URL text of the first stream source of the station.
    pub stream_url: Option<String>,
}

/// The inputs of the info menu.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct InfoMenuInput {
    /// The medium group of the feed GUID.
    pub group: crate::station::MediumGroup,
    /// The song that plays (`track_song_select`).
    pub song: Option<TrackSong>,
    /// The title of the track that plays. The group Now playing shows it.
    pub track_title: String,
    /// The feed GUID of the play.
    pub feed_guid: Option<String>,
    /// The result of `read_play_feed` for the play.
    pub feed: Option<PlayFeed>,
    /// The support links of the relay track (`info_menu_support_links`).
    pub support_links: Vec<crate::relay::RelaySupportLink>,
    /// The station that plays.
    pub station: Option<InfoMenuStation>,
}

/// The action of an info menu entry.
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum InfoMenuAction {
    /// Opens the URL in the browser.
    OpenUrl { url: String },
    /// Copies the text.
    CopyText { text: String },
    /// Opens the page of the feed in its medium group: a release in the group music, or a show in the group
    /// podcast.
    OpenRelease {
        feed_guid: String,
        title: String,
        group: crate::station::MediumGroup,
    },
    /// Opens the station editor of the station that plays.
    EditStation,
}

/// One entry of an info menu group.
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct InfoMenuEntry {
    /// The text of the entry.
    pub label: String,
    /// The action of a tap.
    pub action: InfoMenuAction,
}

/// One group of the info menu. A group always has one or more entries.
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct InfoMenuGroup {
    /// The title of the group.
    pub title: String,
    /// The entries in their sequence.
    pub entries: Vec<InfoMenuEntry>,
}

/// The groups of the info menu, and the state of the info button.
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct InfoMenuState {
    /// The groups in the sequence Song, Now playing, Support links and Station.
    pub groups: Vec<InfoMenuGroup>,
    /// `true` when one or more groups show. The info button is not active when this is `false`.
    pub active: bool,
}

impl From<api::InfoMenuAction> for InfoMenuAction {
    fn from(value: api::InfoMenuAction) -> Self {
        match value {
            api::InfoMenuAction::OpenUrl { url } => Self::OpenUrl { url },
            api::InfoMenuAction::CopyText { text } => Self::CopyText { text },
            api::InfoMenuAction::OpenRelease {
                feed_guid,
                title,
                group,
            } => Self::OpenRelease {
                feed_guid,
                title,
                group: group.into(),
            },
            api::InfoMenuAction::EditStation => Self::EditStation,
        }
    }
}

/// Gives the groups of the player info menu (Rainbrook ADR 0048 items 49 and 50).
///
/// The app draws the groups and does the action of a tapped entry. It makes no URL and decodes no part of the
/// feed body (musicindex ADR 0117 R-CORE-1).
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn info_menu_state(input: InfoMenuInput, language: String) -> InfoMenuState {
    let input = api::InfoMenuInput {
        group: input.group.into(),
        song: input.song.map(Into::into),
        track_title: input.track_title,
        feed_guid: input.feed_guid,
        feed: input.feed.map(Into::into),
        support_links: input.support_links.into_iter().map(Into::into).collect(),
        station: input.station.map(|station| api::InfoMenuStation {
            name: station.name,
            typed: station.kind == crate::station::StationKind::Typed,
            stream_url: station.stream_url,
        }),
    };
    let state = api::info_menu_state(&input, Language::from_tag(&language));
    InfoMenuState {
        groups: state
            .groups
            .into_iter()
            .map(|group| InfoMenuGroup {
                title: group.title,
                entries: group
                    .entries
                    .into_iter()
                    .map(|entry| InfoMenuEntry {
                        label: entry.label,
                        action: entry.action.into(),
                    })
                    .collect(),
            })
            .collect(),
        active: state.active,
    }
}

/// The binding of `LiveSegment`
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum LiveSegment {
    MyStations,
    Music,
    Podcasts,
}
impl From<api::LiveSegment> for LiveSegment {
    fn from(value: api::LiveSegment) -> Self {
        match value {
            api::LiveSegment::MyStations => Self::MyStations,
            api::LiveSegment::Music => Self::Music,
            api::LiveSegment::Podcasts => Self::Podcasts,
        }
    }
}
impl From<LiveSegment> for api::LiveSegment {
    fn from(value: LiveSegment) -> Self {
        match value {
            LiveSegment::MyStations => Self::MyStations,
            LiveSegment::Music => Self::Music,
            LiveSegment::Podcasts => Self::Podcasts,
        }
    }
}
/// The binding of `LiveSegmentView`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct LiveSegmentView {
    /// A row that shows has an unknown explicit flag.
    pub explicit_unknown: bool,
    pub filter: FilterState,
    pub live_now: Vec<LiveTabRow>,
    pub starting_soon: Vec<LiveTabRow>,
    pub state: ListState,
    pub read_at_ms: Option<u64>,
    /// The note to show in place of the rows, or `None`. Podcasts gives "This
    /// index has no podcasts." after a 404 answer.
    #[uniffi(default = None)]
    pub note: Option<String>,
}
impl LiveSegmentView {
    fn from_core(value: api::LiveSegmentView, language: Language) -> Self {
        Self {
            explicit_unknown: value.explicit_unknown,
            filter: FilterState::from_core(value.filter, language),
            live_now: value.live_now.into_iter().map(Into::into).collect(),
            starting_soon: value.starting_soon.into_iter().map(Into::into).collect(),
            state: value.state.into(),
            read_at_ms: value.read_at_ms,
            note: value.note,
        }
    }
}
/// A section of live items
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum LiveTabSection {
    /// Items that are live now.
    LiveNow,
    /// Items that start soon.
    StartingSoon,
    /// Items that ended recently.
    RecentlyLive,
}

/// One live item of the tab
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Each flag gives a different property."
)]
pub struct LiveTabRow {
    /// The row has the explicit mark.
    pub is_explicit: bool,
    pub group: crate::station::MediumGroup,
    pub status: String,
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
    pub candidates: Vec<crate::feed::MediaCandidate>,
    pub versions: Vec<crate::feed::MediaCandidate>,
    /// The live values in feed sequence.
    pub live_values: Vec<crate::relay::LiveValueTag>,
    /// `true` for a row of Live Now.
    pub shows_live_dot: bool,
    /// A `StartingSoon` row cannot play (musicindex ADR 0172 R-PUSH-11 item 1).
    /// Other rows can play if they have a media candidate.
    pub can_play: bool,
    /// The lines below the title.
    #[uniffi(default = [])]
    pub lines: Vec<RowLine>,
}

/// An event for the Live tab
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum LiveTabEvent {
    Segment {
        segment: LiveSegment,
        now_ms: u64,
        unix_secs: i64,
    },
    Stations {
        feed_guids: Vec<String>,
    },
    /// Changes the saved filter.
    Filter {
        filter: Option<ListFilter>,
    },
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
    NetworkFailed {
        request: u64,
    },
    /// Gives the two app clocks.
    Clock {
        now_ms: u64,
        unix_secs: i64,
    },
    /// Closes the tab and stops its read.
    Closed,
    /// Stops new requests until the app resumes.
    AppPaused,
    /// Resumes requests and gives the two app clocks.
    AppResumed {
        now_ms: u64,
        unix_secs: i64,
    },
}

/// The rows and state of the Live tab
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct LiveTabView {
    /// A row that shows has an unknown explicit flag.
    pub explicit_unknown: bool,
    pub segments: Vec<LiveSegment>,
    pub segment: LiveSegment,
    pub music: LiveSegmentView,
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

impl From<api::LiveTabSection> for LiveTabSection {
    fn from(value: api::LiveTabSection) -> Self {
        match value {
            api::LiveTabSection::LiveNow => Self::LiveNow,
            api::LiveTabSection::StartingSoon => Self::StartingSoon,
            api::LiveTabSection::RecentlyLive => Self::RecentlyLive,
        }
    }
}
impl From<LiveTabEvent> for api::LiveTabEvent {
    fn from(value: LiveTabEvent) -> Self {
        match value {
            LiveTabEvent::Segment {
                segment,
                now_ms,
                unix_secs,
            } => Self::Segment {
                segment: segment.into(),
                now_ms,
                unix_secs,
            },
            LiveTabEvent::Stations { feed_guids } => Self::Stations { feed_guids },
            LiveTabEvent::Filter { filter } => Self::Filter {
                filter: filter.map(ListFilter::into_core),
            },
            LiveTabEvent::Open {
                feeds,
                now_ms,
                unix_secs,
            } => Self::Open {
                feeds,
                now_ms,
                unix_secs,
            },
            LiveTabEvent::Follows {
                feeds,
                now_ms,
                unix_secs,
            } => Self::Follows {
                feeds,
                now_ms,
                unix_secs,
            },
            LiveTabEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            } => Self::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            },
            LiveTabEvent::NetworkFailed { request } => Self::NetworkFailed { request },
            LiveTabEvent::Clock { now_ms, unix_secs } => Self::Clock { now_ms, unix_secs },
            LiveTabEvent::Closed => Self::Closed,
            LiveTabEvent::AppPaused => Self::AppPaused,
            LiveTabEvent::AppResumed { now_ms, unix_secs } => {
                Self::AppResumed { now_ms, unix_secs }
            }
        }
    }
}
impl From<api::LiveTabRow> for LiveTabRow {
    fn from(value: api::LiveTabRow) -> Self {
        Self {
            lines: value.lines.into_iter().map(Into::into).collect(),
            is_explicit: value.is_explicit,
            group: value.group.into(),
            status: value.status,
            added: value.added,
            id: value.id,
            section: value.section.into(),
            feed_guid: value.feed_guid,
            title: value.title,
            feed_title: value.feed_title,
            image_url: value.image_url,
            scheduled_start: value.scheduled_start,
            scheduled_end: value.scheduled_end,
            stream_url: value.stream_url,
            candidates: value.candidates.into_iter().map(Into::into).collect(),
            versions: value.versions.into_iter().map(Into::into).collect(),
            shows_live_dot: value.shows_live_dot,
            can_play: value.can_play,
            live_values: value
                .live_values
                .into_iter()
                .map(|v| crate::relay::LiveValueTag {
                    uri: v.uri,
                    protocol: v.protocol,
                })
                .collect(),
        }
    }
}
impl From<LiveTabRow> for api::LiveTabRow {
    fn from(value: LiveTabRow) -> Self {
        Self {
            lines: value.lines.into_iter().map(Into::into).collect(),
            is_explicit: value.is_explicit,
            group: value.group.into(),
            status: value.status,
            added: value.added,
            id: value.id,
            section: match value.section {
                LiveTabSection::LiveNow => api::LiveTabSection::LiveNow,
                LiveTabSection::StartingSoon => api::LiveTabSection::StartingSoon,
                LiveTabSection::RecentlyLive => api::LiveTabSection::RecentlyLive,
            },
            feed_guid: value.feed_guid,
            title: value.title,
            feed_title: value.feed_title,
            image_url: value.image_url,
            scheduled_start: value.scheduled_start,
            scheduled_end: value.scheduled_end,
            stream_url: value.stream_url,
            candidates: value.candidates.into_iter().map(Into::into).collect(),
            versions: value.versions.into_iter().map(Into::into).collect(),
            live_values: value.live_values.into_iter().map(Into::into).collect(),
            shows_live_dot: value.shows_live_dot,
            can_play: value.can_play,
        }
    }
}
impl LiveTabView {
    fn from_core(value: api::LiveTabView, language: Language) -> Self {
        Self {
            explicit_unknown: value.explicit_unknown,
            segments: value.segments.into_iter().map(Into::into).collect(),
            segment: value.segment.into(),
            music: LiveSegmentView::from_core(value.music, language),
            podcasts: LiveSegmentView::from_core(value.podcasts, language),
            filter: FilterState::from_core(value.filter, language),
            live_now: value.live_now.into_iter().map(Into::into).collect(),
            starting_soon: value.starting_soon.into_iter().map(Into::into).collect(),
            recently_live: value.recently_live.into_iter().map(Into::into).collect(),
            state: value.state.into(),
            read_at_ms: value.read_at_ms,
        }
    }
}
/// The binding of the Live tab list
#[derive(Debug, uniffi::Object)]
pub struct LiveTabList {
    list: Mutex<api::LiveTabList>,
}
#[uniffi::export]
impl LiveTabList {
    /// Makes a tab with no completed read
    #[uniffi::constructor]
    #[must_use]
    pub fn new(base_url: &str) -> Self {
        Self {
            list: Mutex::new(api::LiveTabList::new(base_url)),
        }
    }
    /// Applies one event and gives the effects for the app
    pub fn update(&self, event: LiveTabEvent) -> Vec<ListEffect> {
        crate::lock(&self.list)
            .update(event.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }
    /// Gives the rows and state of the tab
    #[must_use]
    #[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
    pub fn view(&self, language: String) -> LiveTabView {
        let language = Language::from_tag(&language);
        LiveTabView::from_core(crate::lock(&self.list).view(language), language)
    }
}

/// The filter fields of each route and row type, from `search_filters` and
/// `list_filters` of the capabilities answer (musicindex ADR 0128 R-QUERY-26).
#[derive(Clone, Debug, Default, Eq, PartialEq, uniffi::Record)]
pub struct FilterFields {
    pub search: std::collections::HashMap<String, Vec<String>>,
    pub lists: std::collections::HashMap<String, std::collections::HashMap<String, Vec<String>>>,
}
impl From<musicindex_search::saved_filter::FilterFields> for FilterFields {
    fn from(value: musicindex_search::saved_filter::FilterFields) -> Self {
        Self {
            search: value
                .search
                .into_iter()
                .map(|(key, values)| (key, values.into_iter().collect()))
                .collect(),
            lists: value
                .lists
                .into_iter()
                .map(|(route, types)| {
                    (
                        route,
                        types
                            .into_iter()
                            .map(|(key, values)| (key, values.into_iter().collect()))
                            .collect(),
                    )
                })
                .collect(),
        }
    }
}
impl From<FilterFields> for musicindex_search::saved_filter::FilterFields {
    fn from(value: FilterFields) -> Self {
        Self {
            search: value
                .search
                .into_iter()
                .map(|(key, values)| (key, values.into_iter().collect()))
                .collect(),
            lists: value
                .lists
                .into_iter()
                .map(|(route, types)| {
                    (
                        route,
                        types
                            .into_iter()
                            .map(|(key, values)| (key, values.into_iter().collect()))
                            .collect(),
                    )
                })
                .collect(),
        }
    }
}

/// The saved text and the filter fields of the node (musicindex ADR 0128). A
/// text that the parser refuses gives an empty saved filter.
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct ListFilter {
    /// The list shows explicit items.
    pub show_explicit: bool,
    pub text: String,
    pub fields: FilterFields,
}
impl ListFilter {
    pub(crate) fn into_core(self) -> api::ListFilter {
        api::ListFilter {
            show_explicit: self.show_explicit,
            saved: musicindex_search::saved_filter::SavedFilter::parse(&self.text)
                .unwrap_or_default(),
            fields: self.fields.into(),
        }
    }
}

/// The filter state of a list (musicindex ADR 0128 R-QUERY-25 and R-QUERY-26).
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum FilterState {
    Off,
    Full,
    Partial { missing: Vec<String>, note: String },
    NoRow,
    TooManyExclusions { note: String },
}
impl FilterState {
    pub(crate) fn from_core(value: api::FilterState, language: Language) -> Self {
        let note = value.note(language).unwrap_or_default();
        match value {
            api::FilterState::Off => Self::Off,
            api::FilterState::Full => Self::Full,
            api::FilterState::Partial { missing } => Self::Partial { missing, note },
            api::FilterState::NoRow => Self::NoRow,
            api::FilterState::TooManyExclusions => Self::TooManyExclusions { note },
        }
    }
}

/// A catalog list route (musicindex ADR 0128 R-QUERY-26 item 2).
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum ListRoute {
    FeedsRecent,
    FeedsByName,
    PlaylistPublishers,
    ArtistNames,
    LiveItems,
    RecentTracks,
}
impl From<ListRoute> for musicindex_search::saved_filter::ListRoute {
    fn from(value: ListRoute) -> Self {
        match value {
            ListRoute::FeedsRecent => Self::FeedsRecent,
            ListRoute::FeedsByName => Self::FeedsByName,
            ListRoute::PlaylistPublishers => Self::PlaylistPublishers,
            ListRoute::ArtistNames => Self::ArtistNames,
            ListRoute::LiveItems => Self::LiveItems,
            ListRoute::RecentTracks => Self::RecentTracks,
        }
    }
}

/// The state and parameters of a list filter
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct ListFilterParams {
    pub state: FilterState,
    pub params: Vec<crate::search::SearchParam>,
}

/// Gives the saved filter parameters for a catalog list route that the crate
/// does not build, `feeds/by-name` and `feeds/playlist-publishers` (musicindex
/// ADR 0128 R-QUERY-26).
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI requires an owned optional string."
)]
pub fn list_filter_params(
    filter: ListFilter,
    route: ListRoute,
    medium: Option<String>,
    language: String,
) -> ListFilterParams {
    let (state, params) =
        api::list_filter_params(&filter.into_core(), route.into(), medium.as_deref());
    ListFilterParams {
        state: FilterState::from_core(state, Language::from_tag(&language)),
        params: params
            .into_iter()
            .map(|(name, value)| crate::search::SearchParam {
                name: name.into(),
                value,
            })
            .collect(),
    }
}

/// The binding type for `musicindex_api::FeedPageKind`
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum FeedPageKind {
    /// A music release.
    Release,
    /// A public playlist.
    PublicPlaylist,
    /// A publisher feed of an artist.
    ArtistPublisher,
    /// A publisher feed of a curator.
    Curator,
}
impl From<api::FeedPageKind> for FeedPageKind {
    fn from(value: api::FeedPageKind) -> Self {
        match value {
            api::FeedPageKind::Release => Self::Release,
            api::FeedPageKind::PublicPlaylist => Self::PublicPlaylist,
            api::FeedPageKind::ArtistPublisher => Self::ArtistPublisher,
            api::FeedPageKind::Curator => Self::Curator,
        }
    }
}
impl From<FeedPageKind> for api::FeedPageKind {
    fn from(value: FeedPageKind) -> Self {
        match value {
            FeedPageKind::Release => Self::Release,
            FeedPageKind::PublicPlaylist => Self::PublicPlaylist,
            FeedPageKind::ArtistPublisher => Self::ArtistPublisher,
            FeedPageKind::Curator => Self::Curator,
        }
    }
}
/// The binding type for `musicindex_api::PageKind`
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum PageKind {
    /// An artist page.
    Artist,
    /// A release page.
    Release,
    /// A public playlist page.
    PublicPlaylist,
    /// A curator page.
    Curator,
    /// A personal playlist page.
    PersonalPlaylist,
}
impl From<api::PageKind> for PageKind {
    fn from(value: api::PageKind) -> Self {
        match value {
            api::PageKind::Artist => Self::Artist,
            api::PageKind::Release => Self::Release,
            api::PageKind::PublicPlaylist => Self::PublicPlaylist,
            api::PageKind::Curator => Self::Curator,
            api::PageKind::PersonalPlaylist => Self::PersonalPlaylist,
        }
    }
}
impl From<PageKind> for api::PageKind {
    fn from(value: PageKind) -> Self {
        match value {
            PageKind::Artist => Self::Artist,
            PageKind::Release => Self::Release,
            PageKind::PublicPlaylist => Self::PublicPlaylist,
            PageKind::Curator => Self::Curator,
            PageKind::PersonalPlaylist => Self::PersonalPlaylist,
        }
    }
}
/// The binding of `PagePlay` (musicindex ADR 0166 R-PAGEHEADER-3)
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum PagePlay {
    None,
    NotAvailable,
    Available,
}
impl From<api::PagePlay> for PagePlay {
    fn from(value: api::PagePlay) -> Self {
        match value {
            api::PagePlay::None => Self::None,
            api::PagePlay::NotAvailable => Self::NotAvailable,
            api::PagePlay::Available => Self::Available,
        }
    }
}
/// The binding of `PageRightIcon` (musicindex ADR 0166 R-PAGEHEADER-3)
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum PageRightIcon {
    Library,
    Follow,
}
impl From<api::PageRightIcon> for PageRightIcon {
    fn from(value: api::PageRightIcon) -> Self {
        match value {
            api::PageRightIcon::Library => Self::Library,
            api::PageRightIcon::Follow => Self::Follow,
        }
    }
}
/// The binding of `PageMenuItem` (musicindex ADR 0166 R-PAGEHEADER-3)
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum PageMenuItem {
    PlayNext,
    AddToQueue,
    AddToLibrary,
    Download,
    StopDownloads,
    RemoveDownloads,
    AddToPlaylist,
    AutoBoost,
    SupportLinks,
    Select,
    ReverseOrder,
    Share,
    RemoveFromLibrary,
    Follow,
    Report,
    DeletePlaylist,
}
impl From<api::PageMenuItem> for PageMenuItem {
    fn from(value: api::PageMenuItem) -> Self {
        match value {
            api::PageMenuItem::PlayNext => Self::PlayNext,
            api::PageMenuItem::AddToQueue => Self::AddToQueue,
            api::PageMenuItem::AddToLibrary => Self::AddToLibrary,
            api::PageMenuItem::Download => Self::Download,
            api::PageMenuItem::StopDownloads => Self::StopDownloads,
            api::PageMenuItem::RemoveDownloads => Self::RemoveDownloads,
            api::PageMenuItem::AddToPlaylist => Self::AddToPlaylist,
            api::PageMenuItem::AutoBoost => Self::AutoBoost,
            api::PageMenuItem::SupportLinks => Self::SupportLinks,
            api::PageMenuItem::Select => Self::Select,
            api::PageMenuItem::ReverseOrder => Self::ReverseOrder,
            api::PageMenuItem::Share => Self::Share,
            api::PageMenuItem::RemoveFromLibrary => Self::RemoveFromLibrary,
            api::PageMenuItem::Follow => Self::Follow,
            api::PageMenuItem::Report => Self::Report,
            api::PageMenuItem::DeletePlaylist => Self::DeletePlaylist,
        }
    }
}
impl From<PageMenuItem> for api::PageMenuItem {
    fn from(value: PageMenuItem) -> Self {
        match value {
            PageMenuItem::PlayNext => Self::PlayNext,
            PageMenuItem::AddToQueue => Self::AddToQueue,
            PageMenuItem::AddToLibrary => Self::AddToLibrary,
            PageMenuItem::Download => Self::Download,
            PageMenuItem::StopDownloads => Self::StopDownloads,
            PageMenuItem::RemoveDownloads => Self::RemoveDownloads,
            PageMenuItem::AddToPlaylist => Self::AddToPlaylist,
            PageMenuItem::AutoBoost => Self::AutoBoost,
            PageMenuItem::SupportLinks => Self::SupportLinks,
            PageMenuItem::Select => Self::Select,
            PageMenuItem::ReverseOrder => Self::ReverseOrder,
            PageMenuItem::Share => Self::Share,
            PageMenuItem::RemoveFromLibrary => Self::RemoveFromLibrary,
            PageMenuItem::Follow => Self::Follow,
            PageMenuItem::Report => Self::Report,
            PageMenuItem::DeletePlaylist => Self::DeletePlaylist,
        }
    }
}
/// The binding of the actions (musicindex ADR 0166 R-PAGEHEADER-3)
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PageActions {
    /// The top bar shows the Information button.
    pub information: bool,
    /// The Play and Shuffle state.
    pub play: PagePlay,
    /// The right circular button.
    pub right: Option<PageRightIcon>,
    /// The menu items in display sequence.
    pub menu: Vec<PageMenuItem>,
    /// The label of the download entry, if present.
    pub download_word: Option<String>,
    /// The label when the menu has the stop entry.
    pub stop_downloads_word: Option<String>,
    /// The label of the remove entry, if present.
    pub remove_downloads_word: Option<String>,
}
impl From<api::PageActions> for PageActions {
    fn from(value: api::PageActions) -> Self {
        Self {
            information: value.information,
            play: value.play.into(),
            right: value.right.map(Into::into),
            menu: value.menu.into_iter().map(Into::into).collect(),
            download_word: value.download_word,
            stop_downloads_word: value.stop_downloads_word,
            remove_downloads_word: value.remove_downloads_word,
        }
    }
}
/// The binding of the footer (musicindex ADR 0166 R-PAGEHEADER-4)
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PageFooter {
    /// The release date in Unix seconds. The app formats it in the language
    /// and the time zone of the reader.
    pub date: Option<i64>,
    /// The count and known total time.
    pub total: String,
}
impl From<api::PageFooter> for PageFooter {
    fn from(value: api::PageFooter) -> Self {
        Self {
            date: value.date,
            total: value.total,
        }
    }
}
/// The binding of `musicindex_api::PageDatePart`
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum PageDatePart {
    /// The year only.
    Year,
    /// The short month name and the year.
    MonthYear,
}
/// The binding of a metadata line date (musicindex ADR 0166 R-PAGEHEADER-5 item 4)
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PageLineDate {
    /// The line shows the date of an update when this value is `true`.
    pub updated: bool,
    /// The time in Unix seconds.
    pub unix_secs: i64,
    /// The part of the date that the app shows.
    pub part: PageDatePart,
}
/// The binding of a metadata line (musicindex ADR 0166 R-PAGEHEADER-2)
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PageMetadataLine {
    /// The words before the date.
    pub words: String,
    /// The date, or `None` when the page has no date value.
    pub date: Option<PageLineDate>,
}
impl From<api::PageMetadataLine> for PageMetadataLine {
    fn from(value: api::PageMetadataLine) -> Self {
        Self {
            words: value.words,
            date: value.date.map(|date| PageLineDate {
                updated: date.updated,
                unix_secs: date.unix_secs,
                part: match date.part {
                    api::PageDatePart::Year => PageDatePart::Year,
                    api::PageDatePart::MonthYear => PageDatePart::MonthYear,
                },
            }),
        }
    }
}
impl From<PageMetadataLine> for api::PageMetadataLine {
    fn from(value: PageMetadataLine) -> Self {
        Self {
            words: value.words,
            date: value.date.map(|date| api::PageLineDate {
                updated: date.updated,
                unix_secs: date.unix_secs,
                part: match date.part {
                    PageDatePart::Year => api::PageDatePart::Year,
                    PageDatePart::MonthYear => api::PageDatePart::MonthYear,
                },
            }),
        }
    }
}
/// The binding of an artist release (musicindex ADR 0166 Open Point 2)
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ArtistRelease {
    /// The date in Unix seconds.
    pub release_date: Option<i64>,
    /// The tracks in release sequence.
    pub items: Vec<FeedPageItem>,
}
/// The binding type for `musicindex_api::FeedPageItem`
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct FeedPageItem {
    /// The item has the explicit mark.
    pub is_explicit: bool,
    /// The group of the feed.
    pub group: crate::station::MediumGroup,
    /// The feed GUID.
    pub feed_guid: String,
    /// The track GUID.
    pub track_guid: String,
    /// The track title.
    pub title: String,
    /// The track artist, with no fallback.
    pub artist: Option<String>,
    /// The row image URL.
    pub image_url: Option<String>,
    /// The first source URL.
    pub audio_url: String,
    /// The media candidates in trial sequence.
    pub candidates: Vec<crate::feed::MediaCandidate>,
    pub versions: Vec<crate::feed::MediaCandidate>,
    /// The duration in seconds.
    pub duration_secs: Option<i64>,
    /// The publish date of the item, in Unix seconds (musicindex ADR 0151 R-LIBPOD-5 item 2).
    #[uniffi(default = None)]
    pub pub_date: Option<i64>,
}
impl From<api::FeedPageItem> for FeedPageItem {
    fn from(value: api::FeedPageItem) -> Self {
        Self {
            is_explicit: value.is_explicit,
            group: value.group.into(),
            feed_guid: value.feed_guid,
            track_guid: value.track_guid,
            title: value.title,
            artist: value.artist,
            image_url: value.image_url,
            audio_url: value.audio_url,
            candidates: value.candidates.into_iter().map(Into::into).collect(),
            versions: value.versions.into_iter().map(Into::into).collect(),
            duration_secs: value.duration_secs,
            pub_date: value.pub_date,
        }
    }
}
/// The binding release values for the Library
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct FeedPageRelease {
    /// The item has the explicit mark.
    pub is_explicit: bool,
    /// The feed GUID.
    pub feed_guid: String,
    /// The release title.
    pub title: String,
    /// The release date in Unix seconds.
    pub release_date: Option<i64>,
    /// The release image URL.
    pub image_url: Option<String>,
    /// The stated release kind.
    pub release_kind: Option<String>,
    /// The track entry count across all feed pages.
    pub track_count: u64,
    /// The header type word.
    pub type_word: Option<String>,
    /// The release artist, with no change.
    pub release_artist: Option<String>,
    /// The source of the release artist.
    pub release_artist_source: Option<String>,
    /// The publisher rows in answer sequence.
    pub publishers: Vec<crate::publisher::ReleasePublisherLink>,
}
impl From<musicindex_publisher::release_artist::ReleasePublisherRow>
    for crate::publisher::ReleasePublisherLink
{
    fn from(value: musicindex_publisher::release_artist::ReleasePublisherRow) -> Self {
        Self {
            feed_guid: value.feed_guid,
            remote_feed_title: value.remote_feed_title,
            remote_release_artist: value.remote_release_artist,
            remote_release_artist_source: value.remote_release_artist_source,
            two_way_validated: value.two_way_validated,
            role_agreement: value.role_agreement,
            publisher_rel: value.publisher_rel,
            music_rel: value.music_rel,
        }
    }
}
impl From<crate::publisher::ReleasePublisherLink>
    for musicindex_publisher::release_artist::ReleasePublisherRow
{
    fn from(value: crate::publisher::ReleasePublisherLink) -> Self {
        Self {
            feed_guid: value.feed_guid,
            remote_feed_title: value.remote_feed_title,
            remote_release_artist: value.remote_release_artist,
            remote_release_artist_source: value.remote_release_artist_source,
            two_way_validated: value.two_way_validated,
            role_agreement: value.role_agreement,
            publisher_rel: value.publisher_rel,
            music_rel: value.music_rel,
        }
    }
}
impl From<api::FeedPageRelease> for FeedPageRelease {
    fn from(value: api::FeedPageRelease) -> Self {
        Self {
            is_explicit: value.is_explicit,
            feed_guid: value.feed_guid,
            title: value.title,
            release_date: value.release_date,
            image_url: value.image_url,
            release_kind: value.release_kind,
            track_count: value.track_count,
            type_word: value.type_word,
            release_artist: value.release_artist,
            release_artist_source: value.release_artist_source,
            publishers: value.publishers.into_iter().map(Into::into).collect(),
        }
    }
}
impl From<FeedPageRelease> for api::FeedPageRelease {
    fn from(value: FeedPageRelease) -> Self {
        Self {
            is_explicit: value.is_explicit,
            feed_guid: value.feed_guid,
            title: value.title,
            release_date: value.release_date,
            image_url: value.image_url,
            release_kind: value.release_kind,
            track_count: value.track_count,
            type_word: value.type_word,
            release_artist: value.release_artist,
            release_artist_source: value.release_artist_source,
            publishers: value.publishers.into_iter().map(Into::into).collect(),
        }
    }
}
/// The binding track values for the Library
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct FeedPageLibraryTrack {
    /// The item has the explicit mark.
    pub is_explicit: bool,
    /// The group of the feed.
    pub group: crate::station::MediumGroup,
    /// The feed GUID.
    pub feed_guid: String,
    /// The track GUID.
    pub track_guid: String,
    /// The track title.
    pub title: String,
    /// The track artist or release artist.
    pub artist: Option<String>,
    /// The track image URL or release image URL.
    pub image_url: Option<String>,
    /// The first source URL.
    pub audio_url: String,
    /// The media candidates in trial sequence.
    pub candidates: Vec<crate::feed::MediaCandidate>,
    pub versions: Vec<crate::feed::MediaCandidate>,
    /// The duration in seconds.
    pub duration_secs: Option<i64>,
    /// The publish date of the item, in Unix seconds.
    #[uniffi(default = None)]
    pub pub_date: Option<i64>,
}
impl From<api::FeedPageLibraryTrack> for FeedPageLibraryTrack {
    fn from(value: api::FeedPageLibraryTrack) -> Self {
        Self {
            is_explicit: value.is_explicit,
            group: value.group.into(),
            feed_guid: value.feed_guid,
            track_guid: value.track_guid,
            title: value.title,
            artist: value.artist,
            image_url: value.image_url,
            audio_url: value.audio_url,
            candidates: value.candidates.into_iter().map(Into::into).collect(),
            versions: value.versions.into_iter().map(Into::into).collect(),
            duration_secs: value.duration_secs,
            pub_date: value.pub_date,
        }
    }
}
impl From<FeedPageItem> for api::FeedPageItem {
    fn from(value: FeedPageItem) -> Self {
        Self {
            is_explicit: value.is_explicit,
            group: value.group.into(),
            feed_guid: value.feed_guid,
            track_guid: value.track_guid,
            title: value.title,
            artist: value.artist,
            image_url: value.image_url,
            audio_url: value.audio_url,
            candidates: value.candidates.into_iter().map(Into::into).collect(),
            versions: value.versions.into_iter().map(Into::into).collect(),
            duration_secs: value.duration_secs,
            pub_date: value.pub_date,
        }
    }
}
/// Gives the Library track with the release artist and image fallbacks
#[uniffi::export]
#[must_use]
pub fn feed_page_library_track(
    item: FeedPageItem,
    release: FeedPageRelease,
) -> FeedPageLibraryTrack {
    api::library_track(&item.into(), &release.into()).into()
}

/// The binding type for `musicindex_api::FeedPageRow`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "The app reads each flag separately"
)]
pub struct FeedPageRow {
    /// The reason that the row cannot play or download.
    pub play_block: Option<PlayBlock>,
    /// The item has the explicit mark.
    pub is_explicit: bool,
    /// The entry index, from zero.
    pub id: u64,
    /// The feed GUID of the entry.
    pub feed_guid: Option<String>,
    /// The track GUID of the entry.
    pub track_guid: Option<String>,
    /// The track or entry title.
    pub title: String,
    /// `true` when the title is a fallback.
    pub title_is_fallback: bool,
    /// The resolved track credit line.
    pub artist: Option<String>,
    /// `true` when the artist is a fallback.
    pub artist_is_fallback: bool,
    /// The duration in seconds.
    pub duration_secs: Option<i64>,
    /// The track or entry image URL.
    pub image_url: Option<String>,
    /// `true` until the track request is done.
    pub pending: bool,
    /// The item with media, when available. A blocked row can have this item.
    pub item: Option<FeedPageItem>,
    /// The item index in the playable rows.
    pub queue_index: Option<u64>,
    /// The lines below the title.
    #[uniffi(default = [])]
    pub lines: Vec<RowLine>,
    /// The played fraction and title color.
    #[uniffi(default)]
    pub listening: RowListeningLook,
}
impl From<api::FeedPageRow> for FeedPageRow {
    fn from(value: api::FeedPageRow) -> Self {
        Self {
            lines: value.lines.into_iter().map(Into::into).collect(),
            listening: value.listening.into(),
            is_explicit: value.is_explicit,
            id: value.id,
            feed_guid: value.feed_guid,
            track_guid: value.track_guid,
            title: value.title,
            title_is_fallback: value.title_is_fallback,
            artist: value.artist,
            artist_is_fallback: value.artist_is_fallback,
            duration_secs: value.duration_secs,
            image_url: value.image_url,
            pending: value.pending,
            item: value.item.map(Into::into),
            queue_index: value.queue_index,
            play_block: value.play_block.map(Into::into),
        }
    }
}
impl From<FeedPageRow> for api::FeedPageRow {
    fn from(value: FeedPageRow) -> Self {
        Self {
            lines: value.lines.into_iter().map(Into::into).collect(),
            listening: value.listening.into(),
            is_explicit: value.is_explicit,
            id: value.id,
            feed_guid: value.feed_guid,
            track_guid: value.track_guid,
            title: value.title,
            title_is_fallback: value.title_is_fallback,
            artist: value.artist,
            artist_is_fallback: value.artist_is_fallback,
            duration_secs: value.duration_secs,
            image_url: value.image_url,
            pending: value.pending,
            item: value.item.map(Into::into),
            queue_index: value.queue_index,
            play_block: value.play_block.map(Into::into),
        }
    }
}

/// The binding type for `musicindex_api::PageQueue`
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct PageQueue {
    /// The playable items in row sequence.
    pub items: Vec<FeedPageItem>,
    /// The start position in `items`, from zero.
    pub start: u32,
}
impl From<api::PageQueue> for PageQueue {
    fn from(value: api::PageQueue) -> Self {
        Self {
            items: value.items.into_iter().map(Into::into).collect(),
            start: value.start,
        }
    }
}

/// Gives the queue from the playable rows of a feed page
#[uniffi::export]
#[must_use]
pub fn page_queue(rows: Vec<FeedPageRow>, row_id: Option<u64>) -> Option<PageQueue> {
    let rows: Vec<_> = rows.into_iter().map(Into::into).collect();
    api::page_queue(&rows, row_id).map(Into::into)
}

/// The binding type for `musicindex_api::PageSubtitle`
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct PageSubtitle {
    /// The subtitle text.
    pub text: String,
    /// `true` when the text is a fallback.
    pub is_fallback: bool,
    /// The link state of the release credit (musicindex ADR 0143). `None` on
    /// the fallback text, on a playlist page, on a credit whose link does not
    /// count, and when the node gives no publisher row for the link.
    #[uniffi(default = None)]
    pub state: Option<crate::publisher::LinkState>,
    /// The publisher page, curator page, artist name page or search
    /// (musicindex ADR 0143 R-LINKSTATE-2 items 4 and 5).
    pub link: Option<SearchListRowTarget>,
}
impl From<api::PageSubtitle> for PageSubtitle {
    fn from(value: api::PageSubtitle) -> Self {
        Self {
            text: value.text,
            is_fallback: value.is_fallback,
            state: value.state.map(Into::into),
            link: value.link.map(Into::into),
        }
    }
}
/// The binding type for `musicindex_api::FeedPageHeader`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct FeedPageHeader {
    /// The information sheet of the page subject.
    pub information: Option<InformationSheet>,
    /// The item has the explicit mark.
    pub is_explicit: bool,
    /// The page kind.
    pub kind: PageKind,
    /// The feed title.
    pub title: String,
    /// The release type word or playlist word.
    pub type_word: Option<String>,
    /// The metadata line (musicindex ADR 0166 R-PAGEHEADER-2).
    pub metadata_line: Option<PageMetadataLine>,
    /// The plain description (musicindex ADR 0166 R-PAGEHEADER-6).
    pub description: Option<String>,
    /// The credit line or curator.
    pub subtitle: Option<PageSubtitle>,
    /// The feed image URL.
    pub image_url: Option<String>,
    /// A maximum of three valid funding links in position sequence.
    pub funding_links: Vec<crate::relay::RelaySupportLink>,
    /// The header actions in display sequence.
    pub actions: PageActions,
}
impl From<api::FeedPageHeader> for FeedPageHeader {
    fn from(value: api::FeedPageHeader) -> Self {
        Self {
            information: value.information.map(Into::into),
            is_explicit: value.is_explicit,
            kind: value.kind.into(),
            title: value.title,
            type_word: value.type_word,
            metadata_line: value.metadata_line.map(Into::into),
            description: value.description,
            subtitle: value.subtitle.map(Into::into),
            image_url: value.image_url,
            funding_links: value.funding_links.into_iter().map(Into::into).collect(),
            actions: value.actions.into(),
        }
    }
}
/// The binding type for `musicindex_api::PageWork`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PageWork {
    /// The item has the explicit mark.
    pub is_explicit: bool,
    /// The GUID of the release or the playlist feed.
    pub feed_guid: String,
    /// The title, or the GUID when the link has no title.
    pub title: String,
    /// `true` when the title is the GUID.
    pub title_is_fallback: bool,
    /// The image URL of the work.
    pub image_url: Option<String>,
    /// The time of the newest item, in seconds.
    pub newest_item_at: Option<i64>,
    /// The link state (musicindex ADR 0143).
    pub state: crate::publisher::LinkState,
    /// The line below the title (musicindex ADR 0180 R-ROWTEXT-4).
    pub line: Option<RowLine>,
    /// The page that a tap opens.
    pub target: SearchListRowTarget,
    /// The release type.
    #[uniffi(default = None)]
    pub kind: Option<ReleaseKind>,
}
impl From<api::PageWork> for PageWork {
    fn from(value: api::PageWork) -> Self {
        Self {
            is_explicit: value.is_explicit,
            feed_guid: value.feed_guid,
            title: value.title,
            title_is_fallback: value.title_is_fallback,
            image_url: value.image_url,
            newest_item_at: value.newest_item_at,
            state: value.state.into(),
            line: value.line.map(Into::into),
            target: value.target.into(),
            kind: value.kind.map(Into::into),
        }
    }
}
/// The binding type for `musicindex_api::PageWorks`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PageWorks {
    /// The listed works, in feed sequence.
    ///
    /// Use these works for downloads. Use `artist_play_items` for Play and Shuffle.
    pub listed: Vec<PageWork>,
    /// The claims, in feed sequence.
    pub claims: Vec<PageWork>,
    /// The release sections of an artist publisher page, with indexes in `listed`.
    #[uniffi(default = [])]
    pub sections: Vec<ReleaseSection>,
}
impl From<api::PageWorks> for PageWorks {
    fn from(value: api::PageWorks) -> Self {
        Self {
            listed: value.listed.into_iter().map(Into::into).collect(),
            claims: value.claims.into_iter().map(Into::into).collect(),
            sections: value.sections.into_iter().map(Into::into).collect(),
        }
    }
}
/// The binding type for `musicindex_api::ReleaseSectionKind`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum ReleaseSectionKind {
    /// Albums, EPs and releases with no known type.
    AlbumsAndEps,
    /// Singles.
    Singles,
}

/// The binding type for `musicindex_api::ReleaseSection`.
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct ReleaseSection {
    /// The section type.
    pub kind: ReleaseSectionKind,
    /// The title in the selected language.
    pub title: String,
    /// The count of rows that show when the list is complete.
    #[uniffi(default = None)]
    pub count: Option<u32>,
    /// The indexes in the source list, in display sequence.
    pub rows: Vec<u32>,
    /// The current layout.
    pub layout: ListLayout,
    /// The section menu, if there is a choice.
    #[uniffi(default = None)]
    pub menu: Option<ListMenu>,
}

impl From<api::ReleaseSection> for ReleaseSection {
    fn from(value: api::ReleaseSection) -> Self {
        Self {
            kind: match value.kind {
                api::ReleaseSectionKind::AlbumsAndEps => ReleaseSectionKind::AlbumsAndEps,
                api::ReleaseSectionKind::Singles => ReleaseSectionKind::Singles,
            },
            title: value.title,
            count: value.count,
            rows: value.rows,
            layout: value.layout.into(),
            menu: value.menu.map(Into::into),
        }
    }
}

/// The live row of a release or show page
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct FeedLiveRow {
    /// The row shows `LiveNow` or `Next`. The player tells the app if the stream plays.
    pub state: crate::station::StationRowState,
    /// The GUID of the live item.
    pub live_item_guid: String,
    /// The title of the live item.
    pub title: String,
    /// The media candidates, also for `Next`. The app compares them with the stream of its player.
    pub candidates: Vec<crate::feed::MediaCandidate>,
    /// The item for the player. `None` gives a row with no play button.
    /// The page sets `added` to `false` because it has no station list.
    pub play_item: Option<LiveTabRow>,
}
impl From<api::FeedLiveRow> for FeedLiveRow {
    fn from(value: api::FeedLiveRow) -> Self {
        Self {
            state: value.state.into(),
            live_item_guid: value.live_item_guid,
            title: value.title,
            candidates: value.candidates.into_iter().map(Into::into).collect(),
            play_item: value.play_item.map(Into::into),
        }
    }
}
/// The binding type for `musicindex_api::FeedPageView`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "The app reads each flag separately"
)]
pub struct FeedPageView {
    /// The last good answer has one live item or more.
    #[uniffi(default = false)]
    pub has_live_item: bool,
    /// The row for an item in `in_now_view` or an upcoming item with a future start.
    #[uniffi(default = None)]
    pub live_row: Option<FeedLiveRow>,
    /// The page is withheld.
    pub is_withheld: bool,
    /// The note for content that the page hides.
    pub explicit_note: Option<String>,
    /// The number of rows and works that the page hides.
    pub hidden_count: u32,
    /// The page shows an unsaved item with an unknown flag when `show` is `false`.
    pub explicit_unknown: bool,
    /// The group of the feed.
    pub group: crate::station::MediumGroup,
    /// The open page kind.
    pub kind: Option<FeedPageKind>,
    /// The request state.
    pub state: ListState,
    /// The header after the first feed answer.
    pub header: Option<FeedPageHeader>,
    /// The text below the list (musicindex ADR 0166 R-PAGEHEADER-4).
    pub footer: Option<PageFooter>,
    /// The release values after the first feed answer.
    pub release: Option<FeedPageRelease>,
    /// The entries in feed sequence.
    pub rows: Vec<FeedPageRow>,
    /// The display sequence and controls of a show page.
    #[uniffi(default = None)]
    pub episodes: Option<ListArrangement>,
    /// The page has the full track list
    #[uniffi(default = false)]
    pub complete_tracks: bool,
    /// `true` when one row or more has a playable item.
    pub can_play: bool,
    /// `true` when the page has a complete release that the Library can add.
    #[uniffi(default = false)]
    pub can_add_release: bool,
    pub add_release_reason: Option<String>,
    /// The works of a publisher page (musicindex ADR 0143 R-LINKSTATE-1).
    #[uniffi(default = None)]
    pub works: Option<PageWorks>,
}
impl From<api::FeedPageView> for FeedPageView {
    fn from(value: api::FeedPageView) -> Self {
        Self {
            has_live_item: value.has_live_item,
            live_row: value.live_row.map(Into::into),
            is_withheld: value.is_withheld,
            explicit_note: value.explicit_note,
            hidden_count: value.hidden_count,
            explicit_unknown: value.explicit_unknown,
            group: value.group.into(),
            kind: value.kind.map(Into::into),
            state: value.state.into(),
            header: value.header.map(Into::into),
            footer: value.footer.map(Into::into),
            release: value.release.map(Into::into),
            rows: value.rows.into_iter().map(Into::into).collect(),
            episodes: value.episodes.map(Into::into),
            complete_tracks: value.complete_tracks,
            can_play: value.can_play,
            can_add_release: value.can_add_release,
            add_release_reason: value.add_release_reason,
            works: value.works.map(Into::into),
        }
    }
}
/// The feed GUIDs and track keys of saved items
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct SavedItems {
    /// The GUIDs of saved releases and followed feeds.
    pub feed_guids: Vec<String>,
    /// The saved track GUIDs for each feed GUID.
    pub tracks: std::collections::HashMap<String, Vec<String>>,
}
impl From<api::SavedItems> for SavedItems {
    fn from(value: api::SavedItems) -> Self {
        Self {
            feed_guids: value.feed_guids.into_iter().collect(),
            tracks: value
                .tracks
                .into_iter()
                .map(|(feed, tracks)| (feed, tracks.into_iter().collect()))
                .collect(),
        }
    }
}
impl From<SavedItems> for api::SavedItems {
    fn from(value: SavedItems) -> Self {
        Self {
            feed_guids: value.feed_guids.into_iter().collect(),
            tracks: value
                .tracks
                .into_iter()
                .map(|(feed, tracks)| (feed, tracks.into_iter().collect()))
                .collect(),
        }
    }
}
/// An event for the feed page binding
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum FeedPageEvent {
    /// Sets the saved list selections.
    Lists { selections: ListSelections },
    /// Sets `show` and the saved items for the next page.
    ExplicitItems { show: bool, saved: SavedItems },
    /// Sets the options for subsequent requests.
    NodeOptions { options: NodeOptions },
    /// Opens a page or retries its failed request.
    Open {
        kind: FeedPageKind,
        feed_guid: String,
        /// Selects one track, or the full page with `None`.
        track_guid: Option<String>,
        /// The route group of the page. A show and an episode use the group
        /// podcast (musicindex ADR 0149 R-PODSEARCH-1 item 5). The app gives
        /// the group of the record, with no default (R-PODSEARCH-5 item 2).
        group: crate::station::MediumGroup,
    },
    /// The HTTP response of an open request.
    Response {
        request: u64,
        status: u16,
        retry_after: Option<String>,
        body: Vec<u8>,
        now_ms: u64,
        /// The current time in Unix seconds.
        unix_secs: i64,
    },
    /// The request gave no HTTP response.
    NetworkFailed { request: u64 },
    /// The time of a wake effect came.
    Clock {
        now_ms: u64,
        /// The current time in Unix seconds.
        unix_secs: i64,
    },
    /// The page closed.
    Closed,
    /// The app went to the background.
    AppPaused,
    /// The app came back from the background.
    AppResumed {
        now_ms: u64,
        /// The current time in Unix seconds.
        unix_secs: i64,
    },
}
impl From<FeedPageEvent> for api::FeedPageEvent {
    fn from(event: FeedPageEvent) -> Self {
        match event {
            FeedPageEvent::Lists { selections } => Self::Lists {
                selections: selections.core(),
            },
            FeedPageEvent::ExplicitItems { show, saved } => Self::ExplicitItems {
                show,
                saved: saved.into(),
            },
            FeedPageEvent::NodeOptions { options } => Self::NodeOptions {
                options: options.into(),
            },
            FeedPageEvent::Open {
                kind,
                feed_guid,
                track_guid,
                group,
            } => Self::Open {
                kind: kind.into(),
                feed_guid,
                track_guid,
                group: group.into(),
            },
            FeedPageEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
                unix_secs,
            } => Self::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
                unix_secs,
            },
            FeedPageEvent::NetworkFailed { request } => Self::NetworkFailed { request },
            FeedPageEvent::Clock { now_ms, unix_secs } => Self::Clock { now_ms, unix_secs },
            FeedPageEvent::Closed => Self::Closed,
            FeedPageEvent::AppPaused => Self::AppPaused,
            FeedPageEvent::AppResumed { now_ms, unix_secs } => {
                Self::AppResumed { now_ms, unix_secs }
            }
        }
    }
}
/// The sections of an information sheet
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct InformationSheet {
    pub title: String,
    pub subject_title: String,
    pub links: Option<InformationLinks>,
    pub payments: Option<InformationPayments>,
    pub credits: Option<InformationCredits>,
}

impl From<api::information::InformationSheet> for InformationSheet {
    fn from(value: api::information::InformationSheet) -> Self {
        Self {
            title: value.title,
            subject_title: value.subject_title,
            links: value.links.map(Into::into),
            payments: value.payments.map(Into::into),
            credits: value.credits.map(Into::into),
        }
    }
}

/// The links of the subject
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct InformationLinks {
    pub title: String,
    pub rows: Vec<InformationLink>,
    pub support_title: Option<String>,
    pub support_links: Vec<crate::relay::RelaySupportLink>,
}

impl From<api::information::InformationLinks> for InformationLinks {
    fn from(value: api::information::InformationLinks) -> Self {
        Self {
            title: value.title,
            rows: value.rows.into_iter().map(Into::into).collect(),
            support_title: value.support_title,
            support_links: value.support_links.into_iter().map(Into::into).collect(),
        }
    }
}

/// A link with its label and copy text
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct InformationLink {
    pub label: String,
    pub url: String,
    pub copy_text: String,
}

impl From<api::information::InformationLink> for InformationLink {
    fn from(value: api::information::InformationLink) -> Self {
        Self {
            label: value.label,
            url: value.url,
            copy_text: value.copy_text,
        }
    }
}

/// The value blocks and time splits
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct InformationPayments {
    pub title: String,
    pub note: Option<String>,
    pub from_release: Option<String>,
    pub blocks: Vec<InformationBlock>,
    pub time_splits_title: Option<String>,
    pub time_splits: Vec<InformationTimeSplit>,
    pub copy_label: String,
    pub type_label: String,
    pub custom_key_label: String,
    pub custom_value_label: String,
}

impl From<api::information::InformationPayments> for InformationPayments {
    fn from(value: api::information::InformationPayments) -> Self {
        Self {
            title: value.title,
            note: value.note,
            from_release: value.from_release,
            blocks: value.blocks.into_iter().map(Into::into).collect(),
            time_splits_title: value.time_splits_title,
            time_splits: value.time_splits.into_iter().map(Into::into).collect(),
            copy_label: value.copy_label,
            type_label: value.type_label,
            custom_key_label: value.custom_key_label,
            custom_value_label: value.custom_value_label,
        }
    }
}

/// A value block of the subject
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct InformationBlock {
    pub label: String,
    pub routes: PaymentRoutes,
    pub empty_text: Option<String>,
}

impl From<api::information::InformationBlock> for InformationBlock {
    fn from(value: api::information::InformationBlock) -> Self {
        Self {
            label: value.label,
            routes: value.routes.into(),
            empty_text: value.empty_text,
        }
    }
}

/// The bar and groups of a read-only value block
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PaymentRoutes {
    pub segments: Vec<PaymentRouteSegment>,
    pub accessibility_name: String,
    pub names_line: String,
    pub groups: Vec<PaymentRouteGroup>,
    pub fee_note: Option<String>,
}

impl From<api::information::PaymentRoutes> for PaymentRoutes {
    fn from(value: api::information::PaymentRoutes) -> Self {
        Self {
            segments: value.segments.into_iter().map(Into::into).collect(),
            accessibility_name: value.accessibility_name,
            names_line: value.names_line,
            groups: value.groups.into_iter().map(Into::into).collect(),
            fee_note: value.fee_note,
        }
    }
}

/// One bar segment
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PaymentRouteSegment {
    pub name: String,
    pub rows: Vec<PaymentRoute>,
    pub is_other: bool,
    pub fraction: f64,
    pub fee: bool,
}

impl From<api::boost::RouteSegment<api::information::PaymentRoute>> for PaymentRouteSegment {
    fn from(value: api::boost::RouteSegment<api::information::PaymentRoute>) -> Self {
        Self {
            name: value.name,
            rows: value.rows.into_iter().map(Into::into).collect(),
            is_other: value.is_other,
            fraction: value.fraction,
            fee: value.fee,
        }
    }
}

/// One route group with its empty text
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PaymentRouteGroup {
    pub title: String,
    pub rows: Vec<PaymentRoute>,
    pub empty_text: String,
}

impl From<api::boost::RouteGroup<api::information::PaymentRoute>> for PaymentRouteGroup {
    fn from(value: api::boost::RouteGroup<api::information::PaymentRoute>) -> Self {
        Self {
            title: value.title,
            rows: value.rows.into_iter().map(Into::into).collect(),
            empty_text: value.empty_text,
        }
    }
}

/// A recipient with its address and share texts
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PaymentRoute {
    pub name: String,
    pub full_address: String,
    pub short_address: String,
    pub type_text: String,
    pub shares_text: String,
    pub percentage_text: String,
    pub fee_percentage_text: Option<String>,
    pub fraction: f64,
    pub fee: bool,
    pub custom_key: Option<String>,
    pub custom_value: Option<String>,
}

impl From<api::information::PaymentRoute> for PaymentRoute {
    fn from(value: api::information::PaymentRoute) -> Self {
        Self {
            name: value.name,
            full_address: value.full_address,
            short_address: value.short_address,
            type_text: value.type_text,
            shares_text: value.shares_text,
            percentage_text: value.percentage_text,
            fee_percentage_text: value.fee_percentage_text,
            fraction: value.fraction,
            fee: value.fee,
            custom_key: value.custom_key,
            custom_value: value.custom_value,
        }
    }
}

/// A time range and its recipients
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct InformationTimeSplit {
    pub start_time: f64,
    pub range_text: String,
    pub block_label: Option<String>,
    pub recipients: InformationSplitRecipients,
}

impl From<api::information::InformationTimeSplit> for InformationTimeSplit {
    fn from(value: api::information::InformationTimeSplit) -> Self {
        Self {
            start_time: value.start_time,
            range_text: value.range_text,
            block_label: value.block_label,
            recipients: value.recipients.into(),
        }
    }
}

/// The recipients of a local or remote time split
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum InformationSplitRecipients {
    Local {
        routes: PaymentRoutes,
    },
    Remote {
        title: String,
        artist: Option<String>,
        image_url: Option<String>,
        percentage_text: String,
        remote_start_time: Option<f64>,
        remote_start_text: Option<String>,
        status_text: Option<String>,
        target: Option<SearchListRowTarget>,
    },
}
impl From<api::information::InformationSplitRecipients> for InformationSplitRecipients {
    fn from(value: api::information::InformationSplitRecipients) -> Self {
        use api::information::InformationSplitRecipients as Core;
        match value {
            Core::Local { routes } => Self::Local {
                routes: routes.into(),
            },
            Core::Remote {
                title,
                artist,
                image_url,
                percentage_text,
                remote_start_time,
                remote_start_text,
                status_text,
                target,
            } => Self::Remote {
                title,
                artist,
                image_url,
                percentage_text,
                remote_start_time,
                remote_start_text,
                status_text,
                target: target.map(Into::into),
            },
        }
    }
}

/// The credits in the sequence of the answer
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct InformationCredits {
    pub title: String,
    pub rows: Vec<InformationCredit>,
}

impl From<api::information::InformationCredits> for InformationCredits {
    fn from(value: api::information::InformationCredits) -> Self {
        Self {
            title: value.title,
            rows: value.rows.into_iter().map(Into::into).collect(),
        }
    }
}

/// One credit and the facts of its link
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct InformationCredit {
    pub name: String,
    pub role_text: Option<String>,
    pub image_url: Option<String>,
    pub npub_url: Option<String>,
    pub npub_label: Option<String>,
    pub state: crate::publisher::LinkState,
    pub marker: crate::publisher::LinkMarker,
    pub label: String,
    pub help_text: String,
    pub target: Option<SearchListRowTarget>,
}

impl From<api::information::InformationCredit> for InformationCredit {
    fn from(value: api::information::InformationCredit) -> Self {
        Self {
            name: value.name,
            role_text: value.role_text,
            image_url: value.image_url,
            npub_url: value.npub_url,
            npub_label: value.npub_label,
            state: value.state.into(),
            marker: value.marker.into(),
            label: value.label,
            help_text: value.help_text,
            target: value.target.map(Into::into),
        }
    }
}

/// The sheet, request state and texts of the track row entry
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct TrackInformationView {
    pub title: String,
    pub state: ListState,
    pub sheet: Option<InformationSheet>,
    pub empty_text: Option<String>,
    pub retry_text: Option<String>,
}

impl From<api::information::TrackInformationView> for TrackInformationView {
    fn from(value: api::information::TrackInformationView) -> Self {
        Self {
            title: value.title,
            state: value.state.into(),
            sheet: value.sheet.map(Into::into),
            empty_text: value.empty_text,
            retry_text: value.retry_text,
        }
    }
}

/// An event of the information sheet of a track row
#[derive(Clone, Debug, uniffi::Enum)]
pub enum TrackInformationEvent {
    NodeOptions {
        options: NodeOptions,
    },
    Open {
        feed_guid: String,
        track_guid: String,
        group: crate::station::MediumGroup,
    },
    Response {
        request: u64,
        status: u16,
        retry_after: Option<String>,
        body: Vec<u8>,
        now_ms: u64,
    },
    NetworkFailed {
        request: u64,
    },
    Clock {
        now_ms: u64,
    },
    Closed,
    AppPaused,
    AppResumed {
        now_ms: u64,
    },
}

impl From<TrackInformationEvent> for api::information::TrackInformationEvent {
    fn from(event: TrackInformationEvent) -> Self {
        match event {
            TrackInformationEvent::NodeOptions { options } => Self::NodeOptions {
                options: options.into(),
            },
            TrackInformationEvent::Open {
                feed_guid,
                track_guid,
                group,
            } => Self::Open {
                feed_guid,
                track_guid,
                group: group.into(),
            },
            TrackInformationEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            } => Self::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            },
            TrackInformationEvent::NetworkFailed { request } => Self::NetworkFailed { request },
            TrackInformationEvent::Clock { now_ms } => Self::Clock { now_ms },
            TrackInformationEvent::Closed => Self::Closed,
            TrackInformationEvent::AppPaused => Self::AppPaused,
            TrackInformationEvent::AppResumed { now_ms } => Self::AppResumed { now_ms },
        }
    }
}

/// The request state of the information sheet of a track row
#[derive(Debug, uniffi::Object)]
pub struct TrackInformation {
    model: Mutex<api::information::TrackInformation>,
}

#[uniffi::export]
impl TrackInformation {
    /// Makes a closed sheet
    #[uniffi::constructor]
    #[must_use]
    pub fn new(base_url: &str) -> Self {
        Self {
            model: Mutex::new(api::information::TrackInformation::new(base_url)),
        }
    }

    /// Applies an event and gives the effects for the app
    pub fn update(&self, event: TrackInformationEvent) -> Vec<ListEffect> {
        crate::lock(&self.model)
            .update(event.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    /// Gives the state and texts in the language of the app
    #[must_use]
    #[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
    pub fn view(&self, language: String) -> TrackInformationView {
        crate::lock(&self.model)
            .view(Language::from_tag(&language))
            .into()
    }
}

/// The binding of the feed page model
#[derive(Debug, uniffi::Object)]
pub struct FeedPage {
    page: Mutex<api::FeedPage>,
}
#[uniffi::export]
impl FeedPage {
    /// Makes a model with no open page
    #[uniffi::constructor]
    #[must_use]
    pub fn new(base_url: &str) -> Self {
        Self {
            page: Mutex::new(api::FeedPage::new(base_url)),
        }
    }
    /// Applies one event and gives the effects for the app
    pub fn update(&self, event: FeedPageEvent) -> Vec<ListEffect> {
        crate::lock(&self.page)
            .update(event.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }
    /// Gives the header, rows and request state
    #[must_use]
    #[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
    pub fn view(&self, language: String) -> FeedPageView {
        crate::lock(&self.page)
            .view(Language::from_tag(&language))
            .into()
    }
}
/// The binding of the download states (musicindex ADR 0153 R-GROUPDL-4)
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PageDownloads {
    /// The app has the full track list.
    pub complete: bool,
    /// The state of each track. Use `None` for an unknown state.
    pub states: Vec<PageTrackDownload>,
}
/// The binding of the download state and play block of one track
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PageTrackDownload {
    pub state: Option<LibraryItemState>,
    pub play_block: Option<PlayBlock>,
}

impl From<PageTrackDownload> for api::PageTrackDownload {
    fn from(value: PageTrackDownload) -> Self {
        Self {
            state: value.state.map(Into::into),
            play_block: value.play_block.map(Into::into),
        }
    }
}

impl From<PageDownloads> for api::PageDownloads {
    fn from(value: PageDownloads) -> Self {
        Self {
            complete: value.complete,
            states: value.states.into_iter().map(Into::into).collect(),
        }
    }
}

/// The binding of the Library facts of a release page
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Record)]
pub struct PageLibrary {
    /// The Library has the release.
    pub in_library: bool,
    /// The app can add the release.
    pub can_add: bool,
}

impl From<PageLibrary> for api::PageLibrary {
    fn from(value: PageLibrary) -> Self {
        Self {
            in_library: value.in_library,
            can_add: value.can_add,
        }
    }
}

/// Gives the header actions in display sequence
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
#[expect(
    clippy::too_many_arguments,
    clippy::fn_params_excessive_bools,
    reason = "The binding gives each page fact separately"
)]
pub fn page_actions(
    kind: PageKind,
    group: crate::station::MediumGroup,
    can_play: bool,
    has_funding: bool,
    has_information: bool,
    track_count: u32,
    complete_tracks: bool,
    downloads: Option<PageDownloads>,
    library: Option<PageLibrary>,
    private_feed: bool,
    language: String,
) -> PageActions {
    let downloads = downloads.map(Into::into);
    api::page_actions(
        kind.into(),
        group.into(),
        can_play,
        has_funding,
        has_information,
        track_count,
        complete_tracks,
        downloads.as_ref(),
        library.map(Into::into),
        private_feed,
        Language::from_tag(&language),
    )
    .into()
}

/// The binding of the state of the right button
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum PageButtonState {
    Release {
        state: LibraryItemState,
        library: PageLibrary,
        add_reason: Option<String>,
        track_count: u32,
    },
    Follow {
        following: bool,
    },
}

impl From<PageButtonState> for api::PageButtonState {
    fn from(value: PageButtonState) -> Self {
        match value {
            PageButtonState::Release {
                state,
                library,
                add_reason,
                track_count,
            } => Self::Release {
                state: state.into(),
                library: library.into(),
                add_reason,
                track_count,
            },
            PageButtonState::Follow { following } => Self::Follow { following },
        }
    }
}

/// The binding of the action of the right button
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum PageButtonAction {
    AddToLibrary,
    NotAvailable,
    RemoveFromLibrary,
    RemoveDownloads,
    Follow,
    Unfollow,
}

impl From<api::PageButtonAction> for PageButtonAction {
    fn from(value: api::PageButtonAction) -> Self {
        match value {
            api::PageButtonAction::AddToLibrary => Self::AddToLibrary,
            api::PageButtonAction::NotAvailable => Self::NotAvailable,
            api::PageButtonAction::RemoveFromLibrary => Self::RemoveFromLibrary,
            api::PageButtonAction::RemoveDownloads => Self::RemoveDownloads,
            api::PageButtonAction::Follow => Self::Follow,
            api::PageButtonAction::Unfollow => Self::Unfollow,
        }
    }
}

/// The binding of the right button of a page
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct PageButton {
    pub action: PageButtonAction,
    pub hint: Option<String>,
    pub reason: Option<String>,
}

/// Gives the action, hint and reason of the right button
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn page_button(state: PageButtonState, language: String) -> PageButton {
    let button = api::page_button(&state.into(), Language::from_tag(&language));
    PageButton {
        action: button.action.into(),
        hint: button.hint,
        reason: button.reason,
    }
}

/// Gives the label of the follow item (musicindex ADR 0155 R-NEW-2)
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn page_follow_word(following: bool, language: String) -> String {
    api::page_follow_word(following, Language::from_tag(&language))
}

/// Tells if a page has the Reverse toggle (musicindex ADR 0180 R-CLIENT-6 item 3)
#[uniffi::export]
#[must_use]
pub fn page_has_reverse(kind: PageKind, track_count: u32) -> bool {
    api::has_reverse(kind.into(), track_count)
}

/// Tells if the listener can move rows in the shown order
#[uniffi::export]
#[must_use]
pub fn can_move_rows(kind: PageKind, reversed: bool) -> bool {
    api::can_move_rows(kind.into(), reversed)
}

/// Gives the index of each track in the shown order (musicindex ADR 0054 R-LIST-13 item 7)
#[uniffi::export]
#[must_use]
pub fn page_track_order(kind: PageKind, track_count: u32, reversed: bool) -> Vec<u32> {
    api::track_order(kind.into(), track_count, reversed)
}

/// The binding of `ReverseItem` (musicindex ADR 0054 R-LIST-14)
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct PageReverseItem {
    /// The visible words "Reverse order" (musicindex ADR 0166 R-PAGEHEADER-1 item 3).
    pub title: String,
    /// The accessible name, which states the current order.
    pub accessible_name: String,
    /// The pressed state.
    pub is_on: bool,
}

/// Gives the Reverse toggle, or no toggle (musicindex ADR 0054 R-LIST-14)
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn page_reverse_item(
    kind: PageKind,
    track_count: u32,
    reversed: bool,
    language: String,
) -> Option<PageReverseItem> {
    api::reverse_item(
        kind.into(),
        track_count,
        reversed,
        Language::from_tag(&language),
    )
    .map(|item| PageReverseItem {
        title: item.title,
        accessible_name: item.accessible_name,
        is_on: item.is_on,
    })
}

/// Gives the letters that a rail with `positions` positions shows
///
/// The number of letters is a minimum of 2 and a maximum of 27, with equal steps
/// between them. 27 positions give each letter (Rainbrook ADR 0050 item 27).
#[uniffi::export]
#[must_use]
pub fn rail_letters(positions: u32, reverse: bool) -> Vec<String> {
    api::rail_letters(positions, reverse)
        .into_iter()
        .map(|letter| letter.to_string())
        .collect()
}

/// Gives the letter at `fraction` of the rail height, from 0 at the top to 1
///
/// Each of the 27 letters has an equal part of the height, also a letter that the
/// rail does not show (Rainbrook ADR 0050 item 27).
#[uniffi::export]
#[must_use]
pub fn rail_letter_at(fraction: f64, reverse: bool) -> String {
    api::rail_letter_at(fraction, reverse).to_string()
}

/// Gives the letter that a rail with `positions` positions marks for `letter`
///
/// A letter that the rail does not show gives the shown letter before it (Rainbrook
/// ADR 0050 item 26). `None` is a text that is no rail letter.
#[uniffi::export]
#[must_use]
pub fn rail_marked_letter(letter: &str, positions: u32, reverse: bool) -> Option<String> {
    api::rail_marked_letter(letter, positions, reverse).map(|letter| letter.to_string())
}

/// Gives the letter at `offset` letters from `letter`, with a stop at each end
///
/// An unknown letter starts at the first position (Rainbrook ADR 0050 item 29).
#[uniffi::export]
#[must_use]
pub fn rail_letter_step(letter: &str, offset: i32, reverse: bool) -> String {
    api::rail_letter_step(letter, offset, reverse).to_string()
}

// musicindex ADR 0174 R-NOTICE-2, R-NOTICE-4 and R-NOTICE-6.

/// The type of a removed item
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum RemovedItem {
    Track,
    Release,
    Artist,
    Download,
    Playlist,
    Station,
    AllDownloads,
    Heard,
}

/// The time of an undo pill
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum UndoPillTime {
    /// 10 seconds.
    Usual,
    /// The larger value of 10 seconds and `ms`, for the accessibility settings of Android.
    AtLeast { ms: u64 },
    /// No end time, for a screen reader.
    UntilNextAction,
}

/// The position of added tracks in Up Next
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum UpNextPlace {
    /// **Play Next**.
    Next,
    /// **Add to Queue**.
    End,
}

/// The destination of added items
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum AddedTo {
    LibraryTracks,
    LibraryReleases,
    Playlist {
        title: String,
    },
    Downloads,
    UpNext {
        place: UpNextPlace,
    },
    /// An album that **Add a Random Album** added to **Queue**.
    /// The pill always shows with its undo, also for an album with one track.
    UpNextAlbum {
        title: String,
    },
}

/// The items that one action of the person added
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct Addition {
    pub to: AddedTo,
    /// The number of selected items. With 1, only `UpNext` and `UpNextAlbum` show a pill.
    pub selected: u32,
    /// The number of added items. With 0, the current pill does not change. `UpNextAlbum` does not show it in its text.
    pub added: u32,
}

/// An app event with times from one app clock, in milliseconds
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum PillEvent {
    /// A removal. The app gives a different `undo` number to each removal.
    Removed {
        undo: u64,
        removal: Removal,
        time: UndoPillTime,
        now_ms: u64,
    },
    /// An addition. The app gives each addition and removal a different undo number.
    Added {
        undo: u64,
        addition: Addition,
        time: UndoPillTime,
        now_ms: u64,
    },
    /// The app sends it at `ends_at_ms` of the pill.
    Clock { now_ms: u64 },
    /// Closes a pill that has no end time.
    Action,
    /// **Undo** in the pill or from the system.
    Undo { undo: u64, now_ms: u64 },
    /// The app goes to the background. The undo ends.
    Background,
}

/// The app operation that ends a pending undo
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum UndoEnd {
    /// The app reverses the action with this undo number.
    PutBack { undo: u64 },
    /// The app deletes the data and the files of a removed download.
    Discard { undo: u64 },
    /// The added items stay. The app deletes no file.
    KeepAddition { undo: u64 },
}

/// The removed items that the app can put back
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct Removal {
    pub item: RemovedItem,
    /// The item title, used only when the count is 1.
    pub title: String,
    pub count: u32,
}

/// A pill that the app shows
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct Pill {
    /// The app announces the pill one time for each number. A pill that comes back keeps its number.
    pub number: u64,
    pub text: String,
    /// The undo number of the pill on the screen, if it has one.
    pub undo: Option<u64>,
    /// The text on the undo button, if the pill has one.
    pub undo_word: Option<String>,
    /// The end time, or no value for a pill that stays until the next action.
    pub ends_at_ms: Option<u64>,
}

/// The pill on the screen and the pending undo
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PillView {
    pub pill: Option<Pill>,
    /// System undo uses the addition undo while its pill shows.
    /// With no addition pill, it uses the pending removal undo.
    pub undo: Option<u64>,
}

impl From<RemovedItem> for api::RemovedItem {
    fn from(value: RemovedItem) -> Self {
        match value {
            RemovedItem::Track => Self::Track,
            RemovedItem::Release => Self::Release,
            RemovedItem::Artist => Self::Artist,
            RemovedItem::Download => Self::Download,
            RemovedItem::Playlist => Self::Playlist,
            RemovedItem::Station => Self::Station,
            RemovedItem::AllDownloads => Self::AllDownloads,
            RemovedItem::Heard => Self::Heard,
        }
    }
}

impl From<UndoPillTime> for api::UndoPillTime {
    fn from(value: UndoPillTime) -> Self {
        match value {
            UndoPillTime::Usual => Self::Usual,
            UndoPillTime::AtLeast { ms } => Self::AtLeast { ms },
            UndoPillTime::UntilNextAction => Self::UntilNextAction,
        }
    }
}

impl From<UpNextPlace> for api::UpNextPlace {
    fn from(value: UpNextPlace) -> Self {
        match value {
            UpNextPlace::Next => Self::Next,
            UpNextPlace::End => Self::End,
        }
    }
}

impl From<AddedTo> for api::AddedTo {
    fn from(value: AddedTo) -> Self {
        match value {
            AddedTo::LibraryTracks => Self::LibraryTracks,
            AddedTo::LibraryReleases => Self::LibraryReleases,
            AddedTo::Playlist { title } => Self::Playlist { title },
            AddedTo::Downloads => Self::Downloads,
            AddedTo::UpNext { place } => Self::UpNext {
                place: place.into(),
            },
            AddedTo::UpNextAlbum { title } => Self::UpNextAlbum { title },
        }
    }
}

impl From<Addition> for api::Addition {
    fn from(value: Addition) -> Self {
        Self {
            to: value.to.into(),
            selected: value.selected,
            added: value.added,
        }
    }
}

impl From<PillEvent> for api::PillEvent {
    fn from(value: PillEvent) -> Self {
        match value {
            PillEvent::Removed {
                undo,
                removal,
                time,
                now_ms,
            } => Self::Removed {
                undo,
                removal: removal.into(),
                time: time.into(),
                now_ms,
            },
            PillEvent::Added {
                undo,
                addition,
                time,
                now_ms,
            } => Self::Added {
                undo,
                addition: addition.into(),
                time: time.into(),
                now_ms,
            },
            PillEvent::Clock { now_ms } => Self::Clock { now_ms },
            PillEvent::Action => Self::Action,
            PillEvent::Undo { undo, now_ms } => Self::Undo { undo, now_ms },
            PillEvent::Background => Self::Background,
        }
    }
}

impl From<api::UndoEnd> for UndoEnd {
    fn from(value: api::UndoEnd) -> Self {
        match value {
            api::UndoEnd::PutBack { undo } => Self::PutBack { undo },
            api::UndoEnd::Discard { undo } => Self::Discard { undo },
            api::UndoEnd::KeepAddition { undo } => Self::KeepAddition { undo },
        }
    }
}

impl From<Removal> for api::Removal {
    fn from(value: Removal) -> Self {
        Self {
            item: value.item.into(),
            title: value.title,
            count: value.count,
        }
    }
}

impl From<api::Pill> for Pill {
    fn from(value: api::Pill) -> Self {
        Self {
            number: value.number,
            text: value.text,
            undo: value.undo,
            undo_word: value.undo_word,
            ends_at_ms: value.ends_at_ms,
        }
    }
}

impl From<api::PillView> for PillView {
    fn from(value: api::PillView) -> Self {
        Self {
            pill: value.pill.map(Into::into),
            undo: value.undo,
        }
    }
}

/// The pill model, with no clock or timer
#[derive(Debug, Default, uniffi::Object)]
pub struct PillModel {
    model: Mutex<api::PillModel>,
}

#[uniffi::export]
impl PillModel {
    /// Makes an empty model
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Applies an event and gives the app operations for the undos that end
    pub fn update(&self, event: PillEvent) -> Vec<UndoEnd> {
        crate::lock(&self.model)
            .update(event.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    /// Gives the complete view
    #[must_use]
    #[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
    pub fn view(&self, language: String) -> PillView {
        crate::lock(&self.model)
            .view(Language::from_tag(&language))
            .into()
    }
}

/// The times, UTC offsets and formatted text for a row of **Starting soon**
#[derive(Debug, uniffi::Record)]
pub struct StartTime {
    /// The start time in Unix seconds.
    pub start_unix: i64,
    /// The current time in Unix seconds.
    pub now_unix: i64,
    /// The local offset from UTC at the start time, in seconds.
    pub start_offset_seconds: i32,
    /// The local offset from UTC at the current time, in seconds.
    pub now_offset_seconds: i32,
    /// The local start time in the language of the app.
    pub clock: String,
    /// The local start date in the language of the app.
    pub date: String,
}

/// Gives the text for a row of **Starting soon**
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn start_time_text(start: StartTime, language: String) -> String {
    api::start_time_text(&start.into(), Language::from_tag(&language))
}

impl From<StartTime> for api::StartTime {
    fn from(start: StartTime) -> Self {
        Self {
            start_unix: start.start_unix,
            now_unix: start.now_unix,
            start_offset_seconds: start.start_offset_seconds,
            now_offset_seconds: start.now_offset_seconds,
            clock: start.clock,
            date: start.date,
        }
    }
}

/// The binding of `page_metadata_text` (musicindex ADR 0166 R-PAGEHEADER-5 item 4)
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn page_metadata_text(
    line: PageMetadataLine,
    date_text: Option<String>,
    language: String,
) -> String {
    api::page_metadata_text(
        &line.into(),
        date_text.as_deref(),
        Language::from_tag(&language),
    )
}

/// The binding of `release_metadata_line` (musicindex ADR 0166 R-PAGEHEADER-5)
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn release_metadata_line(
    type_word: Option<String>,
    release_date: Option<i64>,
) -> Option<PageMetadataLine> {
    api::release_metadata_line(type_word.as_deref(), release_date).map(Into::into)
}

/// The binding of `artist_metadata_line` (musicindex ADR 0166 R-PAGEHEADER-5)
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn artist_metadata_line(releases: Option<i64>, language: String) -> PageMetadataLine {
    api::artist_metadata_line(releases, Language::from_tag(&language)).into()
}

/// The binding of `playlist_metadata_line` (musicindex ADR 0166 R-PAGEHEADER-5)
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn playlist_metadata_line(updated: Option<i64>, language: String) -> PageMetadataLine {
    api::playlist_metadata_line(updated, Language::from_tag(&language)).into()
}

/// The binding of `page_total_text` (musicindex ADR 0166 R-PAGEHEADER-5). No
/// group is the group music (musicindex ADR 0149 R-PODSEARCH-1 item 6).
#[uniffi::export(default(group = None))]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn page_total_text(
    durations: Vec<Option<i64>>,
    group: Option<crate::station::MediumGroup>,
    language: String,
) -> Option<String> {
    api::page_total_text(
        &durations,
        group.map_or(api::MediumGroup::Music, Into::into),
        Language::from_tag(&language),
    )
}

/// The binding of `plain_description` (musicindex ADR 0166 R-PAGEHEADER-5)
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn plain_description(text: Option<String>) -> Option<String> {
    api::plain_description(text.as_deref())
}

/// The artist and release of one item
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ShuffleKey {
    /// The artist name. Use `None` if the item has no artist name.
    #[uniffi(default = None)]
    pub artist: Option<String>,
    /// The release identifier.
    pub release: String,
}

/// The binding of `shuffle_order` (musicindex ADR 0166 R-PAGEHEADER-5)
#[uniffi::export]
#[must_use]
pub fn shuffle_order(keys: Vec<ShuffleKey>, seed: u64) -> Vec<u32> {
    let keys: Vec<_> = keys
        .into_iter()
        .map(|key| api::ShuffleKey {
            artist: key.artist,
            release: key.release,
        })
        .collect();
    api::shuffle_order(&keys, seed)
}

/// The binding of `artist_play_items` (musicindex ADR 0166 R-PAGEHEADER-5)
#[uniffi::export]
#[must_use]
pub fn artist_play_items(releases: Vec<ArtistRelease>) -> Vec<FeedPageItem> {
    api::artist_play_items(
        releases
            .into_iter()
            .map(|release| api::ArtistRelease {
                release_date: release.release_date,
                items: release.items.into_iter().map(Into::into).collect(),
            })
            .collect(),
    )
    .into_iter()
    .map(Into::into)
    .collect()
}

/// The reason that a track cannot play or download
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum PlayBlock {
    ExplicitSetting,
}

impl From<api::PlayBlock> for PlayBlock {
    fn from(value: api::PlayBlock) -> Self {
        match value {
            api::PlayBlock::ExplicitSetting => Self::ExplicitSetting,
        }
    }
}

impl From<PlayBlock> for api::PlayBlock {
    fn from(value: PlayBlock) -> Self {
        match value {
            PlayBlock::ExplicitSetting => Self::ExplicitSetting,
        }
    }
}

/// Checks if the explicit setting blocks a track
#[uniffi::export]
#[must_use]
pub fn play_block(is_explicit: bool, show_explicit: bool) -> Option<PlayBlock> {
    api::play_block(is_explicit, show_explicit).map(Into::into)
}

/// Gives the reason in the requested language
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn play_block_text(reason: PlayBlock, language: String) -> String {
    api::PlayBlock::from(reason).text(Language::from_tag(&language))
}

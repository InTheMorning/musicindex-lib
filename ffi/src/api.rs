//! The search list of the API client (musicindex ADR 0125 R-API-2). The crate
//! `musicindex-api` holds each rule. This module only changes the types.

use std::sync::Mutex;

use musicindex_api as api;

use crate::publisher::{RowDotColor, SearchRowEntity};
use crate::search::{SearchNote, SearchPlanOptions};

/// The options of the node that the app gives to the list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, uniffi::Record)]
pub struct SearchListOptions {
    /// The options of the search plan.
    pub plan: SearchPlanOptions,
    /// `true` when the node states the capability `playlist_links`.
    pub playlist_links: bool,
}

impl From<SearchListOptions> for api::SearchListOptions {
    fn from(options: SearchListOptions) -> Self {
        Self {
            plan: options.plan.into(),
            playlist_links: options.playlist_links,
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
    /// The publisher rows with the agreed role `label`.
    Labels,
}

impl From<SearchListScope> for api::SearchScope {
    fn from(scope: SearchListScope) -> Self {
        match scope {
            SearchListScope::Releases => Self::Releases,
            SearchListScope::Tracks => Self::Tracks,
            SearchListScope::Artists => Self::Artists,
            SearchListScope::Labels => Self::Labels,
        }
    }
}

impl From<api::SearchScope> for SearchListScope {
    fn from(scope: api::SearchScope) -> Self {
        match scope {
            api::SearchScope::Releases => Self::Releases,
            api::SearchScope::Tracks => Self::Tracks,
            api::SearchScope::Artists => Self::Artists,
            api::SearchScope::Labels => Self::Labels,
        }
    }
}

/// An event that the app gives to [`SearchList::update`]. Each time is the
/// milliseconds of one monotonic clock of the app.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SearchListEvent {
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
}

impl From<SearchListEvent> for api::SearchListEvent {
    fn from(event: SearchListEvent) -> Self {
        match event {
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
        }
    }
}

/// An effect that the app does after [`SearchList::update`].
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SearchListEffect {
    /// Send `GET url`, and give the result with `request`.
    Send { request: u64, url: String },
    /// Give the clock event at `at_ms` or later.
    WakeAt { at_ms: u64 },
}

impl From<api::SearchListEffect> for SearchListEffect {
    fn from(effect: api::SearchListEffect) -> Self {
        match effect {
            api::SearchListEffect::Send { request, url } => Self::Send { request, url },
            api::SearchListEffect::WakeAt { at_ms } => Self::WakeAt { at_ms },
        }
    }
}

/// The screen that a row opens.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SearchListRowTarget {
    /// The release `feed_guid`.
    Release { feed_guid: String, title: String },
    /// The playlist `feed_guid`.
    Playlist { feed_guid: String, title: String },
    /// The curator `feed_guid`.
    Curator { feed_guid: String, name: String },
    /// The artist or label publisher `feed_guid`.
    ArtistPublisher { feed_guid: String, name: String },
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
        }
    }
}

/// One row of a scope.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SearchListRow {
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
    /// The entity color of the dot.
    pub dot: RowDotColor,
    /// `true` when the dot is a ring.
    pub hollow: bool,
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
}

impl From<api::SearchListRow> for SearchListRow {
    fn from(row: api::SearchListRow) -> Self {
        Self {
            id: row.id,
            entity: row.entity.into(),
            entity_id: row.entity_id,
            feed_guid: row.feed_guid,
            feed_title: row.feed_title,
            title: row.title,
            type_word: row.type_word,
            dot: row.dot.into(),
            hollow: row.hollow,
            subtitle: row.subtitle,
            subtitle_is_fallback: row.subtitle_is_fallback,
            image_url: row.image_url,
            pub_date: row.pub_date,
            duration_secs: row.duration_secs,
            target: row.target.into(),
        }
    }
}

/// The load state of a scope.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SearchListScopeState {
    /// No request of the scope is open.
    Idle,
    /// A request of the scope is open, or it waits for the app to resume.
    Loading,
    /// The request waits for the 429 pause to end at `until_ms`.
    Paused { until_ms: u64 },
    /// The last request failed. `text` is the text to show.
    Failed { text: String },
}

impl From<api::ScopeState> for SearchListScopeState {
    fn from(state: api::ScopeState) -> Self {
        match state {
            api::ScopeState::Idle => Self::Idle,
            api::ScopeState::Loading => Self::Loading,
            api::ScopeState::Paused { until_ms } => Self::Paused { until_ms },
            api::ScopeState::Failed { text } => Self::Failed { text },
        }
    }
}

/// The view of one scope.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SearchListScopeView {
    /// The scope.
    pub scope: SearchListScope,
    /// The rows in the sequence of the node.
    pub rows: Vec<SearchListRow>,
    /// The load state.
    pub state: SearchListScopeState,
    /// `true` when the node has more rows for the request of the scope.
    pub has_more: bool,
    /// `true` when a load event sends a request.
    pub can_load_more: bool,
    /// The note of a text or a scope that sends no request.
    pub note: Option<SearchNote>,
}

/// The view of the search list.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SearchListView {
    /// The scopes: Releases, Tracks, Artists and Labels.
    pub scopes: Vec<SearchListScopeView>,
    /// Each publisher row in the sequence of the node.
    pub publishers: Vec<SearchListRow>,
}

impl From<api::SearchListView> for SearchListView {
    fn from(view: api::SearchListView) -> Self {
        Self {
            scopes: view
                .scopes
                .into_iter()
                .map(|scope| SearchListScopeView {
                    scope: scope.scope.into(),
                    rows: scope.rows.into_iter().map(Into::into).collect(),
                    state: scope.state.into(),
                    has_more: scope.has_more,
                    can_load_more: scope.can_load_more,
                    note: scope.note.map(Into::into),
                })
                .collect(),
            publishers: view.publishers.into_iter().map(Into::into).collect(),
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
    pub fn update(&self, event: SearchListEvent) -> Vec<SearchListEffect> {
        crate::lock(&self.list)
            .update(event.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    /// Gives the view of the list.
    #[must_use]
    pub fn view(&self) -> SearchListView {
        crate::lock(&self.list).view().into()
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
        assert_eq!(effects.len(), 3);
        assert_eq!(list.view().scopes.len(), 4);
    }
}

//! Node options from the capabilities document (musicindex ADR 0125 R-API-1).
//!
//! [`NodeOptionsRead`] gives the request effects and the state of the read.
//! The app can also send the request from [`node_options_url`].
//! It gives the status and body to [`node_options`]. With no response, it gives status `0` and no bytes.
//! The function reads `capabilities`, `include_params.feed_list`, `search_filters` and `list_filters`.
//! A node with no other field of [`CapabilitiesResponse`] gives its options.
//! A missing `capabilities` list gives the default list options.
//!
//! # Examples
//!
//! ```
//! use musicindex_api::{NodeOptions, node_options, node_options_url};
//!
//! assert_eq!(node_options(0, &[]), NodeOptions::default());
//! assert_eq!(node_options_url("https://node.example/path"),
//!     "https://node.example/path/v1/node/capabilities");
//! ```
use musicindex_language::Language;
use musicindex_search::{plan::IndexEntity, saved_filter::ListRoute};
use serde_json::{Map, Value};

#[cfg(doc)]
use crate::generated::CapabilitiesResponse;
use crate::generated::Pagination;
use crate::request::{ListFailure, Page, PagedRequest, RequestState, Requests, Response};
use crate::{ListEffect, ReadFailure, SearchListOptions, url::url};

/// The options that a node supports
#[derive(Clone, Debug, Default, Eq, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Each field is one capability of the node."
)]
pub struct NodeOptions {
    /// The options of the lists.
    pub list: SearchListOptions,
    /// The node supports feed list link facts.
    pub link_facts: bool,
    /// The node supports grouped track reads.
    pub track_batch: bool,
    /// The node gives the artist list with the newest release first
    /// (musicindex ADR 0050 R-SITE-9 item 5, Stophammer ADR 0089).
    pub artist_newest: bool,
    /// The node can sort Browse lists
    pub sort: bool,
    /// The node supports the agreed role filter in the publisher name list.
    pub browse_agreed_role_other_than: bool,
    /// The node gives the list of the newest tracks (Stophammer ADR 0128).
    /// Without it, the app shows no Tracks tab (Rainbrook ADR 0050 item 17).
    pub recent_tracks: bool,
    /// The node gives the hosts of its feeds (Stophammer ADR 0123 §2). Without it,
    /// the app shows no value rows after `host:` (musicindex ADR 0112 R-QUERY-20).
    pub host_list: bool,
    /// The filter parameters of each route and row type.
    pub filter_fields: musicindex_search::saved_filter::FilterFields,
}

/// Gives the capabilities URL of the node
#[must_use]
pub fn node_options_url(base_url: &str) -> String {
    url(base_url, "/v1/node/capabilities", &[])
}

/// Reads node options, or gives the default after a failure
#[must_use]
pub fn node_options(status: u16, body: &[u8]) -> NodeOptions {
    if status != 200 {
        return NodeOptions::default();
    }
    let Ok(value) = serde_json::from_slice::<Value>(body) else {
        return NodeOptions::default();
    };
    options_from_value(&value)
}

fn options_from_value(value: &Value) -> NodeOptions {
    let filter_fields = musicindex_search::saved_filter::FilterFields::from_capabilities(value);
    let search_agreed_role_other_than = filter_fields
        .search_fields(IndexEntity::Publisher)
        .contains("agreed_role_other_than");
    let browse_agreed_role_other_than = filter_fields
        .list_fields(ListRoute::FeedsByName, Some("publisher"))
        .contains("agreed_role_other_than");
    let Some(capabilities) = strings(&value["capabilities"]) else {
        return NodeOptions {
            filter_fields,
            browse_agreed_role_other_than,
            list: SearchListOptions {
                search_agreed_role_other_than,
                ..SearchListOptions::default()
            },
            ..NodeOptions::default()
        };
    };
    let has = |name: &str| capabilities.contains(&name);
    NodeOptions {
        filter_fields,
        browse_agreed_role_other_than,
        track_batch: has("track_batch"),
        sort: has("sort"),
        artist_newest: has("artist_newest")
            && has("artist_role_filter")
            && has("artist_row_release_artist"),
        recent_tracks: has("recent_tracks"),
        host_list: has("host_list"),
        list: SearchListOptions {
            plan: musicindex_search::plan::PlanOptions {
                send_exclusions_only: has("search_exclusion_only"),
                search_medium: has("search_medium"),
                search_role_filter: has("search_role_filter"),
            },
            playlist_links: has("playlist_links"),
            search_agreed_role_other_than,
            // The node states no capability for the group `podcast`. After a
            // `404` answer, the scope gives a note (musicindex ADR 0149 R-PODSEARCH-2).
            podcasts: true,
        },
        link_facts: strings(&value["include_params"]["feed_list"])
            .is_some_and(|values| values.contains(&"link_facts")),
    }
}

#[derive(serde::Deserialize)]
#[serde(try_from = "Value")]
struct OptionsPage(Map<String, Value>);

impl TryFrom<Value> for OptionsPage {
    type Error = &'static str;

    fn try_from(value: Value) -> Result<Self, Self::Error> {
        match value {
            Value::Object(object) => Ok(Self(object)),
            _ => Err("The body must be a JSON object."),
        }
    }
}

impl Page for OptionsPage {
    type Row = NodeOptions;

    fn into_parts(self) -> (Vec<Self::Row>, Pagination) {
        (
            vec![options_from_value(&Value::Object(self.0))],
            Pagination {
                cursor: None,
                has_more: false,
            },
        )
    }
}

/// An event for the node options read
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NodeOptionsEvent {
    /// Starts a read if there are no known options and no read is open or waits.
    Open,
    /// Starts a read if no read is open or waits.
    Refresh,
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
    /// The app went to the background.
    AppPaused,
    /// The app came back from the background.
    AppResumed { now_ms: u64 },
    /// Stops the read and keeps the known options.
    Closed,
}

/// The state of the node options
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NodeOptionsState {
    /// There are no known options and no read is open or waits.
    Idle,
    /// A read is open or waits, and there are no known options.
    Loading,
    /// The model has options from a response that it can use.
    Known,
    /// The model got a read error before it had options.
    Failed { text: String, failure: ReadFailure },
}

/// The options and state of the read
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NodeOptionsView {
    /// The options from the last response that the model could use.
    pub options: Option<NodeOptions>,
    /// The state of the node options.
    pub state: NodeOptionsState,
    /// A read is open or waits, also during a refresh.
    pub is_reading: bool,
}

/// Reads the options of one node (musicindex ADR 0125 R-API-4)
#[derive(Debug)]
pub struct NodeOptionsRead {
    url: String,
    options: Option<NodeOptions>,
    page: Option<PagedRequest>,
    requests: Requests,
}

impl NodeOptionsRead {
    /// Makes a model with no known options and no open read
    #[must_use]
    pub fn new(base_url: &str) -> Self {
        Self {
            url: node_options_url(base_url),
            options: None,
            page: None,
            requests: Requests::default(),
        }
    }

    /// Applies one event and gives the effects for the app
    pub fn update(&mut self, event: NodeOptionsEvent) -> Vec<ListEffect> {
        let mut effects = Vec::new();
        match event {
            NodeOptionsEvent::Open | NodeOptionsEvent::Refresh => {
                if self.is_reading() || (event == NodeOptionsEvent::Open && self.options.is_some())
                {
                    return effects;
                }
                self.page = Some(PagedRequest::new(true));
                self.requests.wake(true, &mut effects);
            }
            NodeOptionsEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            } => {
                let Some(page) = self.page.as_mut().filter(|page| page.sending(request)) else {
                    return effects;
                };
                if let Some(options) = self.requests.response::<OptionsPage>(
                    page,
                    Response {
                        status,
                        retry_after: retry_after.as_deref(),
                        body: &body,
                        now_ms,
                    },
                    ListFailure::Unavailable,
                    &mut effects,
                ) {
                    self.options = options.into_iter().next();
                }
            }
            NodeOptionsEvent::NetworkFailed { request } => {
                let Some(page) = self.page.as_mut().filter(|page| page.sending(request)) else {
                    return effects;
                };
                self.requests.network_failed(page, &mut effects);
            }
            NodeOptionsEvent::Clock { now_ms } => {
                self.requests.clock(now_ms, self.waiting(), &mut effects);
            }
            NodeOptionsEvent::AppPaused => self.requests.pause_app(),
            NodeOptionsEvent::AppResumed { now_ms } => {
                if let Some(page) = &mut self.page {
                    page.retry_transport();
                }
                self.requests.resume(now_ms, self.waiting(), &mut effects);
            }
            NodeOptionsEvent::Closed => self.page = None,
        }
        if let Some(page) = &mut self.page {
            self.requests.send(page, |_| self.url.clone(), &mut effects);
        }
        effects
    }

    fn waiting(&self) -> bool {
        self.page.as_ref().is_some_and(PagedRequest::waiting)
    }

    fn request_state(&self) -> RequestState {
        self.page
            .as_ref()
            .map_or(RequestState::Idle, |page| self.requests.state(page))
    }

    fn is_reading(&self) -> bool {
        matches!(
            self.request_state(),
            RequestState::Loading | RequestState::Paused { .. }
        )
    }

    /// Gives the options and state of the read
    #[must_use]
    pub fn view(&self, language: Language) -> NodeOptionsView {
        let state = if self.options.is_some() {
            NodeOptionsState::Known
        } else {
            match self.request_state() {
                RequestState::Idle => NodeOptionsState::Idle,
                RequestState::Loading | RequestState::Paused { .. } => NodeOptionsState::Loading,
                RequestState::Failed { failure } => NodeOptionsState::Failed {
                    text: failure.text(language),
                    failure: failure.cause(),
                },
            }
        };
        NodeOptionsView {
            options: self.options.clone(),
            state,
            is_reading: self.is_reading(),
        }
    }
}

/// Gives the strings of a JSON list, or `None` when the value is not a list of
/// strings.
fn strings(value: &Value) -> Option<Vec<&str>> {
    value.as_array()?.iter().map(Value::as_str).collect()
}

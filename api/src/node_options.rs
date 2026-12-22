//! Node options from the capabilities document (musicindex ADR 0125 R-API-1).
//!
//! The app sends the request from [`node_options_url`] and gives the status and
//! body to [`node_options`]. With no response, it gives status `0` and no bytes.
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
use musicindex_search::{plan::IndexEntity, saved_filter::ListRoute};
use serde_json::Value;

#[cfg(doc)]
use crate::generated::CapabilitiesResponse;
use crate::{SearchListOptions, url::url};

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
    let filter_fields = musicindex_search::saved_filter::FilterFields::from_capabilities(&value);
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

/// Gives the strings of a JSON list, or `None` when the value is not a list of
/// strings.
fn strings(value: &Value) -> Option<Vec<&str>> {
    value.as_array()?.iter().map(Value::as_str).collect()
}

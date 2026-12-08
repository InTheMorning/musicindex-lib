//! Node options from the capabilities document (musicindex ADR 0125 R-API-1).
//!
//! The app sends the request from [`node_options_url`] and gives the status and
//! body to [`node_options`]. With no response, it gives status `0` and no bytes.
//! A body that cannot parse as [`CapabilitiesResponse`] gives the default.
//!
//! # Examples
//!
//! ```
//! use musicindex_api::{NodeOptions, node_options, node_options_url};
//!
//! assert_eq!(node_options(0, &[]), NodeOptions::default());
//! assert_eq!(node_options_url("https://node.example/path"),
//!     "https://node.example/v1/node/capabilities");
//! ```
use crate::{SearchListOptions, generated::CapabilitiesResponse, url::url};

/// The options that a node supports
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct NodeOptions {
    /// The options of the lists.
    pub list: SearchListOptions,
    /// The node supports feed list link facts.
    pub link_facts: bool,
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
    let Ok(value) = serde_json::from_slice::<CapabilitiesResponse>(body) else {
        return NodeOptions::default();
    };
    let has = |name: &str| value.capabilities.iter().any(|value| value == name);
    NodeOptions {
        list: SearchListOptions {
            plan: musicindex_search::plan::PlanOptions {
                send_exclusions_only: has("search_exclusion_only"),
                search_medium: has("search_medium"),
                search_role_filter: has("search_role_filter"),
            },
            playlist_links: has("playlist_links"),
        },
        link_facts: value
            .include_params
            .get("feed_list")
            .is_some_and(|values| values.iter().any(|value| value == "link_facts")),
    }
}

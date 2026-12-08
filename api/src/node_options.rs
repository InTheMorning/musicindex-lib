//! Node options from the capabilities document (musicindex ADR 0125 R-API-1).
//!
//! The app sends the request from [`node_options_url`] and gives the status and
//! body to [`node_options`]. With no response, it gives status `0` and no bytes.
//! The function reads only `capabilities` and `include_params.feed_list`. A node
//! that does not have another field of [`CapabilitiesResponse`] still gives its
//! options. The default applies only when `capabilities` is not a list of
//! strings.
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
use serde_json::Value;

#[cfg(doc)]
use crate::generated::CapabilitiesResponse;
use crate::{SearchListOptions, url::url};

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
    let Ok(value) = serde_json::from_slice::<Value>(body) else {
        return NodeOptions::default();
    };
    let Some(capabilities) = strings(&value["capabilities"]) else {
        return NodeOptions::default();
    };
    let has = |name: &str| capabilities.contains(&name);
    NodeOptions {
        list: SearchListOptions {
            plan: musicindex_search::plan::PlanOptions {
                send_exclusions_only: has("search_exclusion_only"),
                search_medium: has("search_medium"),
                search_role_filter: has("search_role_filter"),
            },
            playlist_links: has("playlist_links"),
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

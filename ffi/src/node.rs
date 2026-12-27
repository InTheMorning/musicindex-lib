//! Exposes the node address and service list functions of musicindex ADR 0157.

use std::fmt;
use std::net::IpAddr;

use musicindex_node as node;

#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Error)]
pub enum NodeAddressError {
    Scheme,
    Form,
    NotPrivate,
}

impl From<node::AddressError> for NodeAddressError {
    fn from(error: node::AddressError) -> Self {
        match error {
            node::AddressError::Scheme => Self::Scheme,
            node::AddressError::Form => Self::Form,
            node::AddressError::NotPrivate => Self::NotPrivate,
        }
    }
}

impl fmt::Display for NodeAddressError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Scheme => f.write_str("Use the https or http scheme."),
            Self::Form => f.write_str("The base has an invalid form."),
            Self::NotPrivate => f.write_str("Use a private IP address with http."),
        }
    }
}

impl std::error::Error for NodeAddressError {}

#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum Service {
    Index,
    ImageCache,
    Lyrics,
    Relay,
    Push,
}

impl From<node::Service> for Service {
    fn from(service: node::Service) -> Self {
        match service {
            node::Service::Index => Self::Index,
            node::Service::ImageCache => Self::ImageCache,
            node::Service::Lyrics => Self::Lyrics,
            node::Service::Relay => Self::Relay,
            node::Service::Push => Self::Push,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct ServiceList {
    pub index: String,
    pub image_cache: Option<String>,
    pub lyrics: Option<String>,
    pub relay: Option<String>,
    pub push: Option<String>,
}

impl From<node::ServiceList> for ServiceList {
    fn from(list: node::ServiceList) -> Self {
        Self {
            index: list.index,
            image_cache: list.image_cache,
            lyrics: list.lyrics,
            relay: list.relay,
            push: list.push,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Error)]
pub enum ServiceListError {
    Json,
    Version,
    MissingIndex,
    Base {
        service: Service,
        error: NodeAddressError,
    },
}

impl From<node::ServiceListError> for ServiceListError {
    fn from(error: node::ServiceListError) -> Self {
        match error {
            node::ServiceListError::Json => Self::Json,
            node::ServiceListError::Version => Self::Version,
            node::ServiceListError::MissingIndex => Self::MissingIndex,
            node::ServiceListError::Base { service, error } => Self::Base {
                service: service.into(),
                error: error.into(),
            },
        }
    }
}

impl fmt::Display for ServiceListError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for ServiceListError {}

#[derive(Clone, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum ListResponse {
    Body { bytes: Vec<u8> },
    NotFound,
    Failed,
}

impl From<ListResponse> for node::ListResponse {
    fn from(response: ListResponse) -> Self {
        match response {
            ListResponse::Body { bytes } => Self::Body(bytes),
            ListResponse::NotFound => Self::NotFound,
            ListResponse::Failed => Self::Failed,
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq, uniffi::Record)]
pub struct Overrides {
    pub index: Option<String>,
    pub image_cache: Option<String>,
    pub lyrics: Option<String>,
    pub relay: Option<String>,
}

impl From<Overrides> for node::Overrides {
    fn from(overrides: Overrides) -> Self {
        Self {
            index: overrides.index,
            image_cache: overrides.image_cache,
            lyrics: overrides.lyrics,
            relay: overrides.relay,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct Services {
    pub index: String,
    pub image_cache: Option<String>,
    pub lyrics: Option<String>,
    pub relay: String,
    /// ADR 0172 R-PUSH-2 item 4 gives no override for this base.
    pub push: Option<String>,
}

impl From<node::Services> for Services {
    fn from(services: node::Services) -> Self {
        Self {
            index: services.index,
            image_cache: services.image_cache,
            lyrics: services.lyrics,
            relay: services.relay,
            push: services.push,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Error)]
pub enum ServicesError {
    Node {
        error: NodeAddressError,
    },
    Override {
        service: Service,
        error: NodeAddressError,
    },
    List {
        error: ServiceListError,
    },
    Request,
}

impl From<node::ServicesError> for ServicesError {
    fn from(error: node::ServicesError) -> Self {
        match error {
            node::ServicesError::Node(error) => Self::Node {
                error: error.into(),
            },
            node::ServicesError::Override { service, error } => Self::Override {
                service: service.into(),
                error: error.into(),
            },
            node::ServicesError::List(error) => Self::List {
                error: error.into(),
            },
            node::ServicesError::Request => Self::Request,
        }
    }
}

impl fmt::Display for ServicesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for ServicesError {}

/// Checks the node address and removes one slash at the end.
///
/// # Errors
///
/// Gives the error from the address check.
#[uniffi::export]
pub fn check_node_address(text: &str) -> Result<String, NodeAddressError> {
    node::check_base(text).map_err(Into::into)
}

/// Parses a service list and checks each base.
///
/// # Errors
///
/// Gives the error from the service list parser.
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI gives a byte array as an owned value"
)]
pub fn parse_service_list(bytes: Vec<u8>) -> Result<ServiceList, ServiceListError> {
    Ok(node::parse_service_list(&bytes)?.into())
}

/// Selects service bases for the client.
///
/// # Errors
///
/// Gives the error from the service selection function.
#[uniffi::export]
pub fn node_services(
    node: &str,
    response: ListResponse,
    overrides: Overrides,
) -> Result<Services, ServicesError> {
    Ok(node::node_services(node, &response.into(), &overrides.into())?.into())
}

/// Gives the address of the service list for a node.
///
/// # Errors
///
/// Gives the error from the address check.
#[uniffi::export]
pub fn service_list_url(node: &str) -> Result<String, NodeAddressError> {
    node::service_list_url(node).map_err(Into::into)
}

/// Checks the text for an IP address in a private range.
#[uniffi::export]
#[must_use]
pub fn is_private_address(text: &str) -> bool {
    text.parse::<IpAddr>().is_ok_and(node::is_private_address)
}

/// Gives the default node address.
#[uniffi::export]
#[must_use]
pub fn default_node() -> String {
    node::DEFAULT_NODE.to_owned()
}

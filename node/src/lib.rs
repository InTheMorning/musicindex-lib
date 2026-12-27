//! Checks node addresses and selects service bases (musicindex ADR 0157).

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use serde_json::Value;

/// The default node address.
pub const DEFAULT_NODE: &str = "https://musicindex.org";

/// The cause of an address that fails the check (R-NODE-1 items 3 to 5).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AddressError {
    /// The text does not start with `https://` or `http://`.
    Scheme,
    /// The text has a query, a fragment, a space, a user name, a bad host or a bad port.
    Form,
    /// The scheme is `http` and the host is not a private IP address.
    NotPrivate,
}

/// Tests if an IP address belongs to a private range of ADR 0157.
#[must_use]
pub fn is_private_address(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => ip.is_private() || ip.is_loopback(),
        IpAddr::V6(ip) => ip.segments()[0] & 0xfe00 == 0xfc00 || ip.is_loopback(),
    }
}

/// Checks the base text and removes one slash at the end.
///
/// # Errors
///
/// Gives an error for an invalid scheme, an invalid base or a nonprivate HTTP host.
pub fn check_base(text: &str) -> Result<String, AddressError> {
    let (authority_and_path, http) = if let Some(rest) = text.strip_prefix("https://") {
        (rest, false)
    } else if let Some(rest) = text.strip_prefix("http://") {
        (rest, true)
    } else {
        return Err(AddressError::Scheme);
    };
    if text
        .bytes()
        .any(|byte| matches!(byte, 0..=b' ' | 0x7f | b'?' | b'#'))
    {
        return Err(AddressError::Form);
    }
    let authority = authority_and_path
        .split_once('/')
        .map_or(authority_and_path, |(head, _)| head);
    if authority.contains(['@', '\\']) {
        return Err(AddressError::Form);
    }
    let (ip, port) = if let Some(bracketed) = authority.strip_prefix('[') {
        let (host, suffix) = bracketed.split_once(']').ok_or(AddressError::Form)?;
        let ip = host.parse::<Ipv6Addr>().map_err(|_| AddressError::Form)?;
        let port = if suffix.is_empty() {
            None
        } else {
            Some(suffix.strip_prefix(':').ok_or(AddressError::Form)?)
        };
        (Some(IpAddr::V6(ip)), port)
    } else {
        let (host, port) = authority
            .split_once(':')
            .map_or((authority, None), |(host, port)| (host, Some(port)));
        // A host name has letters, digits, `-`, `.` and `_`, or a character
        // that is not ASCII (an international name).
        if host.is_empty()
            || !host
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '_') || !c.is_ascii())
        {
            return Err(AddressError::Form);
        }
        (host.parse::<Ipv4Addr>().ok().map(IpAddr::V4), port)
    };
    if let Some(port) = port
        && (!port.bytes().all(|byte| byte.is_ascii_digit())
            || port.len() > 5
            || !port.parse::<u16>().is_ok_and(|value| value > 0))
    {
        return Err(AddressError::Form);
    }
    if http && !ip.is_some_and(is_private_address) {
        return Err(AddressError::NotPrivate);
    }
    Ok(text.strip_suffix('/').unwrap_or(text).to_owned())
}

/// Gives the address of the service list for a node.
///
/// # Errors
///
/// Gives the address error if the node address fails the check.
pub fn service_list_url(node: &str) -> Result<String, AddressError> {
    Ok(format!("{}/.well-known/musicindex.json", check_base(node)?))
}

/// A service of a node (R-NODE-2 item 2).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Service {
    Index,
    ImageCache,
    Lyrics,
    Relay,
    Push,
}

/// The checked bases of a service list (R-NODE-2).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ServiceList {
    pub index: String,
    pub image_cache: Option<String>,
    pub lyrics: Option<String>,
    pub relay: Option<String>,
    pub push: Option<String>,
}

/// The cause of a bad service list (R-NODE-2 item 5).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ServiceListError {
    Json,
    Version,
    MissingIndex,
    Base {
        service: Service,
        error: AddressError,
    },
}

/// Parses a version 1 service list and checks each base.
///
/// # Errors
///
/// Gives an error for invalid JSON, a different version, a missing index or an invalid base.
pub fn parse_service_list(bytes: &[u8]) -> Result<ServiceList, ServiceListError> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| ServiceListError::Json)?;
    let object = value.as_object().ok_or(ServiceListError::Json)?;
    if object.get("version").and_then(Value::as_u64) != Some(1) {
        return Err(ServiceListError::Version);
    }
    let base = |key, service| {
        object
            .get(key)
            .filter(|value| !value.is_null())
            .map(|value| {
                value
                    .as_str()
                    .ok_or(AddressError::Form)
                    .and_then(check_base)
                    .map_err(|error| ServiceListError::Base { service, error })
            })
            .transpose()
    };
    Ok(ServiceList {
        index: base("index", Service::Index)?.ok_or(ServiceListError::MissingIndex)?,
        image_cache: base("image_cache", Service::ImageCache)?,
        lyrics: base("lyrics", Service::Lyrics)?,
        relay: base("relay", Service::Relay)?,
        push: base("push", Service::Push)?,
    })
}

/// The result of the request for the service list. `Body` is a 200 answer, `NotFound` is a 404 answer
/// and `Failed` is each other result.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ListResponse {
    Body(Vec<u8>),
    NotFound,
    Failed,
}

/// The override of each service (R-NODE-4). An empty override is no override.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Overrides {
    pub index: Option<String>,
    pub image_cache: Option<String>,
    pub lyrics: Option<String>,
    pub relay: Option<String>,
}

/// The bases that a client uses.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Services {
    pub index: String,
    pub image_cache: Option<String>,
    pub lyrics: Option<String>,
    pub relay: String,
    /// ADR 0172 R-PUSH-2 item 4 gives no override for this base.
    pub push: Option<String>,
}

/// The cause when the function gives no bases. With `Request`, the app keeps its last good bases.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ServicesError {
    Node(AddressError),
    Override {
        service: Service,
        error: AddressError,
    },
    List(ServiceListError),
    Request,
}

/// Selects service bases from the node, the list response and the overrides.
///
/// # Errors
///
/// Gives the first error from the node address, the overrides or the list response.
pub fn node_services(
    node: &str,
    response: &ListResponse,
    overrides: &Overrides,
) -> Result<Services, ServicesError> {
    let node = check_base(node).map_err(ServicesError::Node)?;
    let check_override = |base: Option<&str>, service| {
        base.filter(|text| !text.bytes().all(|byte| byte == b' '))
            .map(check_base)
            .transpose()
            .map_err(|error| ServicesError::Override { service, error })
    };
    let index = check_override(overrides.index.as_deref(), Service::Index)?;
    let image_cache = check_override(overrides.image_cache.as_deref(), Service::ImageCache)?;
    let lyrics = check_override(overrides.lyrics.as_deref(), Service::Lyrics)?;
    let relay = check_override(overrides.relay.as_deref(), Service::Relay)?;
    let list = match response {
        ListResponse::Body(bytes) => parse_service_list(bytes).map_err(ServicesError::List)?,
        ListResponse::NotFound => ServiceList {
            index: node,
            image_cache: None,
            lyrics: None,
            relay: None,
            push: None,
        },
        ListResponse::Failed => return Err(ServicesError::Request),
    };
    let index = index.unwrap_or(list.index);
    let relay = relay.or(list.relay).unwrap_or_else(|| index.clone());
    Ok(Services {
        index,
        image_cache: image_cache.or(list.image_cache),
        lyrics: lyrics.or(list.lyrics),
        relay,
        push: list.push,
    })
}

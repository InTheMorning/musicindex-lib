//! The guarded fetch of the feature `fetch`.

use std::time::{Duration, Instant};

use reqwest::header::{self, HeaderMap, HeaderName};
use url::Url;

use crate::{AddressRule, CheckedHost, GuardError, Target, checked, target_of};

/// The conditions and time limit for one request
#[derive(Clone, Debug, Default)]
pub struct HopRequest {
    /// The value to send in `If-None-Match`.
    pub if_none_match: Option<String>,
    /// The value to send in `If-Modified-Since`.
    pub if_modified_since: Option<String>,
    /// The caller's time limit, subject to the configured hop limit.
    pub timeout: Option<Duration>,
}

/// The response of one guarded request
#[derive(Debug)]
pub struct Hop {
    /// The URL of the request.
    pub url: Url,
    /// The HTTP status code.
    pub status: u16,
    /// The response body. This is empty for a 3xx status, and for an error status
    /// whose body the guard could not read in full.
    pub body: Vec<u8>,
    /// The text of the `ETag` header.
    pub etag: Option<String>,
    /// The text of the `Last-Modified` header.
    pub last_modified: Option<String>,
    /// The text of the `Retry-After` header.
    pub retry_after: Option<String>,
    /// The URL from the `Location` header of a 3xx status, resolved against the
    /// request URL. A different status gives `None`.
    pub location: Option<Url>,
}

/// A fetch that examines each hop of a redirect chain and pins the connection
/// of each hop to the addresses that it examined.
///
/// Production code uses [`GuardedFetch::new`] and the setters for the limits.
/// The address rule is always the public rule of [`crate::is_public_ip`],
/// except with `accept_address_for_tests` of the feature `test-support`.
#[derive(Clone, Debug)]
pub struct GuardedFetch {
    user_agent: String,
    max_redirects: usize,
    hop_timeout: Duration,
    chain_timeout: Duration,
    max_body_bytes: usize,
    rule: AddressRule,
}

impl GuardedFetch {
    /// The default number of redirects.
    pub const DEFAULT_MAX_REDIRECTS: usize = 3;
    /// The default time limit of each hop.
    pub const DEFAULT_HOP_TIMEOUT: Duration = Duration::from_secs(10);
    /// The default time limit of the full redirect chain.
    pub const DEFAULT_CHAIN_TIMEOUT: Duration = Duration::from_secs(30);
    /// The default limit of the body.
    pub const DEFAULT_MAX_BODY_BYTES: usize = 5 * 1024 * 1024;

    /// A fetch with the default limits and the public address rule.
    #[must_use]
    pub fn new(user_agent: impl Into<String>) -> Self {
        Self {
            user_agent: user_agent.into(),
            max_redirects: Self::DEFAULT_MAX_REDIRECTS,
            hop_timeout: Self::DEFAULT_HOP_TIMEOUT,
            chain_timeout: Self::DEFAULT_CHAIN_TIMEOUT,
            max_body_bytes: Self::DEFAULT_MAX_BODY_BYTES,
            rule: AddressRule::Public,
        }
    }

    /// Sets the maximum number of redirects. With 0, a redirect is an error.
    #[must_use]
    pub fn with_max_redirects(mut self, max_redirects: usize) -> Self {
        self.max_redirects = max_redirects;
        self
    }

    /// Sets the time limit of each hop and of the full chain. The limit of a
    /// hop includes the DNS lookup of the hop.
    #[must_use]
    pub fn with_timeouts(mut self, hop: Duration, chain: Duration) -> Self {
        self.hop_timeout = hop;
        self.chain_timeout = chain;
        self
    }

    /// Sets the maximum size of the body in bytes.
    #[must_use]
    pub fn with_max_body_bytes(mut self, max_body_bytes: usize) -> Self {
        self.max_body_bytes = max_body_bytes;
        self
    }

    /// Also accepts the one socket address `addr`, for a test server on the
    /// loopback address. The address and the port must agree.
    ///
    /// Only a test uses this. Production code uses the default rule. Do not
    /// set this from configuration or from an environment variable. The
    /// method exists only with the feature `test-support`, which only a
    /// dev-dependency turns on, and only in a build with debug assertions. A
    /// release build with `--all-features` does not have it.
    #[cfg(all(feature = "test-support", debug_assertions))]
    #[must_use]
    pub fn accept_address_for_tests(mut self, addr: std::net::SocketAddr) -> Self {
        self.rule = AddressRule::PublicOrTestAddress(addr);
        self
    }

    /// Fetches `url` and gives the bytes of the body.
    ///
    /// The fetch examines the URL of each hop with the checks of
    /// [`crate::check_url`], and connects only to the addresses that it
    /// examined. It follows a relative or an absolute `Location`.
    ///
    /// # Errors
    ///
    /// The [`GuardError`] of the first check or request that fails.
    pub async fn fetch(&self, url: &Url) -> Result<Vec<u8>, GuardError> {
        let deadline = Instant::now().checked_add(self.chain_timeout);
        let mut current = url.clone();
        let mut redirects_followed = 0;
        loop {
            let request = HopRequest {
                timeout: deadline.map(|end| end.saturating_duration_since(Instant::now())),
                ..HopRequest::default()
            };
            let hop = self
                .perform_hop(&current, &request, Some(redirects_followed))
                .await?;
            let Some(location) = hop.location else {
                return Ok(hop.body);
            };
            current = location;
            redirects_followed += 1;
        }
    }

    /// Sends one guarded request and returns its response
    ///
    /// The guard checks the request URL and pins the connection to the checked addresses.
    /// The caller can send a new request to the returned location.
    ///
    /// # Errors
    ///
    /// Returns an error if a check fails, the request fails, or a limit is exceeded.
    /// Returns [`GuardError::BadLocation`] if a redirect contains an invalid location.
    /// An error status (4xx or 5xx) whose body fails or exceeds the limit is not an
    /// error. The hop then has the status, the headers and an empty body.
    pub async fn hop(&self, url: &Url, request: &HopRequest) -> Result<Hop, GuardError> {
        self.perform_hop(url, request, None).await
    }

    async fn perform_hop(
        &self,
        url: &Url,
        request: &HopRequest,
        redirects_followed: Option<usize>,
    ) -> Result<Hop, GuardError> {
        let hop_limit = request
            .timeout
            .map_or(self.hop_timeout, |limit| limit.min(self.hop_timeout));
        if hop_limit.is_zero() {
            return Err(GuardError::Timeout);
        }
        let hop_end = Instant::now().checked_add(hop_limit);
        let pinned = tokio::time::timeout(hop_limit, self.check(url))
            .await
            .map_err(|_| GuardError::Timeout)??;
        let client = self.client(&pinned)?;
        let request_limit = hop_end.map_or(hop_limit, |end| {
            end.saturating_duration_since(Instant::now())
        });
        if request_limit.is_zero() {
            return Err(GuardError::Timeout);
        }
        let mut get = client.get(url.as_str()).timeout(request_limit);
        if let Some(value) = &request.if_none_match {
            get = get.header(header::IF_NONE_MATCH, value.as_str());
        }
        if let Some(value) = &request.if_modified_since {
            get = get.header(header::IF_MODIFIED_SINCE, value.as_str());
        }
        let mut response = get.send().await.map_err(request_error)?;
        let status = response.status();
        let is_redirect = status.is_redirection();
        if let Some(redirects_followed) = redirects_followed {
            if !is_redirect && !status.is_success() {
                return Err(GuardError::Status(status.as_u16()));
            }
            if is_redirect && redirects_followed == self.max_redirects {
                return Err(GuardError::TooManyRedirects(self.max_redirects));
            }
        }
        let headers = response.headers();
        let location = if is_redirect {
            response_location(url, headers)?
        } else {
            None
        };
        if redirects_followed.is_some() && is_redirect && location.is_none() {
            return Err(GuardError::BadLocation("no Location header".to_owned()));
        }
        let mut hop = Hop {
            url: url.clone(),
            status: status.as_u16(),
            body: Vec::new(),
            etag: header_text(headers, header::ETAG),
            last_modified: header_text(headers, header::LAST_MODIFIED),
            retry_after: header_text(headers, header::RETRY_AFTER),
            location,
        };
        if !is_redirect {
            match self.read_body(&mut response).await {
                Ok(body) => hop.body = body,
                Err(error) if status.is_success() => return Err(error),
                // The caller must see a 429 or a 503 also when its body is not
                // complete.
                Err(_) => {}
            }
        }
        Ok(hop)
    }

    async fn read_body(&self, response: &mut reqwest::Response) -> Result<Vec<u8>, GuardError> {
        if response
            .content_length()
            .is_some_and(|length| length > self.max_body_bytes as u64)
        {
            return Err(GuardError::TooLarge(self.max_body_bytes));
        }
        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(request_error)? {
            if chunk.len() > self.max_body_bytes - body.len() {
                return Err(GuardError::TooLarge(self.max_body_bytes));
            }
            body.extend_from_slice(&chunk);
        }
        Ok(body)
    }

    /// The checks of [`crate::check_url`] with the rule of this fetch, and an
    /// async DNS lookup.
    async fn check(&self, url: &Url) -> Result<CheckedHost, GuardError> {
        match target_of(url)? {
            Target::Ip(host, addr) => checked(host, vec![addr], self.rule),
            Target::Domain(host, port) => {
                let addrs = tokio::net::lookup_host((host.as_str(), port))
                    .await
                    .map_err(|error| GuardError::Dns(format!("{host}: {error}")))?
                    .collect();
                checked(host, addrs, self.rule)
            }
        }
    }

    /// A client for one hop: no redirect, no proxy, and the DNS of the host
    /// pinned to the checked addresses. A proxy does its own DNS lookup, so the
    /// client ignores a proxy of the environment.
    fn client(&self, pinned: &CheckedHost) -> Result<reqwest::Client, GuardError> {
        reqwest::Client::builder()
            .user_agent(self.user_agent.as_str())
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .resolve_to_addrs(&pinned.host, &pinned.addrs)
            .build()
            .map_err(request_error)
    }
}

fn response_location(url: &Url, headers: &HeaderMap) -> Result<Option<Url>, GuardError> {
    headers
        .get(header::LOCATION)
        .map(|value| {
            // A server can send a path with raw UTF-8 characters. `Url::join`
            // encodes them.
            let location = std::str::from_utf8(value.as_bytes())
                .map_err(|error| GuardError::BadLocation(error.to_string()))?;
            url.join(location)
                .map_err(|error| GuardError::BadLocation(error.to_string()))
        })
        .transpose()
}

fn header_text(headers: &HeaderMap, name: HeaderName) -> Option<String> {
    let value = headers.get(name)?.to_str().ok()?;
    (!value.contains('\t')).then(|| value.to_owned())
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "map_err passes the error by value"
)]
fn request_error(error: reqwest::Error) -> GuardError {
    if error.is_timeout() {
        GuardError::Timeout
    } else {
        GuardError::Request(error.to_string())
    }
}

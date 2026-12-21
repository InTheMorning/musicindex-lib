//! Blocking requests through the shared fetch guard.

use std::sync::Arc;

#[cfg(feature = "feed")]
use musicindex_fetch::{FeedError, FetchDocument, HostThrottled};
use musicindex_fetch_guard::{GuardError, GuardedFetch};
use tokio::runtime::{Builder, Runtime};
use url::Url;

/// Makes the User-Agent for a Music Index runner
pub fn user_agent(name: &str, version: &str) -> String {
    format!("{name}/{version} (+https://musicindex.org)")
}

/// The adapter for blocking HTTP calls
#[derive(Clone, Debug)]
pub struct GuardAdapter {
    guard: GuardedFetch,
    runtime: Arc<Runtime>,
}

impl GuardAdapter {
    /// Makes the shared guarded fetch and its current-thread runtime
    ///
    /// # Errors
    /// Returns an error when the runtime cannot start.
    pub fn new(user_agent: &str, max_body_bytes: usize) -> std::io::Result<Self> {
        Ok(Self {
            guard: GuardedFetch::new(user_agent).with_max_body_bytes(max_body_bytes),
            runtime: Arc::new(Builder::new_current_thread().enable_all().build()?),
        })
    }

    /// Fetches a URL with the shared guard
    ///
    /// # Errors
    /// Returns the guard error when a check or fetch fails.
    ///
    /// # Panics
    /// Panics if a call runs in an asynchronous Tokio context.
    pub fn request(&self, url: &Url) -> Result<Vec<u8>, GuardError> {
        self.runtime.block_on(self.guard.fetch(url))
    }
}

#[cfg(feature = "feed")]
impl FetchDocument for GuardAdapter {
    fn fetch(&mut self, url: &str) -> Result<Vec<u8>, FeedError> {
        let parsed = Url::parse(url).map_err(|_| FeedError::BadUrl { url: url.into() })?;
        self.request(&parsed).map_err(|error| match error {
            GuardError::Status(429) => FeedError::Throttled(HostThrottled {
                host: parsed.host_str().unwrap_or_default().to_ascii_lowercase(),
                retry_after: None,
            }),
            GuardError::Status(status) => FeedError::Status {
                url: url.into(),
                status,
            },
            error => FeedError::Transport {
                url: url.into(),
                message: error.to_string(),
            },
        })
    }
}

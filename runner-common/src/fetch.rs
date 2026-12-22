//! Blocking requests through the shared fetch guard.

use std::sync::Arc;

#[cfg(feature = "feed")]
use musicindex_fetch::{FeedError, FetchDocument, FetchHop, HostThrottled, parse_retry_after};
#[cfg(feature = "feed")]
use musicindex_fetch_guard::HopRequest;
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

    fn fetch_hop(&mut self, url: &str) -> Result<FetchHop, FeedError> {
        let parsed = Url::parse(url).map_err(|_| FeedError::BadUrl { url: url.into() })?;
        let guard = self.guard.clone().with_timeouts(
            std::time::Duration::from_secs(30),
            GuardedFetch::DEFAULT_CHAIN_TIMEOUT,
        );
        let hop = self
            .runtime
            .block_on(guard.hop(&parsed, &HopRequest::default()))
            .map_err(|error| FeedError::Transport {
                url: url.into(),
                message: error.to_string(),
            })?;
        match (hop.status, hop.location) {
            (200..=299, _) => Ok(FetchHop::Body(hop.body)),
            (301 | 302 | 303 | 307 | 308, Some(location)) => {
                Ok(FetchHop::Redirect(location.into()))
            }
            (429, _) => Err(FeedError::Throttled(HostThrottled {
                host: parsed.host_str().unwrap_or_default().to_ascii_lowercase(),
                retry_after: hop.retry_after.as_deref().and_then(parse_retry_after),
            })),
            (status, _) => Err(FeedError::Status {
                url: url.into(),
                status,
            }),
        }
    }
}

#[cfg(all(test, feature = "feed", debug_assertions))]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::time::Duration;

    use super::*;

    #[test]
    fn guarded_hops_give_the_redirect_and_retry_after() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            for (path, response) in [
                ("/start", "302 Found\r\nLocation: /limited"),
                ("/limited", "429 Too Many Requests\r\nRetry-After: 12"),
            ] {
                let (mut stream, _) = listener.accept().unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut reader = BufReader::new(&stream);
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                assert!(line.starts_with(&format!("GET {path} ")));
                loop {
                    line.clear();
                    if reader.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
                        break;
                    }
                }
                write!(
                    stream,
                    "HTTP/1.1 {response}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                )
                .unwrap();
            }
        });
        let mut adapter = GuardAdapter::new("test", 1_024).unwrap();
        adapter.guard = adapter.guard.accept_address_for_tests(address);
        let start = format!("http://{address}/start");
        let limited = format!("http://{address}/limited");
        assert_eq!(
            adapter.fetch_hop(&start).unwrap(),
            FetchHop::Redirect(limited.clone())
        );
        assert!(matches!(
            adapter.fetch_hop(&limited),
            Err(FeedError::Throttled(error))
                if error.host == "127.0.0.1"
                    && error.retry_after == Some(Duration::from_secs(12))
        ));
        server.join().unwrap();
    }
}

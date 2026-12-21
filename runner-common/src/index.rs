//! Sequential JSON requests to the Music Index API.

use std::{fmt, thread, time::Duration};

use musicindex_fetch_guard::GuardError;
use serde::{Deserialize, de::DeserializeOwned};
use url::Url;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IndexErrorKind {
    Throttled,
    Failed,
}

/// An error during an index read or run
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexError {
    kind: IndexErrorKind,
    message: String,
}

impl IndexError {
    /// Makes an index error with the specified message
    ///
    /// Use this function for errors other than HTTP 429.
    pub fn failed(message: impl Into<String>) -> Self {
        Self {
            kind: IndexErrorKind::Failed,
            message: message.into(),
        }
    }

    /// Checks for HTTP 429
    pub fn is_throttled(&self) -> bool {
        self.kind == IndexErrorKind::Throttled
    }
}

impl fmt::Display for IndexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for IndexError {}

/// Reads index responses with a pause after each fetch
#[derive(Debug)]
pub struct IndexReader<F> {
    base: Url,
    fetch: F,
    pause: Duration,
    retry_pause: Duration,
}

impl<F: FnMut(&Url) -> Result<Vec<u8>, GuardError>> IndexReader<F> {
    /// Makes a reader with a 30-second retry pause
    pub fn new(base: Url, fetch: F, pause: Duration) -> Self {
        Self {
            base,
            fetch,
            pause,
            retry_pause: Duration::from_secs(30),
        }
    }

    /// Sets the pause after each fetch and the pause before a retry
    pub fn with_pauses(mut self, pause: Duration, retry_pause: Duration) -> Self {
        self.pause = pause;
        self.retry_pause = retry_pause;
        self
    }

    /// Reads the `data` field of an index response
    ///
    /// Returns `None` for HTTP 404.
    ///
    /// # Errors
    /// Returns an error if the URL cannot hold a path, the fetch fails, or the JSON is invalid.
    pub fn get<T: DeserializeOwned>(
        &mut self,
        segments: &[&str],
        query: &[(&str, &str)],
    ) -> Result<Option<T>, IndexError> {
        #[derive(Deserialize)]
        struct Response<T> {
            data: T,
        }
        self.get_raw::<Response<T>>(segments, query)
            .map(|response| response.map(|response| response.data))
    }

    /// Reads the complete JSON response from the index
    ///
    /// Returns `None` for HTTP 404.
    ///
    /// # Errors
    /// Returns an error if the URL cannot hold a path, the fetch fails, or the JSON is invalid.
    pub fn get_raw<T: DeserializeOwned>(
        &mut self,
        segments: &[&str],
        query: &[(&str, &str)],
    ) -> Result<Option<T>, IndexError> {
        let mut url = self.base.clone();
        url.path_segments_mut()
            .map_err(|()| IndexError::failed("The API URL cannot hold a path."))?
            .pop_if_empty()
            .extend(segments);
        url.set_query(None);
        if !query.is_empty() {
            url.query_pairs_mut().extend_pairs(query);
        }
        url.set_fragment(None);

        let mut result = self.request(&url);
        if matches!(result, Err(GuardError::Timeout))
            || matches!(result, Err(GuardError::Status(status)) if status >= 500)
        {
            thread::sleep(self.retry_pause);
            result = self.request(&url);
        }
        match result {
            Ok(body) => serde_json::from_slice(&body)
                .map(Some)
                .map_err(|_| IndexError::failed("The index returned invalid JSON.")),
            Err(GuardError::Status(404)) => Ok(None),
            Err(error) => Err(IndexError {
                kind: if matches!(error, GuardError::Status(429)) {
                    IndexErrorKind::Throttled
                } else {
                    IndexErrorKind::Failed
                },
                message: format!("The index request failed: {error}"),
            }),
        }
    }

    fn request(&mut self, url: &Url) -> Result<Vec<u8>, GuardError> {
        let result = (self.fetch)(url);
        thread::sleep(self.pause);
        result
    }
}

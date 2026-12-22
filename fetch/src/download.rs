//! The download of one enclosure (musicindex ADR 0092 R-STATION-1 item 4).

use std::fmt::{self, Write as _};
use std::fs;
use std::io::{self, Read, Write};
use std::ops::ControlFlow;
use std::path::Path;
use std::time::Duration;

use reqwest::blocking::Client;
use sha2::{Digest, Sha256};

/// The default enclosure file limit: 1 GiB.
pub const DEFAULT_MAX_ENCLOSURE_BYTES: u64 = 1024 * 1024 * 1024;

/// The address rule and byte limit of an enclosure client
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnclosureConfig {
    /// The `User-Agent` header.
    pub user_agent: String,
    /// Permits internal addresses at each hop. The default is `false`.
    pub internal_addresses: bool,
    /// The file limit in bytes. The default is [`DEFAULT_MAX_ENCLOSURE_BYTES`].
    pub max_bytes: u64,
}

impl EnclosureConfig {
    /// Makes settings with public addresses and the default enclosure limit
    #[must_use]
    pub fn new(user_agent: impl Into<String>) -> Self {
        Self {
            user_agent: user_agent.into(),
            internal_addresses: false,
            max_bytes: DEFAULT_MAX_ENCLOSURE_BYTES,
        }
    }
}

/// A download client with an address rule and a byte limit
///
/// Each hop requires public addresses unless the configuration permits internal addresses.
/// The byte limit defaults to 1 GiB.
#[derive(Clone, Debug)]
pub struct EnclosureClient {
    client: Client,
    internal_addresses: bool,
    max_bytes: u64,
}
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// The result of a good download.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Download {
    /// The SHA-256 hash of the file, as 64 lowercase hexadecimal characters.
    pub sha256: String,
    /// The size of the file in bytes.
    pub bytes: u64,
}

/// The progress of a download.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    /// The number of body bytes in the temporary file.
    pub received: u64,
    /// The `Content-Length` of the answer, or `None` when the server sent none.
    pub length: Option<u64>,
}

/// The error of a download. The path has no new file.
#[derive(Debug)]
#[non_exhaustive]
pub enum DownloadError {
    /// The address guard refused the URL or a redirect.
    Blocked {
        /// The requested URL.
        url: String,
        /// The cause text of the shared address guard.
        reason: String,
    },
    /// The file is larger than the configured limit.
    TooLarge {
        /// The requested URL.
        url: String,
        /// The file limit in bytes.
        max_bytes: u64,
    },
    /// The URL is not an HTTP or HTTPS URL.
    BadUrl(String),
    /// The answer had an HTTP error status.
    Status {
        /// The URL.
        url: String,
        /// The HTTP status code.
        status: u16,
    },
    /// The request or the read of the body failed.
    Transport(reqwest::Error),
    /// The write of the temporary file or its move to the path failed.
    Io(io::Error),
    /// The observer of [`download_enclosure_observed`] stopped the download.
    Stopped,
}

impl fmt::Display for DownloadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Blocked { url, reason } => write!(f, "GET {url}: {reason}"),
            Self::TooLarge { url, max_bytes } => {
                write!(f, "{url} exceeds the limit of {max_bytes} bytes")
            }
            Self::BadUrl(url) => write!(f, "{url} is not an HTTP or HTTPS URL"),
            Self::Status { url, status } => write!(f, "{url} gave HTTP {status}"),
            Self::Transport(error) => write!(f, "download failed: {error}"),
            Self::Io(error) => write!(f, "download write failed: {error}"),
            Self::Stopped => write!(f, "download stopped"),
        }
    }
}

impl std::error::Error for DownloadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Transport(error) => Some(error),
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for DownloadError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// Downloads `url` to `path` with the client of [`enclosure_client`].
/// [`download_enclosure_with`] gives the steps.
/// Each hop requires public addresses. The file limit is [`DEFAULT_MAX_ENCLOSURE_BYTES`].
///
/// # Errors
///
/// Gives [`DownloadError`] when the client cannot be made or the download
/// fails.
pub fn download_enclosure(
    url: &str,
    path: &Path,
    user_agent: &str,
) -> Result<Download, DownloadError> {
    download_enclosure_with(&enclosure_client(user_agent)?, url, path)
}

/// Makes the download client of this crate
///
/// The client has a connect timeout of 10 seconds, a read timeout of 15
/// seconds, a maximum of 10 HTTP or HTTPS redirects, and no decode of a
/// compressed body. Give it to [`download_enclosure_observed`].
///
/// Each hop requires public addresses. The file limit is [`DEFAULT_MAX_ENCLOSURE_BYTES`].
///
/// # Errors
///
/// Gives [`DownloadError::Transport`] when the client cannot be made.
pub fn enclosure_client(user_agent: &str) -> Result<EnclosureClient, DownloadError> {
    enclosure_client_with(&EnclosureConfig::new(user_agent))
}

/// Makes a download client with the configured address rule and byte limit
///
/// Each hop requires public addresses unless `internal_addresses` is true.
/// The file limit is `max_bytes`. The client does not decode compressed bodies.
///
/// # Errors
///
/// Gives [`DownloadError::Transport`] when the client cannot be made.
pub fn enclosure_client_with(config: &EnclosureConfig) -> Result<EnclosureClient, DownloadError> {
    let client = crate::client::client_builder(config.internal_addresses)
        .user_agent(&config.user_agent)
        .connect_timeout(CONNECT_TIMEOUT)
        // A download uses the limit of a player that gets no audio (musicindex
        // ADR 0150 R-SOURCEORDER-2 items 2 and 5). The limit applies to the
        // wait for the answer and to each read of the body.
        .timeout(Duration::from_secs(u64::from(
            musicindex_feed::NO_AUDIO_SECONDS,
        )))
        // The file keeps the bytes of the answer, so the hash is the hash of
        // those bytes. The client asks for no compression and does not
        // decode a body.
        .no_brotli()
        .no_deflate()
        .no_gzip()
        .build()
        .map_err(DownloadError::Transport)?;
    Ok(EnclosureClient {
        client,
        internal_addresses: config.internal_addresses,
        max_bytes: config.max_bytes,
    })
}

/// Downloads `url` to `path` with `client` (musicindex ADR 0092 R-STATION-1
/// item 4).
///
/// The function makes the folder of `path`, writes the body to a temporary
/// file in that folder and computes the SHA-256 hash of the bytes. After the
/// full body is written, it moves the temporary file to `path`, and replaces
/// a file at `path`. When a step fails, it removes the temporary file, so
/// the download leaves no file at `path`. A file that was at `path` before
/// the call stays.
///
/// Each hop uses the address rule of `client`. Its byte limit applies to the file.
///
/// # Errors
///
/// Gives [`DownloadError`] for a URL that is not HTTP or HTTPS, an HTTP error
/// status, a failed request or read, or a failed write.
pub fn download_enclosure_with(
    client: &EnclosureClient,
    url: &str,
    path: &Path,
) -> Result<Download, DownloadError> {
    download_enclosure_observed(client, url, path, &mut |_| ControlFlow::Continue(()))
}

/// Downloads `url` to `path` with `client`, and gives the progress to
/// `observe` (musicindex ADR 0126 R-LIBRARY-2)
///
/// The steps are the steps of [`download_enclosure_with`]. The function calls
/// `observe` one time with `received` 0 before the first read, and again
/// after each write to the temporary file. When `observe` gives
/// [`ControlFlow::Break`], the function stops the read, removes the temporary
/// file and gives [`DownloadError::Stopped`]. A file that was at `path` before
/// the call stays.
///
/// # Examples
///
/// ```no_run
/// use std::ops::ControlFlow;
/// use std::path::Path;
/// use musicindex_fetch::{download_enclosure_observed, enclosure_client};
///
/// let client = enclosure_client("example")?;
/// let download = download_enclosure_observed(
///     &client,
///     "https://example.com/a.mp3",
///     Path::new("a.mp3"),
///     &mut |progress| {
///         println!("{} of {:?}", progress.received, progress.length);
///         ControlFlow::Continue(())
///     },
/// )?;
/// # Ok::<(), musicindex_fetch::DownloadError>(())
/// ```
///
/// Each hop uses the address rule of `client`. Its byte limit applies to the file.
///
/// # Errors
///
/// Gives [`DownloadError`] for a URL that is not HTTP or HTTPS, an HTTP error
/// status, a failed request or read, a failed write, or a stop.
pub fn download_enclosure_observed(
    client: &EnclosureClient,
    url: &str,
    path: &Path,
    observe: &mut dyn FnMut(Progress) -> ControlFlow<()>,
) -> Result<Download, DownloadError> {
    let parsed = reqwest::Url::parse(url).map_err(|_| DownloadError::BadUrl(url.to_owned()))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(DownloadError::BadUrl(url.to_owned()));
    }
    crate::client::check_url(&parsed, client.internal_addresses).map_err(|reason| {
        DownloadError::Blocked {
            url: url.to_owned(),
            reason: reason.to_string(),
        }
    })?;
    let folder = match path.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder,
        _ => Path::new("."),
    };
    fs::create_dir_all(folder)?;

    let mut response = client.client.get(url).send().map_err(|error| {
        if let Some(reason) = crate::client::blocked_reason(&error) {
            DownloadError::Blocked {
                url: url.to_owned(),
                reason,
            }
        } else {
            DownloadError::Transport(error)
        }
    })?;
    let status = response.status();
    if !status.is_success() {
        return Err(DownloadError::Status {
            url: url.to_owned(),
            status: status.as_u16(),
        });
    }

    let length = response.content_length();
    let too_large = || DownloadError::TooLarge {
        url: url.to_owned(),
        max_bytes: client.max_bytes,
    };
    if length.is_some_and(|length| length > client.max_bytes) {
        return Err(too_large());
    }

    // The temporary file is removed when it is dropped before `persist`.
    let mut temporary = tempfile::Builder::new()
        .prefix(".download-")
        .tempfile_in(folder)?;
    let mut hasher = Sha256::new();
    let mut bytes = 0_u64;
    let mut buffer = vec![0_u8; 64 * 1024];
    let mut report = |received| match observe(Progress { received, length }) {
        ControlFlow::Continue(()) => Ok(()),
        ControlFlow::Break(()) => Err(DownloadError::Stopped),
    };
    report(0)?;
    loop {
        let count = match response.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(DownloadError::Io(error)),
        };
        if count as u64 > client.max_bytes - bytes {
            return Err(too_large());
        }
        hasher.update(&buffer[..count]);
        temporary.write_all(&buffer[..count])?;
        bytes += count as u64;
        report(bytes)?;
    }
    temporary.as_file().sync_all()?;
    temporary
        .persist(path)
        .map_err(|error| DownloadError::Io(error.error))?;

    let sha256 = hasher
        .finalize()
        .iter()
        .fold(String::with_capacity(64), |mut text, byte| {
            let _ = write!(text, "{byte:02x}");
            text
        });
    Ok(Download { sha256, bytes })
}

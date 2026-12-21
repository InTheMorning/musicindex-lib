//! Gives the address of a cover copy (musicindex ADR 0137 R-COVER-1).

use std::fmt::{self, Write};

use sha2::{Digest, Sha256};

/// The default base URL for cover copies
pub const DEFAULT_COVER_BASE: &str = "https://musicindex.org/art";

/// The side length of a square cover copy
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CoverSide {
    /// A side of 192 pixels
    Px192,
    /// A side of 512 pixels
    Px512,
}

impl CoverSide {
    /// Gives the side length in pixels
    #[must_use]
    pub const fn pixels(self) -> u16 {
        match self {
            Self::Px192 => 192,
            Self::Px512 => 512,
        }
    }
}

/// The cause of an invalid cover address
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CoverAddressError {
    /// The base fails the text check
    Base,
}

impl fmt::Display for CoverAddressError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Base => f.write_str("Invalid cover base."),
        }
    }
}

impl std::error::Error for CoverAddressError {}

/// Gives the first 32 lowercase hexadecimal digits of the cover URL hash
///
/// SHA-256 uses the original UTF-8 bytes of `cover_url`.
#[must_use]
pub fn cover_key(cover_url: &str) -> String {
    let hash = Sha256::digest(cover_url.as_bytes());
    hash[..16]
        .iter()
        .fold(String::with_capacity(32), |mut key, byte| {
            let _ = write!(key, "{byte:02x}");
            key
        })
}

/// Gives the address of a cover copy
///
/// Removes one trailing slash from `base` before the text check.
///
/// # Examples
///
/// ```
/// use musicindex_feed::{CoverSide, DEFAULT_COVER_BASE, cover_address};
///
/// assert_eq!(
///     cover_address(DEFAULT_COVER_BASE, "", CoverSide::Px192)?,
///     "https://musicindex.org/art/v1/e3b0c44298fc1c149afbf4c8996fb924/192.webp"
/// );
/// # Ok::<(), musicindex_feed::CoverAddressError>(())
/// ```
///
/// # Errors
///
/// Gives [`CoverAddressError::Base`] if the base has no text after `https://`.
/// The same error applies if the prefix differs or the base contains `?` or `#`.
pub fn cover_address(
    base: &str,
    cover_url: &str,
    side: CoverSide,
) -> Result<String, CoverAddressError> {
    let base = base.strip_suffix('/').unwrap_or(base);
    let Some(rest) = base.strip_prefix("https://") else {
        return Err(CoverAddressError::Base);
    };
    if rest.is_empty() || rest.contains(['?', '#']) {
        return Err(CoverAddressError::Base);
    }
    Ok(format!(
        "{base}/v1/{}/{}.webp",
        cover_key(cover_url),
        side.pixels()
    ))
}

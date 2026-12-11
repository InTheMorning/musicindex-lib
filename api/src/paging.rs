//! The paging and the 429 rule of each list of the API client (musicindex ADR
//! 0125 R-API-1).
//!
//! The source is `MusicIndexClient` of `Rainbrook/Core/MusicIndexAPI.swift` at
//! Rainbrook `ad915ba`.

/// The maximum count of pages of a read that the crate continues with no action
/// by the person. `MusicIndexClient.all` reads a maximum of 10 pages. The recent
/// feeds list of an app has no limit, because the person scrolls it. The search
/// scopes have the limit.
pub const PAGE_LIMIT: u32 = 10;

/// The pause after a `429` with no `Retry-After` value that the crate can read.
pub const DEFAULT_RETRY_AFTER_SECS: u64 = 30;

/// Gives the seconds of the `Retry-After` value `header`.
///
/// The value is the trimmed text as an integer, and a negative integer is `0`.
/// A missing value or a text that is not an integer gives
/// [`DEFAULT_RETRY_AFTER_SECS`]. stophammer sends no HTTP date, so the crate
/// does not read one.
#[must_use]
pub fn retry_after_secs(header: Option<&str>) -> u64 {
    let Some(value) = header.map(str::trim) else {
        return DEFAULT_RETRY_AFTER_SECS;
    };
    match value.parse::<i64>() {
        Ok(seconds) => u64::try_from(seconds).unwrap_or(0),
        Err(_) => DEFAULT_RETRY_AFTER_SECS,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_after_reads_an_integer_and_gives_30_for_other_text() {
        assert_eq!(retry_after_secs(Some(" 12 ")), 12);
        assert_eq!(retry_after_secs(Some("-4")), 0);
        assert_eq!(retry_after_secs(Some("soon")), 30);
        assert_eq!(retry_after_secs(Some("")), 30);
        assert_eq!(retry_after_secs(None), 30);
    }
}

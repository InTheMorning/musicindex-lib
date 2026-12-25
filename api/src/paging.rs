//! The paging and the 429 rule of each list of the API client (musicindex ADR
//! 0125 R-API-1).
//!
//! The source is `MusicIndexClient` of `Rainbrook/Core/MusicIndexAPI.swift` at
//! Rainbrook `ad915ba`.

use musicindex_fetch_guard::RetryAfter;

/// The maximum count of pages of a read that the crate continues with no action
/// by the person. `MusicIndexClient.all` reads a maximum of 10 pages. The search
/// scopes and the recent feeds list of an app have no limit, because the person
/// scrolls them.
pub const PAGE_LIMIT: u32 = 10;

/// The pause after a `429` with no `Retry-After` value that the crate can read.
pub const DEFAULT_RETRY_AFTER_SECS: u64 = 30;

/// Gives the pause in seconds from the `Retry-After` header
///
/// The clock of the crate is monotonic, so the crate cannot use an HTTP date.
/// A date, a missing value or an invalid value gives
/// [`DEFAULT_RETRY_AFTER_SECS`]. Zero and negative integers give one second.
#[must_use]
pub fn retry_after_secs(header: Option<&str>) -> u64 {
    match header.and_then(RetryAfter::parse) {
        Some(RetryAfter::After(delay)) => delay.as_secs().max(1),
        None if header.is_some_and(is_negative) => 1,
        Some(RetryAfter::At(_)) | None => DEFAULT_RETRY_AFTER_SECS,
    }
}

/// A negative integer is not a valid value, so [`RetryAfter`] does not read it.
fn is_negative(text: &str) -> bool {
    text.trim().parse::<i64>().is_ok_and(i64::is_negative)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_after_reads_an_integer_and_gives_30_for_other_text() {
        assert_eq!(retry_after_secs(Some(" 12 ")), 12);
        assert_eq!(retry_after_secs(Some("0")), 1);
        assert_eq!(retry_after_secs(Some("-4")), 1);
        assert_eq!(retry_after_secs(Some("+4")), 30);
        assert_eq!(retry_after_secs(Some("Sun, 06 Nov 1994 08:49:37 GMT")), 30);
        assert_eq!(retry_after_secs(Some("soon")), 30);
        assert_eq!(retry_after_secs(Some("")), 30);
        assert_eq!(retry_after_secs(None), 30);
    }
}

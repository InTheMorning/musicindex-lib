use std::time::{Duration, SystemTime};

/// The time to wait after an HTTP response
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetryAfter {
    /// The wait time in seconds.
    After(Duration),
    /// The time from an HTTP date.
    At(SystemTime),
}

impl RetryAfter {
    /// Reads a wait time in seconds or an HTTP date
    ///
    /// The function trims the text. A wait time contains only ASCII digits.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        if text.bytes().all(|byte| byte.is_ascii_digit()) {
            return text
                .parse()
                .ok()
                .map(|seconds| Self::After(Duration::from_secs(seconds)));
        }
        httpdate::parse_http_date(text).ok().map(Self::At)
    }

    /// Gives the wait time from `now`
    ///
    /// A date before `now` gives zero.
    #[must_use]
    pub fn wait(self, now: SystemTime) -> Duration {
        match self {
            Self::After(delay) => delay,
            Self::At(at) => at.duration_since(now).unwrap_or_default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_seconds_and_trims_spaces() {
        let delay = Duration::from_secs(4);
        for text in ["4", " 4 ", "\t4\t"] {
            let retry = RetryAfter::parse(text).unwrap();
            assert_eq!(retry, RetryAfter::After(delay));
            assert_eq!(retry.wait(SystemTime::UNIX_EPOCH), delay);
        }
    }

    #[test]
    fn reads_each_http_date_form() {
        let at = SystemTime::UNIX_EPOCH + Duration::from_secs(784_111_777);
        let second = Duration::from_secs(1);
        for text in [
            " Sun, 06 Nov 1994 08:49:37 GMT ",
            "Sunday, 06-Nov-94 08:49:37 GMT",
            "Sun Nov  6 08:49:37 1994",
        ] {
            let retry = RetryAfter::parse(text).unwrap();
            assert_eq!(retry, RetryAfter::At(at));
            assert_eq!(retry.wait(at - second), second);
            assert_eq!(retry.wait(at + second), Duration::ZERO);
        }
    }

    #[test]
    fn refuses_invalid_values() {
        for text in ["-4", "+4", "", " ", "soon", "٤", "18446744073709551616"] {
            assert_eq!(RetryAfter::parse(text), None, "{text:?}");
        }
    }
}

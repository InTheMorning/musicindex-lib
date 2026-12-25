//! The URL of a request of the API client.

/// Gives the URL of `path` on `base` with the parameters `pairs`. Each byte of a
/// name or a value that is not an unreserved character of RFC 3986 is `%XX`.
///
/// The request keeps the path of `base` (musicindex ADR 0157 R-NODE-1 item 3).
/// It removes the query, the fragment and trailing slashes before it appends `path`.
pub(crate) fn url(base: &str, path: &str, pairs: &[(&str, String)]) -> String {
    let end = base.find(['?', '#']).unwrap_or(base.len());
    let mut text = base[..end].trim_end_matches('/').to_owned();
    text.push_str(path);
    for (index, (name, value)) in pairs.iter().enumerate() {
        text.push(if index == 0 { '?' } else { '&' });
        encode_into(&mut text, name);
        text.push('=');
        encode_into(&mut text, value);
    }
    text
}

pub(crate) fn encode_into(text: &mut String, value: &str) {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            text.push(char::from(byte));
        } else {
            text.push('%');
            text.push(char::from(HEX[usize::from(byte >> 4)]));
            text.push(char::from(HEX[usize::from(byte & 0x0F)]));
        }
    }
}

/// Moves a `/v1` path into the route group `group`
pub(crate) fn in_group(group: crate::MediumGroup, path: &str) -> String {
    format!(
        "{}{}",
        group.path(),
        path.strip_prefix("/v1").unwrap_or(path)
    )
}

/// The `include` value of a full feed read of the apps (Rainbrook `MusicIndexAPI.feed`).
pub(crate) const FEED_INCLUDE: &str = "tracks,remote_items,publisher,source_links,source_ids";

pub(crate) fn feed_path(guid: &str) -> String {
    let mut path = String::from("/v1/feeds/");
    encode_into(&mut path, guid);
    path
}
pub(crate) fn track_path(feed: &str, track: &str) -> String {
    let mut path = feed_path(feed);
    path.push_str("/tracks/");
    encode_into(&mut path, track);
    path
}

/// Tells if a feed or track key is the local key of a private feed (Rainbrook ADR 0045)
///
/// The key has the prefix `private:`.
#[must_use]
pub fn is_private_key(key: &str) -> bool {
    key.starts_with("private:")
}

/// Gives the page of a feed on the site, `https://musicindex.org/#feed=<guid>` (Rainbrook ADR 0048 item 49). The
/// site reads the GUID with `URLSearchParams`, so the GUID is encoded as `encodeURIComponent` encodes it.
pub(crate) fn site_feed_url(guid: &str, group: crate::MediumGroup) -> String {
    let mut text = String::from("https://musicindex.org/#feed=");
    encode_into(&mut text, guid);
    if group == crate::MediumGroup::Podcast {
        text.push_str("&group=podcast");
    }
    text
}

/// Gives the njump page of an npub, `https://njump.me/<npub>` (Rainbrook ADR 0048 item 49).
pub(crate) fn njump_url(npub: &str) -> String {
    let mut text = String::from("https://njump.me/");
    encode_into(&mut text, npub);
    text
}

#[cfg(test)]
mod tests {
    use super::url;

    #[test]
    fn encodes_each_reserved_byte() {
        assert_eq!(
            url(
                "https://node.example/",
                "/v1/search",
                &[("type", "feed".into()), ("q", "a b&c=é/\"".into())]
            ),
            "https://node.example/v1/search?type=feed&q=a%20b%26c%3D%C3%A9%2F%22"
        );
    }

    #[test]
    fn keeps_the_path_and_removes_the_query_and_fragment() {
        for base in [
            "https://node.example",
            "https://node.example/",
            "https://node.example/?old=1",
            "https://node.example?old=1",
        ] {
            assert_eq!(
                url(base, "/v1/search", &[("q", "rain".into())]),
                "https://node.example/v1/search?q=rain",
                "{base}"
            );
        }
        for base in [
            "https://node.example/api",
            "https://node.example/api/",
            "https://node.example/api//",
            "https://node.example/api/#top",
            "https://node.example/api?old=1#top",
        ] {
            assert_eq!(
                url(base, "/v1/search", &[]),
                "https://node.example/api/v1/search",
                "{base}"
            );
        }
        assert_eq!(
            url("http://127.0.0.1:8080/x", "/v1/search", &[]),
            "http://127.0.0.1:8080/x/v1/search"
        );
    }
}

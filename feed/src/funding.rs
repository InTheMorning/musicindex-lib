//! The funding link of an item (musicindex ADR 0101 R-TAG-12).

use stophammer_parser::IngestLink;

/// The maximum length of a funding URL (musicindex ADR 0101 R-TAG-12 item 2).
pub const MAX_FUNDING_URL_CHARS: usize = 512;

/// Gives the first valid `podcast:funding` link of the item. When the item has
/// no valid link, gives the first valid link of the channel (musicindex ADR 0101
/// R-TAG-12 items 1, 3 and 4). The URL has no white space at its edges.
#[must_use]
pub fn funding_url(item: &[IngestLink], channel: &[IngestLink]) -> Option<String> {
    item.iter()
        .filter(|link| link.link_type == "funding")
        .chain(channel.iter().filter(|link| link.link_type == "funding"))
        .map(|link| link.url.trim())
        .find(|url| is_funding_url(url))
        .map(str::to_owned)
}

/// Tells whether `url` passes the limits of musicindex ADR 0101 R-TAG-12 item 2:
/// 1 to 512 characters, the scheme `http` or `https`, a host after `://`, no
/// white space and no control character.
#[must_use]
pub fn is_funding_url(url: &str) -> bool {
    if url.chars().count() > MAX_FUNDING_URL_CHARS
        || url.chars().any(|ch| ch.is_whitespace() || ch.is_control())
    {
        return false;
    }
    url.split_once("://").is_some_and(|(scheme, rest)| {
        (scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https"))
            && !rest.is_empty()
            && !rest.starts_with(['/', '?', '#'])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(link_type: &str, url: &str) -> IngestLink {
        IngestLink {
            position: 0,
            link_type: link_type.to_owned(),
            url: url.to_owned(),
            label: None,
            extraction_path: String::new(),
        }
    }

    #[test]
    fn the_url_limits_are_those_of_the_rule() {
        let long = |count: usize| format!("https://{}", "a".repeat(count - 8));
        for url in ["http://a", "HTTPS://example.com/support?x=1", &long(512)] {
            assert!(is_funding_url(url), "{url}");
        }
        for url in [
            "",
            "ftp://example.com",
            "example.com",
            "https:///support",
            "https://?a",
            "https://a b",
            "https://a\u{7}",
            &long(513),
        ] {
            assert!(!is_funding_url(url), "{url}");
        }
    }

    #[test]
    fn the_first_valid_item_link_comes_before_the_channel() {
        let item = [
            link("website", "https://example.com/site"),
            link("funding", "ftp://example.com"),
            link("funding", " https://example.com/item "),
        ];
        let channel = [link("funding", "https://example.com/channel")];
        assert_eq!(
            funding_url(&item, &channel).as_deref(),
            Some("https://example.com/item")
        );
        assert_eq!(
            funding_url(&item[..2], &channel).as_deref(),
            Some("https://example.com/channel")
        );
        assert_eq!(funding_url(&item[..2], &[]), None);
    }
}

//! Reads the variants of an HLS master playlist, and selects the variant for a stream quality
//! (Rainbrook ADR 0020 §Stream quality).
//!
//! The app keeps the stream quality and its maximum bandwidth, because the quality is a setting
//! of the app.

use crate::text::{self, playlist_lines};
use unicode_segmentation::UnicodeSegmentation;
use url::Url;

const STREAM_INF_TAG: &str = "#EXT-X-STREAM-INF:";

/// One variant of an HLS master playlist
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HlsVariant {
    /// The `BANDWIDTH` value in bits each second
    pub bandwidth: i64,
    /// The absolute URL of the variant
    pub url: String,
}

/// The variants of a master playlist, in file order
///
/// Each `#EXT-X-STREAM-INF` line with a whole-number `BANDWIDTH` and a URI on the next line that
/// is not a comment gives one variant. A relative URI resolves against `base_url`. Lines can end
/// with CR LF. A text that is not a master playlist gives an empty list.
///
/// The URL text comes from the `url` crate. It can differ from Swift `URL.absoluteString` in
/// letter case and in percent encoding.
#[must_use]
pub fn variants(text: &str, base_url: &Url) -> Vec<HlsVariant> {
    let lines = playlist_lines(text);
    if lines.first() != Some(&"#EXTM3U") {
        return Vec::new();
    }
    let mut result = Vec::new();
    // The bandwidth of the last stream tag. It waits for the URI line.
    let mut pending_bandwidth = None;
    // True after a stream tag. Then the next URI line is the URI of that tag.
    let mut waits_for_uri = false;
    for line in lines {
        if text::has_character_prefix(line, STREAM_INF_TAG) {
            pending_bandwidth = bandwidth(&line[STREAM_INF_TAG.len()..]);
            waits_for_uri = true;
        } else if text::has_character_prefix(line, "#") {
        } else if waits_for_uri {
            waits_for_uri = false;
            if let Some(bandwidth) = pending_bandwidth.take()
                && let Ok(url) = base_url.join(line)
            {
                result.push(HlsVariant {
                    bandwidth,
                    url: url.into(),
                });
            }
        }
    }
    result
}

/// The variant for a maximum bandwidth
///
/// With no maximum (the high quality), the highest bandwidth. With a maximum, the highest
/// bandwidth at or below the maximum, else the lowest bandwidth. An empty list gives `None`. Of
/// two equal bandwidths, the first variant wins.
#[must_use]
pub fn select(maximum_bandwidth: Option<i64>, variants: &[HlsVariant]) -> Option<&HlsVariant> {
    let Some(maximum) = maximum_bandwidth else {
        return highest(variants.iter());
    };
    highest(variants.iter().filter(|v| v.bandwidth <= maximum)).or_else(|| {
        variants
            .iter()
            .reduce(|low, v| if v.bandwidth < low.bandwidth { v } else { low })
    })
}

/// The first variant with the highest bandwidth, as Swift `max(by:)` gives it.
fn highest<'a>(variants: impl Iterator<Item = &'a HlsVariant>) -> Option<&'a HlsVariant> {
    variants.reduce(|best, v| {
        if v.bandwidth > best.bandwidth {
            v
        } else {
            best
        }
    })
}

/// The `BANDWIDTH` value of an attribute list, or `None` when it is not a whole number
///
/// A comma in a quoted value does not end the attribute.
fn bandwidth(attributes: &str) -> Option<i64> {
    let mut name = String::new();
    let mut value = String::new();
    let mut in_value = false;
    let mut in_quotes = false;
    let mut found = None;
    let mut end_attribute = |name: &mut String, value: &mut String, in_value: &mut bool| {
        if found.is_none()
            && text::trim(name) == "BANDWIDTH"
            && let Ok(number) = value.parse::<i64>()
            && number >= 0
        {
            found = Some(number);
        }
        name.clear();
        value.clear();
        *in_value = false;
    };
    // Swift reads the attributes as characters (extended grapheme clusters).
    for character in attributes.graphemes(true) {
        if in_value {
            if character == "\"" {
                in_quotes = !in_quotes;
                value.push_str(character);
            } else if character == "," && !in_quotes {
                end_attribute(&mut name, &mut value, &mut in_value);
            } else {
                value.push_str(character);
            }
        } else if character == "=" {
            in_value = true;
        } else {
            name.push_str(character);
        }
    }
    end_attribute(&mut name, &mut value, &mut in_value);
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Vec<HlsVariant> {
        let base = Url::parse("https://example.org/hls/master.m3u8").expect("valid base URL");
        variants(text, &base)
    }

    #[test]
    fn a_comma_with_a_combining_mark_does_not_end_the_attribute() {
        assert_eq!(
            parse("#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=1,\u{301}X=2\nv.m3u8").len(),
            0
        );
    }

    #[test]
    fn a_number_sign_with_a_combining_mark_is_not_a_comment() {
        let found = parse("#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=1\n#\u{301}x\nv.m3u8");
        assert_eq!(found.len(), 1);
        assert_ne!(found[0].url, "https://example.org/hls/v.m3u8");
    }
}

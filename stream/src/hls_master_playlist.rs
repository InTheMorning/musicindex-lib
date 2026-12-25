//! Reads the variants of an HLS master playlist, and selects the variant for a stream quality
//! (Rainbrook ADR 0020 §Stream quality).
//!
//! The app keeps the stream quality and its maximum bandwidth, because the quality is a setting
//! of the app.

use crate::text::{self, playlist_lines};
use std::collections::HashMap;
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
    /// The `AVERAGE-BANDWIDTH` value in bits each second
    pub average_bandwidth: Option<i64>,
    /// The height from `RESOLUTION`
    pub height: Option<i64>,
    /// The `CODECS` text
    pub codecs: Option<String>,
    /// True when each audio rendition of the variant has its own playlist
    pub separate_audio: bool,
}

impl HlsVariant {
    /// Gives the attributes that identify a quality
    #[must_use]
    pub fn quality_key(&self) -> (i64, Option<i64>, Option<&str>) {
        (self.bandwidth, self.height, self.codecs.as_deref())
    }
}

/// The player URL and the variant that gives the target duration
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HlsPlayback {
    /// The URL that the player gets
    pub url: String,
    /// The variant that gives the target duration
    pub variant: HlsVariant,
    /// The maximum bitrate for the player, only with the URL of the master playlist
    pub maximum_bitrate: Option<i64>,
}

/// Gives the player URL and bitrate limit for a variant
#[must_use]
pub fn playback(master_url: &str, variant: &HlsVariant) -> HlsPlayback {
    HlsPlayback {
        url: if variant.separate_audio {
            master_url.to_owned()
        } else {
            variant.url.clone()
        },
        variant: variant.clone(),
        maximum_bitrate: variant.separate_audio.then_some(variant.bandwidth),
    }
}

/// Gives the variants of a master playlist in file order
///
/// Each stream tag with a whole-number `BANDWIDTH` and a URI gives a variant.
/// A relative URI resolves against the base URL. The `url` crate can change the case and percent encoding.
#[must_use]
pub fn variants(text: &str, base_url: &Url) -> Vec<HlsVariant> {
    let lines = playlist_lines(text);
    if lines.first() != Some(&"#EXTM3U") {
        return Vec::new();
    }
    let mut groups = HashMap::new();
    let mut result = Vec::new();
    let mut pending = None;
    for line in lines {
        if text::has_character_prefix(line, STREAM_INF_TAG) {
            pending = Some(attributes(&line[STREAM_INF_TAG.len()..]));
        } else if let Some(media) = line.strip_prefix("#EXT-X-MEDIA:") {
            let attrs = attributes(media);
            if attribute(&attrs, "TYPE") == Some("AUDIO")
                && let Some(group) = quoted(&attrs, "GROUP-ID")
            {
                let external = quoted(&attrs, "URI").is_some();
                groups
                    .entry(group)
                    .and_modify(|all| *all &= external)
                    .or_insert(external);
            }
        } else if !text::has_character_prefix(line, "#")
            && let Some(attrs) = pending.take()
            && let Some(bandwidth) = number(&attrs, "BANDWIDTH")
            && let Ok(url) = base_url.join(line)
        {
            let height = attribute(&attrs, "RESOLUTION")
                .and_then(|value| value.split_once('x'))
                .and_then(|(width, height)| {
                    positive_integer(width)?;
                    positive_integer(height)
                });
            result.push((
                HlsVariant {
                    bandwidth,
                    url: url.into(),
                    average_bandwidth: attribute(&attrs, "AVERAGE-BANDWIDTH")
                        .and_then(positive_integer),
                    height,
                    codecs: quoted(&attrs, "CODECS").map(str::to_owned),
                    separate_audio: false,
                },
                quoted(&attrs, "AUDIO"),
            ));
        }
    }
    for (variant, group) in &mut result {
        variant.separate_audio = group
            .and_then(|id| groups.get(id))
            .copied()
            .unwrap_or(false);
    }
    result.into_iter().map(|(variant, _)| variant).collect()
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

type Attributes<'a> = Vec<(&'a str, &'a str)>;

fn attributes(input: &str) -> Attributes<'_> {
    let mut result = Vec::new();
    let mut start = 0;
    let mut equals = None;
    let mut in_quotes = false;
    // A comma in a quoted value does not end the attribute.
    for (index, character) in input.grapheme_indices(true).chain([(input.len(), ",")]) {
        match character {
            "=" if equals.is_none() => equals = Some(index),
            "\"" if in_quotes => in_quotes = false,
            "\"" if equals.is_some() => {
                in_quotes = input[index + 1..].contains('"');
            }
            "," if !in_quotes || index == input.len() => {
                if let Some(equals) = equals.take() {
                    result.push((text::trim(&input[start..equals]), &input[equals + 1..index]));
                }
                start = index + 1;
            }
            _ => {}
        }
    }
    result
}

fn attribute<'a>(attrs: &Attributes<'a>, name: &str) -> Option<&'a str> {
    attrs
        .iter()
        .find(|(key, _)| *key == name)
        .map(|(_, value)| *value)
}

fn number(attrs: &Attributes<'_>, name: &str) -> Option<i64> {
    attrs
        .iter()
        .filter(|(key, _)| *key == name)
        .find_map(|(_, value)| value.parse::<i64>().ok().filter(|number| *number >= 0))
}

/// Reads a decimal integer above 0. A sign is not permitted (RFC 8216 section 4.2).
fn positive_integer(value: &str) -> Option<i64> {
    value
        .bytes()
        .all(|byte| byte.is_ascii_digit())
        .then(|| value.parse::<i64>().ok())
        .flatten()
        .filter(|number| *number > 0)
}

fn quoted<'a>(attrs: &Attributes<'a>, name: &str) -> Option<&'a str> {
    let value = attribute(attrs, name)?
        .strip_prefix('"')?
        .strip_suffix('"')?;
    (!value.is_empty() && !value.contains('"')).then_some(value)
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

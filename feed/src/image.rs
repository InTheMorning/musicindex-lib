//! The image URL of an item (musicindex ADR 0096 R-IMAGE-1).

use stophammer_parser::{IngestFeedData, IngestTrackData, web_url_or_none};

/// The maximum length of an image URL in characters (musicindex ADR 0096
/// R-IMAGE-1 item 3).
pub const MAX_IMAGE_URL_CHARS: usize = 2048;

/// The image URL of `track` in `feed` (musicindex ADR 0096 R-IMAGE-1), or
/// `None`. No image is not an error.
///
/// The function takes the first good URL of these sources:
///
/// 1. The `itunes:image` of the item.
/// 2. A `podcast:image` of the item with the purpose `artwork` or with no
///    purpose, in feed order. The purpose is a list of words, and one word
///    must be `artwork`.
/// 3. The `podcast:images` `srcset` entry of the item with the largest
///    width. Of two entries with that width, the first in the `srcset`. An
///    entry with no width is not a candidate.
/// 4. The `itunes:image` of the channel.
/// 5. The RSS `image` `url` of the channel.
///
/// A good URL has the scheme `http` or `https` and a maximum of
/// [`MAX_IMAGE_URL_CHARS`] characters (R-IMAGE-1 item 3). The function does
/// not shorten a URL. A URL that is not good goes to the next candidate.
/// When the largest `srcset` entry is not good, the function goes to
/// source 4, not to a smaller entry.
#[must_use]
pub fn image_url<R, S>(feed: &IngestFeedData<S>, track: &IngestTrackData<R>) -> Option<String> {
    // max_by_key gives the last of equal entries, so the reversed
    // iterator gives the first.
    let largest = track
        .podcast_images_srcset
        .iter()
        .rev()
        .filter_map(|entry| entry.width.map(|width| (width, entry.url.as_str())))
        .max_by_key(|(width, _)| *width)
        .map(|(_, url)| url);
    track
        .itunes_image_url
        .as_deref()
        .into_iter()
        .chain(
            track
                .podcast_images
                .iter()
                .filter(|image| is_artwork(image.purpose.as_deref()))
                .map(|image| image.href.as_str()),
        )
        .chain(largest)
        .chain(feed.itunes_image_url.as_deref())
        .chain(feed.rss_image_url.as_deref())
        .find_map(good_image_url)
}

fn is_artwork(purpose: Option<&str>) -> bool {
    purpose.is_none_or(|purpose| {
        purpose
            .split_whitespace()
            .any(|word| word.eq_ignore_ascii_case("artwork"))
    })
}

/// Gives the trimmed URL if it uses HTTP or HTTPS and has at most 2,048 characters.
#[must_use]
pub fn good_image_url(url: &str) -> Option<String> {
    let url = url.trim();
    if url.chars().count() > MAX_IMAGE_URL_CHARS {
        return None;
    }
    web_url_or_none(Some(url))
}

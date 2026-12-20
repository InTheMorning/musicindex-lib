//! Selects artwork for an artist, a label or a playlist.

use musicindex_feed::good_image_url;
use serde::{Deserialize, Serialize};
use url::Url;

/// The artwork of an entity (musicindex ADR 0132 item 21).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EntityArtwork {
    /// One image in a square with rounded corners.
    Image {
        /// The image URL.
        url: String,
    },
    /// Four images in the logo shape.
    Mosaic {
        /// The URLs in row sequence, from left to right in each row.
        cells: [String; 4],
    },
    /// The logo shape with the entity color.
    Placeholder,
}

/// Selects the entity image when it has a good URL.
/// If the entity has no good image URL, selects a maximum of four different cover URLs in sequence.
///
/// See musicindex ADR 0021 R-ART-3 item 2 and ADR 0040 R-ART-7 item 2.
#[must_use]
pub fn entity_artwork(own_image: Option<&str>, covers: &[Option<String>]) -> EntityArtwork {
    if let Some(url) = own_image.and_then(good_image_url) {
        return EntityArtwork::Image { url };
    }

    let mut urls = Vec::with_capacity(4);
    for cover in covers.iter().flatten() {
        let Some(url) = good_image_url(cover).and_then(|url| Url::parse(&url).ok()) else {
            continue;
        };
        let url = String::from(url);
        if !urls.contains(&url) {
            urls.push(url);
            if urls.len() == 4 {
                break;
            }
        }
    }

    match urls.as_slice() {
        [] => EntityArtwork::Placeholder,
        [a] => EntityArtwork::Image { url: a.clone() },
        [a, b] => EntityArtwork::Mosaic {
            cells: [a.clone(), b.clone(), b.clone(), a.clone()],
        },
        [a, b, c] => EntityArtwork::Mosaic {
            cells: [a.clone(), b.clone(), c.clone(), a.clone()],
        },
        [a, b, c, d] => EntityArtwork::Mosaic {
            cells: [a.clone(), b.clone(), c.clone(), d.clone()],
        },
        _ => unreachable!("The list has at most four URLs."),
    }
}

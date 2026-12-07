//! Reads a media playlist (Rainbrook ADR 0035 §The HLS window item 2).

use crate::text::{self, playlist_lines};

const TARGET_DURATION_TAG: &str = "#EXT-X-TARGETDURATION:";

/// Gives the whole-number target duration, or `None` when the playlist has no valid tag
#[must_use]
pub fn target_duration(text: &str) -> Option<i64> {
    let lines = playlist_lines(text);
    if lines.first() != Some(&"#EXTM3U") {
        return None;
    }
    let value = lines
        .iter()
        .find(|line| text::has_character_prefix(line, TARGET_DURATION_TAG))
        .map(|line| &line[TARGET_DURATION_TAG.len()..])?;
    value.parse::<i64>().ok().filter(|duration| *duration > 0)
}

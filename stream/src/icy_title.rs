//! The ICY text of one metadata group and the parse of a `StreamTitle` (Rainbrook ADR 0025,
//! ADR 0027 and ADR 0030).

use crate::text;
use serde_json::Value;

/// A track parsed from an Icecast `StreamTitle` header
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IcyTrack {
    /// The artist, or `None` when the text has no artist
    pub artist: Option<String>,
    /// The title
    pub title: String,
}

/// The `musicindex.hls/2` frame of an HLS segment (Rainbrook ADR 0030, publisher ADR 0038
/// §The Segment Frame)
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SegmentFrame {
    /// The play ID of the segment that starts at the frame, or `None` for a jingle
    pub play_id: Option<String>,
}

/// The schema value of the segment frame (Rainbrook ADR 0030).
pub const SEGMENT_FRAME_SCHEMA: &str = "musicindex.hls/2";

impl SegmentFrame {
    /// Parses the value of a `TXXX` item
    ///
    /// Gives `None` when the value is not a `musicindex.hls/2` frame. A missing `playId`, `null`
    /// or an empty string gives a frame with no play ID. A `playId` of a different type gives
    /// `None` (Rainbrook ADR 0030).
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        // JSONSerialization ignores a byte order mark at the start.
        let json = value.strip_prefix('\u{FEFF}').unwrap_or(value);
        let root: Value = serde_json::from_str(json).ok()?;
        let object = root.as_object()?;
        if object.get("schema").and_then(Value::as_str) != Some(SEGMENT_FRAME_SCHEMA) {
            return None;
        }
        match object.get("playId") {
            None | Some(Value::Null) => Some(Self { play_id: None }),
            Some(Value::String(play_id)) => Some(Self {
                play_id: (!play_id.is_empty()).then(|| play_id.clone()),
            }),
            Some(_) => None,
        }
    }
}

/// The ICY text of one metadata group (Rainbrook ADR 0025, ADR 0027 and ADR 0030)
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IcyText {
    /// The ICY text (Rainbrook ADR 0025)
    pub text: String,
    /// The title item alone, when `text` is "artist - title" from ID3 items (Rainbrook ADR 0027)
    pub title_alone: Option<String>,
    /// The `musicindex.hls/2` frame of the group, or `None` (Rainbrook ADR 0030)
    pub segment_frame: Option<SegmentFrame>,
}

/// Gives the ICY text of one metadata group, or `None` when the group gives no ICY text
///
/// Rainbrook ADR 0025 and ADR 0027: `title_alone` is the trimmed title only when the text joins
/// an artist and a title.
#[must_use]
pub fn icy_text(
    stream_title: Option<&str>,
    artist: Option<&str>,
    title: Option<&str>,
) -> Option<IcyText> {
    let text = text(stream_title, artist, title)?;
    let trimmed_title = title.map_or("", text::trim);
    let joined = stream_title.is_none() && !text::canonical_eq(&text, trimmed_title);
    Some(IcyText {
        title_alone: joined.then(|| trimmed_title.to_owned()),
        text,
        segment_frame: None,
    })
}

/// Gives the ICY text of one metadata group, or `None` when the group gives no ICY text
///
/// Rainbrook ADR 0025:
/// - A `StreamTitle` value wins, also an empty one.
/// - Else a title that is not empty gives "artist - title", or the title alone when the artist
///   is empty.
/// - Else the result is `None`. An empty value is a value with only white space.
#[must_use]
pub fn text(
    stream_title: Option<&str>,
    artist: Option<&str>,
    title: Option<&str>,
) -> Option<String> {
    if let Some(stream_title) = stream_title {
        return Some(stream_title.to_owned());
    }
    let title = title.map(text::trim).filter(|t| !t.is_empty())?;
    match artist.map(text::trim).filter(|a| !a.is_empty()) {
        Some(artist) => Some(format!("{artist} - {title}")),
        None => Some(title.to_owned()),
    }
}

/// Parses an Icecast `StreamTitle`, and gives `None` for an empty text
#[must_use]
pub fn parse(text: &str) -> Option<IcyTrack> {
    // Rule 1: give no track when the trimmed text is empty.
    let trimmed = text::trim(text);
    if trimmed.is_empty() {
        return None;
    }
    // Rule 2: find the first " - " in the original text.
    let Some((before, after)) = text.split_once(" - ") else {
        return Some(IcyTrack {
            artist: None,
            title: trimmed.to_owned(),
        });
    };
    // Rule 3: split at the first " - ".
    let artist = text::trim(before);
    let title = text::trim(after);
    // Rule 4: an empty title part gives the trimmed full text as the title and no artist.
    if title.is_empty() {
        return Some(IcyTrack {
            artist: None,
            title: trimmed.to_owned(),
        });
    }
    // Rule 5: an empty artist part gives no artist.
    Some(IcyTrack {
        artist: (!artist.is_empty()).then(|| artist.to_owned()),
        title: title.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_zero_width_space_is_white_space() {
        assert_eq!(parse("\u{200B}"), None);
        assert_eq!(text(None, None, Some("\u{200B}")), None);
    }

    #[test]
    fn a_byte_order_mark_before_the_frame_is_ignored() {
        let frame =
            SegmentFrame::parse("\u{FEFF}{\"schema\":\"musicindex.hls/2\",\"playId\":\"p\"}");
        assert_eq!(frame.and_then(|f| f.play_id).as_deref(), Some("p"));
    }
}

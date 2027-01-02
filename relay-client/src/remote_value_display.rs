//! Remote display mapping (Rainbrook ADR 0032 and ADR 0038).
use crate::{
    live_value::web_url,
    track_display::{Artwork, TrackDisplay, ValueIdentity, nonempty},
};
use serde_json::Value;

/// The live block type (Rainbrook ADR 0038).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LiveBlockType {
    /// A music block (Rainbrook ADR 0038).
    Music,
    /// A chapter block (Rainbrook ADR 0038).
    Chapter,
    /// A podcast block (Rainbrook ADR 0038).
    Podcast,
    /// A different block (Rainbrook ADR 0038).
    Other,
}
/// The block types selected for auto-boost (Rainbrook ADR 0038).
#[derive(Clone, Debug, Eq, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Rainbrook ADR 0038 selects four independent block types"
)]
pub struct LiveBlockSelection {
    /// Selects music (Rainbrook ADR 0038).
    pub music: bool,
    /// Selects chapters (Rainbrook ADR 0038).
    pub chapter: bool,
    /// Selects podcasts (Rainbrook ADR 0038).
    pub podcast: bool,
    /// Selects other blocks (Rainbrook ADR 0038).
    pub other: bool,
}
impl Default for LiveBlockSelection {
    fn default() -> Self {
        Self {
            music: true,
            chapter: false,
            podcast: false,
            other: false,
        }
    }
}
impl LiveBlockSelection {
    /// Tests the selection (Rainbrook ADR 0038 rule 9).
    #[must_use]
    pub fn includes(&self, block_type: LiveBlockType) -> bool {
        match block_type {
            LiveBlockType::Music => self.music,
            LiveBlockType::Chapter => self.chapter,
            LiveBlockType::Podcast => self.podcast,
            LiveBlockType::Other => self.other,
        }
    }
}
/// Gives the payload block type (Rainbrook ADR 0038 rule 9).
///
/// The types `music` and `song` give a music block.
#[must_use]
pub fn block_type(payload: &[u8]) -> Option<LiveBlockType> {
    let value: Value = serde_json::from_slice(payload).ok()?;
    value.as_object()?;
    Some(match value["type"].as_str() {
        Some("music" | "song") => LiveBlockType::Music,
        Some("chapter") => LiveBlockType::Chapter,
        Some("podcast") => LiveBlockType::Podcast,
        _ => LiveBlockType::Other,
    })
}
/// Gives the selected song key (Rainbrook ADR 0038 rule 4).
#[must_use]
pub fn song_key(
    track: &TrackDisplay,
    block_type: LiveBlockType,
    selection: &LiveBlockSelection,
) -> String {
    track
        .value
        .as_ref()
        .filter(|_| selection.includes(block_type))
        .map(|v| format!("{} {}", v.event_guid, v.block_guid))
        .unwrap_or_default()
}
fn trimmed(value: &Value) -> Option<String> {
    value
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}
/// Maps a remote value payload to a display state (Rainbrook ADR 0032 rule 8).
///
/// Only a `music` or `song` payload gives the artist and the album from `line`.
#[must_use]
pub fn remote_value_track(payload: &[u8]) -> Option<TrackDisplay> {
    let value: Value = serde_json::from_slice(payload).ok()?;
    value.as_object()?;
    let title = trimmed(&value["title"])?;
    let lines = value["line"]
        .as_array()
        .filter(|a| a.iter().all(Value::is_string));
    let music = matches!(value["type"].as_str(), Some("music" | "song"));
    let line = |index| {
        if music {
            lines.and_then(|a| a.get(index)).and_then(trimmed)
        } else {
            None
        }
    };
    let artwork = trimmed(&value["image"])
        .filter(|s| web_url(s).is_some())
        .map(|url| Artwork::Url { url });
    Some(TrackDisplay {
        artist: line(1).unwrap_or_default(),
        title,
        artwork,
        value: nonempty(&value["eventGuid"])
            .zip(nonempty(&value["blockGuid"]))
            .map(|(event_guid, block_guid)| ValueIdentity {
                event_guid,
                block_guid,
            }),
        album: line(0),
        song_line: None,
        play_id: None,
        funding: Vec::new(),
        pub_date: None,
        kind: None,
    })
}

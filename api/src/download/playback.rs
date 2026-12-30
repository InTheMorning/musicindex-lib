//! Playback source and setting values (Rainbrook ADR 0044 items 29 and 32).
use crate::player::QueueItem;
use musicindex_feed::MediaCandidate;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// The setting key used by the iPhone app.
pub const DOWNLOAD_WHAT_YOU_ADD_KEY: &str = "rainbrook.downloads.downloadWhatYouAdd";
/// Downloads are off by default.
pub const DOWNLOAD_WHAT_YOU_ADD_DEFAULT: bool = false;

/// The source that the platform player must open
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PlaybackSource {
    /// The app shows the reason and does not start playback.
    NotPlayable { reason: crate::PlayBlock },
    /// The app resolves the track GUID to a local file.
    File { track_guid: String },
    /// The app tries the media candidates in sequence.
    Stream { candidates: Vec<MediaCandidate> },
}
/// Checks the play block before selecting a file or stream
#[must_use]
pub fn playback_source(
    item: &QueueItem,
    downloaded: &BTreeSet<String>,
    show_explicit: bool,
) -> PlaybackSource {
    if let Some(reason) = crate::play_block(item.is_explicit, show_explicit) {
        return PlaybackSource::NotPlayable { reason };
    }
    if downloaded.contains(&item.track_guid) {
        PlaybackSource::File {
            track_guid: item.track_guid.clone(),
        }
    } else {
        PlaybackSource::Stream {
            candidates: item.candidates.clone(),
        }
    }
}

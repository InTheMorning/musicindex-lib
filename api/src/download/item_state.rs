//! Library state words and actions (musicindex ADR 0126 R-LIBRARY-2 and R-LIBRARY-3).
use super::DownloadJobState;
use musicindex_language::{Language, Message, Value};
use serde::{Deserialize, Serialize};

/// The state shared by a Library item and its download
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum LibraryItemState {
    /// The item is absent from the Library.
    NotInLibrary,
    /// The item is in the Library without a download.
    InLibrary,
    /// The item waits for a download slot.
    Queued,
    /// The item has a running download.
    Downloading { fraction: f64 },
    /// Some tracks have files.
    Partly { downloaded: u32, of: u32 },
    /// Each track has a file.
    Downloaded,
    /// A download used all its tries.
    Failed,
}
/// The action of a tap on the state control
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DownloadTap {
    /// Adds the item.
    AddToLibrary,
    /// Opens the item menu.
    More,
    /// Stops the download.
    StopDownload,
    /// Starts the download again.
    RetryDownload,
}
/// The semantic color role of a state control
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemColorRole {
    /// The secondary text color.
    Secondary,
    /// The accent color.
    Accent,
    /// The warning color.
    Warning,
}
impl LibraryItemState {
    /// Gives the screen reader word
    #[must_use]
    pub fn word(&self, language: Language) -> String {
        match self {
            Self::NotInLibrary => language.text(Message::DownloadNotInLibrary, &[]),
            Self::InLibrary => language.text(Message::DownloadInLibrary, &[]),
            Self::Queued => language.text(Message::DownloadQueued, &[]),
            Self::Downloading { fraction } => language.text(
                Message::DownloadPercent,
                &[(
                    "percent",
                    Value::Decimal {
                        value: (bounded(*fraction) * 100.0).round().abs(),
                        minimum: 0,
                        maximum: 0,
                        rounding: musicindex_language::Rounding::HalfEven,
                    },
                )],
            ),
            Self::Partly { downloaded, of } => language.text(
                Message::DownloadPartly,
                &[
                    ("downloaded", Value::Count(i64::from(*downloaded))),
                    ("total", Value::Count(i64::from(*of))),
                ],
            ),
            Self::Downloaded => language.text(Message::DownloadDownloaded, &[]),
            Self::Failed => language.text(Message::DownloadFailed, &[]),
        }
    }
    /// Gives the screen reader word with the reason for a queued download
    #[must_use]
    pub fn word_with_reason(&self, reason: Option<&str>, language: Language) -> String {
        match (self, reason) {
            (Self::Queued, Some(reason)) => language.text(
                Message::DownloadQueuedWithReason,
                &[("reason", Value::Text(reason))],
            ),
            _ => self.word(language),
        }
    }
    /// Gives the release page word
    #[must_use]
    pub fn page_word(&self, language: Language) -> String {
        match self {
            Self::NotInLibrary => language.text(Message::ActionAddToLibrary, &[]),
            Self::Partly { .. } => language.text(Message::DownloadPagePartly, &[]),
            Self::Downloading { .. } => language.text(Message::DownloadPageRunning, &[]),
            _ => self.word(language),
        }
    }
    /// Gives the state control action
    #[must_use]
    pub fn tap(&self) -> DownloadTap {
        match self {
            Self::NotInLibrary => DownloadTap::AddToLibrary,
            Self::Queued | Self::Downloading { .. } => DownloadTap::StopDownload,
            Self::Failed => DownloadTap::RetryDownload,
            _ => DownloadTap::More,
        }
    }
    /// Gives the tap action for the player state icon
    ///
    /// Each state gives `DownloadTap::More` (musicindex ADR 0126 R-LIBRARY-6 item 1).
    #[must_use]
    pub fn player_tap(&self) -> DownloadTap {
        DownloadTap::More
    }
    /// Gives the state control color role
    #[must_use]
    pub fn color_role(&self) -> ItemColorRole {
        match self {
            Self::NotInLibrary => ItemColorRole::Secondary,
            Self::Failed => ItemColorRole::Warning,
            _ => ItemColorRole::Accent,
        }
    }
}
/// Gives the state of one track, with the job before the file
#[must_use]
pub fn track_item_state(
    in_library: bool,
    has_file: bool,
    job: Option<DownloadJobState>,
    fraction: Option<f64>,
) -> LibraryItemState {
    match job {
        Some(DownloadJobState::Queued) => LibraryItemState::Queued,
        Some(DownloadJobState::Running) => LibraryItemState::Downloading {
            fraction: bounded(fraction.unwrap_or(0.0)),
        },
        Some(DownloadJobState::Failed) => LibraryItemState::Failed,
        None if has_file => LibraryItemState::Downloaded,
        None if in_library => LibraryItemState::InLibrary,
        None => LibraryItemState::NotInLibrary,
    }
}
/// Gives the release state from its track states
#[must_use]
pub fn release_item_state(in_library: bool, tracks: &[LibraryItemState]) -> LibraryItemState {
    let downloaded = tracks
        .iter()
        .filter(|s| **s == LibraryItemState::Downloaded)
        .count();
    let running: Vec<f64> = tracks
        .iter()
        .filter_map(|s| {
            if let LibraryItemState::Downloading { fraction } = s {
                Some(bounded(*fraction))
            } else {
                None
            }
        })
        .collect();
    if !running.is_empty() {
        #[expect(
            clippy::cast_precision_loss,
            reason = "Swift uses Double for the release fraction"
        )]
        let fraction = (downloaded as f64 + running.iter().sum::<f64>()) / tracks.len() as f64;
        return LibraryItemState::Downloading { fraction };
    }
    if tracks.contains(&LibraryItemState::Queued) {
        return LibraryItemState::Queued;
    }
    if tracks.contains(&LibraryItemState::Failed) {
        return LibraryItemState::Failed;
    }
    if downloaded > 0 {
        return if downloaded == tracks.len() {
            LibraryItemState::Downloaded
        } else {
            LibraryItemState::Partly {
                downloaded: u32::try_from(downloaded).unwrap_or(u32::MAX),
                of: u32::try_from(tracks.len()).unwrap_or(u32::MAX),
            }
        };
    }
    if in_library {
        LibraryItemState::InLibrary
    } else {
        LibraryItemState::NotInLibrary
    }
}
pub(super) fn bounded(fraction: f64) -> f64 {
    if fraction.is_finite() {
        fraction.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

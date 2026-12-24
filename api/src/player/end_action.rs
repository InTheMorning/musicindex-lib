//! The queue end setting (Rainbrook ADR 0034).

use musicindex_language::{Language, Message};
use serde::{Deserialize, Serialize};

/// The app reads and writes this key for the end action
pub const END_ACTION_KEY: &str = "rainbrook.queue.endAction";
/// The app removes this old Boolean key after migration
pub const THEN_PLAY_STATION_KEY: &str = "rainbrook.queue.thenPlayStation";

/// The app applies this action when the queue ends
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum QueueEndAction {
    /// The app stops playback and shows the first item of the context at 0:00.
    Stop,
    /// The app plays its selected station. With no station, the action is the same as `Stop`.
    PlayStation,
    /// The app starts the context again.
    RepeatContext,
}
impl QueueEndAction {
    /// Gives the text that the app stores
    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            Self::Stop => "stop",
            Self::PlayStation => "playStation",
            Self::RepeatContext => "repeatContext",
        }
    }
    /// Gives the label that the app shows
    #[must_use]
    pub fn label(self, language: Language) -> String {
        match self {
            Self::Stop => language.text(Message::QueueEndStop, &[]),
            Self::PlayStation => language.text(Message::QueueEndPlayStation, &[]),
            Self::RepeatContext => language.text(Message::QueueEndRepeatContext, &[]),
        }
    }
}

/// The app applies this setting and its store operations
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueEndActionSetting {
    /// The app uses this action.
    pub action: QueueEndAction,
    /// The app writes this text when present.
    pub write: Option<String>,
    /// The app removes the old Boolean key when true.
    pub remove_then_play_station: bool,
}

/// Gives the setting from the stored text or the old Boolean
#[must_use]
pub fn queue_end_action_setting(
    stored: Option<String>,
    then_play_station: bool,
) -> QueueEndActionSetting {
    if let Some(stored) = stored {
        let action = match stored.as_str() {
            "playStation" => QueueEndAction::PlayStation,
            "repeatContext" => QueueEndAction::RepeatContext,
            _ => QueueEndAction::Stop,
        };
        QueueEndActionSetting {
            action,
            write: None,
            remove_then_play_station: false,
        }
    } else {
        let action = if then_play_station {
            QueueEndAction::PlayStation
        } else {
            QueueEndAction::Stop
        };
        QueueEndActionSetting {
            action,
            write: Some(action.text().into()),
            remove_then_play_station: true,
        }
    }
}

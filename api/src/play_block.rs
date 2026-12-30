//! The reason that a track cannot play or download.

use musicindex_language::{Language, Message};
use serde::{Deserialize, Serialize};

/// The reason that a track cannot play or download
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlayBlock {
    /// The track is explicit and the setting is off.
    ExplicitSetting,
}

impl PlayBlock {
    /// Gives the reason in the requested language
    #[must_use]
    pub fn text(self, language: Language) -> String {
        match self {
            Self::ExplicitSetting => language.text(Message::PlayBlockExplicitSetting, &[]),
        }
    }
}

/// Checks if the explicit setting blocks a track
#[must_use]
pub fn play_block(is_explicit: bool, show_explicit: bool) -> Option<PlayBlock> {
    (is_explicit && !show_explicit).then_some(PlayBlock::ExplicitSetting)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setting_and_mark() {
        assert_eq!(play_block(false, false), None);
        assert_eq!(play_block(false, true), None);
        assert_eq!(play_block(true, false), Some(PlayBlock::ExplicitSetting));
        assert_eq!(play_block(true, true), None);
    }

    #[test]
    fn reason_text() {
        let reason = PlayBlock::ExplicitSetting;
        assert_eq!(
            reason.text(Language::En),
            "Explicit content is off in Settings."
        );
        assert_eq!(
            reason.text(Language::Fr),
            "Le contenu explicite est désactivé dans les Réglages."
        );
    }
}

//! Messages for errors that can occur when a stream starts.

use musicindex_language::{Language, Message, Value};
use serde::{Deserialize, Serialize};

/// The cause of a stream start error
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StreamStartError {
    /// The player could not play the stream.
    CouldNotPlay,
    /// The stream gave no answer in the specified time.
    NoResponse {
        /// The time limit in seconds.
        seconds: u32,
    },
    /// The live stream ended.
    Ended,
}

impl StreamStartError {
    /// Gives the error message in the selected language
    #[must_use]
    pub fn message(self, language: Language) -> String {
        match self {
            Self::CouldNotPlay => language.text(Message::PlayerCouldNotPlay, &[]),
            Self::NoResponse { seconds } => language.text(
                Message::PlayerStallBudget,
                &[("seconds", Value::Count(i64::from(seconds)))],
            ),
            Self::Ended => language.text(Message::PlayerStreamEnded, &[]),
        }
    }
}

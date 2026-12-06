//! Song trigger keys (Rainbrook ADR 0038 rule 7).
use crate::event_stream::EventStreamStatus;

/// The action for one key (Rainbrook ADR 0038 rule 7).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Action {
    /// Keep the trigger (Rainbrook ADR 0038).
    None,
    /// Give the key to the trigger (Rainbrook ADR 0038).
    Give(String),
    /// Restart the trigger with the key (Rainbrook ADR 0038).
    Restart(String),
}
/// Song keys and connection history (Rainbrook ADR 0038 rule 7).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SocketIoSongKeys {
    last_key: Option<String>,
    has_seen_live: bool,
    has_gap: bool,
}
impl SocketIoSongKeys {
    /// Records a connection status (Rainbrook ADR 0038 rule 7).
    pub fn status(&mut self, status: &EventStreamStatus) {
        if *status == EventStreamStatus::Live {
            self.has_seen_live = true;
        } else if self.has_seen_live {
            self.has_gap = true;
        }
    }
    /// Selects the action for a key (Rainbrook ADR 0038 rule 7).
    pub fn key(&mut self, key: &str) -> Action {
        let action = match self.last_key.as_deref() {
            Some(last) if last == key => Action::None,
            Some(_) if self.has_gap => Action::Restart(key.into()),
            _ => Action::Give(key.into()),
        };
        self.last_key = Some(key.into());
        self.has_gap = false;
        action
    }
    /// Ends a gap after a repeated state (Rainbrook ADR 0038 rule 7).
    pub fn repeated_state(&mut self) {
        self.has_gap = false;
    }
    /// Starts a session without clearing connection history (Rainbrook ADR 0038 rule 7).
    pub fn new_session(&mut self) {
        self.last_key = None;
    }
    /// Clears the key and connection history (Rainbrook ADR 0038 rule 7).
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

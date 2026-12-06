//! Relay changes (Rainbrook ADR 0036).
use crate::event::RelayEvent;

/// The effects of an event change (Rainbrook ADR 0036).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RelayEventChange {
    /// Clears the clients and relay state (Rainbrook ADR 0036).
    pub clears_relay: bool,
    /// Starts a display client (Rainbrook ADR 0036).
    pub starts_client: bool,
}
/// Selects the effects of an event change (Rainbrook ADR 0036).
#[must_use]
pub fn relay_event_change(
    current: Option<&RelayEvent>,
    new: Option<&RelayEvent>,
    playback_active: bool,
    client_exists: bool,
) -> RelayEventChange {
    let changed = current != new;
    RelayEventChange {
        clears_relay: changed,
        starts_client: playback_active && new.is_some() && (!client_exists || changed),
    }
}

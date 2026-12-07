//! Relay client state without transport or timers (Rainbrook ADR 0008 and ADR 0032).

/// Relay event changes (Rainbrook ADR 0036).
pub mod change;
/// Buffered display delay (Rainbrook ADR 0008).
pub mod display_timing;
/// Engine.IO and Socket.IO packets (Rainbrook ADR 0032).
pub mod engine_io;
/// Relay address parsing (Rainbrook ADR 0008).
pub mod event;
/// Snapshot and SSE client state (Rainbrook ADR 0008 and ADR 0018).
pub mod event_stream;
/// The live value of a live item and its discovery document (Studio ADR 0323 item 4,
/// relay ADR 0015).
pub mod live_item;
/// Live value payloads (Rainbrook ADR 0012).
pub mod live_value;
/// Remote display payloads (Rainbrook ADR 0032 and ADR 0038).
pub mod remote_value_display;
/// Engine.IO polling client state (Rainbrook ADR 0032).
pub mod socket_io;
/// Song keys across connection gaps (Rainbrook ADR 0038).
pub mod song_keys;
/// SSE line parsing (Rainbrook ADR 0008).
pub mod sse;
/// Track display payloads (Rainbrook ADR 0008 and ADR 0031).
pub mod track_display;

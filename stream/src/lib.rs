//! The stream side of a client app: the ICY text, the HLS text, the ICY sync and the HLS
//! playlists (musicindex ADR 0117 R-CORE-1).
//!
//! The app reads the metadata of its player and gets each playlist through its own network API.
//! It gives each text, each playlist body and each relay display state to this crate. The crate
//! has no network call, no thread, no timer and no async runtime (musicindex ADR 0121 R-IO-1).
//! The rules are in the Rainbrook ADRs that each module names.

/// The variants of an HLS master playlist (Rainbrook ADR 0020).
pub mod hls_master_playlist;
/// The target duration of an HLS media playlist (Rainbrook ADR 0035).
pub mod hls_media_playlist;
/// The seek window of an HLS stream (Rainbrook ADR 0035).
pub mod hls_window;
/// The sync of the relay display states with the ICY text (Rainbrook ADR 0011, 0024, 0027, 0028 and 0030).
pub mod icy_sync;
/// The ICY text, the ICY title and the segment frame (Rainbrook ADR 0025, 0027 and 0030).
pub mod icy_title;
/// The station title and image of the dead block (Rainbrook ADR 0028).
pub mod station_identity;
/// The display lines (Rainbrook ADR 0019 and ADR 0031).
pub mod track_lines;

mod text;

/// The relay display session of one playback.
pub mod display_session;

//! The publisher kind, the artist group and the curator row of a publisher feed,
//! and the text of a row.
//!
//! musicindex ADR 0117 R-CORE-1 puts this client logic in one crate, because the
//! website, HitIt and Rainbrook use it. The case file `cases/publisher-cases.json`
//! is the contract of the subject (R-CORE-5). Each case names the record that owns
//! its rule.
//!
//! - [`roles`]: the known roles of a feed and the role label (musicindex ADR 0097
//!   and ADR 0102).
//! - [`names`]: the name match of a release artist and a feed (musicindex ADR 0067
//!   items 79 and 80).
//! - [`kind`]: the kind of a publisher feed and its artist group (musicindex ADR
//!   0057 R-SITE-15 and ADR 0067 item 79).
//! - [`release_artist`]: the artist row of a release (musicindex ADR 0057
//!   R-ARTIST-2, ADR 0067 items 93 and 101, Stophammer ADR 0070 §4).
//! - [`link_state`]: the four states of a link, their words, their marker and
//!   the works of an entity page (musicindex ADR 0143).
//! - [`curators`]: the curator rows of the Playlists browse (musicindex ADR 0119
//!   R-CURATOR-7 to R-CURATOR-9).
//! - [`row_text`]: the credit line and the type word of a row (musicindex ADR
//!   0180 R-CLIENT-3 and R-CLIENT-4).
//!
//! The crate has no I/O. The app reads the rows from the node and formats each
//! date.

pub mod curators;
pub mod kind;
pub mod link_state;
pub mod names;
mod placeholder;
pub mod release_artist;
pub mod roles;
pub mod row_text;

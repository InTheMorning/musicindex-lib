//! The feed parse of the suite with no network call.
//!
//! - [`read_values`] reads the text of a feed with `stophammer-parser` and the
//!   profile `stophammer` (musicindex ADR 0101 R-FEED-1). `musicindex-fetch`
//!   calls it after its fetch.
//! - [`image_url`] gives the image URL of an item (musicindex ADR 0096
//!   R-IMAGE-1).
//! - [`funding_url`] gives the funding link of an item (musicindex ADR 0101
//!   R-TAG-12).
//! - [`parse_private_feed`] gives the values of a private feed that a client app
//!   adds by its URL (musicindex ADR 0124 R-PRIVATE-1).
//!
//! The crate has no network call, no timer and no store (musicindex ADR 0121
//! R-IO-1). The app fetches the text.

pub mod cover;
mod funding;
mod image;
mod private;
pub mod sources;

pub use cover::{CoverAddressError, CoverSide, DEFAULT_COVER_BASE, cover_address, cover_key};
pub use funding::{MAX_FUNDING_URL_CHARS, funding_url, is_funding_url};
pub use image::{MAX_IMAGE_URL_CHARS, good_image_url, image_url};
pub use private::{
    AudioEnclosure, PrivateFeed, PrivateFeedError, PrivateItem, Recipient, ValueBlock,
    parse_private_feed,
};
pub use sources::{
    AlternateInput, CandidateKind, EnclosureInput, ItemMedia, MediaCandidate, MediaKind,
    NO_AUDIO_SECONDS, PlayableTypes, SourceAction, SourceFailure, SourceInput, SourceTrial,
    alternate_sources, canonical_type, filter_candidates, media_candidates, media_versions,
    selected_candidates,
};
pub use stophammer_parser;

use stophammer_parser::{FeedValues, ParseError};

/// Reads the text of a feed with the profile `stophammer`, with no
/// required-field check (musicindex ADR 0101 R-FEED-1 and R-FEED-2).
///
/// # Errors
///
/// Gives the [`ParseError`] of the parser when the text is not XML or has no
/// `channel`.
pub fn read_values(text: &str) -> Result<FeedValues, ParseError> {
    stophammer_parser::profile::stophammer().read(text)
}

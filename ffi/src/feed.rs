//! The private feed subject: the crate `musicindex-feed` (musicindex ADR 0124
//! R-PRIVATE-1).
//!
//! The app fetches the text of the feed and gives it to [`parse_private_feed`].
//! Each type copies a crate type, because UniFFI cannot export a type of a
//! different crate. The function calls the crate, so the rules have one copy.

use std::sync::{Mutex, PoisonError};

use musicindex_feed::{
    self as feed, AudioEnclosure, PrivateFeedError as CrateError, PrivateItem, Recipient,
    ValueBlock,
};

/// The side length of a square cover copy
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum CoverSide {
    /// A side of 192 pixels
    Px192,
    /// A side of 512 pixels
    Px512,
}

impl From<CoverSide> for feed::CoverSide {
    fn from(side: CoverSide) -> Self {
        match side {
            CoverSide::Px192 => Self::Px192,
            CoverSide::Px512 => Self::Px512,
        }
    }
}

/// The cause of an invalid cover address
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Error)]
pub enum CoverAddressError {
    /// The base fails the text check
    Base,
}

impl std::fmt::Display for CoverAddressError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Base => feed::CoverAddressError::Base.fmt(f),
        }
    }
}

impl std::error::Error for CoverAddressError {}

impl From<feed::CoverAddressError> for CoverAddressError {
    fn from(error: feed::CoverAddressError) -> Self {
        match error {
            feed::CoverAddressError::Base => Self::Base,
        }
    }
}

/// Gives the default base URL for cover copies
#[uniffi::export]
#[must_use]
pub fn default_cover_base() -> String {
    feed::DEFAULT_COVER_BASE.to_owned()
}

/// Gives the key of the original cover URL
#[uniffi::export]
#[must_use]
pub fn cover_key(cover_url: &str) -> String {
    feed::cover_key(cover_url)
}

/// Gives the address of a cover copy
///
/// # Errors
///
/// Gives [`CoverAddressError::Base`] if the base fails the text check.
#[uniffi::export]
pub fn cover_address(
    base: &str,
    cover_url: &str,
    side: CoverSide,
) -> Result<String, CoverAddressError> {
    Ok(feed::cover_address(base, cover_url, side.into())?)
}

/// The values of a private feed.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PrivateFeed {
    pub is_explicit: bool,
    /// The URL that the app gave, with no change.
    pub url: String,
    /// The `podcast:guid` of the channel, or `None`.
    pub feed_guid: Option<String>,
    /// The title of the channel, or `None`.
    pub title: Option<String>,
    /// The text of `podcast:medium`, for example `music` or `podcast`.
    pub medium: String,
    /// The `itunes:author` of the channel, or `None`.
    pub author: Option<String>,
    /// The description of the channel with no HTML, or `None`.
    pub description: Option<String>,
    /// The image URL of the channel, or `None`.
    pub image_url: Option<String>,
    /// The `podcast:value` blocks of the channel.
    pub value_blocks: Vec<PrivateFeedValueBlock>,
    /// The items with an audio enclosure, in feed order.
    pub items: Vec<PrivateFeedItem>,
}

/// One item of a private feed: an episode or a track.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PrivateFeedItem {
    pub is_explicit: bool,
    /// The `guid` of the item, or `None`.
    pub guid: Option<String>,
    /// The title of the item, or `None`.
    pub title: Option<String>,
    /// The `itunes:author` of the item, or `None`.
    pub author: Option<String>,
    /// The description of the item with no HTML, or `None`.
    pub description: Option<String>,
    /// The `pubDate` as Unix seconds, or `None`.
    pub pub_date: Option<i64>,
    /// The duration in seconds, or `None`.
    pub duration_secs: Option<i64>,
    /// The `itunes:episode` number, or `None`.
    pub track_number: Option<i64>,
    /// The `itunes:season` number, or `None`.
    pub season: Option<i64>,
    /// The audio file of the item.
    pub enclosure: PrivateFeedEnclosure,
    /// The image URL of the item, else of the channel, or `None`.
    pub image_url: Option<String>,
    /// The `podcast:value` blocks of the item.
    pub value_blocks: Vec<PrivateFeedValueBlock>,
    /// `true` when the item has a value time split with a remote item.
    pub has_songs: bool,
}

/// The audio file of an item.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PrivateFeedEnclosure {
    /// The first source URL.
    pub url: String,
    /// The MIME type of the first candidate, if present.
    pub mime_type: Option<String>,
    /// The length in bytes, or `None`.
    pub bytes: Option<i64>,
    /// The media candidates in trial sequence.
    pub candidates: Vec<MediaCandidate>,
    pub versions: Vec<MediaCandidate>,
}

/// One `podcast:value` block.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PrivateFeedValueBlock {
    /// The `type` of the block, for example `lightning`.
    pub value_type: String,
    /// The `method` of the block, or `None`.
    pub method: Option<String>,
    /// The recipients of the block, in feed order.
    pub recipients: Vec<PrivateFeedRecipient>,
}

/// One `podcast:valueRecipient`.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PrivateFeedRecipient {
    /// The `name`, or `None`.
    pub name: Option<String>,
    /// The `type`: `node`, `lnaddress` or the text of the feed.
    pub route_type: String,
    /// The `address`.
    pub address: String,
    /// The `customKey`, or `None`.
    pub custom_key: Option<String>,
    /// The `customValue`, or `None`.
    pub custom_value: Option<String>,
    /// The `split` text as the feed gives it, or `None`. `split_amount` reads it.
    pub split: Option<String>,
    /// `true` when the recipient is a fee.
    pub fee: bool,
}

/// The cause when the function does not accept a feed (R-PRIVATE-5).
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Error)]
pub enum PrivateFeedError {
    /// The parser cannot read the text: it is not XML or it has no `channel`.
    Unreadable {
        /// The text of the parser error. The name is not `message`, because the
        /// Kotlin exception has a field `message`.
        detail: String,
    },
    /// The channel has no `podcast:medium` tag.
    NoMedium,
    /// No item has an audio enclosure.
    NoAudioEnclosure,
}

impl std::fmt::Display for PrivateFeedError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for PrivateFeedError {}

impl From<CrateError> for PrivateFeedError {
    fn from(error: CrateError) -> Self {
        match error {
            CrateError::Unreadable { message } => Self::Unreadable { detail: message },
            CrateError::NoMedium => Self::NoMedium,
            CrateError::NoAudioEnclosure => Self::NoAudioEnclosure,
        }
    }
}

/// Parses the text of a private feed that the app fetched from `url`
/// (musicindex ADR 0124 R-PRIVATE-1).
///
/// # Errors
///
/// Gives `NoMedium` for a feed with no `podcast:medium` tag, `NoAudioEnclosure`
/// for a feed with no audio enclosure, and `Unreadable` for a text that the
/// parser cannot read.
#[uniffi::export]
pub fn parse_private_feed(text: &str, url: &str) -> Result<PrivateFeed, PrivateFeedError> {
    Ok(feed::parse_private_feed(text, url)?.into())
}
impl From<feed::PrivateFeed> for PrivateFeed {
    fn from(found: feed::PrivateFeed) -> Self {
        Self {
            url: found.url,
            is_explicit: found.is_explicit,
            feed_guid: found.feed_guid,
            title: found.title,
            medium: found.medium,
            author: found.author,
            description: found.description,
            image_url: found.image_url,
            value_blocks: blocks(found.value_blocks),
            items: found.items.into_iter().map(item).collect(),
        }
    }
}

fn item(item: PrivateItem) -> PrivateFeedItem {
    let AudioEnclosure {
        url,
        mime_type,
        bytes,
        candidates,
        versions,
    } = item.enclosure;
    PrivateFeedItem {
        guid: item.guid,
        is_explicit: item.is_explicit,
        title: item.title,
        author: item.author,
        description: item.description,
        pub_date: item.pub_date,
        duration_secs: item.duration_secs,
        track_number: item.track_number,
        season: item.season,
        enclosure: PrivateFeedEnclosure {
            url,
            mime_type,
            bytes,
            candidates: candidates.into_iter().map(Into::into).collect(),
            versions: versions.into_iter().map(Into::into).collect(),
        },
        image_url: item.image_url,
        value_blocks: blocks(item.value_blocks),
        has_songs: item.has_songs,
    }
}

fn blocks(blocks: Vec<ValueBlock>) -> Vec<PrivateFeedValueBlock> {
    blocks
        .into_iter()
        .map(|block| PrivateFeedValueBlock {
            value_type: block.value_type,
            method: block.method,
            recipients: block.recipients.into_iter().map(recipient).collect(),
        })
        .collect()
}

fn recipient(recipient: Recipient) -> PrivateFeedRecipient {
    PrivateFeedRecipient {
        name: recipient.name,
        route_type: recipient.route_type,
        address: recipient.address,
        custom_key: recipient.custom_key,
        custom_value: recipient.custom_value,
        split: recipient.split,
        fee: recipient.fee,
    }
}

impl From<PrivateFeed> for feed::PrivateFeed {
    fn from(v: PrivateFeed) -> Self {
        Self {
            url: v.url,
            feed_guid: v.feed_guid,
            is_explicit: v.is_explicit,
            title: v.title,
            medium: v.medium,
            author: v.author,
            description: v.description,
            image_url: v.image_url,
            value_blocks: v.value_blocks.into_iter().map(Into::into).collect(),
            items: v.items.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<PrivateFeedItem> for PrivateItem {
    fn from(v: PrivateFeedItem) -> Self {
        Self {
            guid: v.guid,
            title: v.title,
            is_explicit: v.is_explicit,
            author: v.author,
            description: v.description,
            pub_date: v.pub_date,
            duration_secs: v.duration_secs,
            track_number: v.track_number,
            season: v.season,
            enclosure: v.enclosure.into(),
            image_url: v.image_url,
            value_blocks: v.value_blocks.into_iter().map(Into::into).collect(),
            has_songs: v.has_songs,
        }
    }
}

impl From<PrivateFeedEnclosure> for AudioEnclosure {
    fn from(v: PrivateFeedEnclosure) -> Self {
        Self {
            url: v.url,
            mime_type: v.mime_type,
            bytes: v.bytes,
            candidates: v.candidates.into_iter().map(Into::into).collect(),
            versions: v.versions.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<PrivateFeedValueBlock> for ValueBlock {
    fn from(v: PrivateFeedValueBlock) -> Self {
        Self {
            value_type: v.value_type,
            method: v.method,
            recipients: v.recipients.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<PrivateFeedRecipient> for Recipient {
    fn from(v: PrivateFeedRecipient) -> Self {
        Self {
            name: v.name,
            route_type: v.route_type,
            address: v.address,
            custom_key: v.custom_key,
            custom_value: v.custom_value,
            split: v.split,
            fee: v.fee,
        }
    }
}

/// The URL and MIME type of an RSS enclosure.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct MediaEnclosureInput {
    pub url: String,
    pub mime_type: Option<String>,
}

/// One `podcast:alternateEnclosure` with its source URLs in feed sequence.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct MediaAlternateInput {
    pub mime_type: Option<String>,
    pub sources: Vec<String>,
    pub title: Option<String>,
    pub bitrate: Option<i64>,
    pub height: Option<i64>,
    pub lang: Option<String>,
    pub codecs: Option<String>,
    pub rel: Option<String>,
    pub default: bool,
}

/// The RSS enclosure and `podcast:alternateEnclosure` elements of an item.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ItemMedia {
    pub enclosure: Option<MediaEnclosureInput>,
    pub alternates: Vec<MediaAlternateInput>,
}

impl From<ItemMedia> for feed::ItemMedia {
    fn from(item: ItemMedia) -> Self {
        Self {
            enclosure: item.enclosure.map(|enclosure| feed::EnclosureInput {
                url: enclosure.url,
                mime_type: enclosure.mime_type,
            }),
            alternates: item
                .alternates
                .into_iter()
                .map(|alternate| feed::AlternateInput {
                    mime_type: alternate.mime_type,
                    sources: alternate.sources,
                    title: alternate.title,
                    bitrate: alternate.bitrate,
                    height: alternate.height,
                    lang: alternate.lang,
                    codecs: alternate.codecs,
                    rel: alternate.rel,

                    default: alternate.default,
                })
                .collect(),
        }
    }
}

/// The group of a media candidate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum MediaCandidateKind {
    DefaultAlternate,
    Enclosure,
    Alternate,
}

impl From<feed::CandidateKind> for MediaCandidateKind {
    fn from(kind: feed::CandidateKind) -> Self {
        match kind {
            feed::CandidateKind::DefaultAlternate => Self::DefaultAlternate,
            feed::CandidateKind::Enclosure => Self::Enclosure,
            feed::CandidateKind::Alternate => Self::Alternate,
        }
    }
}

impl From<MediaCandidateKind> for feed::CandidateKind {
    fn from(kind: MediaCandidateKind) -> Self {
        match kind {
            MediaCandidateKind::DefaultAlternate => Self::DefaultAlternate,
            MediaCandidateKind::Enclosure => Self::Enclosure,
            MediaCandidateKind::Alternate => Self::Alternate,
        }
    }
}

/// One media file and its source URLs in trial sequence.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct MediaCandidate {
    pub kind: MediaCandidateKind,
    pub mime_type: Option<String>,
    pub sources: Vec<String>,
    pub title: Option<String>,
    pub bitrate: Option<i64>,
    pub height: Option<i64>,
    pub lang: Option<String>,
    pub codecs: Option<String>,
    pub rel: Option<String>,
}

impl From<feed::MediaCandidate> for MediaCandidate {
    fn from(candidate: feed::MediaCandidate) -> Self {
        Self {
            kind: candidate.kind.into(),
            mime_type: candidate.mime_type,
            sources: candidate.sources,
            title: candidate.title,
            bitrate: candidate.bitrate,
            height: candidate.height,
            lang: candidate.lang,
            codecs: candidate.codecs,
            rel: candidate.rel,
        }
    }
}

impl From<MediaCandidate> for feed::MediaCandidate {
    fn from(candidate: MediaCandidate) -> Self {
        Self {
            kind: candidate.kind.into(),
            mime_type: candidate.mime_type,
            sources: candidate.sources,
            title: candidate.title,
            bitrate: candidate.bitrate,
            height: candidate.height,
            lang: candidate.lang,
            codecs: candidate.codecs,
            rel: candidate.rel,
        }
    }
}

/// Keeps the candidates of a record that the app can play, in the same sequence.
/// A candidate with no MIME type stays. An empty list permits all MIME types
/// (musicindex ADR 0150 R-SOURCEORDER-3 item 5).
#[uniffi::export]
#[must_use]
pub fn filter_candidates(
    candidates: Vec<MediaCandidate>,
    playable_types: Vec<String>,
) -> Vec<MediaCandidate> {
    let playable = if playable_types.is_empty() {
        feed::PlayableTypes::Any
    } else {
        feed::PlayableTypes::Only(playable_types)
    };
    feed::filter_candidates(candidates.into_iter().map(Into::into).collect(), &playable)
        .into_iter()
        .map(Into::into)
        .collect()
}

/// Gives playable candidates in the sequence of musicindex ADR 0150 R-SOURCEORDER-1.
/// The value `None` for `playable_types` permits all MIME types.
#[uniffi::export]
#[must_use]
pub fn media_candidates(
    item: ItemMedia,
    playable_types: Option<Vec<String>>,
) -> Vec<MediaCandidate> {
    let playable = playable_types.map_or(feed::PlayableTypes::Any, feed::PlayableTypes::Only);
    feed::media_candidates(&item.into(), &playable)
        .into_iter()
        .map(Into::into)
        .collect()
}

/// Gives playable versions in feed sequence.
#[uniffi::export]
#[must_use]
pub fn media_versions(item: ItemMedia, playable_types: Option<Vec<String>>) -> Vec<MediaCandidate> {
    let playable = playable_types.map_or(feed::PlayableTypes::Any, feed::PlayableTypes::Only);
    feed::media_versions(&item.into(), &playable)
        .into_iter()
        .map(Into::into)
        .collect()
}

/// Gives the selected candidate first.
#[uniffi::export]
#[must_use]
pub fn selected_candidates(
    candidates: Vec<MediaCandidate>,
    selected: MediaCandidate,
) -> Vec<MediaCandidate> {
    let candidates: Vec<_> = candidates.into_iter().map(Into::into).collect();
    feed::selected_candidates(&candidates, &selected.into())
        .into_iter()
        .map(Into::into)
        .collect()
}

/// The Audio or Video type of a candidate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum MediaKind {
    Audio,
    Video,
}

impl From<feed::MediaKind> for MediaKind {
    fn from(kind: feed::MediaKind) -> Self {
        match kind {
            feed::MediaKind::Audio => Self::Audio,
            feed::MediaKind::Video => Self::Video,
        }
    }
}

/// Gives the Audio or Video type of a candidate.
#[uniffi::export]
#[must_use]
pub fn candidate_media_kind(candidate: MediaCandidate) -> MediaKind {
    feed::MediaCandidate::from(candidate).media_kind().into()
}

/// The cause of a `SourceInput::Failed` input.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SourceFailure {
    Http { status: u16 },
    Transport,
    Refused,
    Undecodable,
    NoAudio,
}

impl From<SourceFailure> for feed::SourceFailure {
    fn from(failure: SourceFailure) -> Self {
        match failure {
            SourceFailure::Http { status } => Self::Http { status },
            SourceFailure::Transport => Self::Transport,
            SourceFailure::Refused => Self::Refused,
            SourceFailure::Undecodable => Self::Undecodable,
            SourceFailure::NoAudio => Self::NoAudio,
        }
    }
}

impl From<feed::SourceFailure> for SourceFailure {
    fn from(failure: feed::SourceFailure) -> Self {
        match failure {
            feed::SourceFailure::Http { status } => Self::Http { status },
            feed::SourceFailure::Transport => Self::Transport,
            feed::SourceFailure::Refused => Self::Refused,
            feed::SourceFailure::Undecodable => Self::Undecodable,
            feed::SourceFailure::NoAudio => Self::NoAudio,
        }
    }
}

/// An input from the app.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SourceInput {
    Start,
    Failed {
        failure: SourceFailure,
    },
    AudioStarted,
    /// The recovery of the player ended with no playback after the first audio.
    RecoveryEnded,
    TrySameSource,
}

impl From<SourceInput> for feed::SourceInput {
    fn from(input: SourceInput) -> Self {
        match input {
            SourceInput::Start => Self::Start,
            SourceInput::Failed { failure } => Self::Failed(failure.into()),
            SourceInput::AudioStarted => Self::AudioStarted,
            SourceInput::RecoveryEnded => Self::RecoveryEnded,
            SourceInput::TrySameSource => Self::TrySameSource,
        }
    }
}

/// The result for the app after one input.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SourceAction {
    Try {
        candidate: u32,
        source: u32,
        url: String,
        mime_type: Option<String>,
        no_audio_seconds: u32,
        media_kind: MediaKind,
    },
    LoadError {
        last: Option<SourceFailure>,
    },
    Keep,
}

impl From<feed::SourceAction> for SourceAction {
    fn from(action: feed::SourceAction) -> Self {
        match action {
            feed::SourceAction::Try {
                candidate,
                source,
                url,
                mime_type,
                no_audio_seconds,
                media_kind,
            } => Self::Try {
                candidate,
                source,
                url,
                mime_type,
                no_audio_seconds,
                media_kind: media_kind.into(),
            },
            feed::SourceAction::LoadError { last } => Self::LoadError {
                last: last.map(Into::into),
            },
            feed::SourceAction::Keep => Self::Keep,
        }
    }
}

/// Gives the time limit in seconds for the first audio from each source.
#[uniffi::export]
#[must_use]
pub fn no_audio_seconds() -> u32 {
    feed::NO_AUDIO_SECONDS
}

/// The trial of the media sources in candidate sequence.
#[derive(Debug, uniffi::Object)]
pub struct SourceTrial {
    machine: Mutex<feed::SourceTrial>,
}

#[uniffi::export]
impl SourceTrial {
    /// Creates a trial with the given candidate sequence.
    #[uniffi::constructor]
    #[must_use]
    pub fn new(candidates: Vec<MediaCandidate>) -> Self {
        Self {
            machine: Mutex::new(feed::SourceTrial::new(
                candidates.into_iter().map(Into::into).collect(),
            )),
        }
    }

    /// Applies one input from the app and gives one result.
    pub fn step(&self, input: SourceInput) -> SourceAction {
        self.machine
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .step(input.into())
            .into()
    }
}

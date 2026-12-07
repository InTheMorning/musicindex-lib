//! The private feed of a client app (musicindex ADR 0124 R-PRIVATE-1 and
//! R-PRIVATE-5).
//!
//! A listener adds a private feed by its URL. The app fetches the text and gives
//! it to [`parse_private_feed`]. The function requires a `podcast:medium` tag
//! and one or more audio enclosures. It accepts each medium (R-PRIVATE-1
//! item 2).

use std::fmt;

use stophammer_parser::types::IngestAlternateEnclosure;
use stophammer_parser::{
    FeedValues, IngestPaymentRoute, IngestTrackData, IngestValueBlock, RouteType,
};

use crate::image::{good_image_url, image_url};

/// The values of a private feed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrivateFeed {
    /// The URL that the app gave, with no change. The app stores it
    /// (R-PRIVATE-3 item 1).
    pub url: String,
    /// The `podcast:guid` of the channel, or `None`.
    pub feed_guid: Option<String>,
    /// The title of the channel, or `None`.
    pub title: Option<String>,
    /// The text of `podcast:medium`, trimmed, for example `music` or
    /// `podcast`. It is never empty.
    pub medium: String,
    /// The `itunes:author` of the channel, or `None`.
    pub author: Option<String>,
    /// The description of the channel with no HTML, or `None`.
    pub description: Option<String>,
    /// The image URL of the channel: an `http` or `https` URL of a maximum of
    /// [`crate::MAX_IMAGE_URL_CHARS`] characters (musicindex ADR 0096
    /// R-IMAGE-1 item 3), or `None`.
    pub image_url: Option<String>,
    /// The `podcast:value` blocks of the channel, in feed order.
    pub value_blocks: Vec<ValueBlock>,
    /// The items with an audio enclosure, in feed order. The list has one or
    /// more items.
    pub items: Vec<PrivateItem>,
}

/// One item of a private feed: an episode or a track.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrivateItem {
    /// The `guid` of the item, or `None`.
    pub guid: Option<String>,
    /// The title of the item, or `None`.
    pub title: Option<String>,
    /// The `itunes:author` of the item, or `None`. At `72a8238` the parser
    /// gives the RSS `author` when the item has no `itunes:author`. ADR 0124
    /// R-PRIVATE-4 item 3 needs only `itunes:author`, so this case stays open
    /// until the parser gives the two values separately (feed task 001).
    pub author: Option<String>,
    /// The description of the item with no HTML, or `None`.
    pub description: Option<String>,
    /// The `pubDate` as Unix seconds, or `None`.
    pub pub_date: Option<i64>,
    /// The `itunes:duration` in seconds, or `None`.
    pub duration_secs: Option<i64>,
    /// The `itunes:episode` number, or `None`.
    pub track_number: Option<i64>,
    /// The `itunes:season` number, or `None`.
    pub season: Option<i64>,
    /// The audio file of the item.
    pub enclosure: AudioEnclosure,
    /// The image URL of the item from [`crate::image_url`]. It is the image of
    /// the channel when the item has none.
    pub image_url: Option<String>,
    /// The `podcast:value` blocks of the item, in feed order. The function does
    /// not copy the blocks of the channel to the item.
    pub value_blocks: Vec<ValueBlock>,
}

/// The audio file of an item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioEnclosure {
    /// The URL of the file.
    pub url: String,
    /// The MIME type, for example `audio/mpeg`. It starts with `audio/`.
    pub mime_type: String,
    /// The length in bytes, or `None`.
    pub bytes: Option<i64>,
}

/// One `podcast:value` block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueBlock {
    /// The `type` of the block, for example `lightning`. A missing type is
    /// `lightning`.
    pub value_type: String,
    /// The `method` of the block, for example `keysend`, or `None`.
    pub method: Option<String>,
    /// The recipients of the block, in feed order. A block can have none.
    pub recipients: Vec<Recipient>,
}

/// One `podcast:valueRecipient`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recipient {
    /// The `name`, or `None`.
    pub name: Option<String>,
    /// The `type`: `node`, `lnaddress` or the text of the feed. A missing type
    /// is `node`.
    pub route_type: String,
    /// The `address`.
    pub address: String,
    /// The `customKey` as the feed gives it, or `None`.
    pub custom_key: Option<String>,
    /// The `customValue` as the feed gives it, or `None`.
    pub custom_value: Option<String>,
    /// The `split` text as the feed gives it, or `None`. `split_amount` of
    /// `musicindex-value` reads this text. The function does not change these
    /// three texts, because a payment uses them.
    pub split: Option<String>,
    /// `true` when the recipient is a fee.
    pub fee: bool,
}

/// The cause when [`parse_private_feed`] does not accept a feed. The app shows
/// a message for each cause (R-PRIVATE-5 item 2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PrivateFeedError {
    /// The parser cannot read the text: it is not XML or it has no `channel`.
    Unreadable {
        /// The text of the parser error.
        message: String,
    },
    /// The channel has no `podcast:medium` tag, or the tag is empty
    /// (R-PRIVATE-5 item 1).
    NoMedium,
    /// No item has an audio enclosure (R-PRIVATE-5 item 3).
    NoAudioEnclosure,
}

impl fmt::Display for PrivateFeedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable { message } => write!(f, "the feed cannot be read: {message}"),
            Self::NoMedium => f.write_str("the feed has no podcast:medium tag"),
            Self::NoAudioEnclosure => f.write_str("the feed has no audio enclosure"),
        }
    }
}

impl std::error::Error for PrivateFeedError {}

/// Parses the text of a private feed. `url` is the URL that the app fetched.
/// The function does not read it, and gives it back in [`PrivateFeed::url`].
///
/// An audio enclosure is the `enclosure` of an item with a MIME type that
/// starts with `audio/`. When the `enclosure` is not audio, the first
/// `podcast:alternateEnclosure` with an audio type is the audio enclosure. An
/// item with no audio enclosure is not in the result.
///
/// The function makes no network call and does not panic (musicindex ADR 0121
/// R-IO-1 and R-IO-3).
///
/// # Errors
///
/// - [`PrivateFeedError::Unreadable`] when the parser cannot read the text.
/// - [`PrivateFeedError::NoMedium`] when the channel has no `podcast:medium`
///   text. The function makes this check before the check of the enclosures.
/// - [`PrivateFeedError::NoAudioEnclosure`] when no item has an audio
///   enclosure.
pub fn parse_private_feed(text: &str, url: &str) -> Result<PrivateFeed, PrivateFeedError> {
    let feed = read_without_panic(text)?;
    let medium = non_empty(feed.raw_medium.as_deref()).ok_or(PrivateFeedError::NoMedium)?;
    let items: Vec<PrivateItem> = feed
        .tracks
        .iter()
        .filter_map(|track| private_item(&feed, track))
        .collect();
    if items.is_empty() {
        return Err(PrivateFeedError::NoAudioEnclosure);
    }
    Ok(PrivateFeed {
        url: url.to_owned(),
        feed_guid: non_empty(feed.feed_guid.as_deref()),
        title: non_empty(feed.title.as_deref()),
        medium,
        author: non_empty(feed.author_name.as_deref()),
        description: non_empty(feed.description.as_deref()),
        image_url: feed.image_url.as_deref().and_then(good_image_url),
        value_blocks: value_blocks(&feed.feed_value_blocks, &feed.feed_payment_routes),
        items,
    })
}

/// Reads the text with the parser. A panic of the parser becomes
/// [`PrivateFeedError::Unreadable`], because a panic must not go to the app
/// (musicindex ADR 0121 R-IO-3). At `72a8238` the duration parse of the parser
/// can overflow in a build with overflow checks, for example with the
/// `itunes:duration` `9223372036854775807:00`.
fn read_without_panic(text: &str) -> Result<FeedValues, PrivateFeedError> {
    match std::panic::catch_unwind(|| crate::read_values(text)) {
        Ok(Ok(feed)) => Ok(feed),
        Ok(Err(error)) => Err(PrivateFeedError::Unreadable {
            message: error.to_string(),
        }),
        Err(_) => Err(PrivateFeedError::Unreadable {
            message: "the parser stopped on this text".to_owned(),
        }),
    }
}

fn private_item(feed: &FeedValues, track: &IngestTrackData<Option<String>>) -> Option<PrivateItem> {
    Some(PrivateItem {
        guid: non_empty(track.track_guid.as_deref()),
        title: non_empty(track.title.as_deref()),
        author: non_empty(track.author_name.as_deref()),
        description: non_empty(track.description.as_deref()),
        pub_date: track.pub_date,
        duration_secs: track.duration_secs,
        track_number: track.track_number,
        season: track.season,
        enclosure: audio_enclosure(track)?,
        image_url: image_url(feed, track),
        value_blocks: value_blocks(&track.value_blocks, &track.payment_routes),
    })
}

fn audio_enclosure<R>(track: &IngestTrackData<R>) -> Option<AudioEnclosure> {
    let main = track
        .enclosure_url
        .as_deref()
        .and_then(|url| non_empty(Some(url)))
        .zip(audio_type(track.enclosure_type.as_deref()))
        .map(|(url, mime_type)| AudioEnclosure {
            url,
            mime_type,
            bytes: track.enclosure_bytes,
        });
    main.or_else(|| {
        track
            .alternate_enclosures
            .iter()
            .find_map(alternate_audio_enclosure)
    })
}

fn alternate_audio_enclosure(enclosure: &IngestAlternateEnclosure) -> Option<AudioEnclosure> {
    Some(AudioEnclosure {
        url: non_empty(Some(&enclosure.url))?,
        mime_type: audio_type(enclosure.mime_type.as_deref())?,
        bytes: enclosure.bytes,
    })
}

/// The trimmed MIME type when it starts with `audio/`, else `None`.
fn audio_type(mime_type: Option<&str>) -> Option<String> {
    let mime_type = mime_type?.trim();
    let prefix = mime_type.get(..6)?;
    prefix
        .eq_ignore_ascii_case("audio/")
        .then(|| mime_type.to_owned())
}

fn value_blocks(blocks: &[IngestValueBlock], routes: &[IngestPaymentRoute]) -> Vec<ValueBlock> {
    blocks
        .iter()
        .map(|block| ValueBlock {
            value_type: block.value_type.clone(),
            method: non_empty(block.value_method.as_deref()),
            recipients: routes
                .iter()
                .filter(|route| route.block_index == block.block_index)
                .map(recipient)
                .collect(),
        })
        .collect()
}

fn recipient(route: &IngestPaymentRoute) -> Recipient {
    Recipient {
        name: non_empty(route.recipient_name.as_deref()),
        route_type: match &route.route_type {
            RouteType::Node => "node".to_owned(),
            RouteType::Lnaddress => "lnaddress".to_owned(),
            RouteType::Other(text) => text.clone(),
        },
        address: route.address.clone(),
        custom_key: route.custom_key.clone(),
        custom_value: route.custom_value.clone(),
        split: route.split_text.clone(),
        fee: route.fee,
    }
}

/// The trimmed text, or `None` when it is missing or has only white space.
fn non_empty(text: Option<&str>) -> Option<String> {
    text.map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

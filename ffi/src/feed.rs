//! The private feed subject: the crate `musicindex-feed` (musicindex ADR 0124
//! R-PRIVATE-1).
//!
//! The app fetches the text of the feed and gives it to [`parse_private_feed`].
//! Each type copies a crate type, because UniFFI cannot export a type of a
//! different crate. The function calls the crate, so the rules have one copy.

use musicindex_feed::{
    self as feed, AudioEnclosure, PrivateFeedError as CrateError, PrivateItem, Recipient,
    ValueBlock,
};

/// The values of a private feed.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PrivateFeed {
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
}

/// The audio file of an item.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PrivateFeedEnclosure {
    /// The URL of the file.
    pub url: String,
    /// The MIME type. It starts with `audio/`.
    pub mime_type: String,
    /// The length in bytes, or `None`.
    pub bytes: Option<i64>,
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
    } = item.enclosure;
    PrivateFeedItem {
        guid: item.guid,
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
        },
        image_url: item.image_url,
        value_blocks: blocks(item.value_blocks),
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
            author: v.author,
            description: v.description,
            pub_date: v.pub_date,
            duration_secs: v.duration_secs,
            track_number: v.track_number,
            season: v.season,
            enclosure: v.enclosure.into(),
            image_url: v.image_url,
            value_blocks: v.value_blocks.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<PrivateFeedEnclosure> for AudioEnclosure {
    fn from(v: PrivateFeedEnclosure) -> Self {
        Self {
            url: v.url,
            mime_type: v.mime_type,
            bytes: v.bytes,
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

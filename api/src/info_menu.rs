//! The info menu of the player (Rainbrook ADR 0048 items 49 to 51).
//!
//! The crate gives the groups, the entries and the action of each entry. The app draws the menu and does the
//! action. It decodes no part of the feed body and makes no URL (musicindex ADR 0117 R-CORE-1).
use crate::MediumGroup;
use crate::play_feed::PlayFeed;
use crate::player::QueueItem;
use crate::url::{is_private_key, njump_url, site_feed_url};
use musicindex_language::{Language, Message, Value};
use musicindex_relay_client::live_value::LiveValuePayload;
use musicindex_relay_client::track_display::{SupportLink, TrackDisplay, support_link};

/// The song that plays, with its song identity (Rainbrook ADR 0048 item 51).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrackSong {
    /// The feed GUID. It is not empty.
    pub feed_guid: String,
    /// The item GUID. It is not empty.
    pub item_guid: String,
    /// The title of the song.
    pub title: String,
    /// The medium group of the feed. The song opens its page in this group (musicindex ADR 0149 R-PODSEARCH-5).
    pub group: MediumGroup,
}

pub(crate) struct SongSource<'a> {
    pub feed_guid: &'a str,
    pub item_guid: Option<&'a str>,
    pub group: MediumGroup,
}

pub(crate) fn song_source<'a>(
    queue: Option<&'a QueueItem>,
    payload: Option<&'a LiveValuePayload>,
) -> Option<SongSource<'a>> {
    let source = if let Some(queue) = queue {
        SongSource {
            feed_guid: &queue.feed_guid,
            item_guid: Some(&queue.track_guid),
            group: queue.group,
        }
    } else {
        let payload = payload.filter(|payload| !payload.is_dead_block)?;
        SongSource {
            feed_guid: payload.feed_guid.as_deref()?,
            item_guid: payload.item_guid.as_deref(),
            group: payload_group(payload),
        }
    };
    (!source.feed_guid.is_empty()).then_some(source)
}

/// Selects the song that plays (Rainbrook ADR 0048 item 51).
///
/// The queue item applies first, with its title and its group. Without a queue item, the value payload applies
/// when it is not a dead block, with `title` and the group of the payload (musicindex ADR 0149 R-PODSEARCH-5
/// item 5). The payload key `group` with the value `podcast` gives the group podcast. No key or each other value
/// gives the group music. The crate does not try the other group after a 404 answer. A song needs a feed GUID
/// and an item GUID that are not empty.
#[must_use]
pub fn track_song_select(
    queue: Option<&QueueItem>,
    title: &str,
    payload: Option<&LiveValuePayload>,
) -> Option<TrackSong> {
    let source = song_source(queue, payload)?;
    let item_guid = source.item_guid.filter(|guid| !guid.is_empty())?;
    Some(TrackSong {
        feed_guid: source.feed_guid.to_owned(),
        item_guid: item_guid.to_owned(),
        title: queue.map_or(title, |queue| &queue.title).to_owned(),
        group: source.group,
    })
}

/// Gives the medium group of a relay value payload (musicindex ADR 0149 R-PODSEARCH-5 item 5).
///
/// The key `group` with the value `podcast` gives the group podcast. No key or each other value gives the group
/// music. The rule applies also to a dead block and to a payload with no item GUID. An example is the feed title
/// read of a boost song (musicindex ADR 0146 R-BOOSTSONG-3 item 2).
#[must_use]
pub fn payload_group(payload: &LiveValuePayload) -> MediumGroup {
    if payload.group.as_deref() == Some(MediumGroup::Podcast.medium()) {
        MediumGroup::Podcast
    } else {
        MediumGroup::Music
    }
}

/// Selects the support links of the info menu (Rainbrook ADR 0031 items 17 and 18, ADR 0048 item 49).
///
/// A queue play gives no links. A relay track with a value that ended gives no links (Rainbrook ADR 0028). Else the links
/// are the funding links of the relay track that plays, in their sequence. No relay track gives no links.
#[must_use]
pub fn info_menu_support_links(
    queue_play: bool,
    track: Option<&TrackDisplay>,
    value_ended: bool,
) -> Vec<SupportLink> {
    if queue_play || value_ended {
        return Vec::new();
    }
    track.map(|track| track.funding.clone()).unwrap_or_default()
}

/// The station that plays (Rainbrook ADR 0048 item 49).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InfoMenuStation {
    /// The name of the station.
    pub name: String,
    /// `true` for a station that the listener typed. Only a typed station has the group.
    pub typed: bool,
    /// The URL text of the first stream source of the station.
    pub stream_url: Option<String>,
}

/// The inputs of the info menu.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InfoMenuInput {
    /// The medium group of the feed GUID.
    pub group: MediumGroup,
    /// The song that plays (`track_song_select`).
    pub song: Option<TrackSong>,
    /// The title of the track that plays. The group Now playing shows it.
    pub track_title: String,
    /// The feed GUID of the play.
    pub feed_guid: Option<String>,
    /// The result of the feed read of the play.
    pub feed: Option<PlayFeed>,
    /// The support links of the relay track (`info_menu_support_links`).
    pub support_links: Vec<SupportLink>,
    /// The station that plays.
    pub station: Option<InfoMenuStation>,
}

/// The action of a menu entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InfoMenuAction {
    /// Opens the URL in the browser.
    OpenUrl { url: String },
    /// Copies the text.
    CopyText { text: String },
    /// Opens the page of the feed in its medium group: a release in the group music, or a show in the group
    /// podcast.
    OpenRelease {
        feed_guid: String,
        title: String,
        group: MediumGroup,
    },
    /// Opens the station editor of the station that plays.
    EditStation,
}

/// One entry of a menu group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InfoMenuEntry {
    /// The text of the entry.
    pub label: String,
    /// The action of a tap.
    pub action: InfoMenuAction,
}

/// One group of the menu. A group always has one or more entries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InfoMenuGroup {
    /// The title of the group.
    pub title: String,
    /// The entries in their sequence.
    pub entries: Vec<InfoMenuEntry>,
}

/// The groups of the menu, and the state of the info button.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InfoMenuState {
    /// The groups in the sequence Song, Now playing, Support links and Station.
    pub groups: Vec<InfoMenuGroup>,
    /// `true` when one or more groups show. The info button is not active when this is `false`.
    pub active: bool,
}

fn entry(label: impl Into<String>, action: InfoMenuAction) -> InfoMenuEntry {
    InfoMenuEntry {
        label: label.into(),
        action,
    }
}

fn open(url: impl Into<String>) -> InfoMenuAction {
    InfoMenuAction::OpenUrl { url: url.into() }
}

fn now_playing(input: &InfoMenuInput, language: Language) -> Vec<InfoMenuEntry> {
    let mut entries = Vec::new();
    if let Some(guid) = input
        .feed_guid
        .as_deref()
        .filter(|guid| !guid.is_empty() && !is_private_key(guid))
    {
        entries.push(entry(
            language.text(Message::InfoListing, &[]),
            open(site_feed_url(guid, input.group)),
        ));
    }
    let Some(feed) = &input.feed else {
        return entries;
    };
    // The host text is the host text of a support link (Rainbrook ADR 0031 rule 15).
    if let Some(website) = feed
        .website_url
        .as_deref()
        .and_then(|url| support_link(url, None))
    {
        entries.push(entry(
            language.text(
                Message::InfoWebsite,
                &[("name", Value::Text(&website.shown_text))],
            ),
            open(website.url),
        ));
    }
    if let Some(npub) = feed.npub.as_deref().filter(|npub| !npub.is_empty()) {
        entries.push(entry("Nostr", open(njump_url(npub))));
    }
    if let Some(rss) = feed
        .feed_url
        .as_deref()
        .filter(|url| url::Url::parse(url).is_ok())
    {
        entries.push(entry(language.text(Message::InfoRss, &[]), open(rss)));
        entries.push(entry(
            language.text(Message::ActionCopyRssUrl, &[]),
            InfoMenuAction::CopyText {
                text: rss.to_owned(),
            },
        ));
    }
    entries
}

/// Gives the groups of the info menu (Rainbrook ADR 0048 items 49 and 50).
#[must_use]
pub fn info_menu_state(input: &InfoMenuInput, language: Language) -> InfoMenuState {
    let mut groups = Vec::new();
    let mut push = |title: String, entries: Vec<InfoMenuEntry>| {
        if !entries.is_empty() {
            groups.push(InfoMenuGroup { title, entries });
        }
    };
    if let Some(song) = &input.song
        && !is_private_key(&song.feed_guid)
    {
        push(
            language.text(Message::InfoSong, &[("name", Value::Text(&song.title))]),
            vec![entry(
                language.text(Message::InfoOpenRelease, &[]),
                InfoMenuAction::OpenRelease {
                    feed_guid: song.feed_guid.clone(),
                    title: song.title.clone(),
                    group: song.group,
                },
            )],
        );
    }
    push(
        language.text(
            Message::InfoNowPlaying,
            &[("name", Value::Text(&input.track_title))],
        ),
        now_playing(input, language),
    );
    push(
        language.text(Message::InfoSupportLinks, &[]),
        input
            .support_links
            .iter()
            .filter_map(|link| support_link(&link.url, link.label.as_deref()))
            .map(|link| entry(link.shown_text, open(link.url)))
            .collect(),
    );
    if let Some(station) = &input.station
        && station.typed
        && let Some(stream) = station
            .stream_url
            .as_deref()
            .filter(|url| url::Url::parse(url).is_ok())
    {
        push(
            language.text(
                Message::InfoStation,
                &[("name", Value::Text(&station.name))],
            ),
            vec![
                entry(
                    language.text(Message::InfoCopyStream, &[]),
                    InfoMenuAction::CopyText {
                        text: stream.to_owned(),
                    },
                ),
                entry(
                    language.text(Message::InfoEditStation, &[]),
                    InfoMenuAction::EditStation,
                ),
            ],
        );
    }
    let active = !groups.is_empty();
    InfoMenuState { groups, active }
}

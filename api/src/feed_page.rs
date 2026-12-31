//! Release, public playlist, artist publisher and curator pages (musicindex ADR
//! 0125 R-VIEW-4)
//!
//! The model reads all feed pages before it resolves the different tracks.
//! With `track_batch`, each group has a maximum of 100 tracks.
//! Rows appear after the first feed answer. An artist publisher page and a
//! curator page have no track rows. They give their releases or playlists as
//! works, with the link state of each work (musicindex ADR 0143). The app sends requests
//! and supplies the clock (musicindex ADR 0121 R-IO-1).
//!
//! # Examples
//!
//! ```
//! use musicindex_api::{FeedPage, FeedPageEvent, FeedPageKind, MediumGroup};
//! let mut page = FeedPage::new("https://node.example");
//! let effects = page.update(FeedPageEvent::Open {
//!     kind: FeedPageKind::Release, feed_guid: "release".into(), track_guid: None,
//!     group: MediumGroup::Music,
//! });
//! assert_eq!(effects.len(), 1);
//! ```

use crate::boost::track_value::TrackMedia;
use crate::generated::{
    FeedDetailPage, FeedResponse, LiveItemResponse, PublisherResponse, TrackBatchPage,
    TrackBatchPair, TrackBatchRequest, TrackBatchResult, TrackDetailPage, TrackResponse,
};
use crate::information::{
    InformationData, InformationSheet, SplitReads, TRACK_INFORMATION_INCLUDE, funding_links,
};
use crate::library::{SavedItems, add_release_condition};
use crate::list_filter::is_explicit;
use crate::live_tab::{LiveTabRow, READ_INTERVAL_MS, feed_live_play_item};
use crate::page_header::{
    PageActions, PageFooter, PageMetadataLine, page_actions, page_total_text, plain_description,
    playlist_metadata_line, publisher_metadata_line, release_metadata_line, withheld_actions,
};
use crate::phone_list::{
    ListArrangement, ListRowFacts, ListSelections, PhoneList, list_arrangement,
};
use crate::recent_feeds::FeedRowKind;
use crate::release_sections::{ReleaseSection, release_sections};
use crate::request::{ListFailure, PagedRequest, RequestState, Requests, Response};
use crate::row_lines::{
    RowItem, RowItemKind, RowLine, RowList, RowListeningLook, entity_work_line, row_lines,
    row_listening_look,
};
use crate::station::{
    StationRowState, index_item_media, live_item_media, next_start, upcoming_start,
};
use crate::url::{feed_path, in_group, is_private_key, track_path, url};
use crate::{ListEffect, ListState, MediumGroup, NodeOptions, RowTarget};
use musicindex_feed::{
    AlternateInput, MediaCandidate, PlayableTypes, alternate_sources, media_candidates,
    media_versions,
};
use musicindex_language::{Language, Message};
use musicindex_publisher::link_state::{LinkState, entity_page_works, link_state};
use musicindex_publisher::release_artist::{ReleaseArtist, ReleasePublisherRow, release_artist};
use musicindex_publisher::roles::KnownRole;
use musicindex_publisher::row_text::{
    playlist_word, publisher_page_word, release_credit_line, release_type_word,
    resolve_release_kind, track_credit_line, track_not_indexed,
};
use musicindex_relay_client::track_display::SupportLink;
use musicindex_search::kind::ReleaseKind;
use std::collections::{BTreeSet, HashMap};

/// A feed page that the model can open
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FeedPageKind {
    /// A music release.
    Release,
    /// A public playlist.
    PublicPlaylist,
    /// An artist or label publisher feed. Its works are its releases.
    ArtistPublisher,
    /// A curator feed. Its works are its playlists.
    Curator,
}

/// The kind of a browser page header
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PageKind {
    /// An artist page.
    Artist,
    /// A release page.
    Release,
    /// A public playlist page.
    PublicPlaylist,
    /// A curator page.
    Curator,
    /// A personal playlist page.
    PersonalPlaylist,
}
impl From<FeedPageKind> for PageKind {
    fn from(value: FeedPageKind) -> Self {
        match value {
            FeedPageKind::Release => Self::Release,
            FeedPageKind::PublicPlaylist => Self::PublicPlaylist,
            FeedPageKind::ArtistPublisher => Self::Artist,
            FeedPageKind::Curator => Self::Curator,
        }
    }
}

/// One release or playlist of an artist publisher page or a curator page
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PageWork {
    /// The item has the explicit mark.
    pub is_explicit: bool,
    /// The GUID of the release or the playlist.
    pub feed_guid: String,
    /// The title that the node holds, else the GUID.
    pub title: String,
    /// `true` when the node holds no title, so `title` is the GUID.
    pub title_is_fallback: bool,
    /// The image URL of the work.
    pub image_url: Option<String>,
    /// The `newest_item_at` of the work in Unix seconds. On a release it is the
    /// release date.
    pub newest_item_at: Option<i64>,
    /// The release type.
    pub kind: Option<ReleaseKind>,
    /// The link state (musicindex ADR 0143 R-LINKSTATE-1).
    pub state: LinkState,
    /// The line below the title (musicindex ADR 0180 R-ROWTEXT-4).
    pub line: Option<RowLine>,
    /// The page that a tap opens.
    pub target: RowTarget,
}

/// The works of an artist publisher page or a curator page (musicindex ADR 0143
/// R-LINKSTATE-1 item 2)
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PageWorks {
    /// The works of the confirmed links and of the links with the role from the
    /// release, in feed sequence.
    ///
    /// Read the releases in this sequence for downloads, Play and Shuffle.
    /// For Play and Shuffle, pass their tracks to [`crate::artist_play_items`].
    /// The section indexes give the display sequence.
    pub listed: Vec<PageWork>,
    /// The works of the claims, in feed sequence, for a separate section.
    pub claims: Vec<PageWork>,
    /// The release sections of an artist publisher page, with indexes in `listed`.
    pub sections: Vec<ReleaseSection>,
}

fn page_work(
    link: &PublisherResponse,
    row: &ReleasePublisherRow,
    state: LinkState,
    flag: Option<bool>,
    page_kind: FeedPageKind,
    language: Language,
) -> PageWork {
    let guid = &link.music_feed_guid;
    let title = link
        .remote_feed_title
        .clone()
        .filter(|title| !title.is_empty());
    let title_is_fallback = title.is_none();
    let title = title.unwrap_or_else(|| guid.clone());
    let medium = link.remote_feed_medium.as_deref();
    let kind = if page_kind == FeedPageKind::ArtistPublisher
        && FeedRowKind::of(medium) == FeedRowKind::MusicRelease
    {
        resolve_release_kind(medium, None, link.remote_episode_count)
    } else {
        None
    };
    PageWork {
        is_explicit: is_explicit(flag, None),
        feed_guid: guid.clone(),
        title: title.clone(),
        title_is_fallback,
        image_url: link.remote_feed_image_url.clone(),
        newest_item_at: link.newest_item_at,
        kind,
        state,
        line: entity_work_line(page_kind, link, row, state, kind, language),
        target: if page_kind == FeedPageKind::Curator {
            RowTarget::Playlist {
                feed_guid: guid.clone(),
                title,
            }
        } else {
            RowTarget::Release {
                feed_guid: guid.clone(),
                title,
            }
        },
    }
}

/// A playable track of the page
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeedPageItem {
    /// The item has the explicit mark.
    pub is_explicit: bool,
    /// The group of the feed.
    pub group: MediumGroup,
    /// The feed GUID.
    pub feed_guid: String,
    /// The track GUID.
    pub track_guid: String,
    /// The track title.
    pub title: String,
    /// The track artist, with no fallback.
    pub artist: Option<String>,
    /// The row image URL.
    pub image_url: Option<String>,
    /// The first source URL.
    pub audio_url: String,
    /// The media candidates in trial sequence.
    pub candidates: Vec<MediaCandidate>,
    /// The versions in feed sequence.
    pub versions: Vec<MediaCandidate>,
    /// The duration in seconds.
    pub duration_secs: Option<i64>,
    /// The publish date of the item, in Unix seconds (musicindex ADR 0151 R-LIBPOD-5 item 2).
    pub pub_date: Option<i64>,
}

/// The release values for the Library
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeedPageRelease {
    /// The item has the explicit mark.
    pub is_explicit: bool,
    /// The feed GUID.
    pub feed_guid: String,
    /// The release title.
    pub title: String,
    /// The release date in Unix seconds.
    pub release_date: Option<i64>,
    /// The release image URL.
    pub image_url: Option<String>,
    /// The stated release kind.
    pub release_kind: Option<String>,
    /// The track entry count across all feed pages.
    pub track_count: u64,
    /// The header type word.
    pub type_word: Option<String>,
    /// The release artist, with no change.
    pub release_artist: Option<String>,
    /// The source of the release artist.
    pub release_artist_source: Option<String>,
    /// The publisher rows in answer sequence.
    pub publishers: Vec<ReleasePublisherRow>,
}

/// The track values for the Library
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeedPageLibraryTrack {
    /// The item has the explicit mark.
    pub is_explicit: bool,
    /// The group of the feed.
    pub group: MediumGroup,
    /// The feed GUID.
    pub feed_guid: String,
    /// The track GUID.
    pub track_guid: String,
    /// The track title.
    pub title: String,
    /// The track artist, with no fallback.
    pub artist: Option<String>,
    /// The track image URL or release image URL.
    pub image_url: Option<String>,
    /// The first source URL.
    pub audio_url: String,
    /// The media candidates in trial sequence.
    pub candidates: Vec<MediaCandidate>,
    /// The versions in feed sequence.
    pub versions: Vec<MediaCandidate>,
    /// The duration in seconds.
    pub duration_secs: Option<i64>,
    /// The publish date of the item, in Unix seconds.
    pub pub_date: Option<i64>,
}

/// Gives the Library track with the release image as a fallback
///
/// A track with no artist stays with no artist (musicindex ADR 0122 R-CLIENT-3 item 1).
#[must_use]
pub fn library_track(item: &FeedPageItem, release: &FeedPageRelease) -> FeedPageLibraryTrack {
    FeedPageLibraryTrack {
        is_explicit: is_explicit(Some(item.is_explicit), Some(release.is_explicit)),
        group: item.group,
        feed_guid: item.feed_guid.clone(),
        track_guid: item.track_guid.clone(),
        title: item.title.clone(),
        artist: item.artist.clone(),
        image_url: item.image_url.clone().or_else(|| release.image_url.clone()),
        audio_url: item.audio_url.clone(),
        candidates: item.candidates.clone(),
        versions: item.versions.clone(),
        duration_secs: item.duration_secs,
        pub_date: item.pub_date,
    }
}

/// One feed entry in feed sequence
#[derive(Clone, Debug, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "The app reads each flag separately"
)]
pub struct FeedPageRow {
    /// The lines below the title.
    pub lines: Vec<RowLine>,
    /// The played fraction and title color.
    pub listening: RowListeningLook,
    /// The reason that the row cannot play or download.
    pub play_block: Option<crate::PlayBlock>,
    /// The item has the explicit mark.
    pub is_explicit: bool,
    /// The entry index, from zero.
    pub id: u64,
    /// The feed GUID of the entry.
    pub feed_guid: Option<String>,
    /// The track GUID of the entry.
    pub track_guid: Option<String>,
    /// The track or entry title.
    pub title: String,
    /// `true` when the title is a fallback.
    pub title_is_fallback: bool,
    /// The resolved track credit line.
    pub artist: Option<String>,
    /// `true` when the artist is a fallback.
    pub artist_is_fallback: bool,
    /// The duration in seconds.
    pub duration_secs: Option<i64>,
    /// The track or entry image URL.
    pub image_url: Option<String>,
    /// `true` until the track request is done.
    pub pending: bool,
    /// The item with media, when available. A blocked row can have this item.
    pub item: Option<FeedPageItem>,
    /// The item index in the playable rows.
    pub queue_index: Option<u64>,
}

/// The playable items of a feed page and the start position
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PageQueue {
    /// The playable items in row sequence.
    pub items: Vec<FeedPageItem>,
    /// The start position in `items`, from zero.
    pub start: u32,
}

/// Gives the queue from the playable rows of a feed page
///
/// The queue starts at the selected row or at the first playable row without a selection.
/// Returns `None` for an empty queue or a selection with no playable item.
///
/// # Examples
///
/// ```
/// use musicindex_api::page_queue;
///
/// assert!(page_queue(&[], None).is_none());
/// ```
#[must_use]
pub fn page_queue(rows: &[FeedPageRow], row_id: Option<u64>) -> Option<PageQueue> {
    let playable = rows
        .iter()
        .filter(|row| row.play_block.is_none())
        .filter_map(|row| row.item.as_ref().map(|item| (row.id, item)));
    let start = match row_id {
        Some(row_id) => u32::try_from(playable.clone().position(|(id, _)| id == row_id)?).ok()?,
        None => 0,
    };
    let items: Vec<_> = playable.map(|(_, item)| item.clone()).collect();
    (!items.is_empty()).then_some(PageQueue { items, start })
}

/// The subtitle and its optional destination
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PageSubtitle {
    /// The subtitle text.
    pub text: String,
    /// `true` when the text is a fallback.
    pub is_fallback: bool,
    /// The link state of the release credit (musicindex ADR 0143). `None` on
    /// the fallback text, on a playlist page, on a credit whose link does not
    /// count, and when the node gives no publisher row for the link.
    pub state: Option<LinkState>,
    /// The publisher page, curator page, artist name page or search
    /// (musicindex ADR 0143 R-LINKSTATE-2 items 4 and 5).
    pub link: Option<RowTarget>,
}

/// The values of a browser page header
#[derive(Clone, Debug, PartialEq)]
pub struct FeedPageHeader {
    /// The information sheet of the page subject.
    pub information: Option<InformationSheet>,
    /// The item has the explicit mark.
    pub is_explicit: bool,
    /// The page kind.
    pub kind: PageKind,
    /// The feed title.
    pub title: String,
    /// The type word of the page.
    pub type_word: Option<String>,
    /// The metadata line (musicindex ADR 0166 R-PAGEHEADER-2).
    pub metadata_line: Option<PageMetadataLine>,
    /// The plain description (musicindex ADR 0166 R-PAGEHEADER-6).
    pub description: Option<String>,
    /// The credit line or curator.
    pub subtitle: Option<PageSubtitle>,
    /// The feed image URL.
    pub image_url: Option<String>,
    /// A maximum of three valid funding links in position sequence.
    pub funding_links: Vec<SupportLink>,
    /// The header actions in display sequence.
    pub actions: PageActions,
}

/// The live row of a release or show page
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeedLiveRow {
    /// The row shows `LiveNow` or `Next`. The player tells the app if the stream plays.
    pub state: StationRowState,
    /// The GUID of the live item.
    pub live_item_guid: String,
    /// The title of the live item.
    pub title: String,
    /// The media candidates, also for `Next`. The app compares them with the stream of its player.
    pub candidates: Vec<MediaCandidate>,
    /// The item for the player. `None` gives a row with no play button.
    /// The page sets `added` to `false` because it has no station list.
    pub play_item: Option<LiveTabRow>,
}

/// The rows, header and request state of a feed page
#[derive(Clone, Debug, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "The app reads each flag separately"
)]
pub struct FeedPageView {
    /// The last good answer has one live item or more.
    pub has_live_item: bool,
    /// The row for an item in `in_now_view` or an upcoming item with a future start.
    pub live_row: Option<FeedLiveRow>,
    /// The page is withheld.
    pub is_withheld: bool,
    /// The note for content that the page hides.
    pub explicit_note: Option<String>,
    /// The number of rows and works that the page hides.
    pub hidden_count: u32,
    /// The page shows an unsaved item with an unknown flag when `show` is `false`.
    pub explicit_unknown: bool,
    /// The group of the feed.
    pub group: MediumGroup,
    /// The open page kind.
    pub kind: Option<FeedPageKind>,
    /// The request state.
    pub state: ListState,
    /// The header after the first feed answer.
    pub header: Option<FeedPageHeader>,
    /// The text below the list (musicindex ADR 0166 R-PAGEHEADER-4).
    pub footer: Option<PageFooter>,
    /// The release values after the first feed answer.
    pub release: Option<FeedPageRelease>,
    /// The entries in feed sequence.
    pub rows: Vec<FeedPageRow>,
    /// The display sequence and controls of a show page.
    pub episodes: Option<ListArrangement>,
    /// The page has the full track list
    pub complete_tracks: bool,
    /// `true` when one row or more has a playable item.
    pub can_play: bool,
    /// `true` when the page has a complete release that the Library can add.
    ///
    /// For Add to Library, read the release with `ExplicitItems { show: true }`.
    /// Play Next and Add to Queue can use the same read, because the queue removes the blocked tracks.
    pub can_add_release: bool,
    /// The reason for an incomplete track list or a release with no playable track.
    pub add_release_reason: Option<String>,
    /// The works of an artist publisher page or a curator page after the first
    /// feed answer. `None` on each other page.
    pub works: Option<PageWorks>,
}

/// Gives the `music_to_publisher` rows of the feed.
pub(crate) fn release_publishers(
    publisher: Option<&[PublisherResponse]>,
) -> Vec<ReleasePublisherRow> {
    publisher
        .unwrap_or_default()
        .iter()
        .filter(|row| row.direction == "music_to_publisher")
        .map(|row| ReleasePublisherRow {
            feed_guid: row.publisher_feed_guid.clone(),
            remote_feed_title: row.remote_feed_title.clone(),
            remote_release_artist: row.remote_release_artist.clone(),
            remote_release_artist_source: row.remote_release_artist_source.clone(),
            two_way_validated: row.two_way_validated,
            role_agreement: row.role_agreement.clone(),
            publisher_rel: row.publisher_rel.clone(),
            music_rel: row.music_rel.clone(),
        })
        .collect()
}

/// The link state of the release credit (musicindex ADR 0117 R-CORE-1, ADR 0143
/// R-LINKSTATE-1). The credit links to `publisher_feed_guid`. Its state is the
/// state of the publisher row of that GUID. A credit with no publisher GUID is a
/// name. A release with that GUID and no row for it gives no state, because the
/// facts are not known.
fn credit_state(feed: &FeedResponse, fallback: bool) -> Option<LinkState> {
    if fallback {
        return None;
    }
    let Some(guid) = feed.publisher_feed_guid.as_deref() else {
        return link_state(None);
    };
    release_publishers(feed.publisher.as_deref())
        .iter()
        .find(|row| row.feed_guid == guid)
        .and_then(ReleasePublisherRow::link_state)
}

/// Gives the target of the release credit (musicindex ADR 0143 R-LINKSTATE-2 item 5).
/// A fallback text has no target. A credit with a feed opens the publisher page.
/// A music release at the name level opens the artist name page.
/// Each other credit starts a search.
fn credit_target(
    feed: &FeedResponse,
    group: MediumGroup,
    fallback: bool,
    name: String,
) -> Option<RowTarget> {
    if fallback {
        return None;
    }
    if let Some(guid) = &feed.publisher_feed_guid {
        return Some(RowTarget::ArtistPublisher {
            feed_guid: guid.clone(),
            name,
        });
    }
    if group == MediumGroup::Music
        && let ReleaseArtist::Name { key, .. } = release_artist(
            feed.release_artist.as_deref(),
            feed.release_artist_source.as_deref(),
            &release_publishers(feed.publisher.as_deref()),
        )
    {
        return Some(RowTarget::ArtistName {
            artist_key: key,
            name,
        });
    }
    Some(RowTarget::Search { query: name })
}

/// An input to the feed page model
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FeedPageEvent {
    /// Sets the saved list selections.
    Lists { selections: ListSelections },
    /// Sets `show` and the saved items for the current and subsequent pages.
    ExplicitItems { show: bool, saved: SavedItems },
    /// Sets the options for subsequent requests.
    NodeOptions { options: NodeOptions },
    /// Opens a page or retries its failed request.
    Open {
        kind: FeedPageKind,
        feed_guid: String,
        /// Selects one track, or the full page with `None`.
        track_guid: Option<String>,
        /// The route group of the page. A show and an episode use
        /// [`MediumGroup::Podcast`] (musicindex ADR 0149 R-PODSEARCH-1 item 5).
        group: MediumGroup,
    },
    /// The HTTP response of an open request.
    Response {
        request: u64,
        status: u16,
        retry_after: Option<String>,
        body: Vec<u8>,
        now_ms: u64,
        /// The current time in Unix seconds.
        unix_secs: i64,
    },
    /// The request gave no HTTP response.
    NetworkFailed { request: u64 },
    /// The time of a wake effect came.
    Clock {
        now_ms: u64,
        /// The current time in Unix seconds.
        unix_secs: i64,
    },
    /// The page closed.
    Closed,
    /// The app went to the background.
    AppPaused,
    /// The app came back from the background.
    AppResumed {
        now_ms: u64,
        /// The current time in Unix seconds.
        unix_secs: i64,
    },
}

impl RowTarget {
    /// Gives the event that opens the page of the target
    ///
    /// A show and an episode open in the group podcast (musicindex ADR 0149
    /// R-PODSEARCH-1 item 5). An artist name and a search have no feed page, so
    /// they give `None`.
    ///
    /// # Examples
    ///
    /// ```
    /// use musicindex_api::{FeedPageEvent, MediumGroup, RowTarget};
    /// let target = RowTarget::Show { feed_guid: "s".into(), title: "Show".into() };
    /// let Some(FeedPageEvent::Open { group, .. }) = target.page_open() else { panic!() };
    /// assert_eq!(group, MediumGroup::Podcast);
    /// ```
    #[must_use]
    pub fn page_open(&self) -> Option<FeedPageEvent> {
        let (kind, feed_guid, track_guid, group) = match self {
            Self::Release { feed_guid, .. } => {
                (FeedPageKind::Release, feed_guid, None, MediumGroup::Music)
            }
            Self::Playlist { feed_guid, .. } => (
                FeedPageKind::PublicPlaylist,
                feed_guid,
                None,
                MediumGroup::Music,
            ),
            Self::Curator { feed_guid, .. } => {
                (FeedPageKind::Curator, feed_guid, None, MediumGroup::Music)
            }
            Self::ArtistPublisher { feed_guid, .. } => (
                FeedPageKind::ArtistPublisher,
                feed_guid,
                None,
                MediumGroup::Music,
            ),
            Self::Show { feed_guid, .. } => {
                (FeedPageKind::Release, feed_guid, None, MediumGroup::Podcast)
            }
            Self::Track {
                feed_guid,
                track_guid,
                ..
            } => (
                FeedPageKind::Release,
                feed_guid,
                Some(track_guid.clone()),
                MediumGroup::Music,
            ),
            Self::Episode {
                feed_guid,
                track_guid,
                ..
            } => (
                FeedPageKind::Release,
                feed_guid,
                Some(track_guid.clone()),
                MediumGroup::Podcast,
            ),
            Self::ArtistName { .. } | Self::Search { .. } => return None,
        };
        Some(FeedPageEvent::Open {
            kind,
            feed_guid: feed_guid.clone(),
            track_guid,
            group,
        })
    }
}

/// The maximum number of pairs in one group (stophammer ADR 0127 §2)
pub(crate) const TRACK_BATCH_LIMIT: usize = 100;

pub(crate) type TrackKey = (String, String);

pub(crate) fn track_image(track: &TrackResponse) -> Option<String> {
    track
        .track_image_url
        .clone()
        .or_else(|| track.image_url.clone())
        .or_else(|| track.feed_image_url.clone())
}

pub(crate) fn send_track_batch<'a>(
    requests: &mut Requests,
    page: &mut PagedRequest,
    base: &str,
    group: MediumGroup,
    keys: impl Iterator<Item = &'a TrackKey>,
    query: &[(&str, String)],
    effects: &mut Vec<ListEffect>,
) {
    if !page.waiting()
        || !requests.app_is_active()
        || matches!(requests.state(page), RequestState::Paused { .. })
    {
        return;
    }
    let body = TrackBatchRequest {
        tracks: keys
            .map(|(feed, track)| TrackBatchPair {
                feed_guid: feed.clone(),
                track_guid: track.clone(),
            })
            .collect(),
    };
    requests.send_with_body(
        page,
        |_| url(base, &in_group(group, "/v1/track-batch"), query),
        Some(serde_json::to_string(&body).expect("track pairs serialize")),
        effects,
    );
}

pub(crate) fn track_batch_refused(status: u16) -> bool {
    (400..500).contains(&status) && status != 429
}

pub(crate) fn read_track_batch<'a>(
    requests: &mut Requests,
    page: &mut PagedRequest,
    response: Response<'_>,
    keys: impl Iterator<Item = &'a TrackKey>,
    effects: &mut Vec<ListEffect>,
) -> Option<Vec<TrackBatchResult>> {
    let rows =
        requests.response::<TrackBatchPage>(page, response, ListFailure::Unavailable, effects)?;
    if rows
        .iter()
        .map(|row| (&row.feed_guid, &row.track_guid))
        .eq(keys.map(|(feed, track)| (feed, track)))
    {
        Some(rows)
    } else {
        page.fail(ListFailure::Unavailable);
        None
    }
}
#[derive(Debug)]
pub(crate) enum TrackReadFilter {
    Baseline,
    New {
        known: BTreeSet<String>,
        first_read: i64,
    },
}

#[derive(Debug)]
pub(crate) struct FilteredRelease {
    pub(crate) guids: Vec<String>,
    pub(crate) release: FeedPageRelease,
    pub(crate) items: Vec<FeedPageItem>,
}

impl TrackReadFilter {
    fn includes(&self, guid: &str, pub_date: Option<i64>) -> bool {
        match self {
            Self::Baseline => false,
            Self::New { known, first_read } => {
                !known.contains(guid) && pub_date.is_none_or(|date| date >= *first_read)
            }
        }
    }
}

#[derive(Debug)]
struct Entry {
    key: Option<TrackKey>,
    title: String,
    pub_date: Option<i64>,
    duration: Option<i64>,
    image: Option<String>,
    explicit: Option<bool>,
}
#[derive(Debug)]
struct OpenPage {
    kind: FeedPageKind,
    guid: String,
    track_guid: Option<String>,
    route_group: MediumGroup,
    read_information: bool,
    feed: Option<FeedResponse>,
    live_items: Vec<LiveItemResponse>,
    live_read: PagedRequest,
    live_read_at: Option<u64>,
    funding_links: Vec<SupportLink>,
    feed_information: Option<InformationData>,
    track_information: Option<InformationData>,
    split_reads: Option<SplitReads>,
    feed_page: PagedRequest,
    track_filter: Option<TrackReadFilter>,
    entries: Vec<Entry>,
    /// The publisher rows of each feed answer page of a publisher kind.
    links: Vec<PublisherResponse>,
    keys: Vec<TrackKey>,
    tracks: HashMap<TrackKey, Option<TrackResponse>>,
    track_page: PagedRequest,
    /// The pairs of the open, paused or failed group.
    group: Option<Vec<TrackKey>>,
    /// The node refused a group, so the page uses the single route.
    group_refused: bool,
    visibility: Visibility,
}

#[derive(Clone, Debug, Default)]
struct Visibility {
    show: bool,
    saved: SavedItems,
}

impl Visibility {
    fn hides(&self, flag: Option<bool>, saved: bool) -> bool {
        !self.show && !saved && is_explicit(flag, None)
    }
}

#[derive(Default)]
struct HiddenItems {
    count: u32,
    unknown: bool,
}

impl HiddenItems {
    fn record(&mut self, visibility: &Visibility, flag: Option<bool>, saved: bool) -> bool {
        if visibility.hides(flag, saved) {
            self.count = self.count.saturating_add(1);
            true
        } else {
            self.unknown |= !visibility.show && !saved && flag.is_none();
            false
        }
    }
}
impl OpenPage {
    fn new(
        kind: FeedPageKind,
        guid: String,
        track_guid: Option<String>,
        group: MediumGroup,
        visibility: Visibility,
        read_information: bool,
    ) -> Self {
        Self {
            kind,
            guid,
            track_guid,
            route_group: group,
            read_information,
            feed: None,
            live_items: Vec::new(),
            live_read: PagedRequest::new(false),
            live_read_at: None,
            funding_links: Vec::new(),
            feed_information: None,
            track_information: None,
            split_reads: None,
            feed_page: PagedRequest::new(true),
            track_filter: None,
            entries: Vec::new(),
            links: Vec::new(),
            keys: Vec::new(),
            tracks: HashMap::new(),
            track_page: PagedRequest::new(false),
            group: None,
            group_refused: false,
            visibility,
        }
    }
    /// The medium of the row text: a page of the group podcast is a show.
    const fn medium(&self) -> &'static str {
        self.route_group.medium()
    }
    fn active(&self) -> &PagedRequest {
        if self.feed_done() {
            &self.track_page
        } else {
            &self.feed_page
        }
    }
    fn feed_done(&self) -> bool {
        self.feed.is_some() && self.feed_page.idle()
    }
    fn waiting(&self) -> bool {
        self.feed_page.waiting()
            || self.track_page.waiting()
            || self.live_read.waiting()
            || self.split_reads.as_ref().is_some_and(SplitReads::waiting)
    }
    fn send(
        &mut self,
        base: &str,
        options: &NodeOptions,
        requests: &mut Requests,
        effects: &mut Vec<ListEffect>,
    ) {
        if self.live_read.waiting() {
            let path = in_group(self.route_group, &feed_path(&self.guid));
            requests.send(&mut self.live_read, |_| url(base, &path, &[]), effects);
        }
        if self.feed_done() {
            if let Some((feed, track)) = self.keys.get(self.tracks.len()) {
                if self.track_page.waiting()
                    && self.group.is_none()
                    && !self.track_page.repeating_transport()
                    && requests.app_is_active()
                    && !matches!(
                        requests.state(&self.track_page),
                        RequestState::Paused { .. }
                    )
                    && options.track_batch
                    && self.track_guid.is_none()
                    && !self.group_refused
                {
                    self.group = Some(
                        self.keys
                            .iter()
                            .skip(self.tracks.len())
                            .take(TRACK_BATCH_LIMIT)
                            .cloned()
                            .collect(),
                    );
                }
                if let Some(group) = &self.group {
                    send_track_batch(
                        requests,
                        &mut self.track_page,
                        base,
                        self.route_group,
                        group.iter(),
                        &[("include", "source_enclosures".into())],
                        effects,
                    );
                } else {
                    let path = in_group(self.route_group, &track_path(feed, track));
                    let include = if self.track_guid.is_some() && self.has_information_subject() {
                        format!("source_enclosures,{TRACK_INFORMATION_INCLUDE}")
                    } else {
                        "source_enclosures".into()
                    };
                    requests.send(
                        &mut self.track_page,
                        |_| url(base, &path, &[("include", include)]),
                        effects,
                    );
                }
            } else if let Some(reads) = &mut self.split_reads {
                reads.send(base, options, requests, effects);
            }
        } else {
            let path = in_group(self.route_group, &feed_path(&self.guid));
            let has_information = self.has_information_subject();
            requests.send(
                &mut self.feed_page,
                |cursor| {
                    let include = match self.kind {
                        FeedPageKind::Release if self.track_filter.is_some() => "tracks",
                        FeedPageKind::Release => "tracks,remote_items,source_links,publisher",
                        FeedPageKind::PublicPlaylist => "tracks,remote_items,source_links",
                        FeedPageKind::ArtistPublisher | FeedPageKind::Curator => {
                            "source_links,publisher"
                        }
                    };
                    let include = if has_information {
                        format!("{include},source_ids,source_contributors,value_blocks")
                    } else {
                        include.into()
                    };
                    let mut pairs = vec![("include", include)];
                    if let Some(cursor) = cursor {
                        pairs.push(("cursor", cursor.into()));
                    }
                    url(base, &path, &pairs)
                },
                effects,
            );
        }
    }
    fn can_show_live_row(&self) -> bool {
        self.read_information
            && self.kind == FeedPageKind::Release
            && self.track_guid.is_none()
            && !self.is_withheld()
    }

    fn live_row(&self, unix_secs: i64, language: Language) -> Option<FeedLiveRow> {
        if !self.can_show_live_row() {
            return None;
        }
        let (item, state, candidates, play_item) =
            if let Some(item) = self.live_items.iter().find(|item| item.in_now_view) {
                let play_item =
                    feed_live_play_item(item, self.feed.as_ref()?, self.route_group, language);
                let candidates = play_item.candidates.clone();
                let play_item = play_item.can_play.then_some(play_item);
                (item, StationRowState::LiveNow, candidates, play_item)
            } else {
                let starts = self
                    .live_items
                    .iter()
                    .filter_map(|item| upcoming_start(item).map(|start| (start, item)));
                let (start_unix, item) = next_start(starts, unix_secs)?;
                let (candidates, _) = live_item_media(
                    item.enclosure_url.as_deref(),
                    item.enclosure_type.as_deref(),
                    &item.alternate_enclosures,
                );
                (item, StationRowState::Next { start_unix }, candidates, None)
            };
        Some(FeedLiveRow {
            state,
            live_item_guid: item.live_item_guid.clone(),
            title: item.title.clone(),
            candidates,
            play_item,
        })
    }

    fn set_live_items(
        &mut self,
        items: Vec<LiveItemResponse>,
        now_ms: u64,
        effects: &mut Vec<ListEffect>,
    ) {
        self.live_items = items;
        if self.can_show_live_row()
            && self
                .live_items
                .iter()
                .any(|item| item.in_now_view || upcoming_start(item).is_some())
        {
            if self.live_read_at.is_none() {
                self.schedule_live_read(now_ms, effects);
            }
        } else {
            self.live_read_at = None;
            self.live_read = PagedRequest::new(false);
        }
    }

    fn schedule_live_read(&mut self, now_ms: u64, effects: &mut Vec<ListEffect>) {
        let at_ms = now_ms.saturating_add(READ_INTERVAL_MS);
        self.live_read_at = Some(at_ms);
        effects.push(ListEffect::WakeAt { at_ms });
    }

    fn live_clock(&mut self, now_ms: u64, requests: &Requests, effects: &mut Vec<ListEffect>) {
        if requests.app_is_active() && self.live_read_at.is_some_and(|at| now_ms >= at) {
            let ended = |page: &PagedRequest| {
                matches!(
                    requests.state(page),
                    RequestState::Idle | RequestState::Failed { .. }
                )
            };
            // Each page of the feed read also gives the live items. A late page must not replace a newer answer.
            if ended(&self.live_read) && ended(&self.feed_page) {
                requests.wake(!self.waiting(), effects);
                self.live_read = PagedRequest::new(true);
            }
            self.schedule_live_read(now_ms, effects);
        }
    }

    fn live_response(
        &mut self,
        requests: &mut Requests,
        response: Response<'_>,
        effects: &mut Vec<ListEffect>,
    ) {
        if response.status == 404 {
            self.set_live_items(Vec::new(), response.now_ms, effects);
        } else if let Some(feeds) = requests.response::<FeedDetailPage>(
            &mut self.live_read,
            response,
            ListFailure::Unavailable,
            effects,
        ) {
            let items = feeds
                .into_iter()
                .next()
                .and_then(|feed| feed.live_items)
                .unwrap_or_default();
            self.set_live_items(items, response.now_ms, effects);
        }
    }

    fn has_information_subject(&self) -> bool {
        self.read_information
            && matches!(
                self.kind,
                FeedPageKind::Release | FeedPageKind::ArtistPublisher
            )
    }

    fn information(&self, language: Language) -> Option<InformationSheet> {
        if !self.feed_done() || !self.has_information_subject() {
            return None;
        }
        let feed = self.feed_information.as_ref()?;
        if self.track_guid.is_some() {
            self.track_information
                .as_ref()?
                .view(Some(&feed.blocks), language)
        } else {
            feed.view(None, language)
        }
    }

    fn is_withheld(&self) -> bool {
        self.feed.as_ref().is_some_and(|feed| self.withholds(feed))
    }

    /// A page of one saved track shows in full, also when its feed is not saved
    /// (musicindex ADR 0164 R-EXPLICIT-3 item 5).
    fn withholds(&self, feed: &FeedResponse) -> bool {
        let saved = &self.visibility.saved;
        let track_is_saved = self.track_guid.as_ref().is_some_and(|track| {
            saved
                .tracks
                .get(&feed.feed_guid)
                .is_some_and(|tracks| tracks.contains(track))
        });
        self.visibility.hides(
            Some(feed.explicit),
            track_is_saved || saved.feed_guids.contains(&feed.feed_guid),
        )
    }

    fn entry_saved(&self, entry: &Entry) -> bool {
        self.feed
            .as_ref()
            .is_some_and(|feed| self.visibility.saved.feed_guids.contains(&feed.feed_guid))
            || entry.key.as_ref().is_some_and(|(feed, track)| {
                self.visibility
                    .saved
                    .tracks
                    .get(feed)
                    .is_some_and(|tracks| tracks.contains(track))
            })
    }

    fn append(&mut self, feed: &mut FeedResponse) {
        match self.kind {
            FeedPageKind::Release => {
                let feed_explicit =
                    feed.explicit || self.feed.as_ref().is_some_and(|first| first.explicit);
                for track in feed.tracks.take().unwrap_or_default() {
                    self.entries.push(Entry {
                        key: Some((feed.feed_guid.clone(), track.track_guid)),
                        title: track.title,
                        pub_date: track.pub_date,
                        duration: track.duration_secs,
                        image: track.track_image_url.or(track.image_url),
                        explicit: if is_explicit(track.explicit, Some(feed_explicit)) {
                            Some(true)
                        } else {
                            track.explicit
                        },
                    });
                }
            }
            FeedPageKind::PublicPlaylist => {
                // A `podcast:publisher` entry names the curator, not a track. It
                // gives no row and no request (orchestrator choice, api task 006).
                for track in feed
                    .remote_items
                    .take()
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|track| track.source != "podcast_publisher")
                {
                    self.entries.push(Entry {
                        key: track
                            .remote_track_guid
                            .map(|guid| (track.remote_feed_guid, guid)),
                        title: track.remote_track_title.unwrap_or_default(),
                        pub_date: None,
                        duration: track.remote_track_duration_secs,
                        image: track.remote_track_image_url,
                        explicit: track.remote_explicit,
                    });
                }
            }
            FeedPageKind::ArtistPublisher | FeedPageKind::Curator => {
                self.links.extend(feed.publisher.take().unwrap_or_default());
            }
        }
    }
    /// Gives the link facts that the publisher rules read.
    fn publisher_rows(links: &[&PublisherResponse]) -> Vec<ReleasePublisherRow> {
        links
            .iter()
            .map(|link| ReleasePublisherRow {
                feed_guid: link.music_feed_guid.clone(),
                remote_feed_title: link.remote_feed_title.clone(),
                remote_release_artist: None,
                remote_release_artist_source: None,
                two_way_validated: link.two_way_validated,
                role_agreement: link.role_agreement.clone(),
                publisher_rel: link.publisher_rel.clone(),
                music_rel: link.music_rel.clone(),
            })
            .collect()
    }
    /// Gives the works of a publisher kind. The rule of each list is
    /// `entity_page_works` (musicindex ADR 0143 R-LINKSTATE-1 item 2). A link
    /// with no state is in no list (musicindex ADR 0132 item 84).
    fn works(
        &self,
        language: Language,
        hidden: &mut HiddenItems,
        selections: &ListSelections,
    ) -> Option<PageWorks> {
        let direction = match self.kind {
            FeedPageKind::ArtistPublisher => "publisher_to_music",
            FeedPageKind::Curator => "publisher_to_playlist",
            FeedPageKind::Release | FeedPageKind::PublicPlaylist => return None,
        };
        self.feed.as_ref()?;
        let links: Vec<_> = self
            .links
            .iter()
            .filter(|link| link.direction == direction && !link.music_feed_guid.is_empty())
            .collect();
        let rows = Self::publisher_rows(&links);
        let flags = links.iter().fold(HashMap::new(), |mut flags, link| {
            let flag = flags.entry(&link.music_feed_guid).or_insert(None);
            *flag = if is_explicit(*flag, link.remote_explicit) {
                Some(true)
            } else {
                flag.or(link.remote_explicit)
            };
            flags
        });
        let mut work = |guid: &String, listed: bool| {
            let (link, row, state) = links.iter().zip(&rows).find_map(|(link, row)| {
                let state = row.link_state()?;
                if row.feed_guid != *guid || state.on_entity_page() != listed {
                    return None;
                }
                Some((link, row, state))
            })?;
            let flag = flags.get(guid).copied().flatten();
            if hidden.record(
                &self.visibility,
                flag,
                self.visibility.saved.feed_guids.contains(guid),
            ) {
                return None;
            }
            Some((
                page_work(link, row, state, flag, self.kind, language),
                link.publisher_lists_music,
            ))
        };
        let works = entity_page_works(&rows);
        let (listed, page_order): (Vec<_>, Vec<_>) = works
            .listed
            .iter()
            .filter_map(|guid| work(guid, true))
            .unzip();
        let sections = if self.kind == FeedPageKind::ArtistPublisher {
            release_sections(
                listed.iter().zip(page_order).map(|(row, page_order)| {
                    (
                        row.kind,
                        ListRowFacts {
                            name: row.title.clone(),
                            date: row.newest_item_at,
                        },
                        page_order,
                    )
                }),
                self.complete_feed(),
                selections,
                language,
            )
        } else {
            Vec::new()
        };
        Some(PageWorks {
            listed,
            claims: works
                .claims
                .iter()
                .filter_map(|guid| work(guid, false).map(|(row, _)| row))
                .collect(),
            sections,
        })
    }
    fn response(
        &mut self,
        requests: &mut Requests,
        response: Response<'_>,
        effects: &mut Vec<ListEffect>,
    ) {
        if self.feed_done() {
            if self.group.is_some() {
                self.group_response(requests, response, effects);
                return;
            }
            if response.status == 404 && self.track_filter.is_none() {
                self.finish_track(None);
            } else if let Some(tracks) = requests.response::<TrackDetailPage>(
                &mut self.track_page,
                response,
                ListFailure::Unavailable,
                effects,
            ) {
                let track = tracks.into_iter().next();
                let same_track = track
                    .as_ref()
                    .zip(self.keys.get(self.tracks.len()))
                    .is_some_and(|(track, key)| {
                        track.feed_guid == key.0 && track.track_guid == key.1
                    });
                if self.track_filter.is_some() && (self.track_page.has_more || !same_track) {
                    self.track_page.fail(ListFailure::Unavailable);
                } else {
                    self.finish_track(track);
                }
            }
            return;
        }
        if let Some(feeds) = requests.response::<FeedDetailPage>(
            &mut self.feed_page,
            response,
            ListFailure::Unavailable,
            effects,
        ) {
            for mut feed in feeds {
                if self.track_filter.is_some()
                    && (feed.feed_guid != self.guid || feed.tracks.is_none())
                {
                    self.feed_page.fail(ListFailure::Unavailable);
                    return;
                }
                let live_items = feed.live_items.take();
                if self.feed.is_none() && self.withholds(&feed) {
                    feed.source_links = None;
                    feed.source_ids = None;
                    feed.source_contributors = None;
                    feed.value_blocks = None;
                    self.feed = Some(feed);
                    self.set_live_items(live_items.unwrap_or_default(), response.now_ms, effects);
                    self.feed_page = PagedRequest::new(false);
                    return;
                }
                self.append(&mut feed);
                if self.feed.is_none() {
                    if self.has_information_subject() {
                        self.feed_information = Some(InformationData::feed(&feed));
                    }
                    self.funding_links = funding_links(
                        feed.source_links.take().as_deref().unwrap_or_default(),
                        "feed",
                    )
                    .take(3)
                    .collect();
                    feed.source_ids = None;
                    feed.source_contributors = None;
                    feed.value_blocks = None;
                    self.feed = Some(feed);
                }
                // A subsequent page with no list keeps the list of the earlier page.
                if let Some(items) = live_items {
                    self.set_live_items(items, response.now_ms, effects);
                }
            }
            let more = if self.track_filter.is_some() {
                self.feed_page.can_continue()
            } else {
                self.feed_page.has_next_page()
            };
            if more {
                self.feed_page.load_more();
            } else if self.track_filter.is_none() || self.complete_feed() {
                self.append_track_keys();
                self.track_page = PagedRequest::new(!self.keys.is_empty());
            }
        }
    }

    fn complete_feed(&self) -> bool {
        self.feed.is_some() && self.feed_page.ended() && !self.feed_page.has_more
    }

    fn group_response(
        &mut self,
        requests: &mut Requests,
        response: Response<'_>,
        effects: &mut Vec<ListEffect>,
    ) {
        if track_batch_refused(response.status) {
            self.group_refused = true;
            self.group = None;
            self.track_page = PagedRequest::new(true);
            return;
        }
        let group = self.group.as_ref().expect("group request");
        if let Some(rows) = read_track_batch(
            requests,
            &mut self.track_page,
            response,
            group.iter(),
            effects,
        ) {
            for row in rows {
                self.tracks
                    .insert((row.feed_guid, row.track_guid), row.track);
            }
            self.group = None;
            self.track_page = PagedRequest::new(self.tracks.len() < self.keys.len());
        }
    }
    fn finish_track(&mut self, mut track: Option<TrackResponse>) {
        if self.track_guid.is_some()
            && self.has_information_subject()
            && let Some(answer) = &mut track
        {
            let same_track = self
                .keys
                .get(self.tracks.len())
                .is_some_and(|key| key.0 == answer.feed_guid && key.1 == answer.track_guid);
            if same_track
                && self.selected_entries().next().is_some_and(|(_, entry)| {
                    !self.visibility.hides(
                        Self::entry_flag(entry, Some(answer)),
                        self.entry_saved(entry),
                    )
                })
            {
                let data = InformationData::track(answer, self.route_group);
                self.split_reads = SplitReads::new(&data, self.route_group);
                self.track_information = Some(data);
            }
            answer.source_links = None;
            answer.source_contributors = None;
            answer.value_blocks = None;
            answer.value_time_splits = None;
            answer.local_value_time_splits = None;
        }
        if let Some(key) = self.keys.get(self.tracks.len()) {
            self.tracks.insert(key.clone(), track);
        }
        self.track_page = PagedRequest::new(self.tracks.len() < self.keys.len());
    }
    fn selected_entries(&self) -> impl Iterator<Item = (usize, &Entry)> {
        self.entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                self.track_guid
                    .as_ref()
                    .is_none_or(|guid| entry.key.as_ref().is_some_and(|key| key.1 == *guid))
            })
            .take(if self.track_guid.is_some() {
                1
            } else {
                usize::MAX
            })
    }

    fn entry_flag(entry: &Entry, track: Option<&TrackResponse>) -> Option<bool> {
        let track_flag = track.map(|track| track.explicit);
        if is_explicit(entry.explicit, track_flag) {
            Some(true)
        } else {
            track_flag.or(entry.explicit)
        }
    }

    fn selected_track_hidden(&self) -> bool {
        self.track_guid.is_some()
            && self.selected_entries().next().is_some_and(|(_, entry)| {
                let track = entry
                    .key
                    .as_ref()
                    .and_then(|key| self.tracks.get(key))
                    .and_then(Option::as_ref);
                self.visibility
                    .hides(Self::entry_flag(entry, track), self.entry_saved(entry))
            })
    }

    fn append_track_keys(&mut self) {
        let mut seen: std::collections::HashSet<_> = self.keys.iter().collect();
        let new_keys: Vec<_> = self
            .selected_entries()
            .filter(|(_, entry)| {
                !self
                    .visibility
                    .hides(entry.explicit, self.entry_saved(entry))
            })
            .filter_map(|(_, entry)| {
                let key = entry.key.as_ref()?;
                self.track_filter
                    .as_ref()
                    .is_none_or(|filter| filter.includes(&key.1, entry.pub_date))
                    .then_some(key)
            })
            .filter(|key| seen.insert(*key))
            .cloned()
            .collect();
        self.keys.extend(new_keys);
    }

    fn row_list(&self) -> RowList {
        match (self.kind, self.route_group) {
            (FeedPageKind::PublicPlaylist, _) => RowList::PlaylistPage,
            (_, MediumGroup::Podcast) => RowList::ShowPage,
            (_, MediumGroup::Music) => RowList::ReleasePage,
        }
    }

    fn rows(&self, language: Language, hidden: &mut HiddenItems) -> Vec<FeedPageRow> {
        let list = self.row_list();
        let mut queue_index = 0;
        self.selected_entries()
            .filter_map(|(id, entry)| {
                let answer = entry.key.as_ref().and_then(|key| self.tracks.get(key));
                if self.track_filter.is_some() && answer.is_none() {
                    return None;
                }
                let track = answer.and_then(Option::as_ref);
                let flag = Self::entry_flag(entry, track);
                let explicit = flag == Some(true);
                if hidden.record(&self.visibility, flag, self.entry_saved(entry)) {
                    return None;
                }
                let credit = track.and_then(|track| {
                    track_credit_line(Some(self.medium()), track.track_artist.as_deref(), language)
                });
                let artist_is_fallback = credit.as_ref().is_some_and(|line| line.fallback);
                let artist = credit.map(|line| line.text);
                let pending = entry.key.is_some() && answer.is_none();
                let title_is_fallback = self.kind == FeedPageKind::PublicPlaylist
                    && !pending
                    && track.is_none()
                    && entry.title.is_empty();
                let title = if title_is_fallback {
                    track_not_indexed(language)
                } else {
                    track.map_or_else(|| entry.title.clone(), |track| track.title.clone())
                };
                let duration_secs = track.map_or(entry.duration, |track| track.duration_secs);
                let pub_date = track.and_then(|track| track.pub_date).or(entry.pub_date);
                let image_url = track.map_or_else(|| entry.image.clone(), track_image);
                let item = track.and_then(|track| {
                    let TrackMedia {
                        candidates,
                        versions,
                    } = track_media(
                        track.enclosure_url.as_deref(),
                        track.enclosure_type.as_deref(),
                        track.source_enclosures.as_deref().unwrap_or_default(),
                    );
                    let audio_url = candidates.first()?.sources.first()?.clone();
                    Some(FeedPageItem {
                        is_explicit: explicit,
                        group: self.route_group,
                        feed_guid: track.feed_guid.clone(),
                        track_guid: track.track_guid.clone(),
                        title: title.clone(),
                        artist: artist.clone().filter(|_| !artist_is_fallback),
                        image_url: image_url.clone(),
                        audio_url,
                        candidates,
                        versions,
                        duration_secs,
                        pub_date: if self.track_filter.is_some() {
                            entry.pub_date
                        } else {
                            pub_date
                        },
                    })
                });
                let play_block = crate::play_block(explicit, self.visibility.show);
                let index = item.as_ref().filter(|_| play_block.is_none()).map(|_| {
                    let index = queue_index;
                    queue_index += 1;
                    index
                });
                let facts = RowItem {
                    credit: track.and_then(|track| track.track_artist.clone()),
                    credit_unread: track.is_none(),
                    date: pub_date,
                    duration_secs,
                    ..RowItem::new(match self.route_group {
                        MediumGroup::Music => RowItemKind::Track,
                        MediumGroup::Podcast => RowItemKind::Episode,
                    })
                };
                Some(FeedPageRow {
                    lines: row_lines(list, &facts, language),
                    listening: row_listening_look(&facts),
                    play_block,
                    is_explicit: explicit,
                    id: id as u64,
                    feed_guid: entry.key.as_ref().map(|key| key.0.clone()),
                    track_guid: entry.key.as_ref().map(|key| key.1.clone()),
                    title,
                    title_is_fallback,
                    artist,
                    artist_is_fallback,
                    duration_secs,
                    image_url,
                    pending,
                    item,
                    queue_index: index,
                })
            })
            .collect()
    }
    fn episodes(
        &self,
        rows: &[FeedPageRow],
        requests: &Requests,
        selections: &ListSelections,
        language: Language,
    ) -> Option<ListArrangement> {
        if self.kind != FeedPageKind::Release || self.route_group != MediumGroup::Podcast {
            return None;
        }
        let facts: Vec<_> = rows
            .iter()
            .map(|row| {
                let entry = &self.entries
                    [usize::try_from(row.id).expect("row ID comes from the source index")];
                let date = entry
                    .key
                    .as_ref()
                    .and_then(|key| self.tracks.get(key))
                    .and_then(Option::as_ref)
                    .and_then(|track| track.pub_date)
                    .or(entry.pub_date);
                ListRowFacts {
                    name: row.title.clone(),
                    date,
                }
            })
            .collect();
        let complete = self.complete_feed()
            && !matches!(
                requests.state(&self.track_page),
                RequestState::Loading | RequestState::Paused { .. }
            )
            && rows.iter().all(|row| !row.pending);
        Some(list_arrangement(
            PhoneList::Episodes,
            &facts,
            complete,
            false,
            selections,
            language,
        ))
    }

    fn type_word(&self, feed: &FeedResponse, language: Language) -> Option<String> {
        match self.kind {
            FeedPageKind::Release => release_type_word(
                Some(self.medium()),
                feed.release_kind.as_deref(),
                (!self.entries.is_empty())
                    .then(|| i64::try_from(self.entries.len()).unwrap_or(i64::MAX)),
                language,
            ),
            FeedPageKind::PublicPlaylist => Some(playlist_word(language)),
            FeedPageKind::ArtistPublisher => {
                let links: Vec<_> = self
                    .links
                    .iter()
                    .filter(|link| {
                        link.direction == "publisher_to_music" && !link.music_feed_guid.is_empty()
                    })
                    .collect();
                Some(publisher_page_word(
                    &Self::publisher_rows(&links),
                    KnownRole::Artist,
                    language,
                ))
            }
            FeedPageKind::Curator => Some(KnownRole::Curator.screen_word(language)),
        }
    }
    fn release(&self, language: Language) -> Option<FeedPageRelease> {
        if self.kind != FeedPageKind::Release {
            return None;
        }
        let feed = self.feed.as_ref()?;
        Some(FeedPageRelease {
            is_explicit: is_explicit(Some(feed.explicit), None),
            feed_guid: feed.feed_guid.clone(),
            title: feed.title.clone(),
            release_date: feed.release_date,
            image_url: feed.image_url.clone(),
            release_kind: feed.release_kind.clone(),
            track_count: self.entries.len() as u64,
            type_word: self.type_word(feed, language),
            release_artist: feed.release_artist.clone(),
            release_artist_source: feed.release_artist_source.clone(),
            publishers: release_publishers(feed.publisher.as_deref()),
        })
    }
    fn footer(&self, rows: &[FeedPageRow], language: Language) -> Option<PageFooter> {
        let feed = self.feed.as_ref()?;
        let durations: Vec<_> = rows.iter().map(|row| row.duration_secs).collect();
        let total = page_total_text(&durations, self.route_group, language)?;
        Some(PageFooter {
            date: (self.kind == FeedPageKind::Release)
                .then_some(feed.release_date)
                .flatten(),
            total,
        })
    }

    fn header(
        &self,
        can_play: bool,
        track_count: u32,
        works: Option<&PageWorks>,
        language: Language,
    ) -> Option<FeedPageHeader> {
        let feed = self.feed.as_ref()?;
        let kind = PageKind::from(self.kind);
        let is_explicit = is_explicit(Some(feed.explicit), None);
        if self.is_withheld() {
            return Some(FeedPageHeader {
                is_explicit,
                kind,
                title: feed.title.clone(),
                type_word: None,
                metadata_line: None,
                description: None,
                subtitle: None,
                image_url: None,
                funding_links: Vec::new(),
                information: None,
                actions: withheld_actions(kind),
            });
        }
        let subtitle = match self.kind {
            FeedPageKind::Release => release_credit_line(
                Some(self.medium()),
                feed.release_artist.as_deref(),
                feed.release_artist_source.as_deref(),
                language,
            )
            .map(|line| PageSubtitle {
                text: line.text.clone(),
                is_fallback: line.fallback,
                state: credit_state(feed, line.fallback),
                link: credit_target(feed, self.route_group, line.fallback, line.text),
            }),
            FeedPageKind::PublicPlaylist => feed
                .publisher_feed_title
                .as_ref()
                .or(feed.publisher_text.as_ref())
                .filter(|text| !text.is_empty())
                .map(|text| PageSubtitle {
                    text: text.clone(),
                    is_fallback: false,
                    state: None,
                    link: feed
                        .publisher_feed_guid
                        .as_ref()
                        .map(|guid| RowTarget::Curator {
                            feed_guid: guid.clone(),
                            name: text.clone(),
                        }),
                }),
            // An artist page has no line here (musicindex ADR 0166 R-PAGEHEADER-2
            // item 1.3). A curator page has no curator line.
            FeedPageKind::ArtistPublisher | FeedPageKind::Curator => None,
        };
        let information = self.information(language);
        let funding_links = self.funding_links.clone();
        Some(FeedPageHeader {
            is_explicit,
            kind,
            title: feed.title.clone(),
            type_word: self.type_word(feed, language),
            metadata_line: match self.kind {
                FeedPageKind::Release => release_metadata_line(
                    self.type_word(feed, language).as_deref(),
                    feed.release_date,
                ),
                FeedPageKind::PublicPlaylist => Some(playlist_metadata_line(
                    feed.last_build_date.or(feed.newest_item_at),
                    language,
                )),
                FeedPageKind::ArtistPublisher => Some(publisher_metadata_line(
                    self.type_word(feed, language)
                        .as_deref()
                        .unwrap_or_default(),
                    works.map(|works| i64::try_from(works.listed.len()).unwrap_or(i64::MAX)),
                    language,
                )),
                FeedPageKind::Curator => None,
            },
            // The artist data has no description (musicindex ADR 0166
            // R-PAGEHEADER-6 item 4).
            description: match self.kind {
                FeedPageKind::Release | FeedPageKind::PublicPlaylist => {
                    plain_description(feed.description.as_deref())
                }
                FeedPageKind::ArtistPublisher | FeedPageKind::Curator => None,
            },
            subtitle,
            image_url: feed.image_url.clone(),
            actions: page_actions(
                kind,
                self.route_group,
                can_play,
                !funding_links.is_empty(),
                information.is_some(),
                track_count,
                self.complete_feed(),
                None,
                None,
                false,
                language,
            ),
            funding_links,
            information,
        })
    }
}
/// One feed page with its own request state
#[derive(Debug)]
pub struct FeedPage {
    selections: ListSelections,
    base_url: String,
    open: Option<OpenPage>,
    requests: Requests,
    options: NodeOptions,
    visibility: Visibility,
    read_information: bool,
    unix_secs: i64,
}
impl FeedPage {
    pub(crate) fn requests_mut(&mut self) -> &mut Requests {
        &mut self.requests
    }

    pub(crate) fn state(&self) -> RequestState {
        self.open.as_ref().map_or(RequestState::Idle, |open| {
            self.requests.state(open.active())
        })
    }

    /// Makes a model with no open page
    #[must_use]
    pub fn new(base_url: &str) -> Self {
        Self::with_information(base_url, true)
    }

    pub(crate) fn without_information(base_url: &str) -> Self {
        Self::with_information(base_url, false)
    }

    pub(crate) fn open_filtered_release(
        &mut self,
        guid: String,
        group: MediumGroup,
        filter: TrackReadFilter,
    ) -> Vec<ListEffect> {
        let mut open = OpenPage::new(
            FeedPageKind::Release,
            guid,
            None,
            group,
            self.visibility.clone(),
            self.read_information,
        );
        open.feed_page = PagedRequest::new(true).with_page_limit(None);
        open.track_filter = Some(filter);
        self.open = Some(open);
        let mut effects = Vec::new();
        self.requests.wake(self.waiting(), &mut effects);
        self.send(&mut effects);
        effects
    }

    pub(crate) fn complete_filtered_release(&self) -> Option<FilteredRelease> {
        let open = self.open.as_ref()?;
        if !open.complete_feed() || open.keys.len() != open.tracks.len() {
            return None;
        }
        let language = Language::En;
        let release = open.release(language)?;
        let items = if open.keys.is_empty() {
            Vec::new()
        } else {
            open.rows(language, &mut HiddenItems::default())
                .into_iter()
                .filter_map(|row| row.item)
                .collect()
        };
        let guids = open
            .entries
            .iter()
            .filter_map(|entry| entry.key.as_ref().map(|key| key.1.clone()))
            .collect();
        Some(FilteredRelease {
            guids,
            release,
            items,
        })
    }

    fn with_information(base_url: &str, read_information: bool) -> Self {
        Self {
            base_url: base_url.into(),
            selections: ListSelections::default(),
            open: None,
            requests: Requests::default(),
            options: NodeOptions::default(),
            visibility: Visibility::default(),
            read_information,
            unix_secs: 0,
        }
    }
    /// Applies one event and gives the effects for the app
    pub fn update(&mut self, event: FeedPageEvent) -> Vec<ListEffect> {
        let mut effects = Vec::new();
        match event {
            FeedPageEvent::Lists { selections } => {
                self.selections = selections;
                return effects;
            }
            FeedPageEvent::NodeOptions { options } => self.options = options,
            FeedPageEvent::ExplicitItems { show, saved } => {
                if !self.set_explicit_items(show, saved, &mut effects) {
                    return effects;
                }
            }
            FeedPageEvent::Open {
                kind,
                feed_guid,
                track_guid,
                group,
            } => self.open_page(kind, feed_guid, track_guid, group, &mut effects),
            FeedPageEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
                unix_secs,
            } => {
                let Some(open) = self.open.as_mut() else {
                    return effects;
                };
                let response = Response {
                    status,
                    retry_after: retry_after.as_deref(),
                    body: &body,
                    now_ms,
                };
                if open.live_read.sending(request) {
                    open.live_response(&mut self.requests, response, &mut effects);
                } else if open.active().sending(request) {
                    open.response(&mut self.requests, response, &mut effects);
                } else if let Some(reads) = open
                    .split_reads
                    .as_mut()
                    .filter(|reads| reads.sending(request))
                    && let Some(data) = &mut open.track_information
                {
                    reads.response(data, &mut self.requests, response, &mut effects);
                } else {
                    return effects;
                }
                self.unix_secs = unix_secs;
            }
            FeedPageEvent::NetworkFailed { request } => {
                let Some(open) = &mut self.open else {
                    return effects;
                };
                if open.live_read.sending(request) {
                    self.requests
                        .network_failed(&mut open.live_read, &mut effects);
                } else if open.active().sending(request) {
                    if open.feed_done() {
                        self.requests
                            .network_failed(&mut open.track_page, &mut effects);
                    } else {
                        self.requests
                            .network_failed(&mut open.feed_page, &mut effects);
                    }
                } else if let Some(reads) = open
                    .split_reads
                    .as_mut()
                    .filter(|reads| reads.sending(request))
                {
                    reads.network_failed(&self.requests, &mut effects);
                } else {
                    return effects;
                }
            }
            FeedPageEvent::Clock { now_ms, unix_secs } => {
                self.clock(now_ms, unix_secs, false, &mut effects);
            }
            FeedPageEvent::Closed => {
                self.open = None;
                return effects;
            }
            FeedPageEvent::AppPaused => {
                self.requests.pause_app();
                return effects;
            }
            FeedPageEvent::AppResumed { now_ms, unix_secs } => {
                self.clock(now_ms, unix_secs, true, &mut effects);
            }
        }
        self.send(&mut effects);
        effects
    }

    fn send(&mut self, effects: &mut Vec<ListEffect>) {
        if let Some(open) = &mut self.open {
            open.send(&self.base_url, &self.options, &mut self.requests, effects);
        }
    }

    fn set_explicit_items(
        &mut self,
        show: bool,
        saved: SavedItems,
        effects: &mut Vec<ListEffect>,
    ) -> bool {
        let show_changed = self.visibility.show != show;
        if !show_changed && self.visibility.saved == saved {
            return false;
        }
        self.visibility = Visibility { show, saved };
        let Some(open) = &mut self.open else {
            return false;
        };
        if show_changed {
            self.reopen(effects);
            return true;
        }

        let feed_done = open.feed_done();
        let withheld = open.is_withheld();
        let track_hidden = feed_done && open.selected_track_hidden();
        open.visibility.saved = self.visibility.saved.clone();
        if withheld != open.is_withheld()
            || (feed_done && track_hidden != open.selected_track_hidden())
        {
            self.reopen(effects);
            return true;
        }
        if !feed_done {
            return false;
        }
        open.append_track_keys();
        if !open.track_page.idle() || open.tracks.len() == open.keys.len() {
            return false;
        }
        open.track_page = PagedRequest::new(true);
        self.requests.wake(self.waiting(), effects);
        true
    }

    fn clock(&mut self, now_ms: u64, unix_secs: i64, resumed: bool, effects: &mut Vec<ListEffect>) {
        self.unix_secs = unix_secs;
        if resumed && let Some(open) = &mut self.open {
            open.feed_page.retry_transport();
            open.track_page.retry_transport();
            open.live_read.retry_transport();
            if let Some(reads) = &mut open.split_reads {
                reads.retry_transport();
            }
        }
        let waiting = self.waiting();
        if resumed {
            self.requests.resume(now_ms, waiting, effects);
        } else {
            self.requests.clock(now_ms, waiting, effects);
        }
        if let Some(open) = &mut self.open {
            open.live_clock(now_ms, &self.requests, effects);
        }
    }

    fn open_page(
        &mut self,
        kind: FeedPageKind,
        feed_guid: String,
        track_guid: Option<String>,
        group: MediumGroup,
        effects: &mut Vec<ListEffect>,
    ) {
        if is_private_key(&feed_guid) || track_guid.as_deref().is_some_and(is_private_key) {
            self.open = None;
            return;
        }
        if let Some(open) = self.open.as_mut().filter(|open| {
            open.kind == kind
                && open.guid == feed_guid
                && open.track_guid == track_guid
                && open.route_group == group
        }) {
            open.feed_page.retry();
            open.track_page.retry();
        } else {
            self.open = Some(OpenPage::new(
                kind,
                feed_guid,
                track_guid,
                group,
                self.visibility.clone(),
                self.read_information,
            ));
        }
        self.requests.wake(self.waiting(), effects);
    }

    fn reopen(&mut self, effects: &mut Vec<ListEffect>) {
        if let Some(open) = self.open.take() {
            self.open = Some(OpenPage::new(
                open.kind,
                open.guid,
                open.track_guid,
                open.route_group,
                self.visibility.clone(),
                open.read_information,
            ));
            self.requests.wake(self.waiting(), effects);
        }
    }

    fn waiting(&self) -> bool {
        self.open.as_ref().is_some_and(OpenPage::waiting)
    }
    pub(crate) fn release_row_track_guid(&self, row: &FeedPageRow) -> Option<&str> {
        let open = self.open.as_ref()?;
        let index = usize::try_from(row.id).ok()?;
        let (feed_guid, track_guid) = open.entries.get(index)?.key.as_ref()?;
        (feed_guid == &open.guid).then_some(track_guid)
    }

    /// Gives the header, rows and request state
    #[must_use]
    pub fn view(&self, language: Language) -> FeedPageView {
        let Some(open) = &self.open else {
            return FeedPageView {
                has_live_item: false,
                live_row: None,
                is_withheld: false,
                explicit_note: None,
                hidden_count: 0,
                explicit_unknown: false,
                group: MediumGroup::Music,
                kind: None,
                state: ListState::Idle,
                header: None,
                footer: None,
                release: None,
                rows: Vec::new(),
                episodes: None,
                complete_tracks: false,
                can_play: false,
                can_add_release: false,
                add_release_reason: None,
                works: None,
            };
        };
        let is_withheld = open.is_withheld();
        let mut hidden = HiddenItems::default();
        let (rows, release, works) = if is_withheld {
            (Vec::new(), None, None)
        } else {
            (
                open.rows(language, &mut hidden),
                open.release(language),
                open.works(language, &mut hidden, &self.selections),
            )
        };
        let can_play = rows
            .iter()
            .any(|row| row.item.is_some() && row.play_block.is_none());
        let state = self.state().view(language);
        let add_condition = add_release_condition(
            &state,
            release.as_ref(),
            &rows,
            hidden.count,
            open.track_guid.is_none() && open.complete_feed(),
        );
        FeedPageView {
            has_live_item: !open.live_items.is_empty(),
            live_row: open.live_row(self.unix_secs, language),
            is_withheld,
            explicit_note: (is_withheld || hidden.count > 0)
                .then(|| language.text(Message::PageExplicitHidden, &[])),
            hidden_count: hidden.count,
            explicit_unknown: hidden.unknown,
            group: open.route_group,
            kind: Some(open.kind),
            can_add_release: add_condition.is_none(),
            add_release_reason: add_condition.and_then(|condition| condition.reason(language)),
            state,
            header: open
                .header(
                    if open.kind == FeedPageKind::ArtistPublisher {
                        // An artist page plays its releases (musicindex ADR 0166
                        // R-PAGEHEADER-5 item 2).
                        works.as_ref().is_some_and(|works| !works.listed.is_empty())
                    } else {
                        can_play
                    },
                    if open.kind == FeedPageKind::ArtistPublisher {
                        // The rows of the publisher feed are not the tracks of the
                        // listed releases, so the count is not known (musicindex ADR
                        // 0153 R-GROUPDL-1 item 7).
                        0
                    } else {
                        u32::try_from(rows.len()).unwrap_or(u32::MAX)
                    },
                    works.as_ref(),
                    language,
                )
                .map(|mut header| {
                    if !can_play
                        && rows.iter().any(|row| row.play_block.is_some())
                        && header.actions.play == crate::PagePlay::NotAvailable
                    {
                        header.actions.play = crate::PagePlay::None;
                    }
                    header
                }),
            footer: open.footer(&rows, language),
            release,
            episodes: open.episodes(&rows, &self.requests, &self.selections, language),
            rows,
            complete_tracks: open.complete_feed(),
            can_play,
            works,
        }
    }
}

/// Gives the candidates and versions of an index track (musicindex ADR 0165 R-SELECT-2)
///
/// Each source is a parsed URL text (musicindex ADR 0125 R-VIEW-4).
pub(crate) fn track_media(
    url: Option<&str>,
    mime_type: Option<&str>,
    alternates: &[crate::generated::SourceItemEnclosureResponse],
) -> TrackMedia {
    let media = index_item_media(
        url,
        mime_type,
        alternates
            .iter()
            .filter(|alternate| !alternate.is_primary)
            .map(|alternate| {
                (
                    alternate.position,
                    AlternateInput {
                        mime_type: alternate.mime_type.clone(),
                        sources: alternate_sources(
                            alternate.url.as_deref(),
                            alternate.sources.iter().map(|source| source.uri.as_str()),
                        ),
                        title: alternate.title.clone(),
                        bitrate: alternate.bitrate,
                        height: alternate.height,
                        lang: alternate.lang.clone(),
                        codecs: alternate.codecs.clone(),
                        rel: alternate.rel.clone(),
                        default: alternate.is_default == Some(true),
                    },
                )
            }),
    );
    let candidates = parse_track_sources(media_candidates(&media, &PlayableTypes::Any));
    let mut seen: std::collections::HashSet<_> = candidates
        .iter()
        .flat_map(|candidate| candidate.sources.iter().cloned())
        .collect();
    let mut versions = parse_track_sources(media_versions(&media, &PlayableTypes::Any));
    for version in &mut versions {
        version.sources.retain(|source| seen.insert(source.clone()));
    }
    versions.retain(|version| !version.sources.is_empty());
    TrackMedia {
        candidates,
        versions,
    }
}

fn parse_track_sources(candidates: Vec<MediaCandidate>) -> Vec<MediaCandidate> {
    candidates
        .into_iter()
        .filter_map(|mut candidate| {
            candidate.sources = candidate
                .sources
                .iter()
                .filter_map(|source| ::url::Url::parse(source).ok())
                .map(String::from)
                .collect();
            (!candidate.sources.is_empty()).then_some(candidate)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn library_page_skips_episode_split_reads() {
        let file: Value =
            serde_json::from_str(include_str!("../cases/information-cases.json")).unwrap();
        let case = file["cases"]
            .as_array()
            .unwrap()
            .iter()
            .find(|case| case["name"] == "The episode page batches song reads while the sheet and playback are available")
            .unwrap();
        let steps = &case["steps"];

        let mut page = FeedPage::without_information("https://node.example");
        let open = page.update(FeedPageEvent::Open {
            kind: FeedPageKind::Release,
            feed_guid: "show".into(),
            track_guid: Some("episode".into()),
            group: MediumGroup::Podcast,
        });
        assert_eq!(open.len(), 1);
        let response = |request, step: usize| FeedPageEvent::Response {
            request,
            status: 200,
            body: steps[step]["event"]["body"].to_string().into_bytes(),
            retry_after: None,
            now_ms: 0,
            unix_secs: 0,
        };
        let effects = page.update(response(1, 2));
        assert!(matches!(
            effects.as_slice(),
            [ListEffect::Send { request: 2, url, body: None }]
                if url == "https://node.example/podcast/v1/feeds/show/tracks/episode?include=source_enclosures"
        ));
        assert_eq!(page.update(response(2, 3)), []);
        let view = page.view(Language::En);
        assert!(view.can_play);
        assert!(view.header.unwrap().information.is_none());
    }
}

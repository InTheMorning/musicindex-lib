//! The resolved Library add values (Rainbrook ADR 0044 items 15 and 45).

use super::{LibraryArtistInputs, LibraryPublisher, LibraryRelease, LibraryTrack};
use crate::feed_page::library_track;
use crate::url::is_private_key;
use crate::{
    FeedPageEvent, FeedPageItem, FeedPageKind, FeedPageRelease, FeedPageRow, FeedPageView,
    ListState, MediumGroup,
};
use musicindex_language::{Language, Message};

/// The source of a Library add
#[derive(Clone, Debug, PartialEq, Eq)]
#[expect(
    clippy::large_enum_variant,
    reason = "The value API also serves the Swift and Kotlin bindings."
)]
pub enum LibraryAddTarget {
    /// A resolved release.
    Release { release: LibraryRelease },
    /// Resolved tracks in queue sequence.
    Tracks { tracks: Vec<LibraryTrack> },
    /// A release page in its medium group.
    ReleaseFeed {
        feed_guid: String,
        group: MediumGroup,
    },
    /// One track of a release page in its medium group.
    Track {
        feed_guid: String,
        track_guid: String,
        group: MediumGroup,
    },
}

impl LibraryAddTarget {
    /// Gives the open event of the page that the add reads, or `None` when the
    /// target needs no page. The page reads the group of the target (musicindex
    /// ADR 0149 R-PODSEARCH-5 items 1 and 4).
    ///
    /// For a release add, read the page with `ExplicitItems { show: true }`.
    /// Play Next and Add to Queue can use the same read, because the queue removes the blocked tracks.
    #[must_use]
    pub fn page_open(&self) -> Option<FeedPageEvent> {
        match self {
            Self::Release { .. } | Self::Tracks { .. } => None,
            Self::ReleaseFeed { feed_guid, group } => Some(FeedPageEvent::Open {
                kind: FeedPageKind::Release,
                feed_guid: feed_guid.clone(),
                track_guid: None,
                group: *group,
            }),
            Self::Track {
                feed_guid,
                track_guid,
                group,
            } => Some(FeedPageEvent::Open {
                kind: FeedPageKind::Release,
                feed_guid: feed_guid.clone(),
                track_guid: Some(track_guid.clone()),
                group: *group,
            }),
        }
    }
}

/// Gives the open events of the pages that [`library_add_tracks`] needs for
/// `items`: one release page for each feed and group, in item sequence
/// (musicindex ADR 0149 R-PODSEARCH-5 items 1 and 4).
#[must_use]
pub fn library_add_track_page_opens(items: &[FeedPageItem]) -> Vec<FeedPageEvent> {
    track_page_opens(items.iter())
}

fn track_page_opens<'a>(items: impl Iterator<Item = &'a FeedPageItem>) -> Vec<FeedPageEvent> {
    let mut seen: Vec<(&str, MediumGroup)> = Vec::new();
    items
        .filter(|item| {
            let key = (item.feed_guid.as_str(), item.group);
            let new = !seen.contains(&key);
            if new {
                seen.push(key);
            }
            new
        })
        .map(|item| FeedPageEvent::Open {
            kind: FeedPageKind::Release,
            feed_guid: item.feed_guid.clone(),
            track_guid: None,
            group: item.group,
        })
        .collect()
}

/// The resolved items of one Library add
#[derive(Clone, Debug, PartialEq, Eq)]
#[expect(
    clippy::large_enum_variant,
    reason = "The value API also serves the Swift and Kotlin bindings."
)]
pub enum LibraryAddItems {
    /// A release and its playable tracks.
    Release { release: LibraryRelease },
    /// Tracks in input sequence.
    Tracks { tracks: Vec<LibraryTrack> },
}

/// A Library add that the page data cannot resolve
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryAddError {
    /// The page hides one or more tracks of the release.
    HiddenTracks,
    /// The page has no complete release with a playable track.
    UnplayableRelease,
    /// The page has no playable target track.
    UnresolvedTrack,
}
impl std::fmt::Display for LibraryAddError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::HiddenTracks => "The page hides one or more tracks of the release",
            Self::UnplayableRelease => "The page has no complete release with a playable track",
            Self::UnresolvedTrack => "The track cannot be resolved",
        })
    }
}
impl std::error::Error for LibraryAddError {}

impl From<&FeedPageRelease> for LibraryArtistInputs {
    fn from(release: &FeedPageRelease) -> Self {
        Self {
            release_artist: release.release_artist.clone(),
            release_artist_source: release.release_artist_source.clone(),
            publishers: release
                .publishers
                .iter()
                .map(|p| LibraryPublisher {
                    publisher_feed_guid: Some(p.feed_guid.clone()),
                    remote_feed_title: p.remote_feed_title.clone(),
                    direction: Some("music_to_publisher".into()),
                    remote_release_artist: p.remote_release_artist.clone(),
                    remote_release_artist_source: p.remote_release_artist_source.clone(),
                    two_way_validated: Some(p.two_way_validated),
                    role_agreement: p.role_agreement.clone(),
                    publisher_rel: p.publisher_rel.clone(),
                    music_rel: p.music_rel.clone(),
                    ..LibraryPublisher::default()
                })
                .collect(),
        }
    }
}
fn has_audio(item: &FeedPageItem) -> bool {
    !item.candidates.is_empty()
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AddReleaseCondition {
    Reading,
    ReadFailed,
    ExplicitHidden,
    IncompleteTracks,
    NoPlayableTracks,
}

impl AddReleaseCondition {
    pub(crate) fn reason(self, language: Language) -> Option<String> {
        let message = match self {
            Self::IncompleteTracks => Message::PageIncompleteTracks,
            Self::NoPlayableTracks => Message::PageNoPlayableTracks,
            Self::Reading | Self::ReadFailed | Self::ExplicitHidden => return None,
        };
        Some(language.text(message, &[]))
    }
}

/// Gives the first condition that prevents an addition (musicindex ADR 0179 R-LIBRARY-7 item 10)
pub(crate) fn add_release_condition(
    state: &ListState,
    release: Option<&FeedPageRelease>,
    rows: &[FeedPageRow],
    hidden_count: u32,
    complete_tracks: bool,
) -> Option<AddReleaseCondition> {
    use AddReleaseCondition::{
        ExplicitHidden, IncompleteTracks, NoPlayableTracks, ReadFailed, Reading,
    };

    match state {
        ListState::Idle => {}
        ListState::Loading | ListState::Paused { .. } => return Some(Reading),
        ListState::Failed { .. } => return Some(ReadFailed),
    }
    let release = release.filter(|_| rows.iter().all(|row| !row.pending));
    let Some(release) = release else {
        return Some(Reading);
    };
    let with_audio = || {
        rows.iter()
            .filter(|row| row.item.as_ref().is_some_and(has_audio))
    };
    // A saved explicit track is a gray row that does not play.
    if hidden_count > 0 && !with_audio().any(|row| row.play_block.is_none()) {
        return Some(ExplicitHidden);
    }
    if !complete_tracks || release.track_count != rows.len() as u64 + u64::from(hidden_count) {
        return Some(IncompleteTracks);
    }
    with_audio().next().is_none().then_some(NoPlayableTracks)
}

impl LibraryTrack {
    /// Makes a Library track with the shared release fallbacks
    #[must_use]
    pub fn from_page(item: &FeedPageItem, release: &FeedPageRelease) -> Option<Self> {
        if !has_audio(item) {
            return None;
        }
        let track = library_track(item, release);
        Some(Self {
            is_explicit: track.is_explicit,
            group: track.group,
            feed_guid: track.feed_guid,
            track_guid: track.track_guid,
            title: track.title,
            artist: track.artist.unwrap_or_default(),
            artist_inputs: Some(release.into()),
            release_title: release.title.clone(),
            type_word: super::stored_track_type_word(
                track.group,
                release.release_kind.as_deref(),
                (release.track_count > 0)
                    .then(|| i64::try_from(release.track_count).unwrap_or(i64::MAX)),
            )
            .to_owned(),
            release_kind: release.release_kind.clone(),
            track_count: i64::try_from(release.track_count).ok(),
            release_date: release.release_date,
            pub_date: track.pub_date,
            artwork_url: track.image_url.filter(|url| url::Url::parse(url).is_ok()),
            duration_seconds: track.duration_secs,
            audio_url: track.audio_url,
            candidates: track.candidates,
            versions: track.versions,
            source: None,
            medium: None,
            podcast_guid: None,
            value_blocks: None,
            r#match: None,
            item_guid: None,
            channel_value_blocks: None,
            has_songs: None,
        })
    }
}
impl LibraryRelease {
    /// Makes a Library release from its playable page rows
    #[must_use]
    pub fn from_page(feed_guid: &str, view: &FeedPageView) -> Option<Self> {
        if view.hidden_count > 0 {
            return None;
        }
        let release = view.release.as_ref()?;
        let tracks: Vec<_> = view
            .rows
            .iter()
            .filter_map(|row| row.item.as_ref())
            .filter_map(|item| LibraryTrack::from_page(item, release))
            .collect();
        if tracks.is_empty() {
            return None;
        }
        Some(Self {
            is_explicit: release.is_explicit,
            group: view.group,
            feed_guid: feed_guid.into(),
            title: release.title.clone(),
            artist: release.release_artist.clone().unwrap_or_default(),
            artist_inputs: Some(release.into()),
            type_word: super::stored_release_type_word(
                view.group,
                release.release_kind.as_deref(),
                (release.track_count > 0)
                    .then(|| i64::try_from(release.track_count).unwrap_or(i64::MAX)),
            )
            .to_owned(),
            release_kind: release.release_kind.clone(),
            track_count: i64::try_from(release.track_count).ok(),
            release_date: release.release_date,
            artwork_url: release
                .image_url
                .clone()
                .filter(|url| url::Url::parse(url).is_ok()),
            tracks,
            removed_episodes: Vec::new(),
            source: None,
            medium: None,
            podcast_guid: None,
            value_blocks: None,
        })
    }
}

/// Gives the items of a target from an optional resolved page
///
/// For a release add, read the page with `ExplicitItems { show: true }`.
/// Play Next and Add to Queue can use the same read, because the queue removes the blocked tracks.
///
/// # Errors
/// Returns an error when the target has no complete release or no playable track.
pub fn library_add_items(
    target: LibraryAddTarget,
    page: Option<&FeedPageView>,
) -> Result<LibraryAddItems, LibraryAddError> {
    match target {
        LibraryAddTarget::Release { release } => Ok(LibraryAddItems::Release { release }),
        LibraryAddTarget::Tracks { tracks } => Ok(LibraryAddItems::Tracks { tracks }),
        LibraryAddTarget::ReleaseFeed { feed_guid, group } => {
            let page = page
                .filter(|p| p.group == group)
                .filter(|p| {
                    p.can_add_release
                        && add_release_condition(
                            &p.state,
                            p.release.as_ref(),
                            &p.rows,
                            p.hidden_count,
                            true,
                        )
                        .is_none()
                })
                .filter(|p| p.release.as_ref().is_some_and(|r| r.feed_guid == feed_guid))
                .ok_or(LibraryAddError::UnplayableRelease)?;
            if page.hidden_count > 0 {
                return Err(LibraryAddError::HiddenTracks);
            }
            LibraryRelease::from_page(&feed_guid, page)
                .map(|release| LibraryAddItems::Release { release })
                .ok_or(LibraryAddError::UnplayableRelease)
        }
        LibraryAddTarget::Track {
            feed_guid,
            track_guid,
            group,
        } => {
            let page = page
                .filter(|p| p.group == group)
                .filter(|p| !matches!(p.state, ListState::Failed { .. }))
                .ok_or(LibraryAddError::UnplayableRelease)?;
            let release = page
                .release
                .as_ref()
                .filter(|r| r.feed_guid == feed_guid)
                .ok_or(LibraryAddError::UnresolvedTrack)?;
            let track = page
                .rows
                .iter()
                .filter_map(|row| row.item.as_ref())
                .find(|item| item.feed_guid == feed_guid && item.track_guid == track_guid)
                .and_then(|item| LibraryTrack::from_page(item, release))
                .ok_or(LibraryAddError::UnresolvedTrack)?;
            Ok(LibraryAddItems::Tracks {
                tracks: vec![track],
            })
        }
    }
}

/// Gives queue tracks in input sequence, with one resolved page for each feed
///
/// A page row with the same group, feed GUID and track GUID replaces the item.
/// The item applies only when the page has no such row.
///
/// # Errors
/// Returns an error when a feed has no release or an item has no media candidates.
pub fn library_add_tracks(
    items: &[FeedPageItem],
    pages: &[FeedPageView],
) -> Result<Vec<LibraryTrack>, LibraryAddError> {
    items
        .iter()
        .map(|item| track_from_pages(item, pages))
        .collect()
}

fn track_from_pages(
    item: &FeedPageItem,
    pages: &[FeedPageView],
) -> Result<LibraryTrack, LibraryAddError> {
    let page = pages
        .iter()
        .find(|p| {
            p.group == item.group
                && p.release
                    .as_ref()
                    .is_some_and(|r| r.feed_guid == item.feed_guid)
        })
        .filter(|p| !matches!(p.state, ListState::Failed { .. }))
        .ok_or(LibraryAddError::UnplayableRelease)?;
    let release = page
        .release
        .as_ref()
        .ok_or(LibraryAddError::UnplayableRelease)?;
    // The page row has the current candidates. A queue item can have old data
    // (api task 055).
    let row = page
        .rows
        .iter()
        .filter_map(|row| row.item.as_ref())
        .find(|row| {
            row.group == item.group
                && row.feed_guid == item.feed_guid
                && row.track_guid == item.track_guid
        });
    LibraryTrack::from_page(row.unwrap_or(item), release).ok_or(LibraryAddError::UnresolvedTrack)
}

/// One item of a batch
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryBatchItem {
    /// The item of the queue.
    pub item: FeedPageItem,
    /// The track that the phone keeps, or `None`.
    pub kept: Option<LibraryTrack>,
}

/// The tracks of a batch
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryBatchTracks {
    /// The tracks in input sequence.
    pub tracks: Vec<LibraryTrack>,
    /// The items that the batch cannot use, in input sequence.
    pub unused: Vec<FeedPageItem>,
}

fn has_private_key(item: &FeedPageItem) -> bool {
    is_private_key(&item.feed_guid) || is_private_key(&item.track_guid)
}

/// Gives a `FeedPageEvent::Open` for each feed and group that needs a page
#[must_use]
pub fn library_batch_page_opens(items: &[LibraryBatchItem]) -> Vec<FeedPageEvent> {
    track_page_opens(
        items
            .iter()
            .filter(|entry| entry.kept.is_none() && !has_private_key(&entry.item))
            .map(|entry| &entry.item),
    )
}

/// Gives the tracks and the items that the batch cannot use
///
/// A kept track needs no page. The batch uses a private item only if it has a kept track.
#[must_use]
pub fn library_batch_tracks(
    items: Vec<LibraryBatchItem>,
    pages: &[FeedPageView],
) -> LibraryBatchTracks {
    let mut tracks = Vec::new();
    let mut unused = Vec::new();
    for LibraryBatchItem { item, kept } in items {
        let track = match kept {
            Some(track) => Some(track),
            None if has_private_key(&item) => None,
            None => track_from_pages(&item, pages).ok(),
        };
        if let Some(track) = track {
            tracks.push(track);
        } else {
            unused.push(item);
        }
    }
    LibraryBatchTracks { tracks, unused }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_release_condition_uses_the_order_in_adr_0179() {
        let release = FeedPageRelease {
            is_explicit: false,
            feed_guid: "release".into(),
            title: "Release".into(),
            release_date: None,
            image_url: None,
            release_kind: None,
            track_count: 2,
            type_word: None,
            release_artist: None,
            release_artist_source: None,
            publishers: Vec::new(),
        };
        let failed = ListState::Failed {
            text: String::new(),
            failure: crate::request::ReadFailure::Answer,
        };
        for (state, release, hidden_count, expected) in [
            (&failed, None, 1, AddReleaseCondition::ReadFailed),
            (&failed, Some(&release), 1, AddReleaseCondition::ReadFailed),
            (
                &ListState::Idle,
                Some(&release),
                1,
                AddReleaseCondition::ExplicitHidden,
            ),
            (
                &ListState::Idle,
                Some(&release),
                0,
                AddReleaseCondition::IncompleteTracks,
            ),
        ] {
            assert_eq!(
                add_release_condition(state, release, &[], hidden_count, true),
                Some(expected)
            );
        }
    }
}

//! The Library lists and search (Rainbrook ADR 0044 and ADR 0046).

use super::{
    LibraryArtistRow, LibraryContents, LibraryModel, LibraryRelease, LibraryTrack, LibraryView,
    NewView,
};
use crate::{MediumGroup, NAME_ROW_LIMIT, SearchSort};
use musicindex_language::Language;
use musicindex_search::{
    kind::ReleaseKind,
    library_match::{LibraryItem, library_match},
    name_order::{order_key, sort_key},
    query::SearchQuery,
    saved_filter::SavedFilter,
};
use serde::{Deserialize, Serialize};
use serde_json::Number;
use std::collections::HashSet;
use unicode_normalization::UnicodeNormalization;

/// The search field that supplies Library names
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LibraryNameField {
    /// The artist field.
    Artist,
    /// The release field.
    Release,
}

/// One Library name in the search field panel
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LibraryNameRow {
    /// The key with the prefix `Library:`. A key has no capital letter, so no ID of a node row is equal to it.
    pub id: String,
    /// The name to show.
    pub name: String,
}

/// The sort of one Library list
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ListSort {
    /// The newest date first.
    #[default]
    Newest,
    /// The oldest date first.
    Oldest,
    /// Names from A to Z.
    AToZ,
    /// Names from Z to A.
    ZToA,
}
impl ListSort {
    pub(super) fn sorted<T>(
        self,
        rows: Vec<T>,
        name: impl Fn(&T) -> &str,
        date: impl Fn(&T) -> Option<i64>,
    ) -> Vec<T> {
        let sort = match self {
            Self::Newest => SearchSort::Newest,
            Self::Oldest => SearchSort::Oldest,
            Self::AToZ => SearchSort::AToZ,
            Self::ZToA => SearchSort::ZToA,
        };
        sort.sorted_by(rows, name, date)
    }
}

/// A Library list with its own sort
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LibraryList {
    /// The artist list.
    Artists,
    /// The release list.
    Releases,
    /// The track list.
    Tracks,
    /// The public follow and playlist list.
    Playlists,
}
impl LibraryList {
    pub(super) const fn index(self) -> usize {
        match self {
            Self::Artists => 0,
            Self::Releases => 1,
            Self::Tracks => 2,
            Self::Playlists => 3,
        }
    }
    /// Gives the sort menu sequence
    #[must_use]
    pub const fn sorts(self) -> [ListSort; 4] {
        match self {
            Self::Artists => [
                ListSort::AToZ,
                ListSort::ZToA,
                ListSort::Newest,
                ListSort::Oldest,
            ],
            _ => [
                ListSort::Newest,
                ListSort::Oldest,
                ListSort::AToZ,
                ListSort::ZToA,
            ],
        }
    }
}

/// One segment of the Library, in the sequence of musicindex ADR 0151 R-LIBPOD-1 item 1
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LibrarySegment {
    /// The new items from follows.
    New,
    /// The artists of the music records.
    Artists,
    /// The releases of the music records.
    Releases,
    /// The tracks of the music records.
    Tracks,
    /// The public follows and the playlists.
    Playlists,
    /// The saved shows and episodes.
    Podcasts,
}
impl LibrarySegment {
    /// The six segments in their sequence (musicindex ADR 0155 R-NEW-1)
    pub const ALL: [Self; 6] = [
        Self::New,
        Self::Artists,
        Self::Releases,
        Self::Tracks,
        Self::Playlists,
        Self::Podcasts,
    ];
}

/// One view of the segment Podcasts (musicindex ADR 0151 R-LIBPOD-3)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PodcastView {
    /// One row for each show. This view opens first.
    #[default]
    Shows,
    /// Each saved episode, with the newest first.
    Episodes,
}
impl PodcastView {
    /// The two views in their sequence (R-LIBPOD-3 item 1)
    pub const ALL: [Self; 2] = [Self::Shows, Self::Episodes];
}

/// One row of the view Shows (musicindex ADR 0151 R-LIBPOD-4)
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LibraryShowRow {
    /// The feed GUID of the show. It is the stable ID of the row.
    pub feed_guid: String,
    /// The title of the saved show, else the release title of its first saved episode.
    pub title: String,
    /// The host of the saved show, else the artist of its first saved episode.
    pub artist: String,
    /// The artwork of the saved show, else the artwork of its first saved episode that has one.
    pub artwork_url: Option<String>,
    /// `true` when the Library has the show as a release.
    pub is_saved_show: bool,
    /// The number of saved episodes of the show.
    pub episode_count: u64,
}

/// The segment Podcasts (musicindex ADR 0151 R-LIBPOD-3 to R-LIBPOD-5)
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct LibraryPodcastsView {
    /// The two views in their sequence.
    pub views: Vec<PodcastView>,
    /// The view that shows: Shows at the first open, then the last view that the person selected.
    pub view: PodcastView,
    /// The shows from A to Z.
    pub shows: Vec<LibraryShowRow>,
    /// The episodes with the newest publish date first. An episode with no date is last.
    pub episodes: Vec<LibraryTrack>,
    /// `true` when Shows has no row. The app gives the words of the empty state.
    pub shows_empty: bool,
    /// `true` when Episodes has no row. The app gives the words of the empty state.
    pub episodes_empty: bool,
}

/// One section of a sorted list
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct LibrarySection {
    /// The section letter, or an empty string for a date sort.
    pub letter: String,
    /// The row IDs in this section.
    pub ids: Vec<String>,
}

/// One Library search result
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LibrarySearchRow {
    /// A release and the first matched track title, if needed.
    Release {
        id: String,
        release: LibraryRelease,
        matched_track: Option<String>,
    },
    /// A single track.
    Track { id: String, track: LibraryTrack },
}
impl LibrarySearchRow {
    /// Gives the stable search row ID
    #[must_use]
    pub fn id(&self) -> &str {
        match self {
            Self::Release { id, .. } | Self::Track { id, .. } => id,
        }
    }
}

/// The sorted Library lists and search result
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct LibraryListsView {
    /// The Library segments in their sequence (musicindex ADR 0151 R-LIBPOD-1 item 1).
    pub segments: Vec<LibrarySegment>,
    /// The segment New (musicindex ADR 0155).
    pub new: NewView,
    /// The segment Podcasts (musicindex ADR 0151 R-LIBPOD-3).
    pub podcasts: LibraryPodcastsView,
    /// The sort of Artists, Releases, Tracks and Playlists, in that sequence.
    pub sorts: [ListSort; 4],
    /// The filtered music releases in the current sort (musicindex ADR 0151 R-LIBPOD-2 item 1).
    pub releases: Vec<LibraryRelease>,
    /// The filtered music tracks, without private show tracks.
    pub tracks: Vec<LibraryTrack>,
    /// The artists from the music records of the Library (musicindex ADR 0151 R-LIBPOD-2 item 2).
    pub artists: Vec<LibraryArtistRow>,
    /// The public follow and playlist rows.
    pub public_rows: Vec<super::LibraryFollowRow>,
    /// The sections of Artists, Releases and Tracks, in that sequence.
    pub sections: [Vec<LibrarySection>; 3],
    /// The saved filter fields that the Library cannot apply.
    pub missing: Vec<String>,
    /// The search rows that show, with a limit of five.
    pub search: Vec<LibrarySearchRow>,
    /// The saved filter fields that search cannot apply.
    pub search_missing: Vec<String>,
    /// If publisher facts are needed.
    pub needs_facts: bool,
    /// The public feeds without artist inputs, in Library sequence.
    pub missing_feed_guids: Vec<String>,
}

fn host(source: Option<&serde_json::Value>) -> Option<String> {
    let feed = source?.get("privateFeed")?;
    let url = feed.get("_0").unwrap_or(feed).get("url")?.as_str()?;
    url::Url::parse(url).ok()?.host_str().map(str::to_owned)
}
fn kind(value: Option<&str>) -> Option<ReleaseKind> {
    match value {
        Some("album") => Some(ReleaseKind::Album),
        Some("ep") => Some(ReleaseKind::Ep),
        Some("single") => Some(ReleaseKind::Single),
        _ => None,
    }
}
/// A stored date or a view date, as a Unix time
trait UnixDate {
    fn unix_date(&self) -> i64;
}
impl UnixDate for i64 {
    fn unix_date(&self) -> i64 {
        *self
    }
}
impl UnixDate for Number {
    fn unix_date(&self) -> i64 {
        super::unix_date(self)
    }
}
fn track_item<D: UnixDate>(
    track: &LibraryTrack<D>,
    id: String,
    release: Option<&LibraryRelease<D>>,
) -> LibraryItem {
    LibraryItem {
        id,
        title: track.title.clone(),
        artist: track.artist.clone(),
        release_title: release.map_or_else(|| track.release_title.clone(), |r| r.title.clone()),
        feed_host: host(track.source.as_ref())
            .or_else(|| host(release.and_then(|r| r.source.as_ref()))),
        kind: kind(
            track
                .release_kind
                .as_deref()
                .or_else(|| release.and_then(|r| r.release_kind.as_deref())),
        ),
        release_date: track
            .release_date
            .as_ref()
            .or_else(|| release.and_then(|r| r.release_date.as_ref()))
            .map(UnixDate::unix_date),
        duration_secs: track
            .duration_seconds
            .map(|d| u32::try_from(d).unwrap_or(if d < 0 { 0 } else { u32::MAX })),
    }
}
fn items<D: UnixDate>(
    releases: &[LibraryRelease<D>],
    single_tracks: &[LibraryTrack<D>],
) -> Vec<LibraryItem> {
    let mut items = Vec::new();
    for release in releases {
        items.push(LibraryItem {
            id: format!("release:{}", release.feed_guid),
            title: release.title.clone(),
            artist: release.artist.clone(),
            feed_host: host(release.source.as_ref()),
            kind: kind(release.release_kind.as_deref()),
            release_date: release.release_date.as_ref().map(UnixDate::unix_date),
            ..LibraryItem::default()
        });
        items.extend(release.tracks.iter().map(|track| {
            track_item(
                track,
                format!("releaseTrack:{}:{}", release.feed_guid, track.track_guid),
                Some(release),
            )
        }));
    }
    items.extend(
        single_tracks
            .iter()
            .map(|track| track_item(track, format!("track:{}", track.track_guid), None)),
    );
    items
}
fn sections<'a>(
    rows: impl Iterator<Item = (&'a str, &'a str)>,
    sort: ListSort,
) -> Vec<LibrarySection> {
    let mut groups = std::collections::BTreeMap::<String, Vec<String>>::new();
    for (id, name) in rows {
        let letter = if matches!(sort, ListSort::AToZ | ListSort::ZToA) {
            order_key(name)
                .chars()
                .next()
                .filter(char::is_ascii_lowercase)
                .map_or_else(|| "#".into(), |c| c.to_ascii_uppercase().to_string())
        } else {
            String::new()
        };
        groups.entry(letter).or_default().push(id.to_owned());
    }
    let mut result: Vec<_> = groups
        .into_iter()
        .map(|(letter, ids)| LibrarySection { letter, ids })
        .collect();
    if sort == ListSort::ZToA {
        result.reverse();
    }
    result
}
fn search_rows(view: &LibraryView, matched: &HashSet<&str>) -> Vec<LibrarySearchRow> {
    let mut search = Vec::new();
    for release in &view.releases {
        let id = format!("release:{}", release.feed_guid);
        let direct = matched.contains(id.as_str());
        let track = release.tracks.iter().find(|t| {
            matched
                .contains(format!("releaseTrack:{}:{}", release.feed_guid, t.track_guid).as_str())
        });
        if direct || track.is_some() {
            search.push(LibrarySearchRow::Release {
                id,
                release: release.clone(),
                matched_track: if direct {
                    None
                } else {
                    track.map(|t| t.title.clone())
                },
            });
        }
    }
    search.extend(
        view.single_tracks
            .iter()
            .filter(|t| matched.contains(format!("track:{}", t.track_guid).as_str()))
            .map(|t| LibrarySearchRow::Track {
                id: format!("track:{}", t.track_guid),
                track: t.clone(),
            }),
    );
    search.truncate(5);
    search
}
/// Gives the saved episodes in their save sequence: the tracks of the saved releases, then the single tracks.
/// The stored file has no save time, so this sequence is the save order of R-LIBPOD-5 item 2.
fn saved_episodes(all_tracks: &[LibraryTrack]) -> Vec<&LibraryTrack> {
    all_tracks
        .iter()
        .filter(|t| t.group == MediumGroup::Podcast)
        .collect()
}
/// Gives the episodes with the newest publish date first (musicindex ADR 0151 R-LIBPOD-5 item 2)
pub(super) fn newest_first(episodes: Vec<LibraryTrack>) -> Vec<LibraryTrack> {
    ListSort::Newest.sorted(episodes, |t| &t.title, |t| t.pub_date)
}
/// Gives a row for each show that the saved filter keeps and for each show with a kept episode.
fn show_rows(
    view: &LibraryView,
    episodes: &[&LibraryTrack],
    kept: &HashSet<&str>,
) -> Vec<LibraryShowRow> {
    let mut feeds = HashSet::new();
    let mut rows: Vec<LibraryShowRow> = view
        .releases
        .iter()
        .filter(|r| {
            kept.contains(format!("release:{}", r.feed_guid).as_str())
                || episodes.iter().any(|t| t.feed_guid == r.feed_guid)
        })
        .filter(|r| r.group == MediumGroup::Podcast && feeds.insert(&r.feed_guid))
        .map(|r| LibraryShowRow {
            feed_guid: r.feed_guid.clone(),
            title: r.title.clone(),
            artist: r.artist.clone(),
            artwork_url: r.artwork_url.clone(),
            is_saved_show: true,
            episode_count: 0,
        })
        .collect();
    for episode in episodes {
        if let Some(row) = rows.iter_mut().find(|r| r.feed_guid == episode.feed_guid) {
            row.episode_count += 1;
            if row.artwork_url.is_none() {
                row.artwork_url.clone_from(&episode.artwork_url);
            }
        } else {
            rows.push(LibraryShowRow {
                feed_guid: episode.feed_guid.clone(),
                title: episode.release_title.clone(),
                artist: episode.artist.clone(),
                artwork_url: episode.artwork_url.clone(),
                is_saved_show: false,
                episode_count: 1,
            });
        }
    }
    ListSort::AToZ.sorted(rows, |r| &r.title, |_| None)
}
/// The track GUIDs of the episodes that the saved filter keeps (musicindex ADR 0128 R-QUERY-27 item 1).
fn kept_episodes<'a, D: UnixDate>(
    filter: &SavedFilter,
    releases: &'a [LibraryRelease<D>],
    single_tracks: &'a [LibraryTrack<D>],
) -> HashSet<&'a str> {
    releases
        .iter()
        .flat_map(|release| {
            release
                .tracks
                .iter()
                .map(move |track| (track, Some(release)))
        })
        .chain(single_tracks.iter().map(|track| (track, None)))
        .filter(|(track, _)| track.group == MediumGroup::Podcast)
        .filter(|(track, release)| {
            filter.keeps_library_row(&track_item(track, String::new(), *release))
        })
        .map(|(track, _)| track.track_guid.as_str())
        .collect()
}
/// Gives the saved episodes of one show for its Library page, with the newest publish date first (musicindex
/// ADR 0151 R-LIBPOD-4 item 3)
pub(super) fn show_episodes(
    contents: &LibraryContents,
    filter: &SavedFilter,
    feed_guid: &str,
) -> Vec<LibraryTrack> {
    let kept = kept_episodes(filter, &contents.releases, &contents.single_tracks);
    newest_first(
        saved_episodes(&contents.all_tracks())
            .into_iter()
            .filter(|t| t.feed_guid == feed_guid && kept.contains(t.track_guid.as_str()))
            .cloned()
            .collect(),
    )
}
impl LibraryModel {
    /// Gives Library names that start with the prefix and pass the saved filter
    ///
    /// An empty prefix key gives no rows. Names with the same key give one row.
    ///
    /// # Examples
    ///
    /// ```
    /// use musicindex_api::LibraryModel;
    /// use musicindex_api::library::LibraryNameField;
    ///
    /// let library = LibraryModel::default();
    /// assert!(library.field_names(LibraryNameField::Artist, "Ada").is_empty());
    /// ```
    #[must_use]
    pub fn field_names(&self, field: LibraryNameField, prefix: &str) -> Vec<LibraryNameRow> {
        let prefix = sort_key(&prefix.nfc().collect::<String>());
        if prefix.is_empty() {
            return Vec::new();
        }

        let filter = SavedFilter::parse(&self.saved_text).unwrap_or_default();
        let mut names: Vec<_> = items(&self.contents.releases, &self.contents.single_tracks)
            .into_iter()
            .filter(|item| filter.keeps_library_row(item))
            .filter_map(|item| {
                let name = match field {
                    LibraryNameField::Artist => item.artist,
                    LibraryNameField::Release if item.id.starts_with("release:") => item.title,
                    LibraryNameField::Release => item.release_title,
                };
                let key = sort_key(&name.nfc().collect::<String>());
                key.starts_with(&prefix)
                    .then(|| (order_key(&name), name, key))
            })
            .collect();
        names.sort_unstable();

        let mut seen = HashSet::new();
        names
            .into_iter()
            .filter_map(|(_, name, key)| {
                seen.insert(key.clone()).then(|| LibraryNameRow {
                    id: format!("Library:{key}"),
                    name,
                })
            })
            .take(NAME_ROW_LIMIT)
            .collect()
    }

    fn podcasts(
        &self,
        view: &LibraryView,
        filter: &SavedFilter,
        kept: &HashSet<&str>,
    ) -> LibraryPodcastsView {
        let kept_episodes = kept_episodes(filter, &view.releases, &view.single_tracks);
        let mut episodes = saved_episodes(&view.all_tracks);
        episodes.retain(|t| kept_episodes.contains(t.track_guid.as_str()));
        let shows = show_rows(view, &episodes, kept);
        let episodes = newest_first(episodes.into_iter().cloned().collect());
        LibraryPodcastsView {
            views: PodcastView::ALL.to_vec(),
            view: self.podcast_view,
            shows_empty: shows.is_empty(),
            episodes_empty: episodes.is_empty(),
            shows,
            episodes,
        }
    }
    pub(super) fn lists(&self, view: &LibraryView, language: Language) -> LibraryListsView {
        let filter = SavedFilter::parse(&self.saved_text).unwrap_or_default();
        let items = items(&view.releases, &view.single_tracks);
        let kept: HashSet<_> = items
            .iter()
            .filter(|item| filter.keeps_library_row(item))
            .map(|item| item.id.as_str())
            .collect();
        let releases = self.sorts[1].sorted(
            view.releases
                .iter()
                .filter(|r| r.group == MediumGroup::Music)
                .filter(|r| kept.contains(format!("release:{}", r.feed_guid).as_str()))
                .cloned()
                .collect(),
            |r| &r.title,
            |r| r.release_date,
        );
        let mut seen = HashSet::new();
        let tracks = view
            .releases
            .iter()
            .flat_map(|r| {
                r.tracks
                    .iter()
                    .map(|t| (format!("releaseTrack:{}:{}", r.feed_guid, t.track_guid), t))
            })
            .chain(
                view.single_tracks
                    .iter()
                    .map(|t| (format!("track:{}", t.track_guid), t)),
            )
            .filter(|(_, t)| t.group == MediumGroup::Music)
            .filter(|(id, t)| kept.contains(id.as_str()) && seen.insert(&t.track_guid))
            .map(|(_, t)| t)
            .filter(|t| !t.is_private() || matches!(t.medium.as_deref(), Some("music" | "musicL")))
            .cloned()
            .collect();
        let tracks = self.sorts[2].sorted(tracks, |t| &t.title, |t| t.release_date);
        let (artists, needs_facts, missing_feed_guids) =
            super::artists::rows(view, self.sorts[0], self.remote.facts.as_ref());
        let matched: HashSet<_> = library_match(&SearchQuery::parse(&self.search_text), &items)
            .into_iter()
            .filter(|id| kept.contains(id))
            .collect();
        let mut search = search_rows(view, &matched);
        if let Some(ids) = &self.message_ids {
            search.retain(|row| ids.contains(row.id()));
        }
        let sections = [
            sections(
                artists.iter().map(|r| (r.id.as_str(), r.title.as_str())),
                self.sorts[0],
            ),
            sections(
                releases
                    .iter()
                    .map(|r| (r.feed_guid.as_str(), r.title.as_str())),
                self.sorts[1],
            ),
            sections(
                tracks
                    .iter()
                    .map(|t| (t.track_guid.as_str(), t.title.as_str())),
                self.sorts[2],
            ),
        ];
        let public_rows = super::public::rows(&view.follows, self.sorts[3], self.remote.matching());
        let unix_secs = self.followed.unix_secs;
        let day_start = self
            .day_start_secs
            .unwrap_or_else(|| unix_secs.saturating_sub(unix_secs.rem_euclid(86_400)));
        LibraryListsView {
            segments: LibrarySegment::ALL.to_vec(),
            new: self.follows.new_items.view(
                &self.contents,
                &view.follows,
                &public_rows,
                day_start,
                language,
            ),
            podcasts: self.podcasts(view, &filter, &kept),
            sorts: self.sorts,
            releases,
            tracks,
            artists,
            public_rows,
            sections,
            missing: filter.library_missing(),
            search,
            search_missing: filter.library_missing(),
            needs_facts,
            missing_feed_guids,
        }
    }
}

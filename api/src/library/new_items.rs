//! Stored GUIDs and the result of a followed read (musicindex ADR 0155).

use super::stored::{Follow, FollowKind, same_key};
use super::{
    LibraryAddItems, LibraryAddTarget, LibraryContents, LibraryEvent, LibraryFollowRow,
    library_add_items, library_add_tracks,
};
use crate::download::{TrackRowAction, TrackRowItem};
use crate::{
    FeedPage, FeedPageEvent, FeedPageKind, ListEffect, ListState, MediumGroup, RowCountKind,
    RowLine, RowPart, request::RequestState,
};
use musicindex_language::{Language, Message, Value};
use musicindex_publisher::row_text::{
    CreditLine, playlist_word, release_credit_line, release_type_word, track_credit_line,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// The rows and badge of the Library segment New
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
pub struct NewView {
    pub sections: Vec<NewSection>,
    pub count: u32,
    pub badge_label: Option<String>,
    pub new_track_guids: Vec<String>,
}

/// New rows in one time range
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct NewSection {
    pub heading: NewHeading,
    pub heading_text: String,
    pub rows: Vec<NewRow>,
}

/// The time range of a section in New
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NewHeading {
    Today,
    ThisWeek,
    Earlier,
}

impl NewHeading {
    fn for_time(found_at: i64, day_start: i64) -> Self {
        if found_at >= day_start {
            Self::Today
        } else if found_at >= day_start.saturating_sub(518_400) {
            Self::ThisWeek
        } else {
            Self::Earlier
        }
    }

    fn text(self, language: Language) -> String {
        let message = match self {
            Self::Today => Message::LibraryNewHeadingToday,
            Self::ThisWeek => Message::LibraryNewHeadingThisWeek,
            Self::Earlier => Message::LibraryNewHeadingEarlier,
        };
        language.text(message, &[])
    }
}

/// The type of an item in New
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NewRowKind {
    Release,
    Track,
    Playlist,
    /// A new playlist of a followed curator. The title, the page and the GUID are those of the playlist.
    ///
    /// Its report uses `ReportKind::Playlist` (musicindex ADR 0164 R-EXPLICIT-6 item 1).
    Curator,
}

/// One row in the Library segment New
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct NewRow {
    /// The item has the explicit mark.
    pub is_explicit: bool,
    pub id: String,
    pub kind: NewRowKind,
    pub title: String,
    pub subtitle: String,
    pub image_url: Option<String>,
    pub new_count: u32,
    pub found_at: i64,
    pub accessibility_label: String,
    #[serde(serialize_with = "serialize_page_open")]
    pub page_open: FeedPageEvent,
    /// The menu is empty for a track
    ///
    /// For a track, call `track_row_actions` with `TrackRowPlace::New` and the track's download status.
    pub menu: Vec<TrackRowItem>,
    /// The line below the title
    #[serde(skip)]
    pub lines: Vec<RowLine>,
}

fn serialize_page_open<S: serde::Serializer>(
    event: &FeedPageEvent,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    #[derive(Serialize)]
    struct Open<'a> {
        kind: FeedPageKind,
        feed_guid: &'a str,
        track_guid: Option<&'a str>,
        group: MediumGroup,
    }
    let FeedPageEvent::Open {
        kind,
        feed_guid,
        track_guid,
        group,
    } = event
    else {
        return Err(serde::ser::Error::custom(
            "The row requires a page open event",
        ));
    };
    Open {
        kind: *kind,
        feed_guid,
        track_guid: track_guid.as_deref(),
        group: *group,
    }
    .serialize(serializer)
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct KnownGuids {
    pub(super) feeds: BTreeSet<String>,
    pub(super) tracks: BTreeSet<String>,
    pub(super) updated_at: BTreeMap<String, i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) full_read_at: Option<i64>,
}

impl KnownGuids {
    pub(super) fn needs_tracks(&self, feed_guid: &str, updated_at: i64, start: i64) -> bool {
        self.full_read_at
            .is_none_or(|at| start.saturating_sub(at) >= 86_400)
            || self.updated_at.get(feed_guid) != Some(&updated_at)
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct NewItems {
    tracks: Vec<NewTrack>,
    releases: Vec<NewRelease>,
    curators: Vec<CuratorItem>,
    #[serde(skip)]
    revision: u64,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct NewTrack {
    #[serde(flatten)]
    track: ReadTrack,
    found_at: i64,
    played_ms: u64,
    sources: Vec<Source>,
    release_is_new: bool,
    added: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct Source {
    kind: FollowKind,
    key: String,
}

impl Source {
    fn matches(&self, kind: FollowKind, key: &str) -> bool {
        self.kind == kind && same_key(&self.key, key)
    }

    fn is_release_source(&self) -> bool {
        matches!(
            self.kind,
            FollowKind::ArtistName | FollowKind::ArtistPublisher | FollowKind::Release
        )
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct ReadTrack {
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(super) is_explicit: bool,
    pub(super) track_guid: String,
    pub(super) feed_guid: String,
    pub(super) duration_secs: Option<i64>,
    pub(super) title: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct NewRelease {
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(super) is_explicit: bool,
    pub(super) feed_guid: String,
    pub(super) title: String,
    pub(super) artist: String,
    pub(super) release_kind: Option<String>,
    pub(super) track_count: Option<i64>,
    pub(super) image_url: Option<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct CuratorItem {
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(super) is_explicit: bool,
    pub(super) playlist_guid: String,
    pub(super) title: String,
    pub(super) curator_key: String,
    pub(super) curator_name: String,
    pub(super) found_at: i64,
    pub(super) track_guids: BTreeSet<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) image_url: Option<String>,
}

#[derive(Debug, Default)]
pub(super) struct FollowRead {
    pub(super) feeds: BTreeSet<String>,
    pub(super) tracks: Vec<ReadTrack>,
    pub(super) updated_at: BTreeMap<String, i64>,
    pub(super) releases: BTreeMap<String, NewRelease>,
    pub(super) curators: Vec<CuratorItem>,
    pub(super) skipped_tracks: bool,
}

impl PartialEq for NewItems {
    fn eq(&self, other: &Self) -> bool {
        self.tracks == other.tracks
            && self.releases == other.releases
            && self.curators == other.curators
    }
}

impl Eq for NewItems {}

impl NewItems {
    pub(super) fn revision(&self) -> u64 {
        self.revision
    }

    /// Continues the revision of the items that a load replaces
    pub(super) fn replace_revision(&mut self, old: &Self) {
        self.revision = old.revision.wrapping_add(1);
    }

    fn record_change(&mut self, changed: bool) {
        self.revision = self.revision.wrapping_add(u64::from(changed));
    }

    pub(super) fn is_empty(&self) -> bool {
        self.tracks.is_empty() && self.releases.is_empty() && self.curators.is_empty()
    }

    pub(super) fn record(
        &mut self,
        follow: &Follow,
        previous: Option<&KnownGuids>,
        mut read: FollowRead,
        found_at: i64,
    ) -> KnownGuids {
        let mut known = previous.cloned().unwrap_or_default();
        if let Some(previous) = previous {
            let mut changed = false;
            let artist = matches!(
                follow.kind,
                FollowKind::ArtistName | FollowKind::ArtistPublisher
            );
            let mut affected = BTreeSet::new();
            for track in &read.tracks {
                if known.tracks.insert(track.track_guid.clone()) {
                    let release_is_new = artist && !previous.feeds.contains(&track.feed_guid);
                    affected.insert(track.feed_guid.as_str());
                    changed |= self.add_track(follow, track, found_at, release_is_new);
                }
            }
            for guid in affected {
                if let Some(mut release) = read.releases.remove(guid) {
                    if release.track_count.is_none() {
                        let count = read
                            .tracks
                            .iter()
                            .filter(|t| t.feed_guid == guid)
                            .map(|t| &t.track_guid)
                            .collect::<HashSet<_>>()
                            .len();
                        release.track_count = i64::try_from(count).ok();
                    }
                    if let Some(old) = self.releases.iter_mut().find(|r| r.feed_guid == guid) {
                        changed |= *old != release;
                        *old = release;
                    } else {
                        self.releases.push(release);
                        changed = true;
                    }
                }
            }
            changed |= !read.curators.is_empty();
            self.curators.extend(read.curators);
            self.record_change(changed);
        } else {
            known
                .tracks
                .extend(read.tracks.into_iter().map(|track| track.track_guid));
        }
        known.feeds.extend(read.feeds);
        known.updated_at.extend(read.updated_at);
        if !read.skipped_tracks {
            known.full_read_at = Some(found_at);
        }
        known
    }

    fn add_track(
        &mut self,
        follow: &Follow,
        track: &ReadTrack,
        found_at: i64,
        release_is_new: bool,
    ) -> bool {
        let source = Source {
            kind: follow.kind,
            key: follow.key.clone(),
        };
        if let Some(item) = self
            .tracks
            .iter_mut()
            .find(|item| item.track.track_guid == track.track_guid)
        {
            let mut changed = release_is_new && !item.release_is_new;
            if source.is_release_source() {
                changed |= item.track != *track;
                item.track.clone_from(track);
            }
            item.release_is_new |= release_is_new;
            if !item
                .sources
                .iter()
                .any(|other| other.matches(follow.kind, &follow.key))
            {
                item.sources.push(source);
                changed = true;
            }
            changed
        } else {
            self.tracks.push(NewTrack {
                track: track.clone(),
                found_at,
                played_ms: 0,
                sources: vec![source],
                release_is_new,
                added: false,
            });
            true
        }
    }

    pub(super) fn unfollow(&mut self, kind: FollowKind, key: &str) {
        let mut changed = false;
        self.tracks.retain_mut(|track| {
            let count = track.sources.len();
            track.sources.retain(|source| !source.matches(kind, key));
            changed |= track.sources.len() != count || track.sources.is_empty();
            !track.sources.is_empty()
        });
        changed |= self.prune_releases();
        if kind == FollowKind::Curator {
            let count = self.curators.len();
            self.curators
                .retain(|item| !same_key(&item.curator_key, key));
            changed |= self.curators.len() != count;
        }
        self.record_change(changed);
    }

    fn prune_releases(&mut self) -> bool {
        let count = self.releases.len();
        let release_feeds: HashSet<_> = self
            .tracks
            .iter()
            .filter(|track| track.sources.iter().any(Source::is_release_source))
            .map(|track| &track.track.feed_guid)
            .collect();
        self.releases
            .retain(|release| release_feeds.contains(&release.feed_guid));
        self.releases.len() != count
    }
}

impl NewRow {
    fn new(
        kind: NewRowKind,
        page: (&str, Option<&str>),
        title: String,
        line: RowLine,
        artwork: (Option<String>, bool),
        count: usize,
        found_at: i64,
    ) -> Self {
        let (feed_guid, track_guid) = page;
        let prefix = match kind {
            NewRowKind::Release => "release",
            NewRowKind::Track => "track",
            NewRowKind::Playlist => "playlist",
            NewRowKind::Curator => "curator",
        };
        let subtitle = line
            .parts
            .iter()
            .map(|part| match part {
                RowPart::Type { word } => word.as_str(),
                RowPart::Credit { text, .. }
                | RowPart::Count { text, .. }
                | RowPart::NewItem { text } => text.as_str(),
                _ => unreachable!("A New row has only type, credit, count and new item parts."),
            })
            .collect::<Vec<_>>()
            .join(" · ");
        Self {
            id: format!("{prefix}:{}", track_guid.unwrap_or(feed_guid)),
            kind,
            accessibility_label: String::new(),
            title,
            subtitle,
            image_url: artwork.0,
            is_explicit: artwork.1,
            new_count: u32::try_from(count).unwrap_or(u32::MAX),
            found_at,
            page_open: FeedPageEvent::Open {
                kind: match kind {
                    NewRowKind::Release | NewRowKind::Track => FeedPageKind::Release,
                    NewRowKind::Playlist | NewRowKind::Curator => FeedPageKind::PublicPlaylist,
                },
                feed_guid: feed_guid.into(),
                track_guid: track_guid.map(str::to_owned),
                group: MediumGroup::Music,
            },
            menu: Vec::new(),
            lines: vec![line],
        }
    }
}

fn track_count_part(count: usize, all_new: bool, language: Language) -> RowPart {
    let message = if all_new {
        Message::CountTrack
    } else {
        Message::LibraryNewTrackCount
    };
    RowPart::Count {
        kind: RowCountKind::Track,
        value: u64::try_from(count).unwrap_or(u64::MAX),
        text: language.text(
            message,
            &[(
                "count",
                Value::Count(i64::try_from(count).unwrap_or(i64::MAX)),
            )],
        ),
    }
}

impl NewTrack {
    fn has_release_source(&self, feed_guid: &str) -> bool {
        self.track.feed_guid == feed_guid && self.sources.iter().any(Source::is_release_source)
    }

    fn has_playlist_source(&self, key: &str) -> bool {
        self.sources
            .iter()
            .any(|source| source.matches(FollowKind::Playlist, key))
    }

    fn is_heard(&self, duration_ms: Option<u64>) -> bool {
        let duration = duration_ms
            .or_else(|| {
                let seconds = u64::try_from(self.track.duration_secs?).ok()?;
                Some(seconds.saturating_mul(1000))
            })
            .unwrap_or(30_000);
        self.played_ms >= duration.min(30_000)
    }

    fn merge(&mut self, restored: Self) -> bool {
        let mut changed = (restored.release_is_new && !self.release_is_new)
            || (restored.added && !self.added)
            || restored.found_at < self.found_at;
        self.played_ms = self.played_ms.max(restored.played_ms);
        self.release_is_new |= restored.release_is_new;
        self.added |= restored.added;
        self.found_at = self.found_at.min(restored.found_at);
        if !self.sources.iter().any(Source::is_release_source)
            && restored.sources.iter().any(Source::is_release_source)
        {
            changed |= self.track != restored.track;
            self.track = restored.track;
        }
        for source in restored.sources {
            if !self.sources.contains(&source) {
                self.sources.push(source);
                changed = true;
            }
        }
        changed
    }
}

/// Starts the parts of a music row with its credit (musicindex ADR 0180 R-CLIENT-3)
fn credited_line(credit: Option<CreditLine>, parts: impl IntoIterator<Item = RowPart>) -> RowLine {
    let credit = credit.map(|line| RowPart::Credit {
        text: line.text,
        fallback: line.fallback,
    });
    RowLine {
        dot: None,
        parts: credit.into_iter().chain(parts).collect(),
    }
}

impl NewRelease {
    fn row(
        &self,
        tracks: &[&NewTrack],
        library: &LibraryContents,
        language: Language,
    ) -> Option<NewRow> {
        let count = tracks.len();
        let found_at = tracks.iter().map(|t| t.found_at).max()?;
        if tracks.iter().any(|track| !track.added) {
            return None;
        }
        let new_release = tracks.iter().any(|track| track.release_is_new);
        if new_release || count > 1 {
            if tracks
                .iter()
                .any(|track| !library.contains_track(&track.track.track_guid))
            {
                return None;
            }
            let word = release_type_word(
                Some("music"),
                self.release_kind.as_deref(),
                self.track_count,
                language,
            )
            .unwrap_or_else(|| language.text(Message::RowRelease, &[]));
            let all_new = new_release && self.track_count == i64::try_from(count).ok();
            Some(NewRow::new(
                NewRowKind::Release,
                (&self.feed_guid, None),
                self.title.clone(),
                credited_line(
                    release_credit_line(Some("music"), Some(&self.artist), None, language),
                    [
                        RowPart::Type { word },
                        track_count_part(count, all_new, language),
                    ],
                ),
                (
                    self.image_url.clone(),
                    self.is_explicit
                        || library.releases.iter().any(|release| {
                            release.feed_guid == self.feed_guid && release.is_explicit
                        }),
                ),
                count,
                found_at,
            ))
        } else {
            let track = &tracks[0].track;
            let saved = library
                .releases
                .iter()
                .flat_map(|release| &release.tracks)
                .chain(&library.single_tracks)
                .find(|saved| saved.track_guid == track.track_guid)?;
            Some(NewRow::new(
                NewRowKind::Track,
                (&self.feed_guid, Some(&track.track_guid)),
                track.title.clone(),
                credited_line(
                    track_credit_line(Some("music"), Some(&saved.artist), language),
                    [RowPart::NewItem {
                        text: language.text(
                            Message::LibraryNewTrackIn,
                            &[("release", Value::Text(&self.title))],
                        ),
                    }],
                ),
                (
                    saved.artwork_url.clone().or_else(|| self.image_url.clone()),
                    saved.is_explicit || track.is_explicit,
                ),
                1,
                found_at,
            ))
        }
    }
}

impl NewItems {
    pub(super) fn is_new_track(&self, guid: &str) -> bool {
        self.tracks.iter().any(|item| item.track.track_guid == guid)
    }

    fn rows<'a>(
        &'a self,
        library: &LibraryContents,
        follows: &[Follow],
        public_rows: &[LibraryFollowRow],
        language: Language,
    ) -> Vec<(NewRow, Vec<&'a NewTrack>)> {
        let mut rows = Vec::new();
        for release in &self.releases {
            let tracks: Vec<_> = self
                .tracks
                .iter()
                .filter(|track| track.has_release_source(&release.feed_guid))
                .collect();
            if let Some(row) = release.row(&tracks, library, language) {
                rows.push((row, tracks));
            }
        }
        for follow in follows
            .iter()
            .filter(|follow| follow.kind == FollowKind::Playlist)
        {
            let tracks: Vec<_> = self
                .tracks
                .iter()
                .filter(|track| track.has_playlist_source(&follow.key))
                .collect();
            if let Some(found_at) = tracks.iter().map(|t| t.found_at).max() {
                let source = public_rows.iter().find(|row| {
                    row.follow.kind == FollowKind::Playlist
                        && same_key(&row.follow.key, &follow.key)
                });
                rows.push((
                    NewRow::new(
                        NewRowKind::Playlist,
                        (&follow.key, None),
                        follow.name.clone(),
                        RowLine {
                            dot: None,
                            parts: vec![
                                RowPart::Type {
                                    word: playlist_word(language),
                                },
                                track_count_part(tracks.len(), false, language),
                            ],
                        },
                        (
                            source.and_then(|row| row.artwork_url.clone()),
                            source.is_some_and(|row| row.is_explicit),
                        ),
                        tracks.len(),
                        found_at,
                    ),
                    tracks,
                ));
            }
        }
        rows.extend(
            self.curators
                .iter()
                .filter(|item| {
                    !follows.iter().any(|f| {
                        f.kind == FollowKind::Playlist && same_key(&f.key, &item.playlist_guid)
                    })
                })
                .map(|item| {
                    (
                        NewRow::new(
                            NewRowKind::Curator,
                            (&item.playlist_guid, None),
                            item.title.clone(),
                            RowLine {
                                dot: None,
                                parts: vec![RowPart::NewItem {
                                    text: language.text(
                                        Message::LibraryNewPlaylistFrom,
                                        &[("curator", Value::Text(&item.curator_name))],
                                    ),
                                }],
                            },
                            (
                                item.image_url.clone(),
                                public_rows
                                    .iter()
                                    .find(|row| {
                                        row.follow.kind == FollowKind::Playlist
                                            && same_key(&row.follow.key, &item.playlist_guid)
                                    })
                                    .map_or(item.is_explicit, |row| row.is_explicit),
                            ),
                            1,
                            item.found_at,
                        ),
                        Vec::new(),
                    )
                }),
        );
        rows.sort_by(|(a, _), (b, _)| b.found_at.cmp(&a.found_at).then_with(|| a.id.cmp(&b.id)));
        let mut shown = HashSet::new();
        rows.retain(|(row, _)| shown.insert(row.id.clone()));
        rows
    }

    pub(super) fn view(
        &self,
        library: &LibraryContents,
        follows: &[Follow],
        public_rows: &[LibraryFollowRow],
        day_start: i64,
        language: Language,
    ) -> NewView {
        let mut sections = BTreeMap::<_, Vec<_>>::new();
        let rows = self.rows(library, follows, public_rows, language);
        let count = u32::try_from(rows.len()).unwrap_or(u32::MAX);
        for (mut row, _) in rows {
            row.accessibility_label = language.text(
                Message::LibraryNewAccessibility,
                &[
                    ("title", Value::Text(&row.title)),
                    ("subtitle", Value::Text(&row.subtitle)),
                ],
            );
            if row.kind != NewRowKind::Track {
                row.menu.push(TrackRowAction::MarkHeard.item(language));
                row.menu.push(TrackRowAction::Report.item(language));
            }
            sections
                .entry(NewHeading::for_time(row.found_at, day_start))
                .or_default()
                .push(row);
        }
        NewView {
            sections: sections
                .into_iter()
                .map(|(heading, rows)| NewSection {
                    heading,
                    heading_text: heading.text(language),
                    rows,
                })
                .collect(),
            count,
            badge_label: (count > 0).then(|| {
                language.text(
                    Message::LibraryNewItemCount,
                    &[("count", Value::Count(i64::from(count)))],
                )
            }),
            new_track_guids: self
                .tracks
                .iter()
                .map(|item| item.track.track_guid.clone())
                .collect(),
        }
    }

    pub(super) fn played(&mut self, guid: &str, played_ms: u64, duration_ms: Option<u64>) -> bool {
        let Some(i) = self
            .tracks
            .iter()
            .position(|item| item.track.track_guid == guid)
        else {
            return false;
        };
        let item = &mut self.tracks[i];
        item.played_ms = item.played_ms.saturating_add(played_ms);
        if !item.is_heard(duration_ms) {
            return false;
        }
        self.tracks.remove(i);
        self.curators
            .retain(|item| !item.track_guids.contains(guid));
        self.prune_releases();
        self.record_change(true);
        true
    }

    pub(super) fn follow_playlist(&mut self, key: &str) -> bool {
        let before = self.curators.len();
        self.curators
            .retain(|item| !same_key(&item.playlist_guid, key));
        let changed = before != self.curators.len();
        self.record_change(changed);
        changed
    }

    pub(super) fn mark_heard(
        &mut self,
        row_id: &str,
        library: &LibraryContents,
        follows: &[Follow],
    ) -> Option<Self> {
        let (row, tracks) = self
            .rows(library, follows, &[], Language::En)
            .into_iter()
            .find(|(row, _)| row.id == row_id)?;
        let mut removed = Self::default();
        let mut pruned = false;
        if row.kind == NewRowKind::Curator {
            let guid = row_id.strip_prefix("curator:")?;
            removed.curators.extend(
                self.curators
                    .extract_if(.., |item| item.playlist_guid == guid),
            );
        } else {
            let guids: HashSet<_> = tracks
                .into_iter()
                .map(|item| item.track.track_guid.clone())
                .collect();
            removed.tracks.extend(
                self.tracks
                    .extract_if(.., |item| guids.contains(&item.track.track_guid)),
            );
            removed
                .curators
                .extend(self.curators.extract_if(.., |item| {
                    item.track_guids.iter().any(|guid| guids.contains(guid))
                }));
            removed.releases.extend(
                self.releases
                    .iter()
                    .filter(|release| {
                        removed
                            .tracks
                            .iter()
                            .any(|track| track.has_release_source(&release.feed_guid))
                    })
                    .cloned(),
            );
            pruned = self.prune_releases();
        }
        self.record_change(pruned || !removed.tracks.is_empty() || !removed.curators.is_empty());
        Some(removed)
    }

    pub(super) fn restore(&mut self, removed: Self) {
        let mut changed = false;
        let mut heard = HashSet::new();
        for track in removed.tracks {
            if let Some(index) = self
                .tracks
                .iter()
                .position(|t| t.track.track_guid == track.track.track_guid)
            {
                let current = &mut self.tracks[index];
                changed |= current.merge(track);
                if current.is_heard(None) {
                    heard.insert(self.tracks.remove(index).track.track_guid);
                    changed = true;
                }
            } else if track.is_heard(None) {
                heard.insert(track.track.track_guid);
            } else {
                self.tracks.push(track);
                changed = true;
            }
        }
        if !heard.is_empty() {
            changed |= self.prune_releases();
        }
        for release in removed.releases {
            if !self
                .releases
                .iter()
                .any(|r| r.feed_guid == release.feed_guid)
                && (heard.is_empty()
                    || self
                        .tracks
                        .iter()
                        .any(|t| t.has_release_source(&release.feed_guid)))
            {
                self.releases.push(release);
                changed = true;
            }
        }
        let still_new =
            |item: &CuratorItem| item.track_guids.iter().all(|guid| !heard.contains(guid));
        let count = self.curators.len();
        self.curators.retain(still_new);
        changed |= self.curators.len() != count;
        for item in removed.curators.into_iter().filter(still_new) {
            if !self.curators.iter().any(|existing| {
                existing.playlist_guid == item.playlist_guid
                    && existing.curator_key == item.curator_key
            }) {
                self.curators.push(item);
                changed = true;
            }
        }
        self.record_change(changed);
    }

    pub(super) fn next_add(
        &self,
        library: &LibraryContents,
        attempted: &HashSet<String>,
    ) -> Option<(LibraryAddTarget, HashSet<String>)> {
        let pending =
            |track: &&NewTrack| !track.added && !attempted.contains(&track.track.track_guid);
        for release in &self.releases {
            let mut tracks = self
                .tracks
                .iter()
                .filter(|track| track.has_release_source(&release.feed_guid));
            let complete = library.contains_feed(&release.feed_guid)
                || tracks.clone().any(|track| track.release_is_new);
            let Some(first) = tracks.find(pending) else {
                continue;
            };
            let feed_guid = release.feed_guid.clone();
            let group = MediumGroup::Music;
            if complete {
                let guids = std::iter::once(first)
                    .chain(tracks.filter(pending))
                    .map(|track| track.track.track_guid.clone())
                    .collect();
                return Some((LibraryAddTarget::ReleaseFeed { feed_guid, group }, guids));
            }
            let track_guid = first.track.track_guid.clone();
            return Some((
                LibraryAddTarget::Track {
                    feed_guid,
                    track_guid: track_guid.clone(),
                    group,
                },
                HashSet::from([track_guid]),
            ));
        }
        None
    }

    fn added(&mut self, guids: &HashSet<String>, feed_guid: &str) {
        let mut changed = false;
        for item in &mut self.tracks {
            if !item.added
                && item.has_release_source(feed_guid)
                && guids.contains(&item.track.track_guid)
            {
                item.added = true;
                changed = true;
            }
        }
        self.record_change(changed);
    }
}

pub(super) const ADD_SOURCE: u8 = 4;

#[derive(Debug)]
pub(super) struct LibraryPage {
    pub(super) page: FeedPage,
}

impl LibraryPage {
    pub(super) fn new(base_url: &str) -> Self {
        let mut page = FeedPage::without_information(base_url);
        page.update(FeedPageEvent::ExplicitItems {
            show: true,
            saved: crate::SavedItems::default(),
        });
        Self { page }
    }

    pub(super) fn close(&mut self) {
        self.page.update(FeedPageEvent::Closed);
    }

    pub(super) fn is_finished(&self) -> bool {
        matches!(
            self.page.state(),
            RequestState::Idle | RequestState::Failed { .. }
        )
    }

    pub(super) fn event(
        &mut self,
        event: &LibraryEvent,
        request: Option<u64>,
        now_ms: u64,
    ) -> Vec<ListEffect> {
        // The Library page has no live row.
        let unix_secs = 0;
        let page_event = match event {
            LibraryEvent::Response {
                body,
                retry_after,
                status,
                ..
            } => request.map(|request| FeedPageEvent::Response {
                request,
                status: *status,
                retry_after: retry_after.clone(),
                body: body.clone(),
                now_ms,
                unix_secs,
            }),
            LibraryEvent::NetworkFailed { .. } => {
                request.map(|request| FeedPageEvent::NetworkFailed { request })
            }
            LibraryEvent::Clock { .. } => Some(FeedPageEvent::Clock { now_ms, unix_secs }),
            LibraryEvent::AppPaused => Some(FeedPageEvent::AppPaused),
            LibraryEvent::AppResumed => Some(FeedPageEvent::AppResumed { now_ms, unix_secs }),
            _ => None,
        };
        page_event.map_or_else(Vec::new, |event| self.page.update(event))
    }
}

#[derive(Debug)]
pub(super) struct NewAdd {
    pub(super) reader: LibraryPage,
    current: Option<(LibraryAddTarget, HashSet<String>)>,
    attempted: Option<HashSet<String>>,
}

impl NewAdd {
    pub(super) fn new(base_url: &str) -> Self {
        Self {
            reader: LibraryPage::new(base_url),
            current: None,
            attempted: None,
        }
    }

    pub(super) fn is_active(&self) -> bool {
        self.current.is_some()
    }

    pub(super) fn start(&mut self) {
        self.attempted = Some(
            self.current
                .iter()
                .flat_map(|(_, guids)| guids.iter().cloned())
                .collect(),
        );
    }

    /// Permits the adds after a resumed read. An add that is in progress keeps its attempts.
    pub(super) fn resume_read(&mut self) {
        if self.attempted.is_none() {
            self.start();
        }
    }

    pub(super) fn close(&mut self) {
        self.current = None;
        self.attempted = None;
        self.reader.close();
    }

    pub(super) fn cancel(&mut self, feed_guid: &str, items: &NewItems) -> bool {
        if let Some(attempted) = &mut self.attempted {
            attempted.extend(
                items
                    .tracks
                    .iter()
                    .filter(|track| track.has_release_source(feed_guid))
                    .map(|track| track.track.track_guid.clone()),
            );
        }
        if self.current.as_ref().is_some_and(|(target, _)| {
            matches!(target, LibraryAddTarget::ReleaseFeed { feed_guid: current, .. }
                | LibraryAddTarget::Track { feed_guid: current, .. } if current == feed_guid)
        }) {
            self.current = None;
            self.reader.close();
            true
        } else {
            false
        }
    }

    pub(super) fn next(&mut self, items: &NewItems, library: &LibraryContents) -> Vec<ListEffect> {
        if self.current.is_some() {
            return Vec::new();
        }
        let Some(attempted) = &mut self.attempted else {
            return Vec::new();
        };
        let Some((target, guids)) = items.next_add(library, attempted) else {
            self.attempted = None;
            return Vec::new();
        };
        let Some(open) = target.page_open() else {
            return Vec::new();
        };
        attempted.extend(guids.iter().cloned());
        self.current = Some((target, guids));
        self.reader.page.update(open)
    }

    pub(super) fn finish(&mut self, items: &mut NewItems) -> Option<LibraryAddItems> {
        if !self.reader.is_finished() {
            return None;
        }
        let (target, guids) = self.current.take()?;
        let page = self.reader.page.view(Language::En);
        let finished: HashSet<_> = page
            .rows
            .iter()
            .filter_map(|row| self.reader.page.release_row_track_guid(row))
            .filter_map(|guid| guids.get(guid).cloned())
            .collect();
        self.reader.close();
        let feed_guid = &page.release.as_ref()?.feed_guid;
        if page.state != ListState::Idle {
            return None;
        }
        let resolved = if page.rows.iter().all(|row| row.item.is_some()) {
            library_add_items(target, Some(&page))
        } else {
            if finished.is_empty() {
                return None;
            }
            let playable: Vec<_> = page
                .rows
                .iter()
                .filter_map(|row| row.item.as_ref())
                .filter(|item| finished.contains(&item.track_guid))
                .cloned()
                .collect();
            library_add_tracks(&playable, std::slice::from_ref(&page))
                .map(|tracks| LibraryAddItems::Tracks { tracks })
        }
        .ok()?;
        items.added(&finished, feed_guid);
        Some(resolved)
    }
}

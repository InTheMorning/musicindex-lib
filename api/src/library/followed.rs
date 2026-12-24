//! The followed feed read (Rainbrook ADR 0037 and musicindex ADR 0155).

use super::new_items::{CuratorItem, FollowRead, KnownGuids, NewRelease, ReadTrack};
use super::stored::same_key;
use super::{Follow, FollowKind, FollowList};
use crate::ListEffect;
use crate::generated::{FeedDetailPage, FeedResponse, RecentFeedsPage};
use crate::list_filter::filtered_request;
use crate::recent_feeds::FeedRowKind;
use crate::request::{ListFailure, PagedRequest, RequestState, Requests, Response};
use crate::url::{feed_path, is_private_key, url};
use musicindex_search::saved_filter::ListRoute;
use musicindex_search::{plan::IndexFilters, request::index_filter_pairs};
use std::collections::{BTreeSet, VecDeque};

/// The time between full reads, in seconds
pub const FOLLOWED_READ_INTERVAL_SECS: i64 = 900;

#[derive(Debug)]
enum Read {
    ArtistName(Vec<(&'static str, String)>),
    Publisher,
    Tracks {
        guid: String,
        updated_at: Option<i64>,
    },
    Playlist(String),
}

impl Read {
    fn path_and_params(&self, key: &str) -> (String, Vec<(&'static str, String)>) {
        let (guid, include) = match self {
            Self::ArtistName(params) => {
                let mut pairs = vec![("artist_key", key.to_owned())];
                pairs.extend(params.iter().cloned());
                return ("/v1/feeds/by-name".into(), pairs);
            }
            Self::Publisher => (key, "publisher"),
            Self::Tracks { guid, .. } => (guid.as_str(), "tracks"),
            Self::Playlist(guid) => (guid.as_str(), "remote_items"),
        };
        (feed_path(guid), vec![("include", include.into())])
    }
}

#[derive(Debug)]
struct Current {
    follow: Follow,
    page: PagedRequest,
    read: Read,
    pending: VecDeque<Read>,
    live_feeds: Vec<String>,
    result: FollowRead,
}

impl Current {
    fn new(follow: Follow, read: Read) -> Self {
        let live_feeds = if follow.kind == FollowKind::ArtistName {
            Vec::new()
        } else {
            vec![follow.key.clone()]
        };
        Self {
            follow,
            page: PagedRequest::new(true).with_page_limit(None),
            read,
            pending: VecDeque::new(),
            live_feeds,
            result: FollowRead::default(),
        }
    }

    fn add_live_feed(&mut self, guid: &str) {
        if !self.live_feeds.iter().any(|feed| feed == guid) {
            self.live_feeds.push(guid.to_owned());
        }
    }

    fn read_row(&mut self, row: FeedResponse, known: Option<&KnownGuids>, start: i64) {
        let kind = FeedRowKind::of(row.raw_medium.as_deref());
        match &self.read {
            Read::ArtistName(_) => {
                self.add_live_feed(&row.feed_guid);
                if kind == FeedRowKind::MusicRelease
                    && self.result.feeds.insert(row.feed_guid.clone())
                {
                    if known.is_none_or(|known| {
                        known.needs_tracks(&row.feed_guid, row.updated_at, start)
                    }) {
                        self.pending.push_back(Read::Tracks {
                            guid: row.feed_guid,
                            updated_at: Some(row.updated_at),
                        });
                    } else {
                        self.result.skipped_tracks = true;
                    }
                }
            }
            Read::Publisher => self.read_links(row, known),
            Read::Tracks { guid, updated_at } => {
                if kind == FeedRowKind::MusicRelease {
                    self.result
                        .updated_at
                        .insert(guid.clone(), updated_at.unwrap_or(row.updated_at));
                    self.result
                        .releases
                        .entry(guid.clone())
                        .or_insert_with(|| NewRelease {
                            is_explicit: row.explicit,
                            feed_guid: guid.clone(),
                            title: row.title,
                            artist: row
                                .release_artist
                                .unwrap_or_else(|| self.follow.name.clone()),
                            release_kind: row.release_kind,
                            track_count: row.episode_count,
                            image_url: row.image_url,
                        });
                    self.result
                        .tracks
                        .extend(row.tracks.unwrap_or_default().into_iter().map(|track| {
                            ReadTrack {
                                is_explicit: crate::list_filter::is_explicit(
                                    track.explicit,
                                    Some(row.explicit),
                                ),
                                track_guid: track.track_guid,
                                feed_guid: guid.clone(),
                                duration_secs: track.duration_secs,
                                title: track.title,
                            }
                        }));
                } else {
                    self.result.feeds.remove(guid);
                }
            }
            Read::Playlist(_) => {
                if matches!(kind, FeedRowKind::Playlist | FeedRowKind::MusicRelease) {
                    self.read_playlist(row, start);
                } else {
                    self.result.feeds.remove(&row.feed_guid);
                }
            }
        }
    }

    fn read_links(&mut self, row: FeedResponse, known: Option<&KnownGuids>) {
        for link in row.publisher.unwrap_or_default() {
            let guid = link.music_feed_guid;
            if matches!(
                link.direction.as_str(),
                "publisher_to_music" | "publisher_to_playlist"
            ) {
                self.add_live_feed(&guid);
            }
            let kind = FeedRowKind::of(link.remote_feed_medium.as_deref());
            match (self.follow.kind, link.direction.as_str()) {
                (FollowKind::ArtistPublisher, "publisher_to_music")
                    if kind == FeedRowKind::MusicRelease
                        && self.result.feeds.insert(guid.clone()) =>
                {
                    self.pending.push_back(Read::Tracks {
                        guid,
                        updated_at: None,
                    });
                }
                (FollowKind::Curator, "publisher_to_playlist")
                    if matches!(kind, FeedRowKind::Playlist | FeedRowKind::MusicRelease)
                        && self.result.feeds.insert(guid.clone())
                        && known.is_some_and(|known| !known.feeds.contains(&guid)) =>
                {
                    self.pending.push_back(Read::Playlist(guid));
                }
                _ => {}
            }
        }
    }

    fn read_playlist(&mut self, row: FeedResponse, start: i64) {
        let tracks = row
            .remote_items
            .unwrap_or_default()
            .into_iter()
            .filter_map(|item| {
                if item.source == "podcast_publisher"
                    || FeedRowKind::of(item.medium.as_deref()) == FeedRowKind::Podcast
                {
                    return None;
                }
                Some(ReadTrack {
                    is_explicit: crate::list_filter::is_explicit(item.remote_explicit, None),
                    track_guid: item.remote_track_guid?,
                    feed_guid: item.remote_feed_guid,
                    duration_secs: item.remote_track_duration_secs,
                    title: item
                        .remote_track_title
                        .or(item.remote_item_title)
                        .unwrap_or_default(),
                })
            });
        if self.follow.kind == FollowKind::Curator {
            if self
                .result
                .curators
                .last()
                .is_none_or(|item| item.playlist_guid != row.feed_guid)
            {
                self.result.curators.push(CuratorItem {
                    is_explicit: row.explicit,
                    playlist_guid: row.feed_guid,
                    title: row.title,
                    curator_key: self.follow.key.clone(),
                    curator_name: self.follow.name.clone(),
                    found_at: start,
                    track_guids: BTreeSet::new(),
                    image_url: row.image_url,
                });
            }
            if let Some(item) = self.result.curators.last_mut() {
                item.track_guids
                    .extend(tracks.map(|track| track.track_guid));
            }
        } else {
            self.result.tracks.extend(tracks);
        }
    }
}

#[derive(Debug, Default)]
pub(super) struct Followed {
    pub base_url: String,
    pub filter: Option<crate::ListFilter>,
    requests: Requests,
    values: Vec<(Follow, Vec<String>)>,
    done: Vec<Follow>,
    current: Option<Current>,
    active: bool,
    failed: Vec<Follow>,
    pub read_at: Option<i64>,
    read_at_ms: Option<u64>,
    start: i64,
    start_ms: u64,
    pub now_ms: u64,
    pub unix_secs: i64,
}

fn same(a: &Follow, b: &Follow) -> bool {
    a.kind == b.kind && same_key(&a.key, &b.key)
}

impl Followed {
    pub fn requests_mut(&mut self) -> &mut Requests {
        &mut self.requests
    }

    pub fn due(&self) -> bool {
        self.read_at_ms.is_none_or(|at| {
            self.now_ms.saturating_sub(at) >= FOLLOWED_READ_INTERVAL_SECS.unsigned_abs() * 1000
        })
    }

    pub fn state(&self) -> RequestState {
        self.current.as_ref().map_or_else(
            || {
                if !self.failed.is_empty() {
                    RequestState::Failed {
                        failure: ListFailure::Unavailable,
                    }
                } else if self.active {
                    RequestState::Loading
                } else {
                    RequestState::Idle
                }
            },
            |current| self.requests.state(&current.page),
        )
    }

    pub fn feeds(&self, follows: &[Follow]) -> Vec<String> {
        let mut result = Vec::new();
        for follow in follows {
            if let Some((_, values)) = self.values.iter().find(|(f, _)| same(f, follow)) {
                for value in values {
                    if !result.contains(value) {
                        result.push(value.clone());
                    }
                }
            }
        }
        result
    }

    /// Gives the GUIDs of each follow with a cached read, in the sequence of `follows`.
    pub fn feeds_by_follow(&self, follows: &[Follow]) -> Vec<super::LibraryFollowFeeds> {
        follows
            .iter()
            .filter_map(|follow| {
                self.values
                    .iter()
                    .find(|(f, _)| same(f, follow))
                    .map(|(_, values)| super::LibraryFollowFeeds {
                        kind: follow.kind,
                        key: follow.key.clone(),
                        feed_guids: values.clone(),
                    })
            })
            .collect()
    }

    pub fn retain(&mut self, follows: &[Follow]) {
        self.values
            .retain(|(f, _)| follows.iter().any(|other| same(f, other)));
        self.done
            .retain(|f| follows.iter().any(|other| same(f, other)));
        self.failed
            .retain(|f| follows.iter().any(|other| same(f, other)));
        if self
            .current
            .as_ref()
            .is_some_and(|c| !follows.iter().any(|f| same(f, &c.follow)))
        {
            self.current = None;
        }
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn start(&mut self, refresh: bool, effects: &mut Vec<ListEffect>) -> bool {
        if !self.active && (refresh || self.due()) {
            self.done.clear();
            self.current = None;
            self.failed.clear();
            self.active = true;
            self.start = self.unix_secs;
            self.start_ms = self.now_ms;
            self.requests.wake(true, effects);
            return true;
        }
        false
    }

    pub fn closed(&mut self) {
        self.current = None;
        self.active = false;
    }

    pub fn pause(&mut self) {
        self.requests.pause_app();
    }

    pub fn resume(&mut self, effects: &mut Vec<ListEffect>) {
        self.requests.resume(self.now_ms, self.active, effects);
    }

    pub fn clock(&mut self, effects: &mut Vec<ListEffect>) {
        self.requests.clock(self.now_ms, self.active, effects);
    }

    pub fn network_failed(&mut self, request: u64) {
        if self
            .current
            .as_ref()
            .is_some_and(|c| c.page.sending(request))
        {
            self.fail();
        }
    }

    pub fn response(
        &mut self,
        request: u64,
        response: Response<'_>,
        follows: &mut FollowList,
        effects: &mut Vec<ListEffect>,
    ) -> bool {
        let Some(current) = self.current.as_mut().filter(|c| c.page.sending(request)) else {
            return false;
        };
        let rows = if matches!(current.read, Read::ArtistName(_)) {
            self.requests.response::<RecentFeedsPage>(
                &mut current.page,
                response,
                ListFailure::Unavailable,
                effects,
            )
        } else {
            self.requests.response::<FeedDetailPage>(
                &mut current.page,
                response,
                ListFailure::Unavailable,
                effects,
            )
        };
        let Some(rows) = rows else {
            if matches!(
                self.requests.state(&current.page),
                RequestState::Failed { .. }
            ) {
                self.fail();
            }
            return false;
        };
        let known = follows.known_guids(&current.follow);
        for row in rows {
            current.read_row(row, known, self.start);
        }
        if current.page.can_continue() {
            current.page.load_more();
            return false;
        }
        if current.page.has_more {
            self.fail();
            return false;
        }
        if let Some(next) = current.pending.pop_front() {
            current.read = next;
            current.page = PagedRequest::new(true).with_page_limit(None);
            return false;
        }
        let current = self.current.take().expect("The follow read is complete");
        let changed = follows.record(&current.follow, current.result, self.start);
        self.cache(&current.follow, current.live_feeds);
        self.done.push(current.follow);
        changed
    }

    fn fail(&mut self) {
        if let Some(current) = self.current.take() {
            self.failed.push(current.follow.clone());
            self.done.push(current.follow);
        }
    }

    fn cache(&mut self, follow: &Follow, values: Vec<String>) {
        self.values.retain(|(f, _)| !same(f, follow));
        self.values.push((follow.clone(), values));
    }

    pub fn drive(&mut self, follows: &[Follow], effects: &mut Vec<ListEffect>) {
        self.retain(follows);
        while self.active && self.current.is_none() && self.requests.app_is_active() {
            let Some(follow) = follows
                .iter()
                .find(|f| !self.done.iter().any(|d| same(f, d)))
                .cloned()
            else {
                self.active = false;
                if self.failed.is_empty() {
                    self.read_at = Some(self.start);
                    self.read_at_ms = Some(self.start_ms);
                }
                break;
            };
            let read = match follow.kind {
                FollowKind::ArtistName => {
                    let fields = self
                        .filter
                        .as_ref()
                        .map(|filter| filter.fields.list_fields(ListRoute::FeedsByName, None))
                        .unwrap_or_default();
                    let (_, filters) =
                        filtered_request(&IndexFilters::default(), self.filter.as_ref(), &fields);
                    let Some(filters) = filters else {
                        self.cache(&follow, Vec::new());
                        self.done.push(follow);
                        continue;
                    };
                    Read::ArtistName(index_filter_pairs(&filters))
                }
                FollowKind::ArtistPublisher | FollowKind::Curator => Read::Publisher,
                FollowKind::Release => Read::Tracks {
                    guid: follow.key.clone(),
                    updated_at: None,
                },
                FollowKind::Playlist => Read::Playlist(follow.key.clone()),
            };
            if matches!(follow.kind, FollowKind::Playlist | FollowKind::Release) {
                self.cache(&follow, vec![follow.key.clone()]);
            }
            if is_private_key(&follow.key) {
                self.failed.push(follow.clone());
                self.done.push(follow);
                continue;
            }
            self.current = Some(Current::new(follow, read));
        }
        if let Some(current) = &mut self.current {
            self.requests.send(
                &mut current.page,
                |cursor| {
                    let (path, mut pairs) = current.read.path_and_params(&current.follow.key);
                    if let Some(cursor) = cursor {
                        pairs.push(("cursor", cursor.into()));
                    }
                    url(&self.base_url, &path, &pairs)
                },
                effects,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_keys_keep_their_earlier_values() {
        for kind in [
            FollowKind::ArtistName,
            FollowKind::ArtistPublisher,
            FollowKind::Curator,
        ] {
            let follow = Follow {
                kind,
                key: "private:local".into(),
                name: "Local".into(),
            };
            let mut followed = Followed {
                values: vec![(follow.clone(), vec!["earlier-feed".into()])],
                read_at: Some(10),
                unix_secs: 20,
                ..Followed::default()
            };
            let mut effects = Vec::new();
            followed.start(true, &mut effects);
            followed.drive(std::slice::from_ref(&follow), &mut effects);
            assert_eq!(effects.len(), 0);
            assert_eq!(followed.feeds(&[follow]), ["earlier-feed"]);
            assert_eq!(followed.read_at, Some(10));
            assert!(matches!(followed.state(), RequestState::Failed { .. }));
        }
    }

    #[test]
    fn a_blocking_filter_reads_a_private_artist_key_as_empty() {
        let follow = Follow {
            kind: FollowKind::ArtistName,
            key: "private:local".into(),
            name: "Local".into(),
        };
        let mut fields = musicindex_search::saved_filter::FilterFields::default();
        fields.lists.insert(
            "feeds/by-name".into(),
            [("feed".into(), ["after".into(), "before".into()].into())].into(),
        );
        let mut followed = Followed {
            filter: Some(crate::ListFilter {
                show_explicit: false,
                saved: musicindex_search::saved_filter::SavedFilter::parse(
                    "after:2026-12-10 before:2026-01-01",
                )
                .unwrap(),
                fields,
            }),
            unix_secs: 20,
            ..Followed::default()
        };
        let mut effects = Vec::new();
        followed.start(true, &mut effects);
        followed.drive(std::slice::from_ref(&follow), &mut effects);
        assert!(effects.is_empty(), "a blocked filter sends no request");
        assert_eq!(followed.feeds(&[follow]).len(), 0);
        assert_eq!(
            followed.read_at,
            Some(20),
            "Swift gives an empty page before it examines the key"
        );
    }
}

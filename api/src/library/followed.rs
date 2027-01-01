//! The followed feed read (Rainbrook ADR 0037 and musicindex ADR 0155).

use super::new_items::{CuratorItem, FollowRead, KnownGuids, NewRelease, ReadTrack};
use super::stored::{merge_push_feed, same_key};
use super::{Follow, FollowKind, FollowList, LibraryPushFeed};
use crate::generated::{FeedDetailPage, FeedResponse, Pagination, ResponseMeta};
use crate::list_filter::filtered_request;
use crate::recent_feeds::FeedRowKind;
use crate::request::{ListFailure, Page, PagedRequest, RequestState, Requests, Response};
use crate::search_list::named_artist_line;
use crate::url::{feed_path, is_private_key, url};
use crate::{ListEffect, MediumGroup};
use musicindex_search::saved_filter::ListRoute;
use musicindex_search::{plan::IndexFilters, request::index_filter_pairs};
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeSet, VecDeque};

/// The time between full reads, in seconds
pub const FOLLOWED_READ_INTERVAL_SECS: i64 = 900;

pub(super) fn read_due(now_ms: u64, read_at_ms: Option<u64>) -> bool {
    read_at_ms.is_none_or(|at| {
        now_ms.saturating_sub(at) >= FOLLOWED_READ_INTERVAL_SECS.unsigned_abs() * 1000
    })
}

#[derive(Debug)]
enum Read {
    ArtistName(Vec<(&'static str, String)>),
    PushArtist,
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
            Self::PushArtist => return Self::ArtistName(Vec::new()).path_and_params(key),
            Self::Publisher => (key, "publisher"),
            Self::Tracks { guid, .. } => (guid.as_str(), "tracks"),
            Self::Playlist(guid) => (guid.as_str(), "remote_items"),
        };
        (feed_path(guid), vec![("include", include.into())])
    }
}

#[derive(Deserialize)]
struct ArtistPage<T> {
    data: T,
    #[serde(rename = "meta")]
    _meta: ResponseMeta,
    pagination: Pagination,
}

impl Page for ArtistPage<Vec<ArtistFeed>> {
    type Row = ArtistFeed;

    fn into_parts(self) -> (Vec<ArtistFeed>, Pagination) {
        (self.data, self.pagination)
    }
}

impl Page for ArtistPage<ArtistFeed> {
    type Row = ArtistFeed;

    fn into_parts(self) -> (Vec<ArtistFeed>, Pagination) {
        (vec![self.data], self.pagination)
    }
}

struct ArtistFeed {
    row: FeedResponse,
    explicit: Option<bool>,
}

impl<'de> Deserialize<'de> for ArtistFeed {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut value = Value::deserialize(deserializer)?;
        let explicit = value.get("explicit").and_then(Value::as_bool);
        // The generated feed type requires a Boolean.
        if let Some(flag) = value.get_mut("explicit")
            && flag.is_null()
        {
            *flag = Value::Bool(false);
        }
        let row = serde_json::from_value(value).map_err(serde::de::Error::custom)?;
        Ok(Self { row, explicit })
    }
}

#[derive(Debug)]
struct Current {
    follow: Follow,
    scope: Scope,
    page: PagedRequest,
    read: Read,
    pending: VecDeque<Read>,
    live_feeds: Vec<String>,
    push_feeds: Option<Vec<LibraryPushFeed>>,
    result: FollowRead,
}

impl Current {
    fn new(follow: Follow, read: Read, scope: Scope) -> Self {
        let live_feeds = if scope == Scope::Full && follow.kind != FollowKind::ArtistName {
            vec![follow.key.clone()]
        } else {
            Vec::new()
        };
        let reads_push_feeds = match &read {
            Read::PushArtist | Read::Publisher => follow.gives_push_feeds(),
            Read::ArtistName(params) => params.is_empty(),
            _ => false,
        };
        Self {
            follow,
            scope,
            page: PagedRequest::new(true).with_page_limit(None),
            read,
            pending: VecDeque::new(),
            live_feeds,
            push_feeds: reads_push_feeds.then(Vec::new),
            result: FollowRead::default(),
        }
    }

    fn add_live_feed(&mut self, guid: &str) {
        if !self.live_feeds.iter().any(|feed| feed == guid) {
            self.live_feeds.push(guid.to_owned());
        }
    }

    fn add_push_feed(&mut self, guid: &str, explicit: Option<bool>, kind: FeedRowKind) {
        if let Some(feeds) = &mut self.push_feeds {
            let group = if kind == FeedRowKind::Podcast {
                MediumGroup::Podcast
            } else {
                MediumGroup::Music
            };
            merge_push_feed(feeds, guid, explicit, group);
        }
    }

    fn read_row(&mut self, feed: ArtistFeed, known: Option<&KnownGuids>, start: i64) {
        let ArtistFeed { row, explicit } = feed;
        let kind = FeedRowKind::of(row.raw_medium.as_deref());
        match &self.read {
            Read::PushArtist => self.add_push_feed(&row.feed_guid, explicit, kind),
            Read::ArtistName(_) => {
                self.add_push_feed(&row.feed_guid, explicit, kind);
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
            Read::Publisher => {
                let key = self.follow.key.clone();
                self.add_push_feed(&key, explicit, kind);
                self.read_links(row, known);
            }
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
                            // musicindex ADR 0180 R-CLIENT-3 item 2. An empty artist shows
                            // "Unknown artist".
                            artist: named_artist_line(
                                row.release_artist.as_deref(),
                                row.release_artist_source.as_deref(),
                            )
                            .map(|line| line.text)
                            .unwrap_or_default(),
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
            let kind = FeedRowKind::of(link.remote_feed_medium.as_deref());
            if matches!(
                link.direction.as_str(),
                "publisher_to_music" | "publisher_to_playlist"
            ) {
                self.add_push_feed(&guid, link.remote_explicit, kind);
                if self.scope == Scope::Full {
                    self.add_live_feed(&guid);
                }
            }
            if self.scope == Scope::PushOnly {
                continue;
            }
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Scope {
    Full,
    PushOnly,
}

#[derive(Debug, Default)]
pub(super) struct Followed {
    pub base_url: String,
    pub filter: Option<crate::ListFilter>,
    requests: Requests,
    values: Vec<(Follow, Vec<String>)>,
    done: Vec<Follow>,
    current: Option<Current>,
    active: Option<Scope>,
    push_artists: bool,
    push_read_candidates: Vec<Follow>,
    push_done: Vec<Follow>,
    failed: Vec<Follow>,
    transport_failed: Vec<(Follow, Scope)>,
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
        read_due(self.now_ms, self.read_at_ms)
    }

    pub fn state(&self) -> RequestState {
        self.current.as_ref().map_or_else(
            || {
                if !self.failed.is_empty() {
                    RequestState::Failed {
                        failure: if self.transport_failed.is_empty() {
                            ListFailure::Unavailable
                        } else {
                            ListFailure::Transport
                        },
                    }
                } else if self.is_active() {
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

    pub(super) fn feed_guids(&self, kind: FollowKind, key: &str) -> Option<&[String]> {
        self.values
            .iter()
            .find(|(follow, _)| follow.kind == kind && same_key(&follow.key, key))
            .map(|(_, values)| values.as_slice())
    }

    /// Gives the GUIDs of each follow with a cached read, in the sequence of `follows`.
    pub fn feeds_by_follow(&self, follows: &[Follow]) -> Vec<super::LibraryFollowFeeds> {
        follows
            .iter()
            .filter_map(|follow| {
                self.feed_guids(follow.kind, &follow.key)
                    .map(|values| super::LibraryFollowFeeds {
                        kind: follow.kind,
                        key: follow.key.clone(),
                        feed_guids: values.to_vec(),
                    })
            })
            .collect()
    }

    pub fn retain(&mut self, follows: &[Follow]) {
        self.values
            .retain(|(f, _)| follows.iter().any(|other| same(f, other)));
        self.done
            .retain(|f| follows.iter().any(|other| same(f, other)));
        self.push_read_candidates
            .retain(|f| follows.iter().any(|other| same(f, other)));
        self.push_done
            .retain(|f| follows.iter().any(|other| same(f, other)));
        self.failed
            .retain(|f| follows.iter().any(|other| same(f, other)));
        self.transport_failed
            .retain(|(f, _)| follows.iter().any(|other| same(f, other)));
        if self
            .current
            .as_ref()
            .is_some_and(|c| !follows.iter().any(|f| same(f, &c.follow)))
        {
            self.current = None;
        }
        if self.active == Some(Scope::PushOnly)
            && self.current.is_none()
            && self.next_push_follow().is_none()
        {
            self.active = None;
        }
    }

    pub fn is_active(&self) -> bool {
        self.active.is_some()
    }

    pub fn start(&mut self, refresh: bool, effects: &mut Vec<ListEffect>) -> bool {
        // A full read replaces an open push read, because it reads the same feeds again.
        if self.active != Some(Scope::Full) && (refresh || self.due()) {
            self.done.clear();
            self.current = None;
            self.failed.clear();
            self.transport_failed.clear();
            self.push_read_candidates.clear();
            self.push_done.clear();
            self.active = Some(Scope::Full);
            self.start = self.unix_secs;
            self.start_ms = self.now_ms;
            self.requests.wake(true, effects);
            return true;
        }
        false
    }

    pub fn closed(&mut self) {
        self.current = None;
        self.active = None;
        self.push_done.clone_from(&self.push_read_candidates);
        for (follow, _) in self.transport_failed.drain(..) {
            self.failed.retain(|f| !same(f, &follow));
        }
    }

    pub fn pause(&mut self) {
        self.requests.pause_app();
    }

    /// Reads the follows again that got no answer, and tells if a full read is one of them
    pub fn resume(&mut self, effects: &mut Vec<ListEffect>) -> bool {
        let mut full = false;
        self.transport_failed.retain(|(follow, scope)| {
            if *scope == Scope::PushOnly && !self.push_artists {
                return true;
            }
            self.failed.retain(|f| !same(f, follow));
            if *scope == Scope::Full {
                self.done.retain(|f| !same(f, follow));
                self.active = Some(Scope::Full);
                full = true;
            } else {
                self.push_done.retain(|f| !same(f, follow));
                self.active.get_or_insert(Scope::PushOnly);
            }
            false
        });
        self.requests
            .resume(self.now_ms, self.active.is_some(), effects);
        full
    }

    pub fn clock(&mut self, effects: &mut Vec<ListEffect>) {
        self.requests
            .clock(self.now_ms, self.active.is_some(), effects);
    }

    pub fn network_failed(&mut self, request: u64, effects: &mut Vec<ListEffect>) {
        if let Some(current) = self.current.as_mut().filter(|c| c.page.sending(request)) {
            self.requests.network_failed(&mut current.page, effects);
            if current.page.transport_failed() {
                if let Some((_, scope)) = self
                    .transport_failed
                    .iter_mut()
                    .find(|(follow, _)| same(follow, &current.follow))
                {
                    if current.scope == Scope::Full {
                        *scope = Scope::Full;
                    }
                } else {
                    self.transport_failed
                        .push((current.follow.clone(), current.scope));
                }
                self.fail();
            }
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
        let rows = match current.read {
            Read::ArtistName(_) | Read::PushArtist => {
                self.requests.response::<ArtistPage<Vec<ArtistFeed>>>(
                    &mut current.page,
                    response,
                    ListFailure::Unavailable,
                    effects,
                )
            }
            Read::Publisher => self.requests.response::<ArtistPage<ArtistFeed>>(
                &mut current.page,
                response,
                ListFailure::Unavailable,
                effects,
            ),
            Read::Tracks { .. } | Read::Playlist(_) => self
                .requests
                .response::<FeedDetailPage>(
                    &mut current.page,
                    response,
                    ListFailure::Unavailable,
                    effects,
                )
                .map(|rows| {
                    rows.into_iter()
                        .map(|row| ArtistFeed {
                            explicit: Some(row.explicit),
                            row,
                        })
                        .collect()
                }),
        };
        let Some(rows) = rows else {
            if matches!(
                self.requests.state(&current.page),
                RequestState::Failed { .. }
            ) {
                self.fail_answer();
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
            self.fail_answer();
            return false;
        }
        if let Some(next) = current.pending.pop_front() {
            current.read = next;
            current.page = PagedRequest::new(true).with_page_limit(None);
            return false;
        }
        let current = self.current.take().expect("The follow read is complete");
        if current.scope == Scope::Full
            && current.follow.gives_push_feeds()
            && current.push_feeds.is_none()
        {
            self.push_read_candidates.push(current.follow.clone());
        }
        let push_changed = current
            .push_feeds
            .is_some_and(|feeds| follows.record_push_feeds(&current.follow, feeds));
        if current.scope == Scope::PushOnly {
            self.transport_failed
                .retain(|(follow, scope)| *scope == Scope::Full || !same(follow, &current.follow));
            if !self
                .transport_failed
                .iter()
                .any(|(follow, _)| same(follow, &current.follow))
            {
                self.failed.retain(|follow| !same(follow, &current.follow));
            }
            self.push_done.push(current.follow);
            return push_changed;
        }
        let changed = follows.record(&current.follow, current.result, self.start);
        self.cache(&current.follow, current.live_feeds);
        self.done.push(current.follow);
        changed || push_changed
    }

    /// Ends a read with an answer that the model cannot use. An earlier push read that got no answer is not read again.
    fn fail_answer(&mut self) {
        if let Some(current) = &self.current {
            self.transport_failed
                .retain(|(follow, scope)| *scope == Scope::Full || !same(follow, &current.follow));
        }
        self.fail();
    }

    fn fail(&mut self) {
        if let Some(current) = self.current.take() {
            self.failed.push(current.follow.clone());
            if current.scope == Scope::PushOnly {
                self.push_done.push(current.follow);
            } else {
                self.done.push(current.follow);
            }
        }
    }

    fn cache(&mut self, follow: &Follow, values: Vec<String>) {
        self.values.retain(|(f, _)| !same(f, follow));
        self.values.push((follow.clone(), values));
    }

    pub fn push_artists(&self) -> bool {
        self.push_artists
    }

    pub fn follow_added(&mut self, follow: &Follow) {
        if self.push_artists && follow.gives_push_feeds() && self.active != Some(Scope::Full) {
            self.push_read_candidates.push(follow.clone());
            self.active = Some(Scope::PushOnly);
        }
    }

    pub fn set_push_artists(
        &mut self,
        on: bool,
        follows: &FollowList,
        effects: &mut Vec<ListEffect>,
    ) -> bool {
        self.push_artists = on;
        if !on {
            if self
                .current
                .as_ref()
                .is_some_and(|current| current.scope == Scope::PushOnly)
            {
                self.current = None;
            }
            if self.active == Some(Scope::PushOnly) {
                self.active = None;
            }
            return false;
        }
        self.push_done = follows
            .follows
            .iter()
            .filter(|follow| follows.push_feeds(follow).is_some())
            .cloned()
            .collect();
        let needs_full_read = follows.follows.iter().any(|follow| {
            follow.gives_push_feeds()
                && follows.push_feeds(follow).is_none()
                && !self
                    .push_read_candidates
                    .iter()
                    .any(|candidate| same(candidate, follow))
        });
        if needs_full_read {
            return self.start(true, effects);
        }
        if !self.is_active() && self.next_push_follow().is_some() {
            self.active = Some(Scope::PushOnly);
            self.requests.wake(true, effects);
        }
        false
    }

    fn next_push_follow(&self) -> Option<&Follow> {
        self.push_artists
            .then(|| {
                self.push_read_candidates
                    .iter()
                    .find(|follow| !self.push_done.iter().any(|done| same(follow, done)))
            })
            .flatten()
    }

    pub fn drive(&mut self, follows: &FollowList, effects: &mut Vec<ListEffect>) {
        let follows = &follows.follows;
        self.retain(follows);
        while let Some(scope) = self
            .active
            .filter(|_| self.current.is_none() && self.requests.app_is_active())
        {
            if let Some(follow) = self.next_push_follow() {
                let read = if follow.kind == FollowKind::ArtistPublisher {
                    Read::Publisher
                } else {
                    Read::PushArtist
                };
                self.current = Some(Current::new(follow.clone(), read, Scope::PushOnly));
                break;
            }
            let next = (scope == Scope::Full)
                .then(|| {
                    follows
                        .iter()
                        .find(|f| !self.done.iter().any(|d| same(f, d)))
                })
                .flatten();
            let Some(follow) = next.cloned() else {
                self.active = None;
                if scope == Scope::Full && self.failed.is_empty() {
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
                        if follow.gives_push_feeds() {
                            self.push_read_candidates.push(follow.clone());
                        }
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
            self.current = Some(Current::new(follow, read, Scope::Full));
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
    fn resume_reads_only_the_failed_follow_in_each_scope() {
        let first = Follow {
            kind: FollowKind::ArtistName,
            key: "failed".into(),
            name: "Failed".into(),
        };
        let done = Follow {
            kind: FollowKind::ArtistName,
            key: "done".into(),
            name: "Done".into(),
        };
        for scope in [Scope::Full, Scope::PushOnly] {
            let mut follows = FollowList::default();
            follows.follows = vec![first.clone(), done.clone()];
            let (full_done, push_done, push_read_candidates) = match scope {
                Scope::Full => (vec![done.clone()], vec![], vec![]),
                Scope::PushOnly => (
                    follows.follows.clone(),
                    vec![done.clone()],
                    follows.follows.clone(),
                ),
            };
            let mut followed = Followed {
                base_url: "https://node.example".into(),
                push_artists: scope == Scope::PushOnly,
                active: Some(scope),
                done: full_done,
                push_done,
                push_read_candidates,
                ..Followed::default()
            };
            let mut effects = Vec::new();
            let expected = |request| ListEffect::Send {
                request,
                url: "https://node.example/v1/feeds/by-name?artist_key=failed".into(),
                body: None,
            };
            for request in 1..=2 {
                followed.drive(&follows, &mut effects);
                assert_eq!(std::mem::take(&mut effects), [expected(request)]);
                followed.network_failed(request, &mut effects);
            }
            followed.drive(&follows, &mut effects);
            assert_eq!(effects, [] as [ListEffect; 0]);
            assert_eq!(
                followed.state(),
                RequestState::Failed {
                    failure: ListFailure::Transport
                }
            );

            followed.resume(&mut effects);
            followed.drive(&follows, &mut effects);
            assert_eq!(std::mem::take(&mut effects), [expected(3)]);
            assert_eq!(followed.failed, [] as [Follow; 0]);
            assert_eq!(followed.transport_failed, [] as [(Follow, Scope); 0]);
            assert_eq!(followed.current.as_ref().unwrap().scope, scope);
            followed.response(3, Response {
                status: 200,
                retry_after: None,
                body: br#"{"data":[],"pagination":{"has_more":false},"meta":{"api_version":"v1","node_pubkey":"test"}}"#,
                now_ms: 0,
            }, &mut follows, &mut effects);
            followed.drive(&follows, &mut effects);
            assert_eq!(effects, [] as [ListEffect; 0]);
            assert_eq!(followed.state(), RequestState::Idle);
        }
    }

    #[test]
    fn an_answer_failure_replaces_the_push_record_of_an_earlier_read() {
        let follow = Follow {
            kind: FollowKind::ArtistName,
            key: "artist".into(),
            name: "Artist".into(),
        };
        let mut follows = FollowList::default();
        follows.follows.push(follow.clone());
        let mut followed = Followed {
            base_url: "https://node.example".into(),
            push_artists: true,
            active: Some(Scope::PushOnly),
            done: vec![follow.clone()],
            push_read_candidates: vec![follow],
            ..Followed::default()
        };
        let mut effects = Vec::new();
        for request in 1..=2 {
            followed.drive(&follows, &mut effects);
            followed.network_failed(request, &mut effects);
        }
        followed.drive(&follows, &mut effects);
        assert_eq!(followed.transport_failed.len(), 1);

        followed.set_push_artists(false, &follows, &mut effects);
        followed.set_push_artists(true, &follows, &mut effects);
        followed.drive(&follows, &mut effects);
        effects.clear();
        let answer = Response {
            status: 404,
            retry_after: None,
            body: b"",
            now_ms: 0,
        };
        followed.response(3, answer, &mut follows, &mut effects);
        assert!(!followed.resume(&mut effects));
        followed.drive(&follows, &mut effects);
        assert_eq!(effects, []);
        assert_eq!(
            followed.state(),
            RequestState::Failed {
                failure: ListFailure::Unavailable
            }
        );
    }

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
            let mut follows = FollowList::default();
            follows.follows.push(follow.clone());
            followed.drive(&follows, &mut effects);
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
        let mut follows = FollowList::default();
        follows.follows.push(follow.clone());
        followed.drive(&follows, &mut effects);
        assert!(effects.is_empty(), "a blocked filter sends no request");
        assert_eq!(followed.feeds(&[follow]).len(), 0);
        assert_eq!(
            followed.read_at,
            Some(20),
            "Swift gives an empty page before it examines the key"
        );
    }
}

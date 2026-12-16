//! The followed feed read (Rainbrook ADR 0037).

use super::stored::same_key;
use super::{Follow, FollowKind};
use crate::generated::{FeedDetailPage, RecentFeedsPage};
use crate::list_filter::optional_params;
use crate::request::{PagedRequest, Requests, Response};
use crate::url::{feed_path, is_private_key, url};
use crate::{ListEffect, ListState, UNAVAILABLE_TEXT};
use musicindex_search::saved_filter::ListRoute;

/// The time between full reads, in seconds
pub const FOLLOWED_READ_INTERVAL_SECS: i64 = 3600;

#[derive(Debug)]
struct Current {
    follow: Follow,
    page: PagedRequest,
    values: Vec<String>,
    /// The filter parameters at the start of this follow read. Each page uses them.
    params: Vec<(&'static str, String)>,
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
    /// Swift measures the interval with `systemUptime`, so a wall clock change has no effect.
    pub fn due(&self) -> bool {
        self.read_at_ms.is_none_or(|at| {
            self.now_ms.saturating_sub(at) >= FOLLOWED_READ_INTERVAL_SECS.unsigned_abs() * 1000
        })
    }
    pub fn state(&self) -> ListState {
        self.current.as_ref().map_or_else(
            || {
                if !self.failed.is_empty() {
                    ListState::Failed {
                        text: UNAVAILABLE_TEXT.into(),
                    }
                } else if self.active {
                    ListState::Loading
                } else {
                    ListState::Idle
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
    pub fn start(&mut self, refresh: bool, effects: &mut Vec<ListEffect>) {
        if !self.active && (refresh || self.due()) {
            self.done.clear();
            self.current = None;
            self.failed.clear();
            self.active = true;
            self.start = self.unix_secs;
            self.start_ms = self.now_ms;
            self.requests.wake(true, effects);
        }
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
            self.finish(false);
        }
    }
    pub fn response(
        &mut self,
        request: u64,
        response: Response<'_>,
        effects: &mut Vec<ListEffect>,
    ) {
        let Some(current) = self.current.as_mut().filter(|c| c.page.sending(request)) else {
            return;
        };
        let rows = if current.follow.kind == FollowKind::ArtistName {
            self.requests.response::<RecentFeedsPage>(
                &mut current.page,
                response,
                UNAVAILABLE_TEXT,
                effects,
            )
        } else {
            self.requests.response::<FeedDetailPage>(
                &mut current.page,
                response,
                UNAVAILABLE_TEXT,
                effects,
            )
        };
        if let Some(rows) = rows {
            for row in rows {
                let values = if current.follow.kind == FollowKind::ArtistName {
                    vec![row.feed_guid]
                } else {
                    let mut values = vec![current.follow.key.clone()];
                    values.extend(
                        row.publisher
                            .unwrap_or_default()
                            .into_iter()
                            .filter(|p| {
                                matches!(
                                    p.direction.as_str(),
                                    "publisher_to_music" | "publisher_to_playlist"
                                )
                            })
                            .map(|p| p.music_feed_guid),
                    );
                    values
                };
                for value in values {
                    if !current.values.contains(&value) {
                        current.values.push(value);
                    }
                }
            }
            if current.page.has_next_page() && current.follow.kind == FollowKind::ArtistName {
                current.page.load_more();
            } else {
                self.finish(true);
            }
        } else if matches!(self.requests.state(&current.page), ListState::Failed { .. }) {
            self.finish(false);
        }
    }
    fn finish(&mut self, success: bool) {
        let Some(current) = self.current.take() else {
            return;
        };
        if success {
            self.values.retain(|(f, _)| !same(f, &current.follow));
            self.values.push((current.follow.clone(), current.values));
        } else {
            self.failed.push(current.follow.clone());
        }
        self.done.push(current.follow);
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
            let mut params = Vec::new();
            if follow.kind == FollowKind::ArtistName {
                let (state, filter_params) =
                    optional_params(self.filter.as_ref(), ListRoute::FeedsByName, None);
                // Swift gives an empty page for a blocked filter before it examines the key.
                if state.blocks() {
                    self.values.retain(|(f, _)| !same(f, &follow));
                    self.values.push((follow.clone(), Vec::new()));
                    self.done.push(follow);
                    continue;
                }
                params = filter_params;
            }
            if follow.kind == FollowKind::Playlist {
                self.values.retain(|(f, _)| !same(f, &follow));
                self.values.push((follow.clone(), vec![follow.key.clone()]));
                self.done.push(follow);
                continue;
            }
            if is_private_key(&follow.key) {
                self.failed.push(follow.clone());
                self.done.push(follow);
                continue;
            }
            self.current = Some(Current {
                values: vec![],
                follow,
                page: PagedRequest::new(true),
                params,
            });
        }
        if let Some(current) = &mut self.current {
            let mut pairs = Vec::new();
            let path = if current.follow.kind == FollowKind::ArtistName {
                pairs.push(("artist_key", current.follow.key.clone()));
                pairs.extend(current.params.iter().cloned());
                "/v1/feeds/by-name".to_owned()
            } else {
                pairs.push((
                    "include",
                    "tracks,remote_items,publisher,source_links,source_ids".into(),
                ));
                feed_path(&current.follow.key)
            };
            self.requests.send(
                &mut current.page,
                |cursor| {
                    if let Some(cursor) = cursor {
                        pairs.push(("cursor", cursor.into()));
                    }
                    url(&self.base_url, &path, &pairs)
                },
                effects,
            );
        }
        self.retain(follows);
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
            assert!(matches!(followed.state(), ListState::Failed { .. }));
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

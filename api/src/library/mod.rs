//! The Library step function (musicindex ADR 0125 and Rainbrook ADR 0044).
//!
//! The app reads the files and does each save effect. This module has no I/O.

pub mod playlists;
pub mod private_feed;
pub use playlists::{
    PersonalPlaylist, PersonalPlaylistEntry, PersonalPlaylists, PlaylistsEffect, PlaylistsEvent,
    PlaylistsModel, PlaylistsSection, PlaylistsSectionsView, PlaylistsView, playlists_sections,
};
pub use private_feed::{
    PrivateFeedFetch, PrivateFeedFetchError, PrivateFeedFetchResult, PrivateFeedOutcome,
    PrivateFeedRequest, PrivateFeedResponse, PrivateFeedRow, PrivateFeedSource, PrivateFeedStep,
    PrivateValuePlay, private_feed_alert_title, private_feed_release, private_feed_row_mark,
    private_release_row, private_track_row, private_value_payload, private_value_play,
};
mod add;
mod artists;
mod batch;
mod followed;
mod new_items;
mod public;
mod remote;
mod show_reads;
pub(crate) use add::add_release_condition;
pub use add::{
    LibraryAddError, LibraryAddItems, LibraryAddTarget, LibraryBatchItem, LibraryBatchTracks,
    library_add_items, library_add_track_page_opens, library_add_tracks, library_batch_page_opens,
    library_batch_tracks,
};
pub use followed::FOLLOWED_READ_INTERVAL_SECS;
pub use new_items::{NewHeading, NewRow, NewRowKind, NewSection, NewView};
pub use public::{LibraryCuratorData, LibraryFollowRoute, LibraryFollowRow};
use remote::FILTERED_PLAYLISTS_SOURCE;
mod lists;
mod queue_more;
mod stored;
pub use artists::{LibraryArtistKind, LibraryArtistRoute, LibraryArtistRow};
pub use lists::{
    LibraryList, LibraryListsView, LibraryNameField, LibraryNameRow, LibraryPodcastsView,
    LibrarySearchRow, LibrarySection, LibrarySegment, LibraryShowRow, ListSort, PodcastView,
};
pub use queue_more::{QueueMore, QueueMoreAlbum, queue_more_tracks};
pub use stored::{
    APPLE_EPOCH_OFFSET, Follow, FollowKind, FollowList, LibraryArtistInputs, LibraryContents,
    LibraryPublisher, LibraryPushFeed, LibraryRelease, LibraryTrack,
};

use crate::{live_tab::LiveTabRow, player::QueueToolReason};
use musicindex_language::{Language, Message};
use musicindex_search::kind::ReleaseKind;
use serde_json::Number;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use stored::{same_key, stored_date, unix_date};

const STORED_EPISODE_WORD: &str = "Episode";

/// An input to the Library step function
#[derive(Clone, Debug, PartialEq)]
pub enum LibraryEvent {
    /// Adds the release of a private feed after an add fetch (Rainbrook ADR 0045).
    /// `track_ids` has one identifier for each feed item, in item sequence.
    AddPrivateFeed {
        feed: musicindex_feed::PrivateFeed,
        source: PrivateFeedSource,
        release_id: String,
        track_ids: Vec<String>,
    },
    /// Applies a refresh outcome to a private release and removes the single tracks
    /// that the refresh removed. `track_ids` has one identifier for each feed item.
    ApplyPrivateFeed {
        feed_guid: String,
        outcome: PrivateFeedOutcome,
        downloaded_track_keys: Vec<String>,
        track_ids: Vec<String>,
    },
    /// Sets the node capabilities.
    NodeOptions { options: crate::NodeOptions },
    /// Reads the publisher facts, with a one-hour cache.
    ReadArtistFacts {
        now_ms: u64,
        unix_secs: i64,
        refresh: bool,
    },
    /// Reads the public curators and playlists.
    ReadPublicData { now_ms: u64, unix_secs: i64 },
    /// Sets the saved filter and its node fields.
    Filter { filter: Option<crate::ListFilter> },
    /// Sets the public playlist filter toggle.
    PublicPlaylistsFilter { on: bool },
    /// Sets the artist push switch.
    PushArtists {
        on: bool,
        now_ms: u64,
        unix_secs: i64,
    },
    /// Sets automatic downloads for saved shows
    AutoDownloadPodcasts {
        on: bool,
        now_ms: u64,
        unix_secs: i64,
    },
    /// Starts a due read or an explicit refresh.
    ReadFollowedFeeds {
        now_ms: u64,
        unix_secs: i64,
        refresh: bool,
    },
    /// Gives the HTTP response of an open request.
    Response {
        request: u64,
        status: u16,
        retry_after: Option<String>,
        body: Vec<u8>,
        now_ms: u64,
    },
    /// The request gave no HTTP response.
    NetworkFailed { request: u64 },
    /// Gives the two app clocks and the start of the local day.
    Clock {
        now_ms: u64,
        unix_secs: i64,
        day_start_secs: i64,
    },
    /// Adds the play time since the last event for this track.
    Played {
        track_guid: String,
        played_ms: u64,
        duration_ms: Option<u64>,
    },
    /// Marks the new items of a row as heard.
    MarkHeard { row_id: String },
    /// Restores the new items of a row after Mark as Heard.
    UndoMarkHeard { row_id: String },
    /// Adds the resolved items.
    Add { items: LibraryAddItems },
    /// Adds the items of a batch and keeps them for undo.
    AddBatch {
        undo: u64,
        items: Vec<LibraryAddItems>,
    },
    /// Uses `later_downloads` to keep or remove the items of the batch.
    UndoAddBatch {
        undo: u64,
        later_downloads: Vec<String>,
    },
    /// Loads the two files, or their empty values.
    Load {
        library: Option<Vec<u8>>,
        follows: Option<Vec<u8>>,
    },
    /// Adds or replaces a release. Dates are Unix seconds.
    AddRelease { release: LibraryRelease<i64> },
    /// Adds a track unless its GUID is in the Library. Dates are Unix seconds.
    AddTrack { track: LibraryTrack<i64> },
    /// Removes a release and its tracks.
    RemoveRelease { feed_guid: String },
    /// Removes a track. The show stays if the track is an episode.
    RemoveTrack { track_guid: String },
    /// Restores named episodes to a saved show from its earlier record
    RestoreEpisodes {
        release: LibraryRelease,
        track_guids: Vec<String>,
    },
    /// Sets the artist inputs of each item of a feed.
    SetArtistInputs {
        feed_guid: String,
        inputs: LibraryArtistInputs,
    },
    /// Adds a follow unless its kind and key are in the follow list.
    Follow { follow: Follow },
    /// Removes each follow with this kind and key.
    Unfollow { kind: FollowKind, key: String },
    /// Sets the sort of one list.
    Sort { list: LibraryList, sort: ListSort },
    /// Selects a view of the segment Podcasts (musicindex ADR 0151 R-LIBPOD-3 item 3).
    PodcastView { view: PodcastView },
    /// Sets the Library search text.
    Search { text: String },
    /// Keeps new search rows hidden while a message shows.
    SearchMessage { shown: bool },
    /// The screen closed.
    Closed,
    /// The app entered the background.
    AppPaused,
    /// The app returned from the background.
    AppResumed,
}

/// An effect for the app to do
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LibraryEffect {
    /// Sends one GET request.
    Send { request: u64, url: String },
    /// Gives a clock event at this time or later.
    WakeAt { at_ms: u64 },
    /// Writes the Library file.
    SaveLibrary { json: Vec<u8> },
    /// Writes the follow file.
    SaveFollows { json: Vec<u8> },
    /// Gives new episodes to download
    Download { tracks: Vec<LibraryTrack> },
}

/// The Library rows in stored sequence, with Unix dates
#[derive(Clone, Debug, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Each flag gives a different property."
)]
pub struct LibraryView {
    /// A public playlist that shows has an unknown explicit flag.
    pub explicit_unknown: bool,
    /// Each private release in stored sequence, with its source.
    pub private_feeds: Vec<LibraryPrivateFeed>,
    /// The publisher facts are available.
    pub has_artist_facts: bool,
    /// The start time of the last facts read, in Unix seconds.
    pub artist_facts_read_at: Option<i64>,
    /// The facts read state.
    pub artist_facts_state: crate::ListState,
    /// The saved row facts and the current public playlists are complete.
    pub has_public_data: bool,
    /// The public playlist filter state.
    pub public_filter: crate::FilterState,
    /// The followed feed GUIDs in follow sequence, without duplicates.
    pub followed_feeds: Vec<String>,
    /// The followed feed GUIDs of each follow with a cached read, in the sequence of the follows.
    pub followed_feeds_by_follow: Vec<LibraryFollowFeeds>,
    /// The feeds of the followed artists for the push.
    pub artist_push_feeds: Vec<LibraryPushFeed>,
    /// Each public artist follow has a complete push feed read.
    pub artist_push_feeds_known: bool,
    /// The followed feed read state.
    pub followed_feeds_state: crate::ListState,
    /// The start time of the last full read, in Unix seconds.
    pub followed_feeds_read_at: Option<i64>,
    /// `true` when a full read is due.
    pub followed_feeds_is_due: bool,
    /// The release rows. Their feed GUIDs are their stable IDs.
    pub releases: Vec<LibraryRelease<i64>>,
    /// The single track rows. Their track GUIDs are their stable IDs.
    pub single_tracks: Vec<LibraryTrack<i64>>,
    /// The follows. Their kinds and keys are their stable IDs.
    pub follows: Vec<Follow>,
    /// Each track one time, with release tracks first.
    pub all_tracks: Vec<LibraryTrack<i64>>,
    /// The sorted lists and the Library search.
    pub lists: LibraryListsView,
}

impl Default for LibraryView {
    fn default() -> Self {
        Self {
            explicit_unknown: false,
            private_feeds: Vec::new(),
            has_artist_facts: false,
            artist_facts_read_at: None,
            artist_facts_state: crate::ListState::Idle,
            has_public_data: false,
            public_filter: crate::FilterState::Off,
            followed_feeds: Vec::new(),
            followed_feeds_by_follow: Vec::new(),
            artist_push_feeds: Vec::new(),
            artist_push_feeds_known: true,
            followed_feeds_state: crate::ListState::Idle,
            followed_feeds_read_at: None,
            followed_feeds_is_due: true,
            releases: Vec::new(),
            single_tracks: Vec::new(),
            follows: Vec::new(),
            all_tracks: Vec::new(),
            lists: LibraryListsView::default(),
        }
    }
}

impl LibraryView {
    /// `true` when the Library has a release with this feed GUID
    #[must_use]
    pub fn contains_feed(&self, feed_guid: &str) -> bool {
        self.releases
            .iter()
            .any(|release| release.feed_guid == feed_guid)
    }

    /// `true` when the Library has a track with this track GUID
    #[must_use]
    pub fn contains_track(&self, track_guid: &str) -> bool {
        self.all_tracks
            .iter()
            .any(|track| track.track_guid == track_guid)
    }

    /// `true` when a follow has this kind and key
    #[must_use]
    pub fn is_followed(&self, kind: FollowKind, key: &str) -> bool {
        self.follows
            .iter()
            .any(|follow| follow.kind == kind && same_key(&follow.key, key))
    }
}

/// The feed GUIDs and track keys of saved items
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SavedItems {
    /// The GUIDs of saved releases and followed feeds.
    pub feed_guids: std::collections::BTreeSet<String>,
    /// The saved track GUIDs for each feed GUID.
    pub tracks: std::collections::BTreeMap<String, std::collections::BTreeSet<String>>,
}

/// A random saved album or EP, or the cause of an unavailable result
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RandomAlbum {
    /// The selected release in track sequence.
    Available { release: Box<LibraryRelease> },
    /// The cause of an unavailable Random Album result.
    NotAvailable { reason: QueueToolReason },
}

#[derive(Debug, PartialEq)]
struct ViewInputs {
    sorts: [ListSort; 4],
    podcast_view: PodcastView,
    search_text: String,
    message_ids: Option<HashSet<String>>,
    follows: Vec<Follow>,
    followed_feeds: Vec<LibraryFollowFeeds>,
    artist_push_feeds: (Vec<LibraryPushFeed>, bool),
    followed_state: crate::request::RequestState,
    followed_read_at: Option<i64>,
    followed_due: bool,
    facts_state: crate::request::RequestState,
    facts_at: Option<i64>,
    public_filter: crate::FilterState,
    day_start: i64,
    contents_revision: u64,
    new_items_revision: u64,
    remote_revisions: [u64; 3],
}

/// The Library contents and follows, with no file access
#[derive(Debug)]
pub struct LibraryModel {
    followed: followed::Followed,
    new_add: new_items::NewAdd,
    show_reads: show_reads::ShowReads,
    show_clock: (u64, i64),
    remote: remote::Remote,
    routes: Vec<(u64, u8, u64)>,
    next_request: u64,
    contents: LibraryContents,
    contents_revision: u64,
    view_revision: u64,
    last_view_inputs: Option<ViewInputs>,
    library_read: bool,
    first_segment: Option<LibrarySegment>,
    batches: BTreeMap<u64, batch::Batch>,
    follows: FollowList,
    saved_follows: Vec<u8>,
    heard: HashMap<String, new_items::NewItems>,
    day_start_secs: Option<i64>,
    sorts: [ListSort; 4],
    podcast_view: PodcastView,
    search_text: String,
    message_ids: Option<HashSet<String>>,
}

impl Default for LibraryModel {
    fn default() -> Self {
        let follows = FollowList::default();
        let mut model = Self {
            followed: followed::Followed::default(),
            new_add: new_items::NewAdd::new(""),
            show_reads: show_reads::ShowReads::new(""),
            show_clock: (0, 0),
            remote: remote::Remote::default(),
            routes: Vec::new(),
            next_request: 1,
            contents: LibraryContents::default(),
            contents_revision: 0,
            view_revision: 0,
            last_view_inputs: None,
            library_read: false,
            first_segment: None,
            batches: BTreeMap::new(),
            saved_follows: follows.write(),
            follows,
            heard: HashMap::new(),
            day_start_secs: None,
            sorts: [
                ListSort::AToZ,
                ListSort::Newest,
                ListSort::Newest,
                ListSort::Newest,
            ],
            podcast_view: PodcastView::Shows,
            search_text: String::new(),
            message_ids: None,
        };
        model.last_view_inputs = Some(model.view_inputs());
        model
    }
}

impl LibraryModel {
    /// Makes an empty Library
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Makes an empty Library with the API base URL
    #[must_use]
    pub fn with_base_url(base_url: &str) -> Self {
        let mut model = Self::new();
        base_url.clone_into(&mut model.followed.base_url);
        model.new_add = new_items::NewAdd::new(base_url);
        model.show_reads = show_reads::ShowReads::new(base_url);
        model.remote = remote::Remote::new(base_url);
        model
    }

    fn add(&mut self, items: LibraryAddItems) -> bool {
        match items {
            LibraryAddItems::Release { release } => {
                self.contents.add_release(release.map_date(stored_date))
            }
            LibraryAddItems::Tracks { tracks } => {
                let mut changed = false;
                for track in tracks {
                    changed |= self.add_track(track.map_date(stored_date));
                }
                changed
            }
        }
    }

    fn route_effects(
        &mut self,
        source: u8,
        requests: Vec<crate::ListEffect>,
    ) -> Vec<LibraryEffect> {
        requests
            .into_iter()
            .map(|effect| match effect {
                crate::ListEffect::Send {
                    request,
                    url,
                    body: _,
                } => {
                    // Library models send only GET requests.
                    let id = self.next_request;
                    self.next_request = self.next_request.saturating_add(1);
                    self.routes.push((id, source, request));
                    LibraryEffect::Send { request: id, url }
                }
                crate::ListEffect::WakeAt { at_ms } => LibraryEffect::WakeAt { at_ms },
            })
            .collect()
    }

    #[expect(
        clippy::too_many_lines,
        reason = "This match routes the Library read events."
    )]
    fn read_event(&mut self, event: &LibraryEvent) -> Option<Vec<LibraryEffect>> {
        let mut requests = Vec::new();
        let mut saved = false;
        let route = match event {
            LibraryEvent::Response { request, .. } | LibraryEvent::NetworkFailed { request } => {
                let index = self.routes.iter().position(|r| r.0 == *request)?;
                Some(self.routes.remove(index))
            }
            _ => None,
        };
        match event {
            LibraryEvent::ReadArtistFacts {
                now_ms, unix_secs, ..
            }
            | LibraryEvent::ReadPublicData { now_ms, unix_secs }
            | LibraryEvent::PushArtists {
                now_ms, unix_secs, ..
            }
            | LibraryEvent::AutoDownloadPodcasts {
                now_ms, unix_secs, ..
            }
            | LibraryEvent::ReadFollowedFeeds {
                now_ms, unix_secs, ..
            }
            | LibraryEvent::Clock {
                now_ms, unix_secs, ..
            } => {
                self.show_clock = (*now_ms, *unix_secs);
            }
            _ => {}
        }
        let filter_changed = self.remote.changes_public_filter(event);
        if matches!(event, LibraryEvent::PublicPlaylistsFilter { .. }) && !filter_changed {
            return Some(vec![]);
        }
        if filter_changed {
            self.routes.retain(|r| r.1 != FILTERED_PLAYLISTS_SOURCE);
        }
        match event {
            LibraryEvent::ReadPublicData { .. } => {
                self.routes
                    .retain(|r| !matches!(r.1, 2 | 3 | FILTERED_PLAYLISTS_SOURCE));
            }
            LibraryEvent::NodeOptions { options } => self.routes.retain(|r| match r.1 {
                1 => options.link_facts,
                2 | 3 | FILTERED_PLAYLISTS_SOURCE => options.list.playlist_links,
                _ => true,
            }),
            _ => {}
        }
        let remote_effects = self.remote.event(
            event,
            route
                .filter(|r| matches!(r.1, 1..=3 | FILTERED_PLAYLISTS_SOURCE))
                .map(|r| (r.1, r.2)),
        );
        match event {
            LibraryEvent::NodeOptions { .. } | LibraryEvent::PublicPlaylistsFilter { .. } => {}
            LibraryEvent::ReadArtistFacts {
                now_ms, unix_secs, ..
            }
            | LibraryEvent::ReadPublicData { now_ms, unix_secs } => {
                self.followed.now_ms = *now_ms;
                self.followed.unix_secs = *unix_secs;
            }
            LibraryEvent::Filter { filter } => self.followed.filter.clone_from(filter),
            LibraryEvent::PushArtists { on, .. } if *on == self.followed.push_artists() => {}
            LibraryEvent::PushArtists {
                on,
                now_ms,
                unix_secs,
            } => {
                self.followed.now_ms = *now_ms;
                self.followed.unix_secs = *unix_secs;
                self.followed.clock(&mut requests);
                if self
                    .followed
                    .set_push_artists(*on, &self.follows, &mut requests)
                {
                    self.new_add.start();
                }
            }
            LibraryEvent::AutoDownloadPodcasts {
                on,
                now_ms,
                unix_secs,
            } => {
                self.followed.now_ms = *now_ms;
                self.followed.unix_secs = *unix_secs;
                self.show_reads.set_enabled(*on);
                if !on {
                    self.routes
                        .retain(|route| route.1 != show_reads::SHOW_SOURCE);
                }
            }
            LibraryEvent::ReadFollowedFeeds {
                now_ms,
                unix_secs,
                refresh,
            } => {
                self.followed.now_ms = *now_ms;
                self.followed.unix_secs = *unix_secs;
                self.followed.clock(&mut requests);
                if self.followed.start(*refresh, &mut requests) {
                    self.new_add.start();
                }
                self.show_reads.read(*refresh, *now_ms, &self.contents);
            }
            LibraryEvent::Response {
                request: _,
                status,
                retry_after,
                body,
                now_ms,
            } => {
                self.followed.now_ms = *now_ms;
                saved = self.followed.response(
                    route.filter(|r| r.1 == 0).map_or(0, |r| r.2),
                    crate::request::Response {
                        status: *status,
                        retry_after: retry_after.as_deref(),
                        body,
                        now_ms: *now_ms,
                    },
                    &mut self.follows,
                    &mut requests,
                );
            }
            LibraryEvent::NetworkFailed { .. } => self
                .followed
                .network_failed(route.filter(|r| r.1 == 0).map_or(0, |r| r.2), &mut requests),
            LibraryEvent::Clock {
                now_ms,
                unix_secs,
                day_start_secs,
            } => {
                self.followed.now_ms = *now_ms;
                self.followed.unix_secs = *unix_secs;
                self.day_start_secs = Some(*day_start_secs);
                self.followed.clock(&mut requests);
            }
            LibraryEvent::Closed => {
                self.followed.closed();
                self.new_add.close();
                self.show_reads.close();
                self.routes.clear();
            }
            LibraryEvent::AppPaused => self.followed.pause(),
            LibraryEvent::AppResumed => {
                if self.followed.resume(&mut requests) {
                    self.new_add.resume_read();
                }
            }
            _ => return None,
        }
        self.followed.drive(&self.follows, &mut requests);
        let mut effects = Vec::new();
        if saved {
            effects.push(LibraryEffect::SaveFollows {
                json: self.follows.write(),
            });
        }
        effects.extend(self.route_effects(0, requests));
        for (source, requests) in remote_effects {
            effects.extend(self.route_effects(source, requests));
        }
        for (source, requests) in [
            (new_items::ADD_SOURCE, &mut self.new_add.reader),
            (show_reads::SHOW_SOURCE, &mut self.show_reads.reader),
        ]
        .map(|(source, reader)| {
            let request = route.filter(|r| r.1 == source).map(|r| r.2);
            (source, reader.event(event, request, self.followed.now_ms))
        }) {
            effects.extend(self.route_effects(source, requests));
        }
        self.drive_library_reads(&mut effects);
        Some(effects)
    }

    /// Applies one event and gives the effects for the app
    pub fn update(&mut self, event: LibraryEvent) -> Vec<LibraryEffect> {
        let paused = matches!(event, LibraryEvent::AppPaused);
        let load = matches!(event, LibraryEvent::Load { .. });
        self.share_pause();
        let mut effects = self.apply(event);
        self.share_pause();
        if let Some(json) = effects.iter().rev().find_map(|effect| match effect {
            LibraryEffect::SaveFollows { json } => Some(json),
            _ => None,
        }) {
            self.saved_follows.clone_from(json);
        } else if paused {
            let json = self.follows.write();
            if json != self.saved_follows {
                self.saved_follows.clone_from(&json);
                effects.push(LibraryEffect::SaveFollows { json });
            }
        }
        let inputs = self.view_inputs();
        if load || self.last_view_inputs.as_ref() != Some(&inputs) {
            self.view_revision = self.view_revision.wrapping_add(1);
            self.last_view_inputs = Some(inputs);
        }
        effects
    }

    /// Gives the revision of the Library view
    ///
    /// Keep the revision and language of the last view.
    /// Make a new view when the revision or language changes.
    #[must_use]
    pub fn view_revision(&self) -> u64 {
        self.view_revision
    }

    fn view_inputs(&self) -> ViewInputs {
        ViewInputs {
            sorts: self.sorts,
            podcast_view: self.podcast_view,
            search_text: self.search_text.clone(),
            message_ids: self.message_ids.clone(),
            follows: self.follows.follows.clone(),
            followed_feeds: self.followed.feeds_by_follow(&self.follows.follows),
            artist_push_feeds: self.follows.artist_push_feeds(),
            followed_state: self.followed.state(),
            followed_read_at: self.followed.read_at,
            followed_due: self.followed.due(),
            facts_state: self.remote.facts_request_state(),
            facts_at: self.remote.facts_at,
            public_filter: self.remote.public_filter(),
            day_start: self.new_day_start(),
            contents_revision: self.contents_revision,
            new_items_revision: self.follows.new_items.revision(),
            remote_revisions: self.remote.revisions(),
        }
    }

    fn new_day_start(&self) -> i64 {
        let unix_secs = self.followed.unix_secs;
        self.day_start_secs
            .unwrap_or_else(|| unix_secs.saturating_sub(unix_secs.rem_euclid(86_400)))
    }

    fn share_pause(&mut self) {
        let [remote, recent, filtered] = self.remote.requests_mut();
        crate::request::Requests::share_pause(&mut [
            self.followed.requests_mut(),
            remote,
            recent,
            filtered,
            self.new_add.reader.page.requests_mut(),
            self.show_reads.reader.page.requests_mut(),
        ]);
    }

    fn heard_event(&mut self, event: &LibraryEvent) -> Option<Vec<LibraryEffect>> {
        let changed = match event {
            LibraryEvent::Played {
                track_guid,
                played_ms,
                duration_ms,
            } => self
                .follows
                .new_items
                .played(track_guid, *played_ms, *duration_ms),
            LibraryEvent::MarkHeard { row_id } => self
                .follows
                .new_items
                .mark_heard(row_id, &self.contents, &self.follows.follows)
                .is_some_and(|items| {
                    self.heard.insert(row_id.clone(), items);
                    true
                }),
            LibraryEvent::UndoMarkHeard { row_id } => {
                self.heard.remove(row_id).is_some_and(|items| {
                    self.follows.new_items.restore(items);
                    true
                })
            }
            _ => return None,
        };
        Some(
            changed
                .then(|| LibraryEffect::SaveFollows {
                    json: self.follows.write(),
                })
                .into_iter()
                .collect(),
        )
    }

    #[expect(
        clippy::too_many_lines,
        reason = "One match keeps the Library event transitions together."
    )]
    fn apply(&mut self, event: LibraryEvent) -> Vec<LibraryEffect> {
        if let Some(effects) = self.heard_event(&event) {
            return effects;
        }
        if let Some(effects) = self.read_event(&event) {
            return effects;
        }
        match &event {
            LibraryEvent::Sort { list, sort } => {
                if list.sorts().contains(sort) {
                    self.sorts[list.index()] = *sort;
                }
                return vec![];
            }
            LibraryEvent::PodcastView { view } => {
                self.podcast_view = *view;
                return vec![];
            }
            LibraryEvent::Search { text } => {
                self.search_text.clone_from(text);
                return vec![];
            }
            LibraryEvent::SearchMessage { shown } => {
                if *shown && self.message_ids.is_none() {
                    self.message_ids = Some(
                        self.view(Language::En)
                            .lists
                            .search
                            .into_iter()
                            .map(|row| row.id().to_owned())
                            .collect(),
                    );
                } else if !shown {
                    self.message_ids = None;
                }
                return vec![];
            }
            _ => {}
        }
        if let LibraryEvent::Load { library, follows } = event {
            return self.load(library.as_deref(), follows.as_deref());
        }
        let before = self.contents.clone();
        let mut follows_changed = false;
        let mut episodes = Vec::new();
        match event {
            LibraryEvent::AddPrivateFeed {
                feed,
                source,
                release_id,
                track_ids,
            } => {
                follows_changed = self.add_private_feed(&feed, &source, &release_id, &track_ids);
            }
            LibraryEvent::ApplyPrivateFeed {
                feed_guid,
                outcome,
                downloaded_track_keys,
                track_ids,
            } => {
                (follows_changed, episodes) = self.apply_private_feed(
                    &feed_guid,
                    outcome,
                    &downloaded_track_keys,
                    &track_ids,
                );
            }
            LibraryEvent::Add { items } => {
                self.add(items);
            }
            LibraryEvent::AddBatch { undo, items } => self.add_batch(undo, items),
            LibraryEvent::UndoAddBatch {
                undo,
                later_downloads,
            } => {
                if !self.undo_add_batch(undo, &later_downloads) {
                    return Vec::new();
                }
            }
            LibraryEvent::AddRelease { release } => {
                self.contents.add_release(release.map_date(stored_date));
            }
            LibraryEvent::AddTrack { track } => {
                self.add_track(track.map_date(stored_date));
            }
            LibraryEvent::RemoveRelease { feed_guid } => {
                self.cancel_new_add(&feed_guid);
                self.contents
                    .releases
                    .retain(|release| release.feed_guid != feed_guid);
            }
            LibraryEvent::RemoveTrack { track_guid } => {
                let feed_guid = self
                    .contents
                    .releases
                    .iter()
                    .flat_map(|r| &r.tracks)
                    .chain(&self.contents.single_tracks)
                    .find(|track| track.track_guid == track_guid)
                    .map(|track| track.feed_guid.clone());
                if let Some(feed_guid) = feed_guid {
                    self.cancel_new_add(&feed_guid);
                }
                self.contents.remove_track(&track_guid);
            }
            LibraryEvent::RestoreEpisodes {
                release,
                track_guids,
            } => {
                self.contents.restore_episodes(&release, &track_guids);
            }
            LibraryEvent::SetArtistInputs { feed_guid, inputs } => {
                self.contents.set_artist_inputs(&feed_guid, &inputs);
            }
            LibraryEvent::Follow { follow } => {
                if follow.kind == FollowKind::Playlist {
                    follows_changed = self.follows.new_items.follow_playlist(&follow.key);
                    self.heard.retain(|_, items| {
                        items.follow_playlist(&follow.key);
                        !items.is_empty()
                    });
                }
                if !self.follows.is_followed(follow.kind, &follow.key) {
                    self.followed.follow_added(&follow);
                    self.follows.follows.push(follow);
                    follows_changed = true;
                }
            }
            LibraryEvent::Unfollow { kind, key } => {
                follows_changed = self.follows.unfollow(kind, &key);
                self.heard.retain(|_, items| {
                    items.unfollow(kind, &key);
                    !items.is_empty()
                });
            }
            LibraryEvent::NodeOptions { .. }
            | LibraryEvent::ReadArtistFacts { .. }
            | LibraryEvent::ReadPublicData { .. }
            | LibraryEvent::Filter { .. }
            | LibraryEvent::PublicPlaylistsFilter { .. }
            | LibraryEvent::ReadFollowedFeeds { .. }
            | LibraryEvent::AutoDownloadPodcasts { .. }
            | LibraryEvent::PushArtists { .. }
            | LibraryEvent::Response { .. }
            | LibraryEvent::NetworkFailed { .. }
            | LibraryEvent::Clock { .. }
            | LibraryEvent::Played { .. }
            | LibraryEvent::MarkHeard { .. }
            | LibraryEvent::UndoMarkHeard { .. }
            | LibraryEvent::Sort { .. }
            | LibraryEvent::PodcastView { .. }
            | LibraryEvent::Search { .. }
            | LibraryEvent::SearchMessage { .. }
            | LibraryEvent::Load { .. }
            | LibraryEvent::Closed
            | LibraryEvent::AppPaused
            | LibraryEvent::AppResumed => {}
        }
        self.followed.retain(&self.follows.follows);
        let mut effects = Vec::new();
        if before != self.contents {
            self.contents_revision = self.contents_revision.wrapping_add(1);
            effects.push(LibraryEffect::SaveLibrary {
                json: self.contents.write(),
            });
        }
        if follows_changed {
            effects.push(LibraryEffect::SaveFollows {
                json: self.follows.write(),
            });
            self.drive_follows(&mut effects);
        } else {
            self.drive_library_reads(&mut effects);
        }
        show_reads::download_episodes(episodes, self.remote.shows_explicit(), &mut effects);
        effects
    }

    fn cancel_new_add(&mut self, feed_guid: &str) {
        if self.new_add.cancel(feed_guid, &self.follows.new_items) {
            self.routes.retain(|route| route.1 != new_items::ADD_SOURCE);
        }
    }

    fn load(&mut self, library: Option<&[u8]>, follows: Option<&[u8]>) -> Vec<LibraryEffect> {
        self.heard.clear();
        self.new_add.close();
        self.show_reads.reset();
        self.routes
            .retain(|route| !matches!(route.1, new_items::ADD_SOURCE | show_reads::SHOW_SOURCE));
        let old_contents = std::mem::replace(&mut self.contents, LibraryContents::read(library));
        self.library_read = true;
        let mut loaded_follows = FollowList::read(follows);
        loaded_follows
            .new_items
            .replace_revision(&self.follows.new_items);
        self.follows = loaded_follows;
        self.saved_follows = self.follows.write();
        self.followed.retain(&self.follows.follows);
        let before = self.contents.clone();
        self.contents.with_type_words_again();
        if old_contents != self.contents {
            self.contents_revision = self.contents_revision.wrapping_add(1);
        }
        let mut effects = Vec::new();
        if before != self.contents {
            effects.push(LibraryEffect::SaveLibrary {
                json: self.contents.write(),
            });
        }
        self.drive_follows(&mut effects);
        effects
    }

    fn drive_follows(&mut self, effects: &mut Vec<LibraryEffect>) {
        let mut requests = Vec::new();
        self.followed.clock(&mut requests);
        self.followed.drive(&self.follows, &mut requests);
        effects.extend(self.route_effects(0, requests));
        self.drive_library_reads(effects);
    }

    fn drive_library_reads(&mut self, effects: &mut Vec<LibraryEffect>) {
        if let Some(items) = self.new_add.finish(&mut self.follows.new_items) {
            if self.add(items) {
                self.contents_revision = self.contents_revision.wrapping_add(1);
            }
            effects.push(LibraryEffect::SaveLibrary {
                json: self.contents.write(),
            });
            effects.push(LibraryEffect::SaveFollows {
                json: self.follows.write(),
            });
        }
        let was_active = self.show_reads.is_active();
        if self.show_reads.sync(&self.contents, &mut self.follows) {
            effects.push(LibraryEffect::SaveFollows {
                json: self.follows.write(),
            });
        }
        if was_active && !self.show_reads.is_active() {
            self.routes
                .retain(|route| route.1 != show_reads::SHOW_SOURCE);
        }
        self.show_reads.finish(
            &mut self.contents,
            &mut self.follows,
            self.remote.shows_explicit(),
            &mut self.contents_revision,
            effects,
        );
        if self.followed.is_active() || self.show_reads.is_active() {
            return;
        }
        let requests = self.new_add.next(&self.follows.new_items, &self.contents);
        effects.extend(self.route_effects(new_items::ADD_SOURCE, requests));
        if !self.new_add.is_active() {
            let (now_ms, unix_secs) = self.show_clock;
            let elapsed_secs = i64::try_from(self.followed.now_ms.saturating_sub(now_ms) / 1000)
                .unwrap_or(i64::MAX);
            let requests = self.show_reads.next(
                &self.contents,
                &self.follows,
                unix_secs.saturating_add(elapsed_secs),
            );
            effects.extend(self.route_effects(show_reads::SHOW_SOURCE, requests));
        }
    }

    /// Tells if the track has the New dot
    #[must_use]
    pub fn is_new_track(&self, guid: &str) -> bool {
        self.follows.new_items.is_new_track(guid)
    }

    /// Gives the saved items for a feed page
    #[must_use]
    pub fn saved_items(&self) -> SavedItems {
        let mut saved = SavedItems {
            feed_guids: self
                .contents
                .releases
                .iter()
                .map(|release| release.feed_guid.clone())
                .chain(
                    self.follows
                        .follows
                        .iter()
                        .filter(|follow| follow.kind != FollowKind::ArtistName)
                        .map(|follow| follow.key.clone()),
                )
                .collect(),
            ..SavedItems::default()
        };
        for track in self
            .contents
            .releases
            .iter()
            .flat_map(|release| &release.tracks)
            .chain(&self.contents.single_tracks)
        {
            saved
                .tracks
                .entry(track.feed_guid.clone())
                .or_default()
                .insert(track.track_guid.clone());
        }
        saved
    }

    /// Gives the saved episodes of one show, with the newest publish date first
    ///
    /// This method builds no view (musicindex ADR 0151 R-LIBPOD-4 item 3).
    #[must_use]
    pub fn show_episodes(&self, feed_guid: &str) -> Vec<LibraryTrack> {
        lists::show_episodes(&self.contents, feed_guid)
    }

    /// Selects a random saved album or EP and keeps its track sequence
    ///
    /// Supply the queue feed GUIDs and a seed.
    /// All seed values give the same availability.
    /// Use this method after each queue or Library change.
    /// Also use it after `Load`.
    /// For each tap, use a new random seed.
    /// Make queue items with new identities.
    /// Send `AddToQueue` with those items.
    #[must_use]
    pub fn random_album(&self, queue_feed_guids: &[String], mut seed: u64) -> RandomAlbum {
        if !self.library_read {
            return RandomAlbum::NotAvailable {
                reason: QueueToolReason::LibraryNotRead,
            };
        }
        let mut candidates: Vec<_> = self
            .contents
            .releases
            .iter()
            .filter(|release| is_queue_album(release))
            .collect();
        if candidates.is_empty() {
            return RandomAlbum::NotAvailable {
                reason: QueueToolReason::NoAlbumInLibrary,
            };
        }
        let queued: HashSet<_> = queue_feed_guids.iter().map(String::as_str).collect();
        candidates.retain(|release| !queued.contains(release.feed_guid.as_str()));
        if candidates.is_empty() {
            return RandomAlbum::NotAvailable {
                reason: QueueToolReason::AllAlbumsInQueue,
            };
        }
        let show = self.remote.shows_explicit();
        candidates.retain(|release| {
            release
                .tracks
                .iter()
                .any(|track| playable_track(track, show))
        });
        if candidates.is_empty() {
            return RandomAlbum::NotAvailable {
                reason: QueueToolReason::NothingToAdd,
            };
        }
        let index = crate::shuffle::shuffle_index(candidates.len() as u64, &mut seed);
        RandomAlbum::Available {
            release: Box::new(playable_release(candidates[index], show)),
        }
    }

    /// `true` when the Library has a release with this feed GUID. It builds no view.
    #[must_use]
    pub fn contains_feed(&self, feed_guid: &str) -> bool {
        self.contents.contains_feed(feed_guid)
    }

    /// `true` when the Library has a track with this track GUID. It builds no view.
    #[must_use]
    pub fn contains_track(&self, track_guid: &str) -> bool {
        self.contents.contains_track(track_guid)
    }

    /// Gives the GUIDs of the podcast tracks in the Library
    #[must_use]
    pub fn podcast_track_guids(&self) -> Vec<String> {
        self.contents
            .releases
            .iter()
            .flat_map(|release| &release.tracks)
            .chain(&self.contents.single_tracks)
            .filter(|track| track.download_group() == crate::MediumGroup::Podcast)
            .map(|track| track.track_guid.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    /// `true` when a follow has this kind and key. It builds no view.
    #[must_use]
    pub fn is_followed(&self, kind: FollowKind, key: &str) -> bool {
        self.follows.is_followed(kind, key)
    }

    /// Gives the rows of the **Live** section of an artist page
    ///
    /// The app calls this method only for an artist follow.
    /// The app calls this method again after each Library change and after each new Live tab view.
    #[must_use]
    pub fn live_rows(
        &self,
        kind: FollowKind,
        key: &str,
        live_now: Vec<LiveTabRow>,
        starting_soon: Vec<LiveTabRow>,
    ) -> Vec<LiveTabRow> {
        if !self.is_followed(kind, key) {
            return Vec::new();
        }
        let Some(feed_guids) = self.followed.feed_guids(kind, key) else {
            return Vec::new();
        };
        live_now
            .into_iter()
            .chain(starting_soon)
            .filter(|row| feed_guids.iter().any(|guid| same_key(guid, &row.feed_guid)))
            .collect()
    }

    /// Gives the segment for the first show of the Library
    ///
    /// The app calls this method at the first show of the Library.
    /// Before `Load`, the method gives `None`. The app calls it again after `Load`.
    /// The method then keeps the first result for the app run.
    /// The segment that the person selects always wins.
    ///
    /// # Examples
    ///
    /// ```
    /// use musicindex_api::library::{LibraryEvent, LibraryModel, LibrarySegment};
    ///
    /// let mut model = LibraryModel::new();
    /// assert_eq!(model.first_segment(), None);
    /// model.update(LibraryEvent::Load { library: None, follows: None });
    /// assert_eq!(model.first_segment(), Some(LibrarySegment::Artists));
    /// ```
    #[must_use]
    pub fn first_segment(&mut self) -> Option<LibrarySegment> {
        if self.library_read && self.first_segment.is_none() {
            let new = self.view(Language::En).lists.new;
            self.first_segment = Some(if new.count > 0 {
                LibrarySegment::New
            } else {
                LibrarySegment::Artists
            });
        }
        self.first_segment
    }

    /// Gives all rows in Library sequence, with Unix dates
    #[must_use]
    pub fn view(&self, language: Language) -> LibraryView {
        let (artist_push_feeds, artist_push_feeds_known) = self.follows.artist_push_feeds();
        let mut view = LibraryView {
            explicit_unknown: false,
            private_feeds: self
                .contents
                .releases
                .iter()
                .filter_map(|r| {
                    Some(LibraryPrivateFeed {
                        feed_guid: r.feed_guid.clone(),
                        source: PrivateFeedSource::read(r.source.as_ref()?)?,
                    })
                })
                .collect(),
            has_artist_facts: self.remote.facts.is_some(),
            artist_facts_read_at: self.remote.facts_at,
            artist_facts_state: self.remote.facts_state(language),
            has_public_data: self.remote.saved_rows.is_some()
                && self.remote.public_rows().is_some(),
            public_filter: self.remote.public_filter(),
            followed_feeds: self.followed.feeds(&self.follows.follows),
            followed_feeds_by_follow: self.followed.feeds_by_follow(&self.follows.follows),
            artist_push_feeds,
            artist_push_feeds_known,
            followed_feeds_state: self.followed.state().view(language),
            followed_feeds_read_at: self.followed.read_at,
            followed_feeds_is_due: self.followed.due(),
            releases: self
                .contents
                .releases
                .iter()
                .cloned()
                .map(|release| release.map_date(|date| unix_date(&date)))
                .collect(),
            single_tracks: self
                .contents
                .single_tracks
                .iter()
                .cloned()
                .map(|track| track.map_date(|date| unix_date(&date)))
                .collect(),
            follows: self.follows.follows.clone(),
            all_tracks: self.contents.all_tracks(),
            lists: LibraryListsView::default(),
        };
        view.lists = self.lists(&view, language);
        view
    }
}

impl LibraryContents {
    /// Gives each track one time, with release tracks first
    #[must_use]
    pub fn all_tracks(&self) -> Vec<LibraryTrack> {
        let mut seen = HashSet::new();
        self.releases
            .iter()
            .flat_map(|release| &release.tracks)
            .chain(&self.single_tracks)
            .filter(|track| seen.insert(&track.track_guid))
            .cloned()
            .map(|track| track.map_date(|date| unix_date(&date)))
            .collect()
    }

    /// `true` when the Library has a release with this feed GUID
    #[must_use]
    pub fn contains_feed(&self, feed_guid: &str) -> bool {
        self.releases
            .iter()
            .any(|release| release.feed_guid == feed_guid)
    }

    /// `true` when the Library has a track with this track GUID
    #[must_use]
    pub fn contains_track(&self, guid: &str) -> bool {
        self.single_tracks
            .iter()
            .chain(self.releases.iter().flat_map(|release| &release.tracks))
            .any(|track| track.track_guid == guid)
    }

    fn add_track(&mut self, track: LibraryTrack<Number>) -> bool {
        let already_saved = self.contains_track(&track.track_guid);
        if let Some(show) = self.saved_show_mut(&track.feed_guid) {
            let identity = track.episode_identity();
            show.clear_removed_episode(identity);
            if already_saved
                || show
                    .tracks
                    .iter()
                    .any(|saved| stored::same_key(saved.episode_identity(), identity))
            {
                return false;
            }
            let index = episode_insert_index(&show.tracks, &track);
            show.tracks.insert(index, track);
        } else if already_saved {
            return false;
        } else {
            self.single_tracks.push(track);
        }
        true
    }

    fn saved_show_mut(&mut self, feed_guid: &str) -> Option<&mut LibraryRelease<Number>> {
        self.releases.iter_mut().find(|release| {
            release.feed_guid == feed_guid
                && release.download_group() == crate::MediumGroup::Podcast
        })
    }

    fn restore_episodes(&mut self, earlier: &LibraryRelease, track_guids: &[String]) {
        let Some(show) = self.saved_show_mut(&earlier.feed_guid) else {
            return;
        };
        let mut current_guids: Vec<_> = earlier
            .tracks
            .iter()
            .map(|track| {
                show.tracks
                    .iter()
                    .find(|saved| {
                        stored::same_key(saved.episode_identity(), track.episode_identity())
                    })
                    .map(|saved| saved.track_guid.clone())
            })
            .collect();
        let mut restored = HashSet::new();
        for (index, track) in earlier.tracks.iter().enumerate() {
            if !track_guids.contains(&track.track_guid) {
                continue;
            }
            show.clear_removed_episode(track.episode_identity());
            if current_guids[index].is_some() {
                continue;
            }
            let position = show
                .tracks
                .iter()
                .position(|saved| {
                    current_guids[index + 1..]
                        .iter()
                        .flatten()
                        .any(|guid| guid == &saved.track_guid)
                })
                .or_else(|| {
                    show.tracks
                        .iter()
                        .rposition(|saved| {
                            current_guids[..index]
                                .iter()
                                .flatten()
                                .any(|guid| guid == &saved.track_guid)
                        })
                        .map(|position| position + 1)
                })
                .unwrap_or(show.tracks.len());
            current_guids[index] = Some(track.track_guid.clone());
            restored.insert(track.track_guid.clone());
            show.tracks
                .insert(position, track.clone().map_date(stored_date));
        }
        self.single_tracks
            .retain(|track| !restored.contains(&track.track_guid));
    }

    fn add_release(&mut self, release: LibraryRelease<Number>) -> bool {
        let guids: HashSet<_> = release
            .tracks
            .iter()
            .map(|track| track.track_guid.clone())
            .collect();
        let release_changed = if let Some(index) = self
            .releases
            .iter()
            .position(|row| row.feed_guid == release.feed_guid)
        {
            let changed = self.releases[index] != release;
            self.releases[index] = release;
            changed
        } else {
            self.releases.push(release);
            true
        };
        let count = self.single_tracks.len();
        self.single_tracks
            .retain(|track| !guids.contains(&track.track_guid));
        release_changed || self.single_tracks.len() != count
    }

    fn remove_track(&mut self, guid: &str) {
        let mut removed = Vec::new();
        self.releases.retain_mut(|release| {
            if release.download_group() == crate::MediumGroup::Podcast {
                release.remove_episode(guid);
                true
            } else if release.tracks.iter().any(|track| track.track_guid == guid) {
                removed.extend(
                    release
                        .tracks
                        .iter()
                        .filter(|track| track.track_guid != guid)
                        .cloned(),
                );
                false
            } else {
                true
            }
        });
        self.single_tracks.retain(|track| track.track_guid != guid);
        for track in removed {
            if !self.contains_track(&track.track_guid) {
                self.single_tracks.push(track);
            }
        }
    }

    fn set_artist_inputs(&mut self, guid: &str, inputs: &LibraryArtistInputs) {
        for release in self
            .releases
            .iter_mut()
            .filter(|release| release.feed_guid == guid)
        {
            release.artist_inputs = Some(inputs.clone());
            for track in &mut release.tracks {
                track.artist_inputs = Some(inputs.clone());
            }
        }
        for track in self
            .single_tracks
            .iter_mut()
            .filter(|track| track.feed_guid == guid)
        {
            track.artist_inputs = Some(inputs.clone());
        }
    }

    fn with_type_words_again(&mut self) {
        for release in &mut self.releases {
            if release.is_private() {
                continue;
            }
            let count = i64::try_from(release.tracks.len()).unwrap_or(i64::MAX);
            release.type_word = type_word(
                release.group,
                &release.type_word,
                release.release_kind.as_deref(),
                release.track_count,
                count,
            );
            for track in &mut release.tracks {
                track.set_type_word_again(count);
            }
        }
        for track in &mut self.single_tracks {
            track.set_type_word_again(0);
        }
    }
}

fn episode_insert_index(tracks: &[LibraryTrack<Number>], episode: &LibraryTrack<Number>) -> usize {
    let Some(date) = episode.pub_date.as_ref().map(unix_date) else {
        return tracks.len();
    };
    let mut dates = tracks
        .iter()
        .enumerate()
        .filter_map(|(index, track)| Some((index, unix_date(track.pub_date.as_ref()?))));
    let Some((last_index, last)) = dates.next_back() else {
        return 0;
    };
    let first = dates.clone().next().map_or(last, |(_, date)| date);
    let oldest_first = first < last;
    dates
        .chain(std::iter::once((last_index, last)))
        .find(|(_, saved)| {
            if oldest_first {
                *saved > date
            } else {
                *saved < date
            }
        })
        .map_or(last_index + 1, |(index, _)| index)
}

fn is_queue_album(release: &LibraryRelease<Number>) -> bool {
    if !is_queue_music_release(release) {
        return false;
    }
    let stated = release.release_kind.as_deref();
    let kind = ReleaseKind::resolve_with_count(stated, release.track_count).unwrap_or_else(|| {
        ReleaseKind::resolve(stated.or(Some(&release.type_word)), release.tracks.len())
    });
    matches!(kind, ReleaseKind::Album | ReleaseKind::Ep)
        && release.tracks.iter().any(has_queue_media)
}

fn is_queue_music_release(release: &LibraryRelease<Number>) -> bool {
    // The Library stores private shows in the Music group with the Show type word.
    release.group == crate::MediumGroup::Music && release.type_word != "Show"
}

fn playable_release(release: &LibraryRelease<Number>, show: bool) -> LibraryRelease {
    let mut release = release.clone();
    release.tracks.retain(|track| playable_track(track, show));
    release.map_date(|date| unix_date(&date))
}

fn playable_track<D>(track: &LibraryTrack<D>, show: bool) -> bool {
    has_queue_media(track) && crate::play_block(track.is_explicit, show).is_none()
}

fn has_queue_media<D>(track: &LibraryTrack<D>) -> bool {
    if track.candidates.is_empty() {
        musicindex_feed::MediaCandidate::from_url(&track.audio_url).is_some()
    } else {
        track
            .candidates
            .iter()
            .any(|media| !media.sources.is_empty())
    }
}

impl LibraryTrack<Number> {
    fn set_type_word_again(&mut self, stored_track_count: i64) {
        if self.is_private() {
            return;
        }
        self.type_word = match self.group {
            crate::MediumGroup::Podcast => STORED_EPISODE_WORD.to_owned(),
            crate::MediumGroup::Music => type_word(
                self.group,
                &self.type_word,
                self.release_kind.as_deref(),
                self.track_count,
                stored_track_count,
            ),
        };
    }
}

/// Gives the release type word from the group, release type, track count, or stored word
/// (musicindex ADR 0149 R-PODSEARCH-5 item 1).
#[must_use]
pub fn type_word(
    group: crate::MediumGroup,
    stored: &str,
    kind: Option<&str>,
    count: Option<i64>,
    stored_track_count: i64,
) -> String {
    if kind.is_some() || count.is_some() {
        stored_release_type_word(group, kind, count).to_owned()
    } else if stored == "Release" {
        stored_release_type_word(
            group,
            None,
            (stored_track_count > 0).then_some(stored_track_count),
        )
        .to_owned()
    } else {
        stored.to_owned()
    }
}

fn stored_release_type_word(
    group: crate::MediumGroup,
    kind: Option<&str>,
    count: Option<i64>,
) -> &'static str {
    if group == crate::MediumGroup::Podcast {
        return "Show";
    }
    match ReleaseKind::resolve_with_count(kind, count) {
        Some(ReleaseKind::Album) => "Album",
        Some(ReleaseKind::Ep) => "EP",
        Some(ReleaseKind::Single) => "Single",
        None => "",
    }
}

fn stored_track_type_word(
    group: crate::MediumGroup,
    kind: Option<&str>,
    count: Option<i64>,
) -> &'static str {
    match group {
        crate::MediumGroup::Podcast => STORED_EPISODE_WORD,
        crate::MediumGroup::Music => stored_release_type_word(group, kind, count),
    }
}

/// Gives the display text of a stored Library type word
#[must_use]
pub fn stored_type_word_text(type_word: &str, language: Language) -> String {
    let message = match type_word {
        "Album" => Message::KindAlbum,
        "EP" => Message::KindEp,
        "Single" => Message::KindSingle,
        "Release" => Message::RowRelease,
        "Show" => Message::RowShow,
        STORED_EPISODE_WORD => Message::RowEpisode,
        "Track" => Message::RowTrack,
        "Playlist" => Message::RowPlaylist,
        _ => return type_word.to_owned(),
    };
    language.text(message, &[])
}

/// The followed feed GUIDs of one follow, identified by its kind and key
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct LibraryFollowFeeds {
    /// The follow kind.
    pub kind: FollowKind,
    /// The follow key.
    pub key: String,
    /// The feed GUIDs of the last read of this follow.
    pub feed_guids: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(rows: &[String], cursor: Option<&str>) -> Vec<u8> {
        let pagination = cursor.map_or_else(
            || r#"{"has_more":false,"cursor":null}"#.to_owned(),
            |c| format!(r#"{{"has_more":true,"cursor":"{c}"}}"#),
        );
        format!(
            r#"{{"data":[{}],"pagination":{pagination},"meta":{{"api_version":"v1","node_pubkey":"test"}}}}"#,
            rows.join(",")
        )
        .into_bytes()
    }
    fn feed(guid: &str) -> String {
        format!(
            r#"{{"feed_guid":"{guid}","title":"{guid}","copy_count":0,"created_at":0,"updated_at":0,"explicit":false,"feed_url":"https://example.org/feed"}}"#
        )
    }
    fn new_model() -> LibraryModel {
        let mut model = LibraryModel::with_base_url("https://node.example");
        model.update(LibraryEvent::NodeOptions {
            options: crate::node_options(
                200,
                br#"{"capabilities":["playlist_links"],"include_params":{"feed_list":["link_facts"]}}"#,
            ),
        });
        model
    }
    fn response(request: u64, status: u16, now_ms: u64, body: Vec<u8>) -> LibraryEvent {
        LibraryEvent::Response {
            request,
            status,
            retry_after: (status == 429).then(|| "30".into()),
            body,
            now_ms,
        }
    }
    fn sends(effects: &[LibraryEffect]) -> Vec<(u64, String)> {
        effects
            .iter()
            .filter_map(|e| match e {
                LibraryEffect::Send { request, url } => Some((*request, url.clone())),
                _ => None,
            })
            .collect()
    }
    fn wakes(effects: &[LibraryEffect]) -> Vec<u64> {
        effects
            .iter()
            .filter_map(|e| match e {
                LibraryEffect::WakeAt { at_ms } => Some(*at_ms),
                _ => None,
            })
            .collect()
    }
    fn facts(now_ms: u64, unix_secs: i64) -> LibraryEvent {
        LibraryEvent::ReadArtistFacts {
            now_ms,
            unix_secs,
            refresh: false,
        }
    }

    #[test]
    fn facts_resume_at_the_first_page_after_a_transport_failure() {
        let mut model = new_model();
        let first = sends(&model.update(facts(0, 0)));
        let [(request, first_url)] = first.as_slice() else {
            panic!("Expected one facts request");
        };
        let second = sends(&model.update(response(
            *request,
            200,
            0,
            page(&[feed("partial")], Some("next")),
        )));
        assert_eq!(second, [(2, format!("{first_url}&cursor=next"))]);
        let repeat = sends(&model.update(LibraryEvent::NetworkFailed { request: 2 }));
        assert_eq!(repeat, [(3, second[0].1.clone())]);
        assert_eq!(
            model.update(LibraryEvent::NetworkFailed { request: 3 }),
            [] as [LibraryEffect; 0]
        );
        assert_eq!(
            model.view(Language::En).artist_facts_state,
            crate::ListState::Failed {
                text: crate::unavailable_text(Language::En),
                failure: crate::ReadFailure::Transport,
            }
        );
        assert_eq!(
            sends(&model.update(LibraryEvent::AppResumed)),
            [(4, first_url.clone())]
        );
        assert_eq!(
            model.update(response(4, 200, 1, page(&[feed("complete")], None))),
            [] as [LibraryEffect; 0]
        );
        assert_eq!(
            model.remote.facts.as_ref().unwrap().publishers[0].feed_guid,
            "complete"
        );
        assert_eq!(model.remote.facts.as_ref().unwrap().publishers.len(), 1);
        assert_eq!(
            model.update(LibraryEvent::AppResumed),
            [] as [LibraryEffect; 0]
        );
    }

    #[test]
    fn catalog_filter_keeps_saved_library_rows() {
        let mut model = LibraryModel::new();
        model.update(LibraryEvent::Load {
            library: Some(br#"{
                "releases": [{
                    "feedGuid": "album", "title": "Example Album", "artist": "Ada", "typeWord": "Album",
                    "tracks": [{
                        "feedGuid": "album", "trackGuid": "song", "title": "Song", "artist": "Ada",
                        "releaseTitle": "Example Album", "typeWord": "Track", "audioURL": "https://example.org/song.mp3"
                    }]
                }],
                "singleTracks": [{
                    "feedGuid": "show", "trackGuid": "episode", "title": "Episode", "artist": "Ada",
                    "releaseTitle": "Show", "typeWord": "Episode", "group": "podcast",
                    "audioURL": "https://example.org/episode.mp3"
                }]
            }"#.to_vec()),
            follows: None,
        });
        model.update(LibraryEvent::Search {
            text: "title:example".into(),
        });
        let before = model.view(Language::En).lists;
        assert_ne!(before.releases, []);
        assert_ne!(before.tracks, []);
        assert_ne!(before.podcasts.episodes, []);
        assert_ne!(before.search, []);
        let episodes = model.show_episodes("show");
        assert_ne!(episodes, []);

        model.update(LibraryEvent::Filter {
            filter: Some(crate::ListFilter {
                show_explicit: false,
                saved: musicindex_search::saved_filter::SavedFilter::parse("-artist:Ada").unwrap(),
                fields: musicindex_search::saved_filter::FilterFields::default(),
            }),
        });

        let after = model.view(Language::En).lists;
        assert_eq!(before.releases, after.releases);
        assert_eq!(before.tracks, after.tracks);
        assert_eq!(before.podcasts, after.podcasts);
        assert_eq!(before.search, after.search);
        assert_eq!(episodes, model.show_episodes("show"));
    }

    #[test]
    fn membership_calls_equal_the_view_with_an_active_search() {
        let mut model = LibraryModel::new();
        model.update(LibraryEvent::Load {
            library: Some(
                include_bytes!("../../cases/library/iphone-library-current.json").to_vec(),
            ),
            follows: Some(include_bytes!("../../cases/library/iphone-follows.json").to_vec()),
        });
        model.update(LibraryEvent::Search {
            text: "no such words".into(),
        });
        let view = model.view(Language::En);
        assert_eq!(view.lists.search, []);
        for guid in [
            "fixture-release",
            "fixture-1",
            "fixture-single",
            "private:00000000-0000-0000-0000-000000000005",
            "absent",
        ] {
            assert_eq!(
                model.contains_feed(guid),
                view.contains_feed(guid),
                "{guid}"
            );
            assert_eq!(
                model.contains_track(guid),
                view.contains_track(guid),
                "{guid}"
            );
        }
        assert!(model.contains_feed("fixture-release"));
        assert!(model.contains_track("fixture-2"));
        assert!(model.contains_track("private:00000000-0000-0000-0000-000000000005"));
        let decomposed = "cafe\u{301}";
        model.update(LibraryEvent::Follow {
            follow: Follow {
                kind: FollowKind::ArtistName,
                key: "caf\u{e9}".into(),
                name: "Cafe".into(),
            },
        });
        let view = model.view(Language::En);
        for kind in [
            FollowKind::ArtistName,
            FollowKind::ArtistPublisher,
            FollowKind::Playlist,
            FollowKind::Curator,
            FollowKind::Release,
        ] {
            for key in ["artistName", "playlist", "curator", decomposed, "absent"] {
                assert_eq!(
                    model.is_followed(kind, key),
                    view.is_followed(kind, key),
                    "{kind:?} {key}"
                );
            }
        }
        assert!(model.is_followed(FollowKind::ArtistName, decomposed));
    }

    #[test]
    fn a_429_pause_covers_the_followed_facts_and_public_reads() {
        let mut model = new_model();
        model.update(LibraryEvent::Follow {
            follow: Follow {
                kind: FollowKind::Curator,
                key: "c".into(),
                name: "C".into(),
            },
        });
        let effects = model.update(LibraryEvent::ReadPublicData {
            now_ms: 0,
            unix_secs: 0,
        });
        let [(request, _)] = sends(&effects)[..] else {
            panic!("one curator request: {effects:?}")
        };
        let effects = model.update(response(request, 429, 0, page(&[], None)));
        assert_eq!(wakes(&effects), [30_000]);
        let effects = model.update(LibraryEvent::ReadFollowedFeeds {
            now_ms: 1000,
            unix_secs: 1,
            refresh: false,
        });
        assert!(
            sends(&effects).is_empty(),
            "Swift has one pause for all routes"
        );
        assert_eq!(wakes(&effects), [30_000]);
        let effects = model.update(LibraryEvent::Clock {
            now_ms: 30_000,
            unix_secs: 30,
            day_start_secs: 0,
        });
        let urls: Vec<_> = sends(&effects).into_iter().map(|s| s.1).collect();
        assert!(
            urls.iter().any(|u| u.contains("playlist-publishers")),
            "{urls:?}"
        );
        assert!(urls.iter().any(|u| u.contains("/v1/feeds/c?")), "{urls:?}");

        let mut model = new_model();
        model.update(LibraryEvent::Follow {
            follow: Follow {
                kind: FollowKind::Curator,
                key: "c".into(),
                name: "C".into(),
            },
        });
        let effects = model.update(LibraryEvent::ReadFollowedFeeds {
            now_ms: 0,
            unix_secs: 0,
            refresh: false,
        });
        let [(request, _)] = sends(&effects)[..] else {
            panic!("one followed request: {effects:?}")
        };
        model.update(response(request, 429, 0, page(&[], None)));
        let effects = model.update(facts(1000, 1));
        assert!(sends(&effects).is_empty(), "the reverse order also pauses");
        assert_eq!(wakes(&effects), [30_000]);
    }

    #[test]
    fn the_read_intervals_use_elapsed_time() {
        let mut model = new_model();
        let effects = model.update(facts(0, 10_000));
        let [(request, _)] = sends(&effects)[..] else {
            panic!("one facts request: {effects:?}")
        };
        model.update(response(request, 200, 0, page(&[feed("a")], None)));
        model.update(LibraryEvent::ReadFollowedFeeds {
            now_ms: 0,
            unix_secs: 10_000,
            refresh: false,
        });
        assert!(!model.view(Language::En).followed_feeds_is_due);
        assert!(
            sends(&model.update(facts(1000, 20_000))).is_empty(),
            "a forward wall clock change does not expire the facts"
        );
        assert!(!model.view(Language::En).followed_feeds_is_due);
        model.update(LibraryEvent::Clock {
            now_ms: FOLLOWED_READ_INTERVAL_SECS.unsigned_abs() * 1000 - 1,
            unix_secs: 20_000,
            day_start_secs: 0,
        });
        assert!(!model.view(Language::En).followed_feeds_is_due);
        model.update(LibraryEvent::Clock {
            now_ms: FOLLOWED_READ_INTERVAL_SECS.unsigned_abs() * 1000,
            unix_secs: 10_000,
            day_start_secs: 0,
        });
        assert!(model.view(Language::En).followed_feeds_is_due);
        assert_eq!(
            sends(&model.update(facts(3_600_000, 10_000))).len(),
            1,
            "a backward wall clock change does not keep the facts"
        );
    }

    #[test]
    fn the_paged_reads_keep_each_page() {
        let mut model = new_model();
        let effects = model.update(facts(0, 0));
        let [(request, _)] = sends(&effects)[..] else {
            panic!("one facts request: {effects:?}")
        };
        let effects = model.update(response(request, 200, 0, page(&[feed("a")], Some("next"))));
        let [(request, _)] = sends(&effects)[..] else {
            panic!("a second facts page: {effects:?}")
        };
        model.update(response(request, 200, 0, page(&[feed("b")], None)));
        let guids: Vec<_> = model.remote.facts.as_ref().map_or(vec![], |f| {
            f.publishers.iter().map(|p| p.feed_guid.as_str()).collect()
        });
        assert_eq!(guids, ["a", "b"]);

        let mut effects = model.update(LibraryEvent::ReadPublicData {
            now_ms: 0,
            unix_secs: 0,
        });
        for (rows, cursor) in [
            (vec![feed("c1")], Some("c2")),
            (vec![feed("c2")], None),
            (vec![], None),
        ] {
            let [(request, _)] = sends(&effects)[..] else {
                panic!("one public request: {effects:?}")
            };
            effects = model.update(response(request, 200, 0, page(&rows, cursor)));
        }
        let guids: Vec<_> = model.remote.saved_rows.as_ref().map_or(vec![], |d| {
            d.curators.iter().map(|c| c.feed_guid.as_str()).collect()
        });
        assert_eq!(guids, ["c1", "c2"]);
    }
}

/// A private release and its latest fetch source
#[derive(Clone, Debug, PartialEq)]
pub struct LibraryPrivateFeed {
    /// The key of the release.
    pub feed_guid: String,
    /// The source of the latest fetch.
    pub source: PrivateFeedSource,
}

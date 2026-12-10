//! The Library step function (musicindex ADR 0125 and Rainbrook ADR 0044).
//!
//! The app reads the files and does each save effect. This module has no I/O.

mod add;
mod artists;
mod followed;
pub use add::{
    LibraryAddError, LibraryAddItems, LibraryAddTarget, library_add_items, library_add_tracks,
};
pub use followed::FOLLOWED_READ_INTERVAL_SECS;
mod lists;
mod stored;
pub use artists::{LibraryArtistKind, LibraryArtistRoute, LibraryArtistRow};
pub use lists::{LibraryList, LibraryListsView, LibrarySearchRow, LibrarySection, ListSort};
pub use stored::{
    APPLE_EPOCH_OFFSET, Follow, FollowKind, FollowList, LibraryArtistInputs, LibraryContents,
    LibraryPublisher, LibraryRelease, LibraryTrack,
};

use musicindex_publisher::row_text::release_type_word;
use serde_json::Number;
use std::collections::HashSet;
use stored::{same_key, stored_date, unix_date};

/// An input to the Library step function
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LibraryEvent {
    /// Sets the saved catalog filter for followed feed reads.
    Filter { filter: Option<crate::ListFilter> },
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
    /// Gives the two app clocks.
    Clock { now_ms: u64, unix_secs: i64 },
    /// Adds the resolved items.
    Add { items: LibraryAddItems },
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
    /// Removes a track and keeps the other release tracks as single tracks.
    RemoveTrack { track_guid: String },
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
    /// Sets the saved filter text.
    SavedFilter { text: String },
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
}

/// The Library rows in stored sequence, with Unix dates
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryView {
    /// The followed feed GUIDs in follow sequence, without duplicates.
    pub followed_feeds: Vec<String>,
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
            followed_feeds: Vec::new(),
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

/// The Library contents and follows, with no file access
#[derive(Debug)]
pub struct LibraryModel {
    followed: followed::Followed,
    contents: LibraryContents,
    follows: FollowList,
    sorts: [ListSort; 3],
    saved_text: String,
    search_text: String,
    message_ids: Option<HashSet<String>>,
}

impl Default for LibraryModel {
    fn default() -> Self {
        Self {
            followed: followed::Followed::default(),
            contents: LibraryContents::default(),
            follows: FollowList::default(),
            sorts: [ListSort::AToZ, ListSort::Newest, ListSort::Newest],
            saved_text: String::new(),
            search_text: String::new(),
            message_ids: None,
        }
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
        model
    }

    fn add(&mut self, items: LibraryAddItems) {
        match items {
            LibraryAddItems::Release { release } => {
                self.contents.add_release(release.map_date(stored_date));
            }
            LibraryAddItems::Tracks { tracks } => {
                for track in tracks {
                    self.contents.add_track(track.map_date(stored_date));
                }
            }
        }
    }

    fn read_event(&mut self, event: &LibraryEvent) -> Option<Vec<LibraryEffect>> {
        let mut requests = Vec::new();
        match event {
            LibraryEvent::Filter { filter } => self.followed.filter.clone_from(filter),
            LibraryEvent::ReadFollowedFeeds {
                now_ms,
                unix_secs,
                refresh,
            } => {
                self.followed.now_ms = *now_ms;
                self.followed.unix_secs = *unix_secs;
                self.followed.clock(&mut requests);
                self.followed.start(*refresh, &mut requests);
            }
            LibraryEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            } => {
                self.followed.now_ms = *now_ms;
                self.followed.response(
                    *request,
                    crate::request::Response {
                        status: *status,
                        retry_after: retry_after.as_deref(),
                        body,
                        now_ms: *now_ms,
                    },
                    &mut requests,
                );
            }
            LibraryEvent::NetworkFailed { request } => self.followed.network_failed(*request),
            LibraryEvent::Clock { now_ms, unix_secs } => {
                self.followed.now_ms = *now_ms;
                self.followed.unix_secs = *unix_secs;
                self.followed.clock(&mut requests);
            }
            LibraryEvent::Closed => self.followed.closed(),
            LibraryEvent::AppPaused => self.followed.pause(),
            LibraryEvent::AppResumed => self.followed.resume(&mut requests),
            _ => return None,
        }
        self.followed.drive(&self.follows.follows, &mut requests);
        Some(
            requests
                .into_iter()
                .map(|effect| match effect {
                    crate::ListEffect::Send { request, url } => {
                        LibraryEffect::Send { request, url }
                    }
                    crate::ListEffect::WakeAt { at_ms } => LibraryEffect::WakeAt { at_ms },
                })
                .collect(),
        )
    }

    /// Applies one event and gives the effects for the app
    pub fn update(&mut self, event: LibraryEvent) -> Vec<LibraryEffect> {
        if let Some(effects) = self.read_event(&event) {
            return effects;
        }
        match &event {
            LibraryEvent::Sort { list, sort } => {
                self.sorts[list.index()] = *sort;
                return vec![];
            }
            LibraryEvent::SavedFilter { text } => {
                self.saved_text.clone_from(text);
                return vec![];
            }
            LibraryEvent::Search { text } => {
                self.search_text.clone_from(text);
                return vec![];
            }
            LibraryEvent::SearchMessage { shown } => {
                if *shown && self.message_ids.is_none() {
                    self.message_ids = Some(
                        self.view()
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
        let follows_before = self.follows.clone();
        match event {
            LibraryEvent::Add { items } => self.add(items),
            LibraryEvent::AddRelease { release } => {
                self.contents.add_release(release.map_date(stored_date));
            }
            LibraryEvent::AddTrack { track } => {
                self.contents.add_track(track.map_date(stored_date));
            }
            LibraryEvent::RemoveRelease { feed_guid } => self
                .contents
                .releases
                .retain(|release| release.feed_guid != feed_guid),
            LibraryEvent::RemoveTrack { track_guid } => self.contents.remove_track(&track_guid),
            LibraryEvent::SetArtistInputs { feed_guid, inputs } => {
                self.contents.set_artist_inputs(&feed_guid, &inputs);
            }
            LibraryEvent::Follow { follow } => {
                if !self.follows.is_followed(follow.kind, &follow.key) {
                    self.follows.follows.push(follow);
                }
            }
            LibraryEvent::Unfollow { kind, key } => self
                .follows
                .follows
                .retain(|follow| follow.kind != kind || !same_key(&follow.key, &key)),
            LibraryEvent::Filter { .. }
            | LibraryEvent::ReadFollowedFeeds { .. }
            | LibraryEvent::Response { .. }
            | LibraryEvent::NetworkFailed { .. }
            | LibraryEvent::Clock { .. }
            | LibraryEvent::Sort { .. }
            | LibraryEvent::SavedFilter { .. }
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
            effects.push(LibraryEffect::SaveLibrary {
                json: self.contents.write(),
            });
        }
        if follows_before != self.follows {
            effects.push(LibraryEffect::SaveFollows {
                json: self.follows.write(),
            });
        }
        if follows_before != self.follows {
            self.drive_follows(&mut effects);
        }
        effects
    }

    fn load(&mut self, library: Option<&[u8]>, follows: Option<&[u8]>) -> Vec<LibraryEffect> {
        self.contents = LibraryContents::read(library);
        self.follows = FollowList::read(follows);
        self.followed.retain(&self.follows.follows);
        let before = self.contents.clone();
        self.contents.with_type_words_again();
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
        self.followed.drive(&self.follows.follows, &mut requests);
        effects.extend(requests.into_iter().map(|effect| match effect {
            crate::ListEffect::Send { request, url } => LibraryEffect::Send { request, url },
            crate::ListEffect::WakeAt { at_ms } => LibraryEffect::WakeAt { at_ms },
        }));
    }

    /// Gives all rows in Library sequence, with Unix dates
    #[must_use]
    pub fn view(&self) -> LibraryView {
        let mut view = LibraryView {
            followed_feeds: self.followed.feeds(&self.follows.follows),
            followed_feeds_state: self.followed.state(),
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
        view.lists = self.lists(&view);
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

    fn contains_track(&self, guid: &str) -> bool {
        self.single_tracks
            .iter()
            .chain(self.releases.iter().flat_map(|release| &release.tracks))
            .any(|track| track.track_guid == guid)
    }

    fn add_track(&mut self, track: LibraryTrack<Number>) {
        if !self.contains_track(&track.track_guid) {
            self.single_tracks.push(track);
        }
    }

    fn add_release(&mut self, release: LibraryRelease<Number>) {
        let guids: HashSet<_> = release
            .tracks
            .iter()
            .map(|track| track.track_guid.clone())
            .collect();
        if let Some(index) = self
            .releases
            .iter()
            .position(|row| row.feed_guid == release.feed_guid)
        {
            self.releases[index] = release;
        } else {
            self.releases.push(release);
        }
        self.single_tracks
            .retain(|track| !guids.contains(&track.track_guid));
    }

    fn remove_track(&mut self, guid: &str) {
        let mut removed = Vec::new();
        self.releases.retain(|release| {
            if release.tracks.iter().any(|track| track.track_guid == guid) {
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
            self.add_track(track);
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
                &release.type_word,
                release.release_kind.as_deref(),
                release.track_count,
                count,
            );
            for track in &mut release.tracks {
                track.type_word = type_word(
                    &track.type_word,
                    track.release_kind.as_deref(),
                    track.track_count,
                    count,
                );
            }
        }
        for track in &mut self.single_tracks {
            if track.is_private() {
                continue;
            }
            track.type_word = type_word(
                &track.type_word,
                track.release_kind.as_deref(),
                track.track_count,
                0,
            );
        }
    }
}

/// Gives the type word from the stated kind, count, or earlier stored word
#[must_use]
pub fn type_word(
    stored: &str,
    kind: Option<&str>,
    count: Option<i64>,
    stored_track_count: i64,
) -> String {
    if kind.is_some() || count.is_some() {
        release_type_word(Some("music"), kind, count)
            .unwrap_or_default()
            .to_owned()
    } else if stored == "Release" {
        release_type_word(
            Some("music"),
            None,
            (stored_track_count > 0).then_some(stored_track_count),
        )
        .unwrap_or_default()
        .to_owned()
    } else {
        stored.to_owned()
    }
}

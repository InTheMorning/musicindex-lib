//! The musicindex API client in the view model form (musicindex ADR 0125).
//!
//! The crate holds the routes, the types, the paging, the 429 pause, the join
//! of equal requests and the list state (R-API-1). It makes no network call and
//! reads no clock (musicindex ADR 0121 R-IO-1). The app sends each request of a
//! [`ListEffect::Send`], runs the timer of a [`ListEffect::WakeAt`]
//! and gives each result back as an event.
//!
//! [`generated`] holds the response types. `musicindex-api-codegen` writes it
//! from the pinned stophammer `OpenAPI` document (R-API-3).

#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic, missing_docs, rustdoc::all)]
pub mod generated;
pub mod paging;
pub mod search_list;
mod song;
mod url;

pub use search_list::{
    ALL_ROW_LIMIT, RowTarget, SearchAllView, SearchList, SearchListEvent, SearchListOptions,
    SearchListRow, SearchListView, SearchScope, SearchScopeView,
};
#[doc(inline)]
pub use song::{Song, first_text};

mod request;
use musicindex_language::{Language, Message};
pub use request::{ListEffect, ListState, ReadFailure, no_podcasts_text, unavailable_text};

pub mod letter_rail;
pub use letter_rail::{rail_letter_at, rail_letter_step, rail_letters, rail_marked_letter};

pub mod artist_browse;
pub mod artist_names;
pub mod artwork;
pub mod info_menu;
pub mod information;
pub mod node_options;
pub mod phone_list;
pub mod play_feed;
pub mod recent_feeds;
pub mod recent_tracks;
pub mod release_sections;
pub mod singles_group;
pub use artist_browse::{
    ArtistBrowseEvent, ArtistBrowseGroup, ArtistBrowseJump, ArtistBrowseList, ArtistBrowseRow,
    ArtistBrowseView, PublisherBrowseGroup,
};
pub use artist_names::{
    ArtistNameListRow, ArtistNamesEvent, ArtistNamesList, ArtistNamesView, NAME_ROW_LIMIT,
};
pub use artwork::{EntityArtwork, entity_artwork};
pub use info_menu::{
    InfoMenuAction, InfoMenuEntry, InfoMenuGroup, InfoMenuInput, InfoMenuState, InfoMenuStation,
    TrackSong, info_menu_state, info_menu_support_links, payload_group, track_song_select,
};
pub use node_options::{
    NodeOptions, NodeOptionsEvent, NodeOptionsRead, NodeOptionsState, NodeOptionsView,
    node_options, node_options_url,
};
pub use phone_list::{
    LibraryMenuState, ListArrangement, ListLayout, ListMenu, ListMenuChoice, ListMenuEntry,
    ListMenuGroup, ListRowFacts, ListSelections, ListShow, PhoneList, library_episodes_list,
    library_list_menu, list_arrangement,
};
pub use play_feed::{PlayFeed, PlayFeedArtist, play_feed_url, read_play_feed};
pub use recent_feeds::{
    PublisherLink, RecentFeedRow, RecentFeedsEvent, RecentFeedsList, RecentFeedsQuery,
    RecentFeedsView, ReleaseFilter, ReleaseFilterOption,
};
pub use recent_tracks::{RecentTrackRow, RecentTracksEvent, RecentTracksList, RecentTracksView};
pub use release_sections::{ReleaseSection, ReleaseSectionKind};
pub use singles_group::{
    RecentFeedItem, SinglesGroup, SinglesPage, SpanDay, singles_group_label, singles_page_list,
    singles_span_text,
};
pub use url::is_private_key;

pub mod live_tab;
pub use live_tab::{
    LiveSegment, LiveSegmentView, LiveTabEvent, LiveTabList, LiveTabRow, LiveTabSection,
    LiveTabView, READ_INTERVAL_MS, RECENTLY_LIVE_SECS,
};

pub mod play_block;
pub use play_block::{PlayBlock, play_block};

pub mod list_filter;
pub use list_filter::{FilterState, ListFilter, filtered_request, list_filter_params};

pub mod feed_page;
pub use feed_page::{
    FeedLiveRow, FeedPage, FeedPageEvent, FeedPageHeader, FeedPageItem, FeedPageKind,
    FeedPageLibraryTrack, FeedPageRelease, FeedPageRow, FeedPageView, PageKind, PageQueue,
    PageSubtitle, PageWork, PageWorks, library_track, page_queue,
};

pub mod row_lines;
pub use row_lines::{
    RowCountKind, RowDatePart, RowItem, RowItemKind, RowLine, RowLineDot, RowList, RowListening,
    RowListeningLook, RowLive, RowPart, row_lines, row_listening_look,
};

pub mod library;
pub use library::{
    LibraryEffect, LibraryEvent, LibraryModel, LibraryPushFeed, LibraryView, PlaylistsEffect,
    PlaylistsEvent, PlaylistsModel, PlaylistsView, SavedItems,
};

pub mod pill;
pub use pill::{
    AddedTo, Addition, Pill, PillEvent, PillModel, PillView, Removal, RemovedItem, SHORT_PILL_MS,
    UNDO_PILL_MS, UndoEnd, UndoPillTime, UpNextPlace,
};

pub mod player;

pub mod push;
pub use push::{
    PushBell, PushChoices, PushEvent, PushFeed, PushInputs, PushReadError, PushView,
    push_bell_label, push_bell_remove_label, push_station_feeds,
};

pub mod push_registration;
pub use push_registration::{
    DeviceAddress, PushMessage, PushMethod, PushPlatform, PushRegistration, PushRegistrationEffect,
    PushRegistrationEvent, PushRegistrationState, PushRegistrationView, PushTarget, push_message,
};

pub mod start_time;
pub use start_time::{StartTime, start_time_text};

pub mod station;
pub use station::{
    AddressError, FeedStationState, MAXIMUM_STATION_COUNT, MediumGroup, Station, StationDeletion,
    StationError, StationEvent, StationKind, StationList, StationListView, StationPlay,
    StationReadError, StationResult, StationRow, StationRowState, StationSource, StationState,
    TypedStream, feed_station_state, station_error_text, station_live_now_text, station_next_text,
    station_stream_text,
};

pub mod boost;

/// Download rules with no platform I/O.
pub mod download;

pub mod report;
pub use report::{
    ReportKind, ReportMessage, ReportSubject, content_concern_label, live_statement, report_label,
    report_message,
};

pub mod page_header;
#[doc(inline)]
pub use page_header::{
    ArtistRelease, PageActions, PageButton, PageButtonAction, PageButtonState, PageDatePart,
    PageDownloads, PageFooter, PageLibrary, PageLineDate, PageMenuItem, PageMetadataLine, PagePlay,
    PageRightIcon, PageTrackDownload, REVERSE_FROM, ReverseItem, artist_metadata_line,
    artist_play_items, can_move_rows, has_reverse, page_actions, page_button, page_follow_word,
    page_metadata_text, page_total_text, plain_description, playlist_metadata_line,
    release_metadata_line, reverse_item, track_order,
};

pub mod shuffle;
pub use shuffle::{ShuffleKey, shuffle_order};

/// A tab in the browse view
///
/// The app hides Tracks when [`NodeOptions::recent_tracks`] is `false`.
/// The app applies its existing visibility rule for Podcasts.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum BrowseTab {
    /// The recent releases.
    Releases,
    /// The artists.
    Artists,
    /// The recent tracks.
    Tracks,
    /// The podcasts.
    Podcasts,
    /// The Backstage publishers.
    Backstage,
}

impl BrowseTab {
    /// The tabs in the sequence of the browse view.
    pub const ALL: [Self; 5] = [
        Self::Releases,
        Self::Artists,
        Self::Tracks,
        Self::Podcasts,
        Self::Backstage,
    ];

    /// Gives the title of the browse tab
    #[must_use]
    pub fn title(self, language: Language) -> String {
        let message = match self {
            Self::Releases => Message::ScopeReleases,
            Self::Artists => Message::ScopeArtists,
            Self::Tracks => Message::ScopeTracks,
            Self::Podcasts => Message::ScopePodcasts,
            Self::Backstage => Message::ScopeBackstage,
        };
        language.text(message, &[])
    }
}

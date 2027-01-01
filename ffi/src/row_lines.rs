//! The bindings for the parts of a row line

use musicindex_api as api;
use musicindex_language::Language;

use crate::publisher::{LinkState, RowDotColor};

/// The binding of a row line
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct RowLine {
    /// The optional dot before the first part.
    pub dot: Option<RowLineDot>,
    /// The parts in display sequence.
    pub parts: Vec<RowPart>,
}

impl From<api::RowLine> for RowLine {
    fn from(value: api::RowLine) -> Self {
        Self {
            dot: value.dot.map(Into::into),
            parts: value.parts.into_iter().map(Into::into).collect(),
        }
    }
}

/// The binding of a row line dot
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct RowLineDot {
    /// The color of the dot.
    pub color: RowDotColor,
    /// The app draws a hollow dot when this value is `true`.
    pub hollow: bool,
}

/// One value in a row line
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum RowPart {
    /// The type of the item.
    Type {
        /// The type word in the language of the labels.
        word: String,
    },
    /// A date that the app writes in the language of the labels and in the reader's time zone.
    Date {
        /// The date in Unix seconds.
        unix_secs: i64,
        /// The part of the date to show.
        part: RowDatePart,
    },
    /// The label for the link's `LinkState`.
    State {
        /// The word in the language of the labels.
        word: String,
    },
    /// The artist or author of the item.
    Credit {
        /// The credit text.
        text: String,
        /// The credit is the localized fallback when this value is `true`.
        fallback: bool,
    },
    /// The name of the feed.
    FeedName {
        /// The title of the feed.
        text: String,
    },
    /// The title of a matched track or a live item.
    ItemTitle {
        /// The title of the item.
        text: String,
    },
    /// The number of items of one type.
    Count {
        /// The type of item.
        kind: RowCountKind,
        /// The number of items.
        value: u64,
        /// The localized count and its word.
        text: String,
    },
    /// The play time of the item.
    Duration {
        /// The play time in seconds.
        secs: i64,
    },
    /// The time left in a started episode.
    TimeLeft {
        /// The time left in the language of the labels.
        text: String,
    },
    /// The label for a played episode.
    Played {
        /// The word in the language of the labels.
        word: String,
    },
    /// The range of dates in a group.
    DateRange {
        /// The oldest date in Unix seconds.
        oldest: i64,
        /// The newest date in Unix seconds.
        newest: i64,
    },
    /// The live state with a live dot.
    LiveNow {
        /// The live state in the language of the labels.
        word: String,
    },
    /// The scheduled start time of a live item.
    StartTime {
        /// The start time in Unix seconds.
        unix_secs: i64,
    },
    /// The sentence that tells what is new
    NewItem {
        /// The sentence in the language of the labels
        text: String,
    },
}

impl From<api::RowPart> for RowPart {
    fn from(value: api::RowPart) -> Self {
        match value {
            api::RowPart::Type { word } => Self::Type { word },
            api::RowPart::Date { unix_secs, part } => Self::Date {
                unix_secs,
                part: part.into(),
            },
            api::RowPart::State { word } => Self::State { word },
            api::RowPart::Credit { text, fallback } => Self::Credit { text, fallback },
            api::RowPart::FeedName { text } => Self::FeedName { text },
            api::RowPart::ItemTitle { text } => Self::ItemTitle { text },
            api::RowPart::Count { kind, value, text } => Self::Count {
                kind: kind.into(),
                value,
                text,
            },
            api::RowPart::Duration { secs } => Self::Duration { secs },
            api::RowPart::TimeLeft { text } => Self::TimeLeft { text },
            api::RowPart::Played { word } => Self::Played { word },
            api::RowPart::DateRange { oldest, newest } => Self::DateRange { oldest, newest },
            api::RowPart::LiveNow { word } => Self::LiveNow { word },
            api::RowPart::StartTime { unix_secs } => Self::StartTime { unix_secs },
            api::RowPart::NewItem { text } => Self::NewItem { text },
        }
    }
}

impl From<RowPart> for api::RowPart {
    fn from(value: RowPart) -> Self {
        match value {
            RowPart::Type { word } => Self::Type { word },
            RowPart::Date { unix_secs, part } => Self::Date {
                unix_secs,
                part: part.into(),
            },
            RowPart::State { word } => Self::State { word },
            RowPart::Credit { text, fallback } => Self::Credit { text, fallback },
            RowPart::FeedName { text } => Self::FeedName { text },
            RowPart::ItemTitle { text } => Self::ItemTitle { text },
            RowPart::Count { kind, value, text } => Self::Count {
                kind: kind.into(),
                value,
                text,
            },
            RowPart::Duration { secs } => Self::Duration { secs },
            RowPart::TimeLeft { text } => Self::TimeLeft { text },
            RowPart::Played { word } => Self::Played { word },
            RowPart::DateRange { oldest, newest } => Self::DateRange { oldest, newest },
            RowPart::LiveNow { word } => Self::LiveNow { word },
            RowPart::StartTime { unix_secs } => Self::StartTime { unix_secs },
            RowPart::NewItem { text } => Self::NewItem { text },
        }
    }
}

/// The type of item in a row count
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum RowCountKind {
    /// Tracks.
    Track,
    /// Releases.
    Release,
    /// Playlists.
    Playlist,
    /// Singles.
    Single,
}

impl From<api::RowCountKind> for RowCountKind {
    fn from(value: api::RowCountKind) -> Self {
        match value {
            api::RowCountKind::Track => Self::Track,
            api::RowCountKind::Release => Self::Release,
            api::RowCountKind::Playlist => Self::Playlist,
            api::RowCountKind::Single => Self::Single,
        }
    }
}

impl From<RowCountKind> for api::RowCountKind {
    fn from(value: RowCountKind) -> Self {
        match value {
            RowCountKind::Track => Self::Track,
            RowCountKind::Release => Self::Release,
            RowCountKind::Playlist => Self::Playlist,
            RowCountKind::Single => Self::Single,
        }
    }
}

/// The part of a date to show
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum RowDatePart {
    /// The year only.
    Year,
    /// The day, short month name and year (musicindex ADR 0163 R-DATE-1 item 1).
    Day,
}

impl From<api::RowDatePart> for RowDatePart {
    fn from(value: api::RowDatePart) -> Self {
        match value {
            api::RowDatePart::Year => Self::Year,
            api::RowDatePart::Day => Self::Day,
        }
    }
}

impl From<RowDatePart> for api::RowDatePart {
    fn from(value: RowDatePart) -> Self {
        match value {
            RowDatePart::Year => Self::Year,
            RowDatePart::Day => Self::Day,
        }
    }
}

/// The type of item in the row
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum RowItemKind {
    /// A music release.
    Release,
    /// A podcast show.
    Show,
    /// A music track.
    Track,
    /// A podcast episode.
    Episode,
    /// A playlist.
    Playlist,
    /// A publisher feed or an artist name.
    Publisher,
    /// A group of singles.
    SinglesGroup,
    /// A live item.
    Live,
}

impl From<RowItemKind> for api::RowItemKind {
    fn from(value: RowItemKind) -> Self {
        match value {
            RowItemKind::Release => Self::Release,
            RowItemKind::Show => Self::Show,
            RowItemKind::Track => Self::Track,
            RowItemKind::Episode => Self::Episode,
            RowItemKind::Playlist => Self::Playlist,
            RowItemKind::Publisher => Self::Publisher,
            RowItemKind::SinglesGroup => Self::SinglesGroup,
            RowItemKind::Live => Self::Live,
        }
    }
}

/// The list that selects the parts of each row
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum RowList {
    /// The Library artists.
    LibraryArtists,
    /// The Library releases.
    LibraryReleases,
    /// The Library tracks.
    LibraryTracks,
    /// The Library shows.
    LibraryShows,
    /// The Library episodes.
    LibraryEpisodes,
    /// The personal playlists.
    PersonalPlaylists,
    /// The Library curators.
    LibraryCurators,
    /// The Library public playlists.
    LibraryPublicPlaylists,
    /// The releases on an artist or Backstage page.
    EntityPageReleases,
    /// The playlists on a curator page.
    CuratorPagePlaylists,
    /// The tracks on a release page.
    ReleasePage,
    /// The episodes on a show page.
    ShowPage,
    /// The tracks on a playlist page.
    PlaylistPage,
    /// The singles on a group page.
    SinglesPage,
    /// The matches in the Library.
    SearchLibrary,
    /// The release search results.
    SearchReleases,
    /// The track search results.
    SearchTracks,
    /// The artist search results.
    SearchArtists,
    /// The Backstage search results.
    SearchBackstage,
    /// The podcast search results.
    SearchPodcasts,
    /// The releases on the Browse tab.
    BrowseReleases {
        /// The Singles filter is selected when this value is `true`.
        singles_only: bool,
    },
    /// The groups of singles on the Browse tab.
    BrowseSinglesGroups,
    /// The tracks on the Browse tab.
    BrowseTracks,
    /// The artists on the Browse tab.
    BrowseArtists,
    /// The publishers on the Backstage tab.
    BrowseBackstage,
    /// The podcasts on the Browse tab.
    BrowsePodcasts,
    /// The queue, context and history rows.
    Queue,
    /// The live items on the Live tab or on an artist page.
    LiveItems,
    /// The live row on a release or show page.
    LivePageRow,
}

impl From<RowList> for api::RowList {
    fn from(value: RowList) -> Self {
        match value {
            RowList::LibraryArtists => Self::LibraryArtists,
            RowList::LibraryReleases => Self::LibraryReleases,
            RowList::LibraryTracks => Self::LibraryTracks,
            RowList::LibraryShows => Self::LibraryShows,
            RowList::LibraryEpisodes => Self::LibraryEpisodes,
            RowList::PersonalPlaylists => Self::PersonalPlaylists,
            RowList::LibraryCurators => Self::LibraryCurators,
            RowList::LibraryPublicPlaylists => Self::LibraryPublicPlaylists,
            RowList::EntityPageReleases => Self::EntityPageReleases,
            RowList::CuratorPagePlaylists => Self::CuratorPagePlaylists,
            RowList::ReleasePage => Self::ReleasePage,
            RowList::ShowPage => Self::ShowPage,
            RowList::PlaylistPage => Self::PlaylistPage,
            RowList::SinglesPage => Self::SinglesPage,
            RowList::SearchLibrary => Self::SearchLibrary,
            RowList::SearchReleases => Self::SearchReleases,
            RowList::SearchTracks => Self::SearchTracks,
            RowList::SearchArtists => Self::SearchArtists,
            RowList::SearchBackstage => Self::SearchBackstage,
            RowList::SearchPodcasts => Self::SearchPodcasts,
            RowList::BrowseReleases { singles_only } => Self::BrowseReleases { singles_only },
            RowList::BrowseSinglesGroups => Self::BrowseSinglesGroups,
            RowList::BrowseTracks => Self::BrowseTracks,
            RowList::BrowseArtists => Self::BrowseArtists,
            RowList::BrowseBackstage => Self::BrowseBackstage,
            RowList::BrowsePodcasts => Self::BrowsePodcasts,
            RowList::Queue => Self::Queue,
            RowList::LiveItems => Self::LiveItems,
            RowList::LivePageRow => Self::LivePageRow,
        }
    }
}

/// The live state that has a row part
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum RowLive {
    /// The item is live.
    Now,
    /// The item has a scheduled start.
    Starts {
        /// The start time in Unix seconds.
        unix_secs: i64,
    },
}

impl From<RowLive> for api::RowLive {
    fn from(value: RowLive) -> Self {
        match value {
            RowLive::Now => Self::Now,
            RowLive::Starts { unix_secs } => Self::Starts { unix_secs },
        }
    }
}

/// The listening state of an episode
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, uniffi::Enum)]
pub enum RowListening {
    /// The episode has no play position.
    #[default]
    NotStarted,
    /// The episode has a play position.
    Started {
        /// The play position in seconds.
        position_secs: i64,
    },
    /// The listener played the episode.
    Played,
}

/// The progress line and title color of an episode row
#[derive(Clone, Copy, Debug, Default, PartialEq, uniffi::Record)]
pub struct RowListeningLook {
    /// The played fraction, from zero to one.
    #[uniffi(default = None)]
    pub progress: Option<f64>,
    /// The app uses the secondary title color when this value is `true`.
    #[uniffi(default = false)]
    pub played: bool,
}

impl From<RowListening> for api::RowListening {
    fn from(value: RowListening) -> Self {
        match value {
            RowListening::NotStarted => Self::NotStarted,
            RowListening::Started { position_secs } => Self::Started { position_secs },
            RowListening::Played => Self::Played,
        }
    }
}

impl From<api::RowListeningLook> for RowListeningLook {
    fn from(value: api::RowListeningLook) -> Self {
        Self {
            progress: value.progress,
            played: value.played,
        }
    }
}

impl From<RowListeningLook> for api::RowListeningLook {
    fn from(value: RowListeningLook) -> Self {
        Self {
            progress: value.progress,
            played: value.played,
        }
    }
}

/// The facts that can supply row parts
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct RowItem {
    /// The type of item.
    pub kind: RowItemKind,
    /// The release type or publisher role in the language of the labels.
    #[uniffi(default = None)]
    pub type_word: Option<String>,
    /// The publisher or link dot.
    #[uniffi(default = None)]
    pub dot: Option<RowLineDot>,
    /// The state of the link.
    #[uniffi(default = None)]
    pub link_state: Option<LinkState>,
    /// The credit from the feed.
    #[uniffi(default = None)]
    pub credit: Option<String>,
    /// The item has no indexed facts when this value is `true`.
    #[uniffi(default = false)]
    pub credit_unread: bool,
    /// The title of the feed.
    #[uniffi(default = None)]
    pub feed_title: Option<String>,
    /// The title of a matched track or a live item.
    #[uniffi(default = None)]
    pub item_title: Option<String>,
    /// The count of items.
    #[uniffi(default = None)]
    pub count: Option<u64>,
    /// The date in Unix seconds. For a group, this is the newest date.
    #[uniffi(default = None)]
    pub date: Option<i64>,
    /// The oldest date of a group in Unix seconds.
    #[uniffi(default = None)]
    pub oldest_date: Option<i64>,
    /// The play time in seconds.
    #[uniffi(default = None)]
    pub duration_secs: Option<i64>,
    /// The live state.
    #[uniffi(default = None)]
    pub live: Option<RowLive>,
    /// The listening state of an episode. The default means `NotStarted`.
    #[uniffi(default = None)]
    pub listening: Option<RowListening>,
}

impl From<RowLineDot> for api::RowLineDot {
    fn from(value: RowLineDot) -> Self {
        Self {
            color: value.color.into(),
            hollow: value.hollow,
        }
    }
}

impl From<api::RowLineDot> for RowLineDot {
    fn from(value: api::RowLineDot) -> Self {
        Self {
            color: value.color.into(),
            hollow: value.hollow,
        }
    }
}

impl From<RowLine> for api::RowLine {
    fn from(value: RowLine) -> Self {
        Self {
            dot: value.dot.map(Into::into),
            parts: value.parts.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<RowItem> for api::RowItem {
    fn from(value: RowItem) -> Self {
        Self {
            kind: value.kind.into(),
            type_word: value.type_word,
            dot: value.dot.map(Into::into),
            link_state: value.link_state.map(Into::into),
            credit: value.credit,
            credit_unread: value.credit_unread,
            feed_title: value.feed_title,
            item_title: value.item_title,
            count: value.count,
            date: value.date,
            oldest_date: value.oldest_date,
            duration_secs: value.duration_secs,
            live: value.live.map(Into::into),
            listening: value.listening.unwrap_or_default().into(),
        }
    }
}

/// Gives the lines of an item in its list
#[uniffi::export]
pub fn row_lines(list: RowList, item: RowItem, language: &str) -> Vec<RowLine> {
    api::row_lines(list.into(), &item.into(), Language::from_tag(language))
        .into_iter()
        .map(Into::into)
        .collect()
}

/// Gives the progress line and title color of an episode row
#[uniffi::export]
#[must_use]
pub fn row_listening_look(item: RowItem) -> RowListeningLook {
    api::row_listening_look(&item.into()).into()
}

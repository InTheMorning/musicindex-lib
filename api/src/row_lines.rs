//! The parts of a row line (musicindex ADR 0180 R-ROWTEXT-1)
//!
//! The app draws the dot and writes each value. It puts " · " between the parts.
//! The app does not add or remove parts. It keeps the sequence of the parts.

use musicindex_language::{Language, Message, Value};
use musicindex_publisher::link_state::LinkState;
use musicindex_publisher::names::is_placeholder_text;
use musicindex_publisher::release_artist::ReleasePublisherRow;
use musicindex_publisher::roles::KnownRole;
use musicindex_publisher::row_text::{
    RowDot, episode_word, item_type_word, playlist_word, release_type_word, show_word,
    unknown_artist, work_type_word,
};
use musicindex_search::kind::ReleaseKind;

use crate::feed_page::FeedPageKind;
use crate::generated::PublisherResponse;
use crate::recent_feeds::FeedRowKind;

/// A line below the title of a row
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RowLine {
    /// The optional dot before the first part.
    pub dot: Option<RowLineDot>,
    /// The parts in display sequence.
    pub parts: Vec<RowPart>,
}

/// The dot of a row line
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RowLineDot {
    /// The color of the dot.
    pub color: RowDot,
    /// The app draws a hollow dot when this value is `true`.
    pub hollow: bool,
}

/// One value in a row line
#[derive(Clone, Debug, Eq, PartialEq)]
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

/// The part of a date to show
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RowDatePart {
    /// The year only.
    Year,
    /// The day, short month name and year (musicindex ADR 0163 R-DATE-1 item 1).
    Day,
}

fn state_part(state: LinkState, first: bool, language: Language) -> Option<RowPart> {
    matches!(state, LinkState::RoleFromRelease | LinkState::Claim).then(|| RowPart::State {
        word: if first {
            state.label(language)
        } else {
            state.row_text("", language)
        },
    })
}

/// The type of item in a row count
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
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

/// The type of item in the row
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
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

/// The live state that has a row part
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RowLive {
    /// The item is live.
    Now,
    /// The item has a scheduled start.
    Starts {
        /// The start time in Unix seconds.
        unix_secs: i64,
    },
}

/// The listening state of an episode
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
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
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RowListeningLook {
    /// The played fraction, from zero to one.
    pub progress: Option<f64>,
    /// The app uses the secondary title color when this value is `true`.
    pub played: bool,
}

/// The facts that can supply row parts
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RowItem {
    /// The type of item.
    pub kind: RowItemKind,
    /// The release type or publisher role in the language of the labels.
    pub type_word: Option<String>,
    /// The publisher or link dot.
    pub dot: Option<RowLineDot>,
    /// The state of the link.
    pub link_state: Option<LinkState>,
    /// The credit from the feed.
    pub credit: Option<String>,
    /// The item has no indexed facts when this value is `true`.
    pub credit_unread: bool,
    /// The title of the feed.
    pub feed_title: Option<String>,
    /// The title of a matched track or a live item.
    pub item_title: Option<String>,
    /// The count of items.
    pub count: Option<u64>,
    /// The date in Unix seconds. For a group, this is the newest date.
    pub date: Option<i64>,
    /// The oldest date of a group in Unix seconds.
    pub oldest_date: Option<i64>,
    /// The play time in seconds.
    pub duration_secs: Option<i64>,
    /// The live state.
    pub live: Option<RowLive>,
    /// The listening state of an episode.
    pub listening: RowListening,
}

impl RowItem {
    /// Makes an item with only its type
    #[must_use]
    pub fn new(kind: RowItemKind) -> Self {
        Self {
            kind,
            type_word: None,
            dot: None,
            link_state: None,
            credit: None,
            credit_unread: false,
            feed_title: None,
            item_title: None,
            count: None,
            date: None,
            oldest_date: None,
            duration_secs: None,
            live: None,
            listening: RowListening::default(),
        }
    }

    fn duration(&self) -> Option<i64> {
        self.duration_secs.filter(|&secs| secs > 0)
    }

    fn type_part(&self, language: Language) -> Option<RowPart> {
        let word = match self.kind {
            RowItemKind::Release | RowItemKind::Publisher => row_text(self.type_word.as_deref())?,
            RowItemKind::Show => show_word(language),
            RowItemKind::Track => item_type_word(None, language),
            RowItemKind::Episode => episode_word(language),
            RowItemKind::Playlist => playlist_word(language),
            RowItemKind::SinglesGroup | RowItemKind::Live => return None,
        };
        Some(RowPart::Type { word })
    }

    /// Gives the dot of a release on an entity page: the link state first, then the type word
    fn entity_page_dot(&self, has_type_word: bool) -> Option<RowLineDot> {
        self.link_dot().or_else(|| {
            (has_type_word && self.link_state != Some(LinkState::Name))
                .then(|| self.type_dot())
                .flatten()
        })
    }

    fn type_dot(&self) -> Option<RowLineDot> {
        let color = match self.kind {
            RowItemKind::Release | RowItemKind::Show => RowDot::Feed,
            RowItemKind::Track | RowItemKind::Episode => RowDot::Track,
            RowItemKind::Playlist => RowDot::Playlist,
            RowItemKind::Publisher => return self.link_dot(),
            RowItemKind::SinglesGroup | RowItemKind::Live => return None,
        };
        Some(RowLineDot {
            color,
            hollow: matches!(
                self.link_state,
                Some(LinkState::RoleFromRelease | LinkState::Claim)
            ),
        })
    }

    fn link_dot(&self) -> Option<RowLineDot> {
        let mut dot = self.dot.clone()?;
        match self.link_state {
            Some(LinkState::Name) => return None,
            Some(state) => dot.hollow = state != LinkState::Confirmed,
            None => {}
        }
        Some(dot)
    }

    fn credit_part(&self, language: Language) -> Option<RowPart> {
        let credit = self
            .credit
            .as_ref()
            .filter(|text| !is_placeholder_text(text));
        match credit {
            Some(text) => Some(RowPart::Credit {
                text: text.clone(),
                fallback: false,
            }),
            None if !self.credit_unread
                && matches!(self.kind, RowItemKind::Release | RowItemKind::Track) =>
            {
                Some(RowPart::Credit {
                    text: unknown_artist(language),
                    fallback: true,
                })
            }
            None => None,
        }
    }

    fn count_part(
        &self,
        kind: RowCountKind,
        language: Language,
        open_singles_group: bool,
    ) -> Option<RowPart> {
        let value = self.count.filter(|&count| count > 0)?;
        let message = match kind {
            RowCountKind::Track => Some(Message::CountTrack),
            RowCountKind::Release => Some(Message::CountRelease),
            RowCountKind::Playlist => Some(Message::CountPlaylist),
            RowCountKind::Single => None,
        };
        let text = message.map_or_else(
            || crate::singles_group::singles_count_text(value, open_singles_group, language),
            |message| language.text(message, &[("count", Value::WideCount(i128::from(value)))]),
        );
        Some(RowPart::Count { kind, value, text })
    }
}

fn row_text(value: Option<&str>) -> Option<String> {
    value
        .filter(|text| !text.trim().is_empty())
        .map(str::to_owned)
}

/// The list that selects the parts of each row
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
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

impl RowList {
    fn shows_state(self) -> bool {
        matches!(
            self,
            Self::LibraryArtists
                | Self::SearchArtists
                | Self::BrowseArtists
                | Self::EntityPageReleases
                | Self::CuratorPagePlaylists
                | Self::SearchBackstage
                | Self::BrowseBackstage
        )
    }
}

/// Gives the lines of an item in its list
///
/// The result omits empty lines.
#[must_use]
pub fn row_lines(list: RowList, item: &RowItem, language: Language) -> Vec<RowLine> {
    build_row_lines(list, item, language, false)
}

pub(crate) fn singles_group_row_lines(
    item: &RowItem,
    open: bool,
    language: Language,
) -> Vec<RowLine> {
    build_row_lines(RowList::BrowseSinglesGroups, item, language, open)
}

fn build_row_lines(
    list: RowList,
    item: &RowItem,
    language: Language,
    open_singles_group: bool,
) -> Vec<RowLine> {
    if list == RowList::ShowPage && item.kind == RowItemKind::Episode {
        return episode_date_line(item, language).into_iter().collect();
    }
    let mut lines = Vec::new();
    lines.extend(second_line(list, item, language, open_singles_group));
    lines.extend(third_line(list, item, language));
    lines
}

fn third_line(list: RowList, item: &RowItem, language: Language) -> Option<RowLine> {
    if item.kind == RowItemKind::Episode
        && matches!(
            list,
            RowList::LibraryEpisodes | RowList::SearchLibrary | RowList::SearchPodcasts
        )
    {
        return episode_date_line(item, language);
    }
    let part = match list {
        RowList::SearchLibrary if matches!(item.kind, RowItemKind::Release | RowItemKind::Show) => {
            row_text(item.item_title.as_deref()).map(|text| RowPart::ItemTitle { text })
        }
        RowList::LiveItems => item.live.map(|live| match live {
            RowLive::Now => RowPart::LiveNow {
                word: language.text(Message::StationLiveNow, &[]),
            },
            RowLive::Starts { unix_secs } => RowPart::StartTime { unix_secs },
        }),
        _ => None,
    }?;
    Some(RowLine {
        dot: None,
        parts: vec![part],
    })
}

fn episode_date_line(item: &RowItem, language: Language) -> Option<RowLine> {
    let mut parts = Vec::new();
    parts.extend(item.date.map(|unix_secs| RowPart::Date {
        unix_secs,
        part: RowDatePart::Day,
    }));
    parts.extend(match item.listening {
        RowListening::NotStarted => item.duration().map(|secs| RowPart::Duration { secs }),
        RowListening::Started { position_secs } => item.duration().map(|duration| {
            let remaining = duration - position_secs.clamp(0, duration);
            RowPart::TimeLeft {
                text: time_left_text(remaining, language),
            }
        }),
        RowListening::Played => Some(RowPart::Played {
            word: language.text(Message::RowEpisodePlayed, &[]),
        }),
    });
    (!parts.is_empty()).then_some(RowLine { dot: None, parts })
}

fn time_left_text(seconds: i64, language: Language) -> String {
    let total_minutes = (seconds / 60 + i64::from(seconds % 60 != 0)).max(1);
    let hours = total_minutes / 60;
    let minutes = total_minutes % 60;
    let message = match (hours, minutes) {
        (0, _) => Message::RowEpisodeMinutesLeft,
        (_, 0) => Message::RowEpisodeHoursLeft,
        _ => Message::RowEpisodeHoursMinutesLeft,
    };
    language.text(
        message,
        &[
            ("hours", Value::Count(hours)),
            ("minutes", Value::Count(minutes)),
        ],
    )
}

/// Gives the progress line and title color of an episode row
///
/// For a started episode, the function divides the play position by the positive play time.
///
/// # Examples
///
/// ```
/// use musicindex_api::{RowItem, RowItemKind, RowListening, row_listening_look};
///
/// let mut item = RowItem::new(RowItemKind::Episode);
/// item.duration_secs = Some(120);
/// item.listening = RowListening::Started { position_secs: 30 };
/// assert_eq!(row_listening_look(&item).progress, Some(0.25));
/// ```
#[must_use]
#[expect(
    clippy::cast_precision_loss,
    reason = "The app draws the fraction as f64"
)]
pub fn row_listening_look(item: &RowItem) -> RowListeningLook {
    if item.kind != RowItemKind::Episode {
        return RowListeningLook::default();
    }
    let progress = match item.listening {
        RowListening::Started { position_secs } => item
            .duration()
            .map(|duration| position_secs.clamp(0, duration) as f64 / duration as f64),
        RowListening::NotStarted | RowListening::Played => None,
    };
    RowListeningLook {
        progress,
        played: item.listening == RowListening::Played,
    }
}

fn second_line(
    list: RowList,
    item: &RowItem,
    language: Language,
    open_singles_group: bool,
) -> Option<RowLine> {
    use RowList::{
        BrowseArtists, BrowseBackstage, BrowsePodcasts, BrowseReleases, BrowseSinglesGroups,
        BrowseTracks, CuratorPagePlaylists, EntityPageReleases, LibraryArtists, LibraryCurators,
        LibraryEpisodes, LibraryPublicPlaylists, LibraryReleases, LibraryShows, LibraryTracks,
        LiveItems, LivePageRow, PersonalPlaylists, PlaylistPage, Queue, ReleasePage, SearchArtists,
        SearchBackstage, SearchLibrary, SearchPodcasts, SearchReleases, SearchTracks, ShowPage,
        SinglesPage,
    };

    let mut dot = None;
    let mut parts = Vec::new();
    let credit = || item.credit_part(language);
    let duration = || item.duration().map(|secs| RowPart::Duration { secs });
    let date = |part| item.date.map(|unix_secs| RowPart::Date { unix_secs, part });
    let feed = || row_text(item.feed_title.as_deref()).map(|text| RowPart::FeedName { text });
    let title = || row_text(item.item_title.as_deref()).map(|text| RowPart::ItemTitle { text });
    let count = |kind| item.count_part(kind, language, open_singles_group);

    match list {
        LibraryArtists | SearchArtists | BrowseArtists => {
            dot = item.link_dot();
            parts.extend(count(RowCountKind::Release));
        }
        LibraryReleases
        | SearchReleases
        | BrowseReleases {
            singles_only: false,
        } => {
            if let Some(part) = item.type_part(language) {
                dot = item.type_dot();
                parts.push(part);
            }
            parts.extend(credit());
        }
        LibraryTracks | PlaylistPage | SearchTracks | BrowseTracks => {
            parts.extend(credit());
            parts.extend(duration());
        }
        LibraryEpisodes | LiveItems => parts.extend(feed()),
        LibraryShows
        | LibraryPublicPlaylists
        | BrowseReleases { singles_only: true }
        | BrowsePodcasts
        | Queue => parts.extend(credit()),
        PersonalPlaylists => parts.extend(count(RowCountKind::Track)),
        LibraryCurators => {
            parts.extend(count(RowCountKind::Playlist));
            parts.extend(date(RowDatePart::Day));
        }
        EntityPageReleases => {
            let type_part = item.type_part(language);
            dot = item.entity_page_dot(type_part.is_some());
            parts.extend(type_part);
            parts.extend(date(RowDatePart::Year));
        }
        CuratorPagePlaylists if item.link_state != Some(LinkState::Confirmed) => {
            dot = item.link_dot();
        }
        CuratorPagePlaylists | ShowPage | SinglesPage => {}
        ReleasePage => parts.extend(duration()),
        SearchLibrary | SearchPodcasts => {
            if let Some(part) = item.type_part(language) {
                dot = item.type_dot();
                parts.push(part);
            }
            if item.kind == RowItemKind::Episode {
                parts.extend(feed());
            } else {
                parts.extend(credit());
                if list == SearchLibrary {
                    parts.extend(duration());
                }
            }
        }
        SearchBackstage | BrowseBackstage => {
            dot = item.link_dot();
            parts.extend(item.type_part(language));
            if list == BrowseBackstage {
                parts.extend(count(RowCountKind::Release));
            }
        }
        BrowseSinglesGroups => {
            parts.extend(count(RowCountKind::Single));
            if let Some((oldest, newest)) = item.oldest_date.zip(item.date) {
                parts.push(RowPart::DateRange { oldest, newest });
            }
        }
        LivePageRow => parts.extend(title()),
    }

    // With no link state, a dot shows only with its type word (R-ROWTEXT-2 item 3).
    if item.link_state.is_none() && !matches!(parts.first(), Some(RowPart::Type { .. })) {
        dot = None;
    }
    if list.shows_state()
        && let Some(state) = item.link_state
    {
        parts.extend(state_part(state, parts.is_empty(), language));
    }

    (dot.is_some() || !parts.is_empty()).then_some(RowLine { dot, parts })
}

/// Gives the row line of a work on an entity page
pub(crate) fn entity_work_line(
    page_kind: FeedPageKind,
    link: &PublisherResponse,
    row: &ReleasePublisherRow,
    state: LinkState,
    kind: Option<ReleaseKind>,
    language: Language,
) -> Option<RowLine> {
    let mut item = RowItem::new(RowItemKind::Release);
    item.link_state = Some(state);
    let (list, color) = match page_kind {
        FeedPageKind::ArtistPublisher => {
            let medium = link.remote_feed_medium.as_deref();
            item.type_word = match FeedRowKind::of(medium) {
                FeedRowKind::MusicRelease => kind.map(|kind| kind.label(language)),
                FeedRowKind::Podcast | FeedRowKind::Other => {
                    release_type_word(medium, None, link.remote_episode_count, language)
                }
                FeedRowKind::Playlist | FeedRowKind::Publisher => None,
            };
            item.date = link.newest_item_at;
            (RowList::EntityPageReleases, RowDot::Feed)
        }
        FeedPageKind::Curator if state != LinkState::Confirmed => (
            RowList::CuratorPagePlaylists,
            work_type_word(row, KnownRole::Curator, language)?.dot,
        ),
        FeedPageKind::Curator | FeedPageKind::Release | FeedPageKind::PublicPlaylist => {
            return None;
        }
    };
    item.dot = Some(RowLineDot {
        color,
        hollow: state != LinkState::Confirmed,
    });
    row_lines(list, &item, language).into_iter().next()
}

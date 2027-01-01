//! Page header actions and text (musicindex ADR 0166 R-PAGEHEADER-5)
//!
//! The app supplies dates, durations and shuffle seeds. This module reads no system state.
//! A date is a time value: the app formats it (ADR 0166 R-PAGEHEADER-5 item 4).
//! Artist releases keep their track sequence.
//!
//! # Examples
//!
//! ```
//! use musicindex_language::Language;
//! use musicindex_api::{MediumGroup, PageKind, PagePlay, page_actions, page_total_text};
//! assert_eq!(page_actions(PageKind::Artist, MediumGroup::Music, true, false, false, 0, true, None, None, false, Language::En).play, PagePlay::Available);
//! assert_eq!(page_total_text(&[Some(20)], MediumGroup::Music, Language::En).as_deref(), Some("1 track, 1 min"));
//! ```

use crate::download::LibraryItemState;
use crate::{FeedPageItem, MediumGroup, PageKind};
use musicindex_language::{Language, Message, Value};
use musicindex_publisher::{roles::KnownRole, row_text::artist_row_line};

/// The Play and Shuffle state (ADR 0166 R-PAGEHEADER-3)
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PagePlay {
    /// The page has no track controls.
    None,
    /// The controls cannot play.
    NotAvailable,
    /// The controls can play.
    Available,
}

/// The right circular button (ADR 0166 R-PAGEHEADER-3)
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PageRightIcon {
    /// Adds a release to the Library or removes it.
    Library,
    /// Starts or ends a follow.
    Follow,
}

/// An item of the page menu (ADR 0166 R-PAGEHEADER-1)
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PageMenuItem {
    /// Plays the page next.
    PlayNext,
    /// Adds the page to the queue.
    AddToQueue,
    /// Adds the release to the Library.
    AddToLibrary,
    /// Downloads the page.
    Download,
    /// Stops the queued and running downloads of the release.
    ///
    /// The app sends [`DownloadEvent::Stop`](crate::download::DownloadEvent::Stop) with the track
    /// GUIDs of the page. This event keeps the complete files.
    StopDownloads,
    /// Stops downloads and removes downloaded files for the page.
    RemoveDownloads,
    /// Adds the page to a playlist.
    AddToPlaylist,
    /// Opens the automatic boost controls.
    AutoBoost,
    /// Opens the funding links.
    SupportLinks,
    /// Selects tracks.
    Select,
    /// Reverses the track sequence.
    ReverseOrder,
    /// Shares the page.
    Share,
    /// Removes the release from the Library.
    RemoveFromLibrary,
    /// Starts or stops a follow for the release (musicindex ADR 0155 R-NEW-2).
    Follow,
    /// Opens a report for the page.
    Report,
    /// Deletes the personal playlist (Rainbrook ADR 0044 item 45).
    DeletePlaylist,
}

/// The action row and menu (ADR 0166 R-PAGEHEADER-3)
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PageActions {
    /// The top bar shows the Information button.
    pub information: bool,
    /// The state of Play and Shuffle.
    pub play: PagePlay,
    /// The circular button at the right of Play.
    pub right: Option<PageRightIcon>,
    /// The menu items in display sequence.
    pub menu: Vec<PageMenuItem>,
    /// The label of the download entry, if present.
    pub download_word: Option<String>,
    /// The label when the menu has the stop entry.
    pub stop_downloads_word: Option<String>,
    /// The label of the remove entry, if present.
    pub remove_downloads_word: Option<String>,
}

pub(crate) fn withheld_actions(kind: PageKind) -> PageActions {
    let mut menu = vec![PageMenuItem::Share];
    if can_report_page(kind) {
        menu.push(PageMenuItem::Report);
    }
    PageActions {
        information: false,
        play: PagePlay::None,
        right: None,
        menu,
        download_word: None,
        stop_downloads_word: None,
        remove_downloads_word: None,
    }
}

fn can_report_page(kind: PageKind) -> bool {
    matches!(
        kind,
        PageKind::Release | PageKind::Artist | PageKind::PublicPlaylist
    )
}

/// The download states of the tracks on a page (musicindex ADR 0153 R-GROUPDL-4)
#[derive(Clone, Debug, PartialEq)]
pub struct PageDownloads {
    /// The app has the full track list.
    pub complete: bool,
    /// The state of each track. Use `None` for an unknown state.
    pub states: Vec<PageTrackDownload>,
}

/// The download state and play block of one track
#[derive(Clone, Debug, PartialEq)]
pub struct PageTrackDownload {
    /// Use `None` for an unknown state.
    pub state: Option<LibraryItemState>,
    /// The reason that the track cannot download.
    pub play_block: Option<crate::PlayBlock>,
}

/// The Library facts of a release page
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize)]
pub struct PageLibrary {
    /// The Library has the release.
    pub in_library: bool,
    /// The app can add the release. [`FeedPageView::can_add_release`](crate::FeedPageView::can_add_release) gives this value.
    pub can_add: bool,
}

/// Gives the action row and menu (ADR 0166 R-PAGEHEADER-3)
///
/// The app calls this function with the Library facts. Use `None` for no Library entry.
/// A private release page has no `AddToLibrary` entry.
///
/// `track_count` is the track count for the page actions. Set `complete_tracks` when the app has the full list.
/// [`PageMenuItem::ReverseOrder`] also requires [`has_reverse`]. A show uses Newest and Oldest.
/// A playable release, artist or playlist page has two download entries by default.
/// It hides an entry only if `downloads` has a `LibraryItemState` for each track in the full list.
/// For an artist page, count the tracks of each release that the page lists.
/// Set `PageDownloads::complete` to `false` if the app has no full track list for a listed release.
///
/// # Examples
///
/// ```
/// use musicindex_language::Language;
/// use musicindex_api::{MediumGroup, PageDownloads, PageKind, PageTrackDownload, page_actions};
/// use musicindex_api::download::LibraryItemState;
/// let downloads = PageDownloads {
///     complete: true,
///     states: vec![PageTrackDownload { state: Some(LibraryItemState::Downloaded), play_block: None }],
/// };
/// let actions = page_actions(PageKind::Release, MediumGroup::Music, true, false, false, 1, true, Some(&downloads), None, false, Language::En);
/// assert_eq!(actions.download_word, None);
/// assert_eq!(actions.remove_downloads_word.as_deref(), Some("Remove Download"));
/// ```
#[must_use]
#[expect(
    clippy::too_many_arguments,
    clippy::fn_params_excessive_bools,
    reason = "The binding gives each page fact separately"
)]
pub fn page_actions(
    kind: PageKind,
    group: MediumGroup,
    can_play: bool,
    has_funding: bool,
    has_information: bool,
    track_count: u32,
    complete_tracks: bool,
    downloads: Option<&PageDownloads>,
    library: Option<PageLibrary>,
    private_feed: bool,
    language: Language,
) -> PageActions {
    let play = match (kind, can_play) {
        (PageKind::Curator, _) => PagePlay::None,
        (_, true) => PagePlay::Available,
        (_, false) => PagePlay::NotAvailable,
    };
    let right = match kind {
        PageKind::Release => Some(PageRightIcon::Library),
        PageKind::Artist | PageKind::PublicPlaylist | PageKind::Curator => {
            Some(PageRightIcon::Follow)
        }
        PageKind::PersonalPlaylist => None,
    };
    let mut menu = Vec::new();
    let mut download_word = None;
    let mut remove_downloads_word = None;
    let is_release = kind == PageKind::Release;
    let library = library.filter(|_| is_release);
    let show_stop = is_release && has_active_download(downloads);
    let track_list = matches!(
        kind,
        PageKind::Release | PageKind::PublicPlaylist | PageKind::PersonalPlaylist
    );
    // If the Library does not have the public release, its page button clears `Failed` jobs
    // (musicindex ADR 0179 R-LIBRARY-7 item 11).
    let remove_blocked_failure = private_feed || library.is_none_or(|library| library.in_library);
    let (show_download, show_remove) =
        download_entries(downloads, track_count, remove_blocked_failure);
    // A file of a page with no playable track also needs its remove entry
    // (musicindex ADR 0153 R-GROUPDL-2 item 2).
    let show_remove = show_remove && (can_play || has_download(downloads));
    if kind != PageKind::Curator {
        if can_play {
            menu.extend([PageMenuItem::PlayNext, PageMenuItem::AddToQueue]);
        }
        if !private_feed && library.is_some_and(|library| !library.in_library && library.can_add) {
            menu.push(PageMenuItem::AddToLibrary);
        }
        if can_play && show_download {
            menu.push(PageMenuItem::Download);
            let word = if track_count == 1 {
                language.text(Message::ActionDownload, &[])
            } else {
                language.text(Message::PageDownloadAll, &[])
            };
            download_word = Some(word);
        }
        if show_stop {
            menu.push(PageMenuItem::StopDownloads);
        }
        if show_remove {
            menu.push(PageMenuItem::RemoveDownloads);
            remove_downloads_word = Some(language.text(remove_downloads_message(track_count), &[]));
        }
        if can_play && track_list {
            menu.push(PageMenuItem::AddToPlaylist);
        }
    }
    if kind == PageKind::Release {
        menu.push(PageMenuItem::Follow);
        menu.push(PageMenuItem::AutoBoost);
    }
    if has_funding && (private_feed || matches!(kind, PageKind::PublicPlaylist | PageKind::Curator))
    {
        menu.push(PageMenuItem::SupportLinks);
    }
    if can_play && track_list {
        menu.push(PageMenuItem::Select);
    }
    if (can_play || kind == PageKind::PersonalPlaylist)
        && complete_tracks
        && has_reverse(kind, track_count)
        && !(kind == PageKind::Release && group == MediumGroup::Podcast)
    {
        menu.push(PageMenuItem::ReverseOrder);
    }
    if kind != PageKind::PersonalPlaylist {
        menu.push(PageMenuItem::Share);
    }
    if library.is_some_and(|library| library.in_library) {
        menu.push(PageMenuItem::RemoveFromLibrary);
    }
    if !private_feed && can_report_page(kind) {
        menu.push(PageMenuItem::Report);
    }
    if kind == PageKind::PersonalPlaylist {
        menu.push(PageMenuItem::DeletePlaylist);
    }
    PageActions {
        information: has_information
            && !private_feed
            && matches!(kind, PageKind::Release | PageKind::Artist),
        play,
        right,
        menu,
        download_word,
        stop_downloads_word: show_stop.then(|| {
            language.text(
                Message::PageStopDownloads,
                &[("count", download_grammar_count(track_count))],
            )
        }),
        remove_downloads_word,
    }
}

/// The state of the right button of a page
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PageButtonState {
    /// A release page or a show page, public or private.
    Release {
        /// The Library and download state of the release.
        state: LibraryItemState,
        /// The Library facts of the page.
        library: PageLibrary,
        /// The reason from the feed page.
        add_reason: Option<String>,
        /// The track count of the release.
        track_count: u32,
    },
    /// A public playlist page, an artist page or a curator page.
    Follow {
        /// The app follows this page.
        following: bool,
    },
}

/// The action of a tap on the right button of a page
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PageButtonAction {
    /// Adds the release to the Library.
    AddToLibrary,
    /// Gives the optional reason and adds nothing.
    NotAvailable,
    /// Removes the release from the Library.
    RemoveFromLibrary,
    /// Removes the downloads of the release.
    RemoveDownloads,
    /// Starts a follow.
    Follow,
    /// Ends a follow.
    Unfollow,
}

/// The right button of a page
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PageButton {
    /// The action of a tap.
    pub action: PageButtonAction,
    /// The hint for the screen reader. Only a release page has it.
    pub hint: Option<String>,
    /// The text to show after a tap when the button is unavailable.
    pub reason: Option<String>,
}

/// Gives the action, hint and reason of the right button (musicindex ADR 0179 R-LIBRARY-7)
///
/// # Examples
///
/// ```
/// use musicindex_api::{PageButtonAction, PageButtonState, PageLibrary, download::LibraryItemState, page_button};
/// use musicindex_language::Language;
/// let button = page_button(
///     &PageButtonState::Release {
///         state: LibraryItemState::Queued,
///         library: PageLibrary { in_library: false, can_add: true },
///         add_reason: None,
///         track_count: 1,
///     },
///     Language::En,
/// );
/// assert_eq!(button.action, PageButtonAction::RemoveDownloads);
/// assert_eq!(button.hint.as_deref(), Some("Remove Download"));
/// ```
#[must_use]
pub fn page_button(state: &PageButtonState, language: Language) -> PageButton {
    use PageButtonAction::{
        AddToLibrary, Follow, NotAvailable, RemoveDownloads, RemoveFromLibrary, Unfollow,
    };

    let (action, hint, reason) = match state {
        PageButtonState::Release {
            state,
            library,
            add_reason,
            track_count,
        } => match state {
            LibraryItemState::NotInLibrary if library.can_add => {
                (AddToLibrary, Some(Message::ActionAddToLibrary), None)
            }
            LibraryItemState::NotInLibrary => (NotAvailable, None, add_reason.clone()),
            LibraryItemState::InLibrary => (
                RemoveFromLibrary,
                Some(Message::ActionRemoveFromLibrary),
                None,
            ),
            LibraryItemState::Queued
            | LibraryItemState::Downloading { .. }
            | LibraryItemState::Partly { .. }
            | LibraryItemState::Downloaded
            | LibraryItemState::Failed => {
                if library.in_library {
                    (
                        RemoveFromLibrary,
                        Some(Message::ActionRemoveFromLibrary),
                        None,
                    )
                } else {
                    (
                        RemoveDownloads,
                        Some(remove_downloads_message(*track_count)),
                        None,
                    )
                }
            }
        },
        PageButtonState::Follow { following: false } => (Follow, None, None),
        PageButtonState::Follow { following: true } => (Unfollow, None, None),
    };
    PageButton {
        action,
        hint: hint.map(|message| language.text(message, &[])),
        reason,
    }
}

fn remove_downloads_message(track_count: u32) -> Message {
    if track_count == 1 {
        Message::ActionRemoveDownload
    } else {
        Message::PageRemoveAllDownloads
    }
}

// Use singular text only for a release with one track.
fn download_grammar_count(track_count: u32) -> Value<'static> {
    Value::Count(if track_count == 1 { 1 } else { 2 })
}

/// Gives the label of the follow item (musicindex ADR 0155 R-NEW-2)
///
/// # Examples
///
/// ```
/// use musicindex_language::Language;
/// use musicindex_api::page_follow_word;
/// assert_eq!(page_follow_word(false, Language::En), "Follow");
/// assert_eq!(page_follow_word(true, Language::En), "Following");
/// ```
#[must_use]
pub fn page_follow_word(following: bool, language: Language) -> String {
    let message = if following {
        Message::PageFollowing
    } else {
        Message::PageFollow
    };
    language.text(message, &[])
}

fn has_active_download(downloads: Option<&PageDownloads>) -> bool {
    use LibraryItemState::{Downloading, Queued};

    downloads.is_some_and(|downloads| {
        downloads
            .states
            .iter()
            .any(|track| matches!(track.state, Some(Queued | Downloading { .. })))
    })
}

/// `true` when one track has a file or a running download.
fn has_download(downloads: Option<&PageDownloads>) -> bool {
    use LibraryItemState::{Downloaded, Downloading, Queued};

    downloads.is_some_and(|downloads| {
        downloads.states.iter().any(|track| {
            matches!(track.state, Some(Queued | Downloading { .. } | Downloaded))
                || (track.play_block.is_some() && track.state == Some(LibraryItemState::Failed))
        })
    })
}

fn download_entries(
    downloads: Option<&PageDownloads>,
    track_count: u32,
    remove_blocked_failure: bool,
) -> (bool, bool) {
    use LibraryItemState::{
        Downloaded, Downloading, Failed, InLibrary, NotInLibrary, Partly, Queued,
    };

    let Some(downloads) = downloads.filter(|downloads| {
        downloads.complete && u32::try_from(downloads.states.len()) == Ok(track_count)
    }) else {
        return (true, true);
    };
    let mut show_download = false;
    let mut show_remove = false;
    for track in &downloads.states {
        let can_download = track.play_block.is_none();
        match track.state {
            Some(NotInLibrary | InLibrary) => show_download |= can_download,
            Some(Failed) => {
                show_download |= can_download;
                show_remove |= remove_blocked_failure && !can_download;
            }
            Some(Queued | Downloading { .. } | Downloaded) => show_remove = true,
            None | Some(Partly { .. }) => {
                show_download |= can_download;
                show_remove = true;
            }
        }
    }
    (show_download, show_remove)
}

/// The lowest track count with Reverse (musicindex ADR 0180 R-CLIENT-6 item 3)
pub const REVERSE_FROM: u32 = 2;

/// Tells if a page has the Reverse toggle
///
/// A release and a playlist have Reverse from [`REVERSE_FROM`] tracks.
/// A show page uses the sort menu (musicindex ADR 0180 "The Phone Lists").
///
/// # Examples
///
/// ```
/// use musicindex_api::{PageKind, page_header::has_reverse};
/// assert!(!has_reverse(PageKind::Release, 1));
/// assert!(has_reverse(PageKind::Release, 2));
/// assert!(has_reverse(PageKind::PersonalPlaylist, 2));
/// ```
#[must_use]
pub fn has_reverse(kind: PageKind, track_count: u32) -> bool {
    matches!(
        kind,
        PageKind::Release | PageKind::PublicPlaylist | PageKind::PersonalPlaylist
    ) && track_count >= REVERSE_FROM
}

/// Tells if the listener can move rows in the shown order
///
/// The listener can move rows only in a personal playlist in Playlist Order.
///
/// # Examples
///
/// ```
/// use musicindex_api::{PageKind, can_move_rows};
/// assert!(can_move_rows(PageKind::PersonalPlaylist, false));
/// assert!(!can_move_rows(PageKind::PersonalPlaylist, true));
/// ```
#[must_use]
pub fn can_move_rows(kind: PageKind, reversed: bool) -> bool {
    kind == PageKind::PersonalPlaylist && !reversed
}

/// Gives the index of each track in the shown order
///
/// The reversed order reverses all tracks of the page, not only the loaded rows. Each row keeps
/// its number (musicindex ADR 0054 R-LIST-13 item 7). A page with no Reverse keeps the usual
/// order.
///
/// # Examples
///
/// ```
/// use musicindex_api::{PageKind, page_header::track_order};
/// assert_eq!(track_order(PageKind::Release, 2, true)[0], 1);
/// assert_eq!(track_order(PageKind::Release, 1, true)[0], 0);
/// ```
#[must_use]
pub fn track_order(kind: PageKind, track_count: u32, reversed: bool) -> Vec<u32> {
    if reversed && has_reverse(kind, track_count) {
        (0..track_count).rev().collect()
    } else {
        (0..track_count).collect()
    }
}

/// The Reverse toggle of a page (musicindex ADR 0054 R-LIST-14)
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReverseItem {
    /// The visible words "Reverse order" (musicindex ADR 0166 R-PAGEHEADER-1 item 3).
    pub title: String,
    /// The accessible name, which states the current order (item 3).
    pub accessible_name: String,
    /// The pressed state, true in the reversed order (item 2).
    pub is_on: bool,
}

/// Gives the Reverse toggle, or `None` when the page has no Reverse
///
/// # Examples
///
/// ```
/// use musicindex_language::Language;
/// use musicindex_api::{PageKind, page_header::reverse_item};
/// let item = reverse_item(PageKind::PersonalPlaylist, 2, true, Language::En).expect("item");
/// assert_eq!(item.accessible_name, "Reverse, now Playlist Order, Reversed");
/// ```
#[must_use]
pub fn reverse_item(
    kind: PageKind,
    track_count: u32,
    reversed: bool,
    language: Language,
) -> Option<ReverseItem> {
    has_reverse(kind, track_count).then(|| {
        let order = match (
            matches!(kind, PageKind::PublicPlaylist | PageKind::PersonalPlaylist),
            reversed,
        ) {
            (true, false) => Message::PagePlaylistOrder,
            (true, true) => Message::PagePlaylistOrderReversed,
            (false, false) => Message::PageTrackOrder,
            (false, true) => Message::PageTrackOrderReversed,
        };
        ReverseItem {
            title: language.text(Message::PageReverse, &[]),
            accessible_name: language.text(order, &[]),
            is_on: reversed,
        }
    })
}

/// The part of a date that a metadata line shows (ADR 0166 R-PAGEHEADER-5 item 4)
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PageDatePart {
    /// The year only, for example "2025".
    Year,
    /// The short month name and the year, for example "Dec 2025".
    MonthYear,
}

/// The date of a metadata line. The app formats it in the language and the
/// time zone of the reader (ADR 0166 R-PAGEHEADER-5 item 4).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PageLineDate {
    /// The line shows the date of an update when this value is `true`.
    pub updated: bool,
    /// The time in Unix seconds.
    pub unix_secs: i64,
    /// The part of the date that the app shows.
    pub part: PageDatePart,
}

/// The metadata line of a page header (ADR 0166 R-PAGEHEADER-2)
///
/// [`page_metadata_text`] makes the text from the line and the date text of the app.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PageMetadataLine {
    /// The words before the date, for example "Album" or "Artist · 14 releases".
    /// It is empty for a release with no type word.
    pub words: String,
    /// The date, or `None` when the page has no date value.
    pub date: Option<PageLineDate>,
}

/// Gives the release metadata line: the type word and the year of the release
/// date (ADR 0166 R-PAGEHEADER-2). With no type word and no date, `None`.
///
/// # Examples
///
/// ```
/// use musicindex_api::{PageDatePart, release_metadata_line};
/// let line = release_metadata_line(Some("Album"), Some(0)).unwrap();
/// assert_eq!(line.words, "Album");
/// assert_eq!(line.date.unwrap().part, PageDatePart::Year);
/// ```
#[must_use]
pub fn release_metadata_line(
    type_word: Option<&str>,
    release_date: Option<i64>,
) -> Option<PageMetadataLine> {
    if type_word.is_none() && release_date.is_none() {
        return None;
    }
    Some(PageMetadataLine {
        words: type_word.unwrap_or_default().to_owned(),
        date: release_date.map(|unix_secs| PageLineDate {
            updated: false,
            unix_secs,
            part: PageDatePart::Year,
        }),
    })
}

/// Gives the artist metadata line, for example "Artist · 14 releases"
/// (ADR 0166 R-PAGEHEADER-2, ADR 0085 R-WORD-9). It has no date.
///
/// # Examples
///
/// ```
/// use musicindex_language::Language;
/// assert_eq!(musicindex_api::artist_metadata_line(Some(1), Language::En).words, "Artist · 1 release");
/// ```
#[must_use]
pub fn artist_metadata_line(releases: Option<i64>, language: Language) -> PageMetadataLine {
    publisher_metadata_line(&KnownRole::Artist.screen_word(language), releases, language)
}

/// Gives the metadata line of a publisher page from its role words, for example
/// "Label · 4 releases" (ADR 0166 R-PAGEHEADER-2, ADR 0158 R-AGREED-2).
pub(crate) fn publisher_metadata_line(
    word: &str,
    releases: Option<i64>,
    language: Language,
) -> PageMetadataLine {
    PageMetadataLine {
        words: artist_row_line(word, releases, language),
        date: None,
    }
}

/// Gives the playlist metadata line: "Playlist" and the month and the year of
/// the last update (ADR 0166 R-PAGEHEADER-2).
///
/// # Examples
///
/// ```
/// use musicindex_language::Language;
/// assert_eq!(musicindex_api::playlist_metadata_line(None, Language::En).words, "Playlist");
/// ```
#[must_use]
pub fn playlist_metadata_line(updated: Option<i64>, language: Language) -> PageMetadataLine {
    PageMetadataLine {
        words: language.text(Message::PagePlaylist, &[]),
        date: updated.map(|unix_secs| PageLineDate {
            updated: true,
            unix_secs,
            part: PageDatePart::MonthYear,
        }),
    }
}

/// Gives the text of a metadata line. `date_text` is the date of the line that
/// the app formatted, for example "Dec 2025". With no date text, the line
/// shows its words only (ADR 0166 R-PAGEHEADER-5 item 4).
///
/// # Examples
///
/// ```
/// use musicindex_language::Language;
/// let line = musicindex_api::playlist_metadata_line(Some(0), Language::En);
/// assert_eq!(
///     musicindex_api::page_metadata_text(&line, Some("Jan 1970"), Language::En),
///     "Playlist · updated Jan 1970"
/// );
/// ```
#[must_use]
pub fn page_metadata_text(
    line: &PageMetadataLine,
    date_text: Option<&str>,
    language: Language,
) -> String {
    let date = line
        .date
        .as_ref()
        .zip(date_text.filter(|text| !text.is_empty()))
        .map(|(date, text)| {
            if date.updated {
                language.text(Message::PageUpdatedDate, &[("date", Value::Text(text))])
            } else {
                text.to_owned()
            }
        });
    match (line.words.is_empty(), date) {
        (false, Some(date)) => format!("{} · {date}", line.words),
        (true, Some(date)) => date,
        (_, None) => line.words.clone(),
    }
}

/// Gives the count and known total time (ADR 0166 R-PAGEHEADER-4). A page of
/// the group podcast counts episodes (musicindex ADR 0149 R-PODSEARCH-1 item 6).
///
/// # Examples
///
/// ```
/// use musicindex_language::Language;
/// use musicindex_api::{MediumGroup, page_total_text};
/// assert_eq!(page_total_text(&[None], MediumGroup::Music, Language::En).as_deref(), Some("1 track"));
/// assert_eq!(page_total_text(&[None], MediumGroup::Podcast, Language::En).as_deref(), Some("1 episode"));
/// ```
#[must_use]
pub fn page_total_text(
    durations: &[Option<i64>],
    group: MediumGroup,
    language: Language,
) -> Option<String> {
    if durations.is_empty() {
        return None;
    }
    let count = Value::Count(i64::try_from(durations.len()).unwrap_or(i64::MAX));
    let mut known = durations
        .iter()
        .flatten()
        .copied()
        .filter(|duration| *duration >= 0)
        .peekable();
    if known.peek().is_none() {
        let message = match group {
            MediumGroup::Music => Message::CountTrack,
            MediumGroup::Podcast => Message::PageEpisodes,
        };
        return Some(language.text(message, &[("count", count)]));
    }
    let seconds: i128 = known.map(i128::from).sum();
    let minutes = if seconds > 0 {
        ((seconds + 30) / 60).max(1)
    } else {
        0
    };
    let hours = minutes / 60;
    let minutes = minutes % 60;
    let message = match (group, hours, minutes) {
        (MediumGroup::Music, 0, _) => Message::PageTrackMinutes,
        (MediumGroup::Music, _, 0) => Message::PageTrackHours,
        (MediumGroup::Music, _, _) => Message::PageTrackHoursMinutes,
        (MediumGroup::Podcast, 0, _) => Message::PageEpisodeMinutes,
        (MediumGroup::Podcast, _, 0) => Message::PageEpisodeHours,
        (MediumGroup::Podcast, _, _) => Message::PageEpisodeHoursMinutes,
    };
    Some(language.text(
        message,
        &[
            ("count", count),
            ("hours", Value::WideCount(hours)),
            ("minutes", Value::Count(i64::try_from(minutes).unwrap_or(0))),
        ],
    ))
}

/// Gives the plain description text (ADR 0166 R-PAGEHEADER-6)
///
/// # Examples
///
/// ```
/// assert_eq!(musicindex_api::plain_description(Some("<p>Text</p>")).as_deref(), Some("Text"));
/// ```
#[must_use]
pub fn plain_description(text: Option<&str>) -> Option<String> {
    let text = text?;
    let mut breaks = String::with_capacity(text.len());
    let mut rest = text;
    // Only a known break tag at this `<` changes. Other text stays, so a `<`
    // that is not a tag does not hide the break tag after it.
    while let Some(start) = rest.find('<') {
        breaks.push_str(&rest[..start]);
        rest = &rest[start..];
        let tag = ["<br>", "<br/>", "<br />", "</p>", "</div>", "</li>"]
            .into_iter()
            .find(|tag| {
                rest.get(..tag.len())
                    .is_some_and(|head| head.eq_ignore_ascii_case(tag))
            });
        if let Some(tag) = tag {
            breaks.push('\n');
            rest = &rest[tag.len()..];
        } else {
            breaks.push('<');
            rest = &rest[1..];
        }
    }
    breaks.push_str(rest);
    let plain = stophammer_parser::html::strip_html(&breaks).replace('\u{00a0}', " ");
    let mut lines = Vec::new();
    for line in plain.lines().map(str::trim) {
        if !line.is_empty() || lines.last().is_some_and(|last: &&str| !last.is_empty()) {
            lines.push(line);
        }
    }
    if lines.last() == Some(&"") {
        lines.pop();
    }
    let result = lines.join("\n");
    (!result.is_empty()).then_some(result)
}

/// One artist release for playback (ADR 0166 Open Point 2)
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArtistRelease {
    /// The release date in UTC Unix seconds.
    pub release_date: Option<i64>,
    /// The tracks in release sequence.
    pub items: Vec<FeedPageItem>,
}

/// Gives artist tracks with the newest release first (ADR 0166 Open Point 2)
///
/// # Examples
///
/// ```
/// assert!(musicindex_api::artist_play_items(Vec::new()).is_empty());
/// ```
#[must_use]
pub fn artist_play_items(mut releases: Vec<ArtistRelease>) -> Vec<FeedPageItem> {
    releases.sort_by_key(|release| std::cmp::Reverse(release.release_date));
    releases
        .into_iter()
        .flat_map(|release| release.items)
        .collect()
}

/// The text below the list (ADR 0166 R-PAGEHEADER-4)
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PageFooter {
    /// The release date in Unix seconds. The app formats it in the language
    /// and the time zone of the reader (ADR 0166 R-PAGEHEADER-5 item 4).
    pub date: Option<i64>,
    /// The track count and known total time.
    pub total: String,
}

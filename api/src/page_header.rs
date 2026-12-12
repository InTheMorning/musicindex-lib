//! Page header actions and text (musicindex ADR 0142 R-PAGEHEADER-5)
//!
//! The app supplies dates, durations and shuffle seeds. This module reads no system state.
//! Dates use UTC. Artist releases keep their track sequence.
//!
//! # Examples
//!
//! ```
//! use musicindex_api::{PageKind, PagePlay, page_actions, page_total_text};
//! assert_eq!(page_actions(PageKind::Artist, true, false).play, PagePlay::Available);
//! assert_eq!(page_total_text(&[Some(20)]).as_deref(), Some("1 track, 1 min"));
//! ```

use crate::{FeedPageItem, PageKind};
use musicindex_publisher::{
    roles::KnownRole,
    row_text::{PLAYLIST_WORD, artist_row_line},
};

/// The Play and Shuffle state (ADR 0142 R-PAGEHEADER-3)
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PagePlay {
    /// The page has no track controls.
    None,
    /// The controls cannot play.
    NotAvailable,
    /// The controls can play.
    Available,
}

/// The right circular button (ADR 0142 R-PAGEHEADER-3)
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PageRightIcon {
    /// Opens the Library controls.
    Library,
    /// Opens the follow controls.
    Follow,
}

/// An item of the page menu (ADR 0142 R-PAGEHEADER-1)
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PageMenuItem {
    /// Plays the page next.
    PlayNext,
    /// Adds the page to the queue.
    AddToQueue,
    /// Downloads the page.
    Download,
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
}

/// The action row and menu (ADR 0142 R-PAGEHEADER-3)
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PageActions {
    /// The state of Play and Shuffle.
    pub play: PagePlay,
    /// The circular button at the right of Play.
    pub right: Option<PageRightIcon>,
    /// The menu items in display sequence.
    pub menu: Vec<PageMenuItem>,
}

/// Gives the action row and menu (ADR 0142 R-PAGEHEADER-3)
///
/// # Examples
///
/// ```
/// use musicindex_api::{PageKind, PagePlay, page_actions};
/// assert_eq!(page_actions(PageKind::Curator, true, false).play, PagePlay::None);
/// ```
#[must_use]
pub fn page_actions(kind: PageKind, can_play: bool, has_funding: bool) -> PageActions {
    let play = if kind == PageKind::Curator {
        PagePlay::None
    } else if can_play {
        PagePlay::Available
    } else {
        PagePlay::NotAvailable
    };
    let right = match kind {
        PageKind::Release => Some(PageRightIcon::Library),
        PageKind::Artist | PageKind::PublicPlaylist | PageKind::Curator => {
            Some(PageRightIcon::Follow)
        }
        PageKind::PersonalPlaylist => None,
    };
    let mut menu = Vec::new();
    let track_list = matches!(
        kind,
        PageKind::Release | PageKind::PublicPlaylist | PageKind::PersonalPlaylist
    );
    if can_play && kind != PageKind::Curator {
        menu.extend([PageMenuItem::PlayNext, PageMenuItem::AddToQueue]);
        if track_list {
            menu.extend([PageMenuItem::Download, PageMenuItem::AddToPlaylist]);
        }
    }
    if kind == PageKind::Release {
        menu.push(PageMenuItem::AutoBoost);
    }
    if has_funding && kind != PageKind::PersonalPlaylist {
        menu.push(PageMenuItem::SupportLinks);
    }
    if can_play && track_list {
        menu.extend([PageMenuItem::Select, PageMenuItem::ReverseOrder]);
    }
    if kind != PageKind::PersonalPlaylist {
        menu.push(PageMenuItem::Share);
    }
    PageActions { play, right, menu }
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

// Gregorian eras have 146_097 days. March starts each year for the leap day arithmetic.
fn date_parts(unix_secs: i64) -> (i64, usize, i64) {
    let days = unix_secs.div_euclid(86_400) + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let march_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * march_month + 2) / 5 + 1;
    let month = march_month + if march_month < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);
    (
        year,
        usize::try_from(month - 1).expect("month is 1 through 12"),
        day,
    )
}

/// Gives the UTC date text (ADR 0142 R-PAGEHEADER-4)
///
/// # Examples
///
/// ```
/// assert_eq!(musicindex_api::page_date_text(0), "Jan 1, 1970");
/// ```
#[must_use]
pub fn page_date_text(unix_secs: i64) -> String {
    let (year, month, day) = date_parts(unix_secs);
    format!("{} {day}, {year}", MONTHS[month])
}

/// Gives the release metadata line (ADR 0142 R-PAGEHEADER-2)
///
/// # Examples
///
/// ```
/// assert_eq!(musicindex_api::release_metadata_line(Some("Album"), Some(0)).as_deref(), Some("Album · 1970"));
/// ```
#[must_use]
pub fn release_metadata_line(type_word: Option<&str>, release_date: Option<i64>) -> Option<String> {
    let year = release_date.map(|date| date_parts(date).0);
    match (type_word, year) {
        (Some(word), Some(year)) => Some(format!("{word} · {year}")),
        (Some(word), None) => Some(word.into()),
        (None, Some(year)) => Some(year.to_string()),
        (None, None) => None,
    }
}

/// Gives the artist metadata line (ADR 0142 R-PAGEHEADER-2)
///
/// # Examples
///
/// ```
/// assert_eq!(musicindex_api::artist_metadata_line(Some(1)), "Artist · 1 release");
/// ```
#[must_use]
pub fn artist_metadata_line(releases: Option<i64>) -> String {
    artist_row_line(KnownRole::Artist.screen_word(), releases)
}

/// Gives the playlist metadata line (ADR 0142 R-PAGEHEADER-2)
///
/// # Examples
///
/// ```
/// assert_eq!(musicindex_api::playlist_metadata_line(None), "Playlist");
/// ```
#[must_use]
pub fn playlist_metadata_line(updated: Option<i64>) -> String {
    updated.map_or_else(
        || PLAYLIST_WORD.into(),
        |date| {
            let (year, month, _) = date_parts(date);
            format!("{PLAYLIST_WORD} · updated {} {year}", MONTHS[month])
        },
    )
}

/// Gives the count and known total time (ADR 0142 R-PAGEHEADER-4)
///
/// # Examples
///
/// ```
/// assert_eq!(musicindex_api::page_total_text(&[None]).as_deref(), Some("1 track"));
/// ```
#[must_use]
pub fn page_total_text(durations: &[Option<i64>]) -> Option<String> {
    if durations.is_empty() {
        return None;
    }
    let count = durations.len();
    let word = if count == 1 { "track" } else { "tracks" };
    let count_text = format!("{count} {word}");
    let mut known = durations
        .iter()
        .flatten()
        .copied()
        .filter(|duration| *duration >= 0)
        .peekable();
    if known.peek().is_none() {
        return Some(count_text);
    }
    let seconds: i128 = known.map(i128::from).sum();
    let minutes = if seconds > 0 {
        ((seconds + 30) / 60).max(1)
    } else {
        0
    };
    let time = match (minutes / 60, minutes % 60) {
        (0, minutes) => format!("{minutes} min"),
        (hours, 0) => format!("{hours} h"),
        (hours, minutes) => format!("{hours} h {minutes} min"),
    };
    Some(format!("{count_text}, {time}"))
}

/// Gives the plain description text (ADR 0142 R-PAGEHEADER-6)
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

/// Gives a seeded shuffle sequence (ADR 0142 Open Point 1)
///
/// # Examples
///
/// ```
/// assert_eq!(musicindex_api::shuffle_order(1, 42), vec![0]);
/// ```
#[must_use]
pub fn shuffle_order(count: u32, mut seed: u64) -> Vec<u32> {
    let mut order: Vec<_> = (0..count).collect();
    for index in (1..count).rev() {
        order.swap(
            index as usize,
            shuffle_index(u64::from(index) + 1, &mut seed),
        );
    }
    order
}

fn shuffle_index(bound: u64, seed: &mut u64) -> usize {
    // Rejecting the lowest values removes bias from the bounded random number.
    let threshold = bound.wrapping_neg() % bound;
    loop {
        *seed = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut value = *seed;
        value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        value ^= value >> 31;
        if value >= threshold {
            return usize::try_from(value % bound).expect("index fits usize");
        }
    }
}

/// One artist release for playback (ADR 0142 Open Point 2)
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArtistRelease {
    /// The release date in UTC Unix seconds.
    pub release_date: Option<i64>,
    /// The tracks in release sequence.
    pub items: Vec<FeedPageItem>,
}

/// Gives artist tracks with the newest release first (ADR 0142 Open Point 2)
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

/// The text below the list (ADR 0142 R-PAGEHEADER-4)
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PageFooter {
    /// The release date text, when available.
    pub date: Option<String>,
    /// The track count and known total time.
    pub total: String,
}

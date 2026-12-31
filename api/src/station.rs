//! Stations from feeds and typed stations (musicindex ADR 0140).
//!
//! The app supplies identities, stores the JSON array, and runs each effect.
//! The stored array has no feed playback data.
//!
//! # Examples
//!
//! ```
//! use musicindex_api::{StationList, StationEvent};
//! use musicindex_language::Language;
//!
//! let mut stations = StationList::new("https://node.example");
//! let added = stations.update(StationEvent::AddTyped {
//!     id: "station-a".into(), name: "My station".into(),
//!     stream: "https://stream.example/audio".into(),
//!     alternate_stream: String::new(), track_info: String::new(),
//! });
//! assert!(added.changed);
//! assert!(stations.view(Language::En).rows[0].can_play);
//! let played = stations.update(StationEvent::Play {
//!     id: "station-a".into(), now_ms: 0, unix_secs: 0,
//! });
//! assert!(played.play.is_some());
//! assert!(played.effects.is_empty());
//! ```

use musicindex_language::{Language, Message, Value};
use std::collections::HashMap;
use std::fmt;

use musicindex_feed::{
    AlternateInput, CandidateKind, EnclosureInput, ItemMedia, MediaCandidate, PlayableTypes,
    alternate_sources, media_candidates, media_versions, selected_candidates,
};
use musicindex_relay_client::{event::parse_relay_event, live_item::LiveValueTag};
use serde::{Deserialize, Serialize};
use unicode_segmentation::UnicodeSegmentation;

use crate::generated::{
    FeedDetailPage, FeedResponse, LiveItemAlternateEnclosureResponse, LiveItemResponse,
};
use crate::request::{ListFailure, PagedRequest, RequestState, Requests, Response};
use crate::url::{encode_into, url};
use crate::{ListEffect, READ_INTERVAL_MS, StartTime, start_time_text};

/// The maximum station count
pub const MAXIMUM_STATION_COUNT: usize = 20;

/// The group of a feed
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediumGroup {
    /// The music routes.
    #[default]
    Music,
    /// The podcast routes.
    Podcast,
}
impl MediumGroup {
    /// Gives `true` for the music group
    ///
    /// # Examples
    /// ```
    /// use musicindex_api::MediumGroup;
    /// assert!(MediumGroup::Music.is_music());
    /// ```
    #[must_use]
    pub const fn is_music(&self) -> bool {
        matches!(self, Self::Music)
    }

    /// Gives the medium value that the type words read: `music` or `podcast`
    ///
    /// # Examples
    /// ```
    /// use musicindex_api::MediumGroup;
    /// assert_eq!(MediumGroup::Podcast.medium(), "podcast");
    /// ```
    #[must_use]
    pub const fn medium(self) -> &'static str {
        match self {
            Self::Music => "music",
            Self::Podcast => "podcast",
        }
    }

    /// Gives the path prefix of the group
    #[must_use]
    pub const fn path(self) -> &'static str {
        match self {
            Self::Music => "/v1",
            Self::Podcast => "/podcast/v1",
        }
    }
}

/// The selected field of a typed station
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TypedStream {
    Stream,
    Alternate,
}

/// The stored source of a station
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StationSource {
    /// A feed identity with no stored playback data.
    Feed {
        feed_guid: String,
        group: MediumGroup,
        live_item_guid: String,
        title: String,
        image_url: Option<String>,
    },
    /// The validated texts of a typed station.
    Typed {
        name: String,
        stream: String,
        alternate_stream: Option<String>,
        selected_stream: Option<TypedStream>,
        selected_bandwidth: Option<i64>,
        track_info: Option<String>,
    },
}
/// A stored station with an identity from the app
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Station {
    pub id: String,
    pub source: StationSource,
}

/// An error in a stream address
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AddressError {
    Empty,
    InvalidUrl,
    Credentials,
    Fragment,
}
/// An error in a station edit
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StationError {
    Stream(AddressError),
    AlternateStream(AddressError),
    SameStreams,
    TrackInfo,
    ListFull,
}
/// An unreadable stored station list
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StationReadError;
macro_rules! display_error {
    ($ty:ty) => {
        impl fmt::Display for $ty {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{self:?}")
            }
        }
        impl std::error::Error for $ty {}
    };
}
display_error!(AddressError);
display_error!(StationError);
display_error!(StationReadError);

impl StationReadError {
    /// Gives the text of a stored station list error
    #[must_use]
    pub fn text(self, language: Language) -> String {
        language.text(Message::StationReadFailed, &[])
    }
}

/// Gives the station editor text from Rainbrook ADR 0017
#[must_use]
pub fn station_error_text(error: &StationError, language: Language) -> String {
    match error {
        StationError::Stream(AddressError::Empty) => {
            language.text(Message::StationStreamEmpty, &[])
        }
        StationError::Stream(AddressError::InvalidUrl) => {
            language.text(Message::StationStreamInvalid, &[])
        }
        StationError::Stream(AddressError::Credentials) => {
            language.text(Message::StationStreamCredentials, &[])
        }
        StationError::Stream(AddressError::Fragment) => {
            language.text(Message::StationStreamFragment, &[])
        }
        StationError::AlternateStream(AddressError::Empty) => {
            language.text(Message::StationAlternateEmpty, &[])
        }
        StationError::AlternateStream(AddressError::InvalidUrl) => {
            language.text(Message::StationAlternateInvalid, &[])
        }
        StationError::AlternateStream(AddressError::Credentials) => {
            language.text(Message::StationAlternateCredentials, &[])
        }
        StationError::AlternateStream(AddressError::Fragment) => {
            language.text(Message::StationAlternateFragment, &[])
        }
        StationError::SameStreams => language.text(Message::StationSameStreams, &[]),
        StationError::TrackInfo => language.text(Message::StationTrackInfo, &[]),
        StationError::ListFull => language.text(
            Message::StationListFull,
            &[(
                "count",
                Value::Count(i64::try_from(MAXIMUM_STATION_COUNT).unwrap_or(i64::MAX)),
            )],
        ),
    }
}

/// Gives the text for the next show.
#[must_use]
pub fn station_next_text(start: &StartTime, language: Language) -> String {
    let start = start_time_text(start, language);
    language.text(Message::StationNext, &[("start", Value::Text(&start))])
}

/// Gives the text for a stream.
#[must_use]
pub fn station_stream_text(language: Language) -> String {
    language.text(Message::StationStream, &[])
}

/// Gives the text for `LiveNow`
#[must_use]
pub fn station_live_now_text(language: Language) -> String {
    language.text(Message::StationLiveNow, &[])
}

fn address(text: &str) -> Result<(String, String), AddressError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(AddressError::Empty);
    }
    if text.chars().any(char::is_whitespace) {
        return Err(AddressError::InvalidUrl);
    }
    let (scheme, rest) = text.split_once("://").ok_or(AddressError::InvalidUrl)?;
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return Err(AddressError::InvalidUrl);
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let parsed = url::Url::parse(text).map_err(|_| AddressError::InvalidUrl)?;
    if authority.is_empty()
        || authority.contains('\\')
        || parsed.host_str().is_none_or(str::is_empty)
    {
        return Err(AddressError::InvalidUrl);
    }
    if authority.contains('@') {
        return Err(AddressError::Credentials);
    }
    if text.contains('#') {
        return Err(AddressError::Fragment);
    }
    let port = if authority.starts_with('[') {
        authority
            .split_once(']')
            .and_then(|(_, tail)| tail.strip_prefix(':'))
    } else {
        authority.split_once(':').map(|(_, port)| port)
    };
    if let Some(port) = port
        && !port.is_empty()
        && port.parse::<u16>().ok().is_none_or(|p| p == 0)
    {
        return Err(AddressError::InvalidUrl);
    }
    let host = if authority.starts_with('[') {
        authority
            .split_once(']')
            .map_or(authority, |(host, _)| &host[1..])
    } else {
        authority.split(':').next().unwrap_or_default()
    };
    let host = if host.is_ascii() {
        percent_decoded(host)
    } else {
        parsed.host_str().unwrap_or(host).to_owned()
    };
    Ok((text.to_owned(), host))
}
/// Decodes each `%XX` triplet, as Swift `URLComponents.host` does.
fn percent_decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes
            .get(i + 1..i + 3)
            .and_then(|h| std::str::from_utf8(h).ok())
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        match (bytes[i], hex) {
            (b'%', Some(byte)) => {
                out.push(byte);
                i += 3;
            }
            (byte, _) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}
fn typed(
    name: &str,
    stream: &str,
    alternate: &str,
    track: &str,
) -> Result<StationSource, StationError> {
    let (stream, host) = address(stream).map_err(StationError::Stream)?;
    let alternate_stream = if alternate.trim().is_empty() {
        None
    } else {
        let (alternate, _) = address(alternate).map_err(StationError::AlternateStream)?;
        if alternate == stream {
            return Err(StationError::SameStreams);
        }
        Some(alternate)
    };
    let track_info = if track.trim().is_empty() {
        None
    } else {
        parse_relay_event(track.trim()).map_err(|_| StationError::TrackInfo)?;
        Some(track.trim().to_owned())
    };
    let name = if name.trim().is_empty() {
        host
    } else {
        name.trim().graphemes(true).take(40).collect()
    };
    Ok(StationSource::Typed {
        name,
        stream,
        alternate_stream,
        selected_stream: None,
        selected_bandwidth: None,
        track_info,
    })
}

/// The state of a station row
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StationState {
    Unread,
    Loading,
    Ready {
        live_item_guid: Option<String>,
        status: String,
    },
    OffAir,
    Failed {
        text: String,
        failure: crate::ReadFailure,
    },
}
/// The current playback data from a feed answer
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeedStationState {
    pub state: StationState,
    pub candidates: Vec<MediaCandidate>,
    /// The versions in feed sequence.
    pub versions: Vec<MediaCandidate>,
    pub live_values: Vec<LiveValueTag>,
}
impl FeedStationState {
    fn empty(state: StationState) -> Self {
        Self {
            state,
            candidates: vec![],
            versions: vec![],
            live_values: vec![],
        }
    }
}

/// Gives the media fields of an index item (musicindex ADR 0150
/// R-SOURCEORDER-3 item 3)
///
/// Each alternate has its position in the feed.
pub(crate) fn index_item_media(
    url: Option<&str>,
    mime_type: Option<&str>,
    alternates: impl IntoIterator<Item = (i64, AlternateInput)>,
) -> ItemMedia {
    let mut alternates: Vec<_> = alternates.into_iter().collect();
    alternates.sort_by_key(|(position, _)| *position);
    ItemMedia {
        enclosure: url.map(|url| EnclosureInput {
            url: url.to_owned(),
            mime_type: mime_type.map(str::to_owned),
        }),
        alternates: alternates
            .into_iter()
            .map(|(_, alternate)| alternate)
            .collect(),
    }
}

pub(crate) fn live_item_media(
    url: Option<&str>,
    mime_type: Option<&str>,
    alternates: &[LiveItemAlternateEnclosureResponse],
) -> (Vec<MediaCandidate>, Vec<MediaCandidate>) {
    let media = index_item_media(
        url,
        mime_type,
        alternates.iter().map(|alternate| {
            (
                alternate.position,
                AlternateInput {
                    mime_type: alternate.mime_type.clone(),
                    sources: alternate_sources(
                        Some(&alternate.url),
                        alternate.sources.iter().map(|source| source.uri.as_str()),
                    ),
                    title: alternate.title.clone(),
                    bitrate: alternate.bitrate,
                    height: alternate.height,
                    lang: alternate.lang.clone(),
                    codecs: alternate.codecs.clone(),
                    rel: alternate.rel.clone(),
                    default: alternate.is_default == Some(true),
                },
            )
        }),
    );
    (
        media_candidates(&media, &PlayableTypes::Any),
        media_versions(&media, &PlayableTypes::Any),
    )
}

/// Selects a live item and its playback data (musicindex ADR 0140 R-STATION-2)
#[must_use]
pub fn feed_station_state(live_item_guid: &str, feed: &FeedResponse) -> FeedStationState {
    let items = feed.live_items.as_deref().unwrap_or_default();
    station_playback(select_live_item(live_item_guid, items))
}

fn select_live_item<'a>(guid: &str, items: &'a [LiveItemResponse]) -> Option<&'a LiveItemResponse> {
    let live = || items.iter().find(|item| item.status == "live");
    match items.iter().find(|item| item.live_item_guid == guid) {
        Some(saved) if saved.status == "ended" => live().or(Some(saved)),
        Some(saved) => Some(saved),
        None => live().or_else(|| items.iter().find(|item| item.status == "pending")),
    }
}

pub(crate) fn station_playback(item: Option<&LiveItemResponse>) -> FeedStationState {
    let Some(item) = item else {
        return FeedStationState::empty(StationState::OffAir);
    };
    let (candidates, versions) = live_item_media(
        item.enclosure_url.as_deref(),
        item.enclosure_type.as_deref(),
        &item.alternate_enclosures,
    );
    if candidates.is_empty() {
        return FeedStationState::empty(StationState::OffAir);
    }
    FeedStationState {
        state: StationState::Ready {
            live_item_guid: Some(item.live_item_guid.clone()),
            status: item.status.clone(),
        },
        candidates,
        versions,
        live_values: item
            .live_values
            .iter()
            .map(|v| LiveValueTag {
                uri: v.uri.clone(),
                protocol: v.protocol.clone().unwrap_or_default(),
            })
            .collect(),
    }
}
/// The record for a station removal and undo
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StationDeletion {
    pub station: Station,
    pub index: u32,
    pub was_selected: bool,
}
/// The playback command for the app
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StationPlay {
    pub id: String,
    pub candidates: Vec<MediaCandidate>,
    /// The versions in feed sequence.
    pub versions: Vec<MediaCandidate>,
    pub live_values: Vec<LiveValueTag>,
    pub track_info: Option<String>,
    pub selected_bandwidth: Option<i64>,
}
/// An event for the station list
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StationEvent {
    AddFeed {
        id: String,
        feed_guid: String,
        group: MediumGroup,
        live_item_guid: String,
        title: String,
        image_url: Option<String>,
    },
    AddTyped {
        id: String,
        name: String,
        stream: String,
        alternate_stream: String,
        track_info: String,
    },
    UpdateTyped {
        id: String,
        name: String,
        stream: String,
        alternate_stream: String,
        track_info: String,
    },
    Delete {
        id: String,
    },
    Restore {
        deletion: StationDeletion,
    },
    Select {
        id: String,
    },
    SelectStream {
        id: String,
        candidate: MediaCandidate,
    },
    SelectQuality {
        id: String,
        bandwidth: Option<i64>,
    },
    Open {
        now_ms: u64,
        unix_secs: i64,
    },
    Play {
        id: String,
        now_ms: u64,
        unix_secs: i64,
    },
    Response {
        request: u64,
        status: u16,
        retry_after: Option<String>,
        body: Vec<u8>,
        now_ms: u64,
    },
    NetworkFailed {
        request: u64,
    },
    Clock {
        now_ms: u64,
        unix_secs: i64,
    },
    /// The app leaves the station list or ends the wait for a play (Rainbrook ADR 0053, energy audit D1).
    /// Each pending read, its play flag and its retry wait end. A later response for it does nothing.
    /// A 429 pause of the node stays until its time.
    Close,
}
/// The result of one station event
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct StationResult {
    pub changed: bool,
    pub error: Option<StationError>,
    pub deletion: Option<StationDeletion>,
    pub play: Option<StationPlay>,
    pub effects: Vec<ListEffect>,
}
/// The source identity of a station row
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StationKind {
    Feed {
        group: MediumGroup,
        feed_guid: String,
    },
    Typed,
}
/// The state for the second line of a station row.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StationRowState {
    /// The selected item is in the Now view.
    LiveNow,
    /// An upcoming show has a future start.
    Next { start_unix: i64 },
    /// The station has a stream.
    Stream,
    /// The feed has no stream or upcoming start.
    OffAir,
}
/// One station row for the app
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StationRow {
    pub id: String,
    pub kind: StationKind,
    pub name: String,
    pub image_url: Option<String>,
    /// The state of the last read. The apps use it to stop the wait for a play.
    pub state: StationState,
    /// The state for the second line, if the row has one.
    pub row_state: Option<StationRowState>,
    /// The GUID of the live item that supplied the candidates.
    pub live_item_guid: Option<String>,
    pub candidates: Vec<MediaCandidate>,
    /// The versions in feed sequence.
    pub versions: Vec<MediaCandidate>,
    pub live_values: Vec<LiveValueTag>,
    /// The first field of the station editor. `candidates` has the selected
    /// stream first, so the editor must not read its fields from `candidates`.
    /// `None` for a station from a feed.
    pub stream: Option<String>,
    /// The second field of the station editor.
    pub alternate_stream: Option<String>,
    pub track_info: Option<String>,
    pub can_play: bool,
    pub shows_live_dot: bool,
}
/// The station rows and selection for the app
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StationListView {
    pub rows: Vec<StationRow>,
    pub selected: Option<String>,
    pub feed_guids: Vec<String>,
    pub is_full: bool,
}

#[derive(Debug)]
struct FeedRead {
    page: PagedRequest,
    play: bool,
}
impl FeedRead {
    fn new() -> Self {
        Self {
            page: PagedRequest::new(true),
            play: false,
        }
    }
}
pub(crate) fn upcoming_start(item: &LiveItemResponse) -> Option<i64> {
    item.scheduled_start.filter(|_| item.in_upcoming_view)
}

pub(crate) fn next_start<T>(
    starts: impl Iterator<Item = (i64, T)>,
    unix_secs: i64,
) -> Option<(i64, T)> {
    starts
        .filter(|(start, _)| *start > unix_secs)
        .min_by_key(|(start, _)| *start)
}

#[derive(Debug)]
struct FeedAnswer {
    playback: FeedStationState,
    in_now_view: bool,
    upcoming_starts: Vec<i64>,
}
impl FeedAnswer {
    fn new(guid: &str, items: &[LiveItemResponse]) -> Self {
        let selected = select_live_item(guid, items);
        Self {
            playback: station_playback(selected),
            in_now_view: selected.is_some_and(|item| item.in_now_view),
            upcoming_starts: items.iter().filter_map(upcoming_start).collect(),
        }
    }

    fn row_state(&self, unix_secs: i64) -> StationRowState {
        if self.in_now_view {
            StationRowState::LiveNow
        } else if let Some((start_unix, ())) = next_start(
            self.upcoming_starts.iter().map(|&start| (start, ())),
            unix_secs,
        ) {
            StationRowState::Next { start_unix }
        } else if self.playback.candidates.is_empty() {
            StationRowState::OffAir
        } else {
            StationRowState::Stream
        }
    }
}

/// The station list with no storage or network calls
#[derive(Debug)]
pub struct StationList {
    base_url: String,
    stations: Vec<Station>,
    selected: Option<String>,
    requests: Requests,
    reads: HashMap<String, FeedRead>,
    answers: HashMap<String, FeedAnswer>,
    failures: HashMap<String, ListFailure>,
    last_round_ms: Option<u64>,
    // The app has a timer for the next round.
    has_round_wake: bool,
    unix_secs: i64,
}

// Swift uses no kind key for a typed station.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Stored {
    id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    feed_guid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    group: Option<MediumGroup>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    live_item_guid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    image_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    stream: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    alternate_stream: Option<String>,
    #[serde(
        default,
        deserialize_with = "read_selected_stream",
        skip_serializing_if = "Option::is_none"
    )]
    selected_stream: Option<TypedStream>,
    #[serde(
        default,
        deserialize_with = "read_selected_bandwidth",
        skip_serializing_if = "Option::is_none"
    )]
    selected_bandwidth: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    track_info: Option<String>,
}

fn read_optional_stored<'de, D, T>(
    deserializer: D,
    accepts: impl FnOnce(&str) -> bool,
) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned,
{
    // The raw text also accepts a number that is out of range.
    let value = Box::<serde_json::value::RawValue>::deserialize(deserializer)?;
    let text = value.get();
    Ok(accepts(text)
        .then(|| serde_json::from_str(text).ok())
        .flatten())
}

fn read_selected_stream<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<TypedStream>, D::Error> {
    read_optional_stored(deserializer, |text| text.starts_with('"'))
}

fn read_selected_bandwidth<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<i64>, D::Error> {
    read_optional_stored(deserializer, |_| true)
        .map(|value| value.filter(|bandwidth| *bandwidth >= 0))
}

impl StationList {
    /// Makes an empty station list
    #[must_use]
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.into(),
            stations: vec![],
            selected: None,
            requests: Requests::default(),
            reads: HashMap::new(),
            answers: HashMap::new(),
            failures: HashMap::new(),
            last_round_ms: None,
            has_round_wake: false,
            unix_secs: 0,
        }
    }
    /// Reads the stored JSON array without changes to its texts
    ///
    /// # Errors
    /// Returns an error for an unreadable array or station.
    pub fn read(
        base_url: &str,
        json: &str,
        selected: Option<String>,
    ) -> Result<Self, StationReadError> {
        let parse = || -> Option<Vec<Station>> {
            let stored: Vec<Stored> = serde_json::from_str(json).ok()?;
            stored
                .into_iter()
                .map(|s| {
                    let source = match s.kind.as_deref() {
                        Some("feed") => StationSource::Feed {
                            feed_guid: s.feed_guid?,
                            group: s.group?,
                            live_item_guid: s.live_item_guid?,
                            title: s.title?,
                            image_url: s.image_url,
                        },
                        None => StationSource::Typed {
                            name: s.name?,
                            stream: s.stream?,
                            alternate_stream: s.alternate_stream,
                            selected_stream: s.selected_stream,
                            selected_bandwidth: s.selected_bandwidth,
                            track_info: s.track_info,
                        },
                        Some(_) => return None,
                    };
                    Some(Station { id: s.id, source })
                })
                .collect()
        };
        let stations = parse().ok_or(StationReadError)?;
        let mut list = Self::new(base_url);
        list.stations = stations;
        list.selected = selected;
        Ok(list)
    }
    /// Gives the stored JSON array with the Swift keys
    #[must_use]
    #[expect(
        clippy::missing_panics_doc,
        reason = "The stored array contains only strings and enum values."
    )]
    pub fn to_json(&self) -> String {
        let rows: Vec<_> = self
            .stations
            .iter()
            .map(|s| {
                let mut row = Stored {
                    id: s.id.clone(),
                    kind: None,
                    feed_guid: None,
                    group: None,
                    live_item_guid: None,
                    title: None,
                    image_url: None,
                    name: None,
                    stream: None,
                    alternate_stream: None,
                    selected_stream: None,
                    selected_bandwidth: None,
                    track_info: None,
                };
                match &s.source {
                    StationSource::Feed {
                        feed_guid,
                        group,
                        live_item_guid,
                        title,
                        image_url,
                    } => {
                        row.kind = Some("feed".into());
                        row.feed_guid = Some(feed_guid.clone());
                        row.group = Some(*group);
                        row.live_item_guid = Some(live_item_guid.clone());
                        row.title = Some(title.clone());
                        row.image_url.clone_from(image_url);
                    }
                    StationSource::Typed {
                        name,
                        stream,
                        alternate_stream,
                        selected_stream,
                        selected_bandwidth,
                        track_info,
                    } => {
                        row.name = Some(name.clone());
                        row.stream = Some(stream.clone());
                        row.alternate_stream.clone_from(alternate_stream);
                        row.selected_stream = *selected_stream;
                        row.selected_bandwidth = *selected_bandwidth;
                        row.track_info.clone_from(track_info);
                    }
                }
                row
            })
            .collect();
        serde_json::to_string(&rows).expect("station texts serialize")
    }
    /// Applies one event and gives storage changes and app commands
    #[expect(
        clippy::too_many_lines,
        reason = "The event match keeps the station transitions together."
    )]
    pub fn update(&mut self, event: StationEvent) -> StationResult {
        let mut result = StationResult::default();
        let updating = matches!(&event, StationEvent::UpdateTyped { .. });
        match event {
            StationEvent::AddFeed {
                id,
                feed_guid,
                group,
                live_item_guid,
                title,
                image_url,
            } => {
                let duplicate = self.stations.iter().any(|s| s.id == id || matches!(
                    &s.source, StationSource::Feed { feed_guid: guid, .. } if guid == &feed_guid
                ));
                if !duplicate {
                    let source = StationSource::Feed {
                        feed_guid,
                        group,
                        live_item_guid,
                        title,
                        image_url,
                    };
                    self.add(Station { id, source }, &mut result);
                }
            }
            StationEvent::AddTyped {
                id,
                name,
                stream,
                alternate_stream,
                track_info,
            }
            | StationEvent::UpdateTyped {
                id,
                name,
                stream,
                alternate_stream,
                track_info,
            } => {
                let position = self.stations.iter().position(|s| s.id == id);
                if updating
                    && position.is_none_or(|i| {
                        !matches!(self.stations[i].source, StationSource::Typed { .. })
                    })
                {
                    return result;
                }
                if !updating && self.stations.len() >= MAXIMUM_STATION_COUNT {
                    result.error = Some(StationError::ListFull);
                } else if updating || position.is_none() {
                    match typed(&name, &stream, &alternate_stream, &track_info) {
                        Ok(mut source) => {
                            if let Some(i) = position {
                                let stored = &mut self.stations[i].source;
                                keep_typed_selection(stored, &mut source);
                                result.changed = *stored != source;
                                *stored = source;
                            } else {
                                self.add(Station { id, source }, &mut result);
                            }
                        }
                        Err(error) => result.error = Some(error),
                    }
                }
            }
            StationEvent::Delete { id } => {
                result.deletion = self.delete(&id);
                result.changed = result.deletion.is_some();
            }
            StationEvent::Restore { deletion } => {
                result.changed = self.restore(deletion, &mut result.effects);
            }
            StationEvent::Select { id } => {
                if self.stations.iter().any(|s| s.id == id) && self.selected.as_ref() != Some(&id) {
                    self.selected = Some(id);
                    result.changed = true;
                }
            }
            StationEvent::SelectStream { id, candidate } => {
                result.changed = self.select_stream(&id, &candidate);
            }
            StationEvent::SelectQuality { id, bandwidth } => {
                result.changed = self.select_quality(&id, bandwidth);
            }
            StationEvent::Open { now_ms, unix_secs } => {
                self.unix_secs = unix_secs;
                self.read_round(now_ms, &mut result.effects);
                self.clock(now_ms, &mut result.effects);
            }
            StationEvent::Play {
                id,
                now_ms,
                unix_secs,
            } => {
                self.unix_secs = unix_secs;
                if let Some(station) = self.stations.iter().find(|station| station.id == id) {
                    if let StationSource::Typed {
                        selected_bandwidth, ..
                    } = &station.source
                    {
                        result.play = Some(play(self.row(station, None), *selected_bandwidth));
                        return result;
                    }
                    self.reads.entry(id).or_insert_with(FeedRead::new).play = true;
                    self.clock(now_ms, &mut result.effects);
                }
            }
            StationEvent::Clock { now_ms, unix_secs } => {
                self.unix_secs = unix_secs;
                if self
                    .last_round_ms
                    .is_some_and(|at| now_ms >= at.saturating_add(READ_INTERVAL_MS))
                {
                    if self.has_feed() {
                        self.read_round(now_ms, &mut result.effects);
                    } else {
                        self.has_round_wake = false;
                    }
                }
                self.clock(now_ms, &mut result.effects);
            }
            StationEvent::Close => {
                self.last_round_ms = None;
                self.has_round_wake = false;
                self.reads.clear();
            }
            StationEvent::NetworkFailed { request } => {
                if let Some(read) = self.reads.values_mut().find(|r| r.page.sending(request)) {
                    self.requests
                        .network_failed(&mut read.page, &mut result.effects);
                } else {
                    return result;
                }
            }
            StationEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            } => {
                self.response(
                    request,
                    Response {
                        status,
                        retry_after: retry_after.as_deref(),
                        body: &body,
                        now_ms,
                    },
                    &mut result,
                );
            }
        }
        self.finish_failures();
        self.send(&mut result.effects);
        result
    }
    fn delete(&mut self, id: &str) -> Option<StationDeletion> {
        let index = self.stations.iter().position(|s| s.id == id)?;
        let was_selected = self.selected.as_deref() == Some(id);
        let station = self.stations.remove(index);
        if was_selected {
            self.selected = None;
        }
        self.reads.remove(id);
        self.answers.remove(id);
        self.failures.remove(id);

        Some(StationDeletion {
            station,
            index: u32::try_from(index).expect("station index"),
            was_selected,
        })
    }
    fn restore(&mut self, deletion: StationDeletion, effects: &mut Vec<ListEffect>) -> bool {
        if self.stations.len() >= MAXIMUM_STATION_COUNT
            || self.stations.iter().any(|s| s.id == deletion.station.id)
        {
            return false;
        }
        if deletion.was_selected {
            self.selected = Some(deletion.station.id.clone());
        }
        self.read_if_open(&deletion.station, effects);
        self.stations.insert(
            (deletion.index as usize).min(self.stations.len()),
            deletion.station,
        );
        true
    }
    fn response(&mut self, request: u64, response: Response<'_>, result: &mut StationResult) {
        let Some(id) = self.stations.iter().find_map(|s| {
            self.reads
                .get(&s.id)
                .filter(|r| r.page.sending(request))
                .map(|_| s.id.clone())
        }) else {
            return;
        };
        let read = self.reads.get_mut(&id).expect("matching read");
        if response.status == 404 {
            self.answers.insert(id.clone(), FeedAnswer::new("", &[]));
            self.failures.remove(&id);
            self.reads.remove(&id);
        } else if let Some(feeds) = self.requests.response::<FeedDetailPage>(
            &mut read.page,
            response,
            ListFailure::Unavailable,
            &mut result.effects,
        ) {
            if let Some(Station {
                source: StationSource::Feed { live_item_guid, .. },
                ..
            }) = self.stations.iter().find(|s| s.id == id)
                && let Some(feed) = feeds.first()
            {
                let items = feed.live_items.as_deref().unwrap_or_default();
                self.answers
                    .insert(id.clone(), FeedAnswer::new(live_item_guid, items));
                self.failures.remove(&id);
            }
            let should_play = read.play;
            self.reads.remove(&id);

            if should_play {
                result.play = self
                    .stations
                    .iter()
                    .find(|station| station.id == id)
                    .map(|station| self.row(station, None))
                    .filter(|row| row.can_play)
                    .map(|row| play(row, None));
            }
        }
    }
    fn add(&mut self, station: Station, result: &mut StationResult) {
        if self.stations.len() >= MAXIMUM_STATION_COUNT {
            result.error = Some(StationError::ListFull);
        } else {
            self.read_if_open(&station, &mut result.effects);
            self.stations.push(station);
            result.changed = true;
        }
    }
    fn read_if_open(&mut self, station: &Station, effects: &mut Vec<ListEffect>) {
        let Some(last_round_ms) = self.last_round_ms else {
            return;
        };
        if !matches!(station.source, StationSource::Feed { .. }) {
            return;
        }
        // With no feed, no timer runs. The first feed must start it.
        if !self.has_round_wake {
            self.has_round_wake = true;
            effects.push(ListEffect::WakeAt {
                at_ms: last_round_ms.saturating_add(READ_INTERVAL_MS),
            });
        }
        self.reads
            .entry(station.id.clone())
            .or_insert_with(FeedRead::new);
    }

    fn has_feed(&self) -> bool {
        self.stations
            .iter()
            .any(|station| matches!(station.source, StationSource::Feed { .. }))
    }

    fn read_round(&mut self, now_ms: u64, effects: &mut Vec<ListEffect>) {
        self.last_round_ms = Some(now_ms);
        for station in &self.stations {
            if matches!(station.source, StationSource::Feed { .. }) {
                self.reads
                    .entry(station.id.clone())
                    .or_insert_with(FeedRead::new);
            }
        }
        self.has_round_wake = self.has_feed();
        if self.has_round_wake {
            effects.push(ListEffect::WakeAt {
                at_ms: now_ms.saturating_add(READ_INTERVAL_MS),
            });
        }
    }

    fn clock(&mut self, now: u64, effects: &mut Vec<ListEffect>) {
        self.requests
            .clock(now, self.reads.values().any(|r| r.page.waiting()), effects);
    }
    fn finish_failures(&mut self) {
        let failed: Vec<_> = self
            .reads
            .iter()
            .filter_map(|(id, r)| match self.requests.state(&r.page) {
                RequestState::Failed { failure } => Some((id.clone(), failure)),
                _ => None,
            })
            .collect();
        for (id, failure) in failed {
            self.reads.remove(&id);
            self.failures.insert(id, failure);
        }
    }
    fn send(&mut self, effects: &mut Vec<ListEffect>) {
        // The stored sequence fixes the order of requests.
        for station in &self.stations {
            if let (
                StationSource::Feed {
                    feed_guid, group, ..
                },
                Some(read),
            ) = (&station.source, self.reads.get_mut(&station.id))
            {
                let mut path = format!("{}/feeds/", group.path());
                encode_into(&mut path, feed_guid);
                self.requests
                    .send(&mut read.page, |_| url(&self.base_url, &path, &[]), effects);
            }
        }
    }
    /// Gives the station rows and selection
    #[must_use]
    pub fn view(&self, language: Language) -> StationListView {
        let rows = self
            .stations
            .iter()
            .map(|station| self.row(station, Some(language)))
            .collect();
        StationListView {
            rows,
            selected: self.selected.clone(),
            feed_guids: self
                .stations
                .iter()
                .filter_map(|s| match &s.source {
                    StationSource::Feed { feed_guid, .. } => Some(feed_guid.clone()),
                    StationSource::Typed { .. } => None,
                })
                .collect(),
            is_full: self.stations.len() >= MAXIMUM_STATION_COUNT,
        }
    }
    fn select_stream(&mut self, id: &str, candidate: &MediaCandidate) -> bool {
        let Some(StationSource::Typed {
            stream,
            alternate_stream: Some(alternate),
            selected_stream,
            ..
        }) = self
            .stations
            .iter_mut()
            .find(|s| s.id == id)
            .map(|s| &mut s.source)
        else {
            return false;
        };
        // The menu gives these candidates, so a stored URL with spaces also agrees.
        let streams = typed_candidates(stream, Some(alternate), None);
        if streams.len() < 2 {
            return false;
        }
        let Some(selected) = streams
            .iter()
            .find(|s| s.sources.iter().any(|url| candidate.sources.contains(url)))
        else {
            return false;
        };
        let selection = if selected.kind == CandidateKind::Alternate {
            TypedStream::Alternate
        } else {
            TypedStream::Stream
        };
        selected_stream.replace(selection) != Some(selection)
    }

    fn select_quality(&mut self, id: &str, bandwidth: Option<i64>) -> bool {
        if bandwidth.is_some_and(|value| value < 0) {
            return false;
        }
        let Some(StationSource::Typed {
            selected_bandwidth, ..
        }) = self
            .stations
            .iter_mut()
            .find(|station| station.id == id)
            .map(|station| &mut station.source)
        else {
            return false;
        };
        std::mem::replace(selected_bandwidth, bandwidth) != bandwidth
    }

    fn row(&self, station: &Station, language: Option<Language>) -> StationRow {
        let row = match &station.source {
            StationSource::Typed {
                name,
                stream,
                alternate_stream,
                selected_stream,
                track_info,
                ..
            } => {
                let candidates =
                    typed_candidates(stream, alternate_stream.as_deref(), *selected_stream);
                let state = if candidates.is_empty() {
                    StationState::OffAir
                } else {
                    StationState::Ready {
                        live_item_guid: None,
                        status: String::new(),
                    }
                };
                let data = FeedStationState {
                    state,
                    candidates,
                    versions: vec![],
                    live_values: vec![],
                };
                (
                    StationKind::Typed,
                    name.clone(),
                    None,
                    data,
                    (Some(stream.clone()), alternate_stream.clone()),
                    track_info.clone(),
                    Some(StationRowState::Stream),
                )
            }
            StationSource::Feed {
                feed_guid,
                group,
                title,
                image_url,
                ..
            } => {
                let answer = self.answers.get(&station.id);
                let data = answer.map_or_else(
                    || FeedStationState::empty(StationState::Unread),
                    |answer| answer.playback.clone(),
                );
                (
                    StationKind::Feed {
                        group: *group,
                        feed_guid: feed_guid.clone(),
                    },
                    title.clone(),
                    image_url.clone(),
                    data,
                    (None, None),
                    None,
                    answer.map(|answer| answer.row_state(self.unix_secs)),
                )
            }
        };
        let (kind, name, image_url, data, (stream, alternate_stream), track_info, row_state) = row;
        let (live_item_guid, shows_live_dot) = match &data.state {
            StationState::Ready {
                live_item_guid,
                status,
            } => (live_item_guid.clone(), status == "live"),
            _ => (None, false),
        };
        let state = if self.reads.contains_key(&station.id) {
            StationState::Loading
        } else if let (Some(failure), Some(language)) = (self.failures.get(&station.id), language) {
            StationState::Failed {
                text: failure.text(language),
                failure: failure.cause(),
            }
        } else {
            data.state
        };
        StationRow {
            id: station.id.clone(),
            kind,
            name,
            image_url,
            shows_live_dot,
            row_state,
            live_item_guid,
            can_play: !data.candidates.is_empty(),
            state,
            candidates: data.candidates,
            versions: data.versions,
            live_values: data.live_values,
            stream,
            alternate_stream,
            track_info,
        }
    }
}

/// Gives a stored address in the form that the station editor gives, or `None` for an empty text
fn typed_address(text: &str) -> Option<String> {
    address(text).ok().map(|(address, _)| address)
}

fn keep_typed_selection(stored: &StationSource, updated: &mut StationSource) {
    if let (
        StationSource::Typed {
            stream,
            alternate_stream,
            selected_stream,
            selected_bandwidth,
            ..
        },
        StationSource::Typed {
            stream: updated_stream,
            alternate_stream: updated_alternate,
            selected_stream: updated_selection,
            selected_bandwidth: updated_bandwidth,
            ..
        },
    ) = (stored, updated)
        && typed_address(stream).as_ref() == Some(updated_stream)
        && alternate_stream.as_deref().and_then(typed_address) == *updated_alternate
    {
        *updated_selection = *selected_stream;
        *updated_bandwidth = *selected_bandwidth;
    }
}

fn typed_candidates(
    stream: &str,
    alternate_stream: Option<&str>,
    selected_stream: Option<TypedStream>,
) -> Vec<MediaCandidate> {
    let alternate = alternate_stream
        .and_then(MediaCandidate::from_url)
        .map(|mut candidate| {
            candidate.kind = CandidateKind::Alternate;
            candidate
        });
    let candidates: Vec<_> = MediaCandidate::from_url(stream)
        .into_iter()
        .chain(alternate)
        .collect();
    if selected_stream == Some(TypedStream::Alternate)
        && let Some(selected) = candidates
            .iter()
            .find(|c| c.kind == CandidateKind::Alternate)
    {
        return selected_candidates(&candidates, selected);
    }
    candidates
}

fn play(row: StationRow, selected_bandwidth: Option<i64>) -> StationPlay {
    StationPlay {
        id: row.id,
        candidates: row.candidates,
        versions: row.versions,
        live_values: row.live_values,
        track_info: row.track_info,
        selected_bandwidth,
    }
}

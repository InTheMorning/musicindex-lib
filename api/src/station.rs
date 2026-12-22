//! Stations from feeds and typed stations (musicindex ADR 0140).
//!
//! The app supplies identities, stores the JSON array, and runs each effect.
//! The stored array has no feed playback data.
//!
//! # Examples
//!
//! ```
//! use musicindex_api::{StationList, StationEvent};
//!
//! let mut stations = StationList::new("https://node.example");
//! let added = stations.update(StationEvent::AddTyped {
//!     id: "station-a".into(), name: "My station".into(),
//!     stream: "https://stream.example/audio".into(),
//!     alternate_stream: String::new(), track_info: String::new(),
//! });
//! assert!(added.changed);
//! assert!(stations.view().rows[0].can_play);
//! let played = stations.update(StationEvent::Play {
//!     id: "station-a".into(), now_ms: 0,
//! });
//! assert!(played.play.is_some());
//! assert!(played.effects.is_empty());
//! ```

use std::collections::HashMap;
use std::fmt;

use musicindex_feed::{
    AlternateInput, EnclosureInput, ItemMedia, MediaCandidate, PlayableTypes, media_candidates,
};
use musicindex_relay_client::{event::parse_relay_event, live_item::LiveValueTag};
use serde::{Deserialize, Serialize};
use unicode_segmentation::UnicodeSegmentation;

use crate::generated::{
    EnclosureSourceResponse, FeedDetailPage, FeedResponse, LiveItemAlternateEnclosureResponse,
};
use crate::request::{PagedRequest, Requests, Response};
use crate::url::{encode_into, url};
use crate::{ListEffect, ListState, UNAVAILABLE_TEXT};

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
pub struct StationReadError {
    pub detail: String,
}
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

/// Gives the station editor text from Rainbrook ADR 0017
#[must_use]
pub fn station_error_text(error: &StationError, app_name: &str) -> String {
    match error {
        StationError::Stream(AddressError::Empty) => {
            return format!("Open {app_name} and save your stream URL first.");
        }
        StationError::Stream(AddressError::InvalidUrl) => {
            "Enter a complete HTTP or HTTPS stream URL."
        }
        StationError::Stream(AddressError::Credentials) => {
            "Use a stream URL without a username or password."
        }
        StationError::Stream(AddressError::Fragment) => {
            "Remove the fragment after the # character from the stream URL."
        }
        StationError::AlternateStream(AddressError::Empty) => {
            "Enter an alternate stream URL, or leave it empty."
        }
        StationError::AlternateStream(AddressError::InvalidUrl) => {
            "Enter a complete HTTP or HTTPS alternate stream URL."
        }
        StationError::AlternateStream(AddressError::Credentials) => {
            "Use an alternate stream URL without a username or password."
        }
        StationError::AlternateStream(AddressError::Fragment) => {
            "Remove the fragment after the # character from the alternate stream URL."
        }
        StationError::SameStreams => "The alternate stream must be different from the stream.",
        StationError::TrackInfo => {
            "Enter a correct live value address, or leave the live value address empty."
        }
        StationError::ListFull => "Delete a station first. The list already has 20 stations.",
    }
    .into()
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
    },
}
/// The current playback data from a feed answer
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeedStationState {
    pub state: StationState,
    pub candidates: Vec<MediaCandidate>,
    pub live_values: Vec<LiveValueTag>,
}
impl FeedStationState {
    fn empty(state: StationState) -> Self {
        Self {
            state,
            candidates: vec![],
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

/// Gives the source URLs of an index alternate in their sequence
///
/// An answer with no `sources` gives its `url`.
pub(crate) fn index_sources(url: Option<&str>, sources: &[EnclosureSourceResponse]) -> Vec<String> {
    if sources.is_empty() {
        url.map(str::to_owned).into_iter().collect()
    } else {
        sources.iter().map(|source| source.uri.clone()).collect()
    }
}

pub(crate) fn live_item_candidates(
    url: Option<&str>,
    mime_type: Option<&str>,
    alternates: &[LiveItemAlternateEnclosureResponse],
) -> Vec<MediaCandidate> {
    let media = index_item_media(
        url,
        mime_type,
        alternates.iter().map(|alternate| {
            (
                alternate.position,
                AlternateInput {
                    mime_type: alternate.mime_type.clone(),
                    sources: index_sources(Some(&alternate.url), &alternate.sources),
                    rel: alternate.rel.clone(),
                    default: alternate.is_default == Some(true),
                },
            )
        }),
    );
    media_candidates(&media, &PlayableTypes::Any)
}

/// Selects a live item and its playback data (musicindex ADR 0140 R-STATION-2)
#[must_use]
pub fn feed_station_state(live_item_guid: &str, feed: &FeedResponse) -> FeedStationState {
    let items = feed.live_items.as_deref().unwrap_or_default();
    let item = items
        .iter()
        .find(|i| i.live_item_guid == live_item_guid)
        .or_else(|| items.iter().find(|i| i.status == "live"))
        .or_else(|| items.iter().find(|i| i.status == "pending"));
    let Some(item) = item else {
        return FeedStationState::empty(StationState::OffAir);
    };
    let candidates = live_item_candidates(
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
    pub live_values: Vec<LiveValueTag>,
    pub track_info: Option<String>,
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
    Open {
        now_ms: u64,
    },
    Play {
        id: String,
        now_ms: u64,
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
/// One station row for the app
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StationRow {
    pub id: String,
    pub kind: StationKind,
    pub name: String,
    pub image_url: Option<String>,
    pub state: StationState,
    pub candidates: Vec<MediaCandidate>,
    pub live_values: Vec<LiveValueTag>,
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
/// The station list with no storage or network calls
#[derive(Debug)]
pub struct StationList {
    base_url: String,
    stations: Vec<Station>,
    selected: Option<String>,
    requests: Requests,
    reads: HashMap<String, FeedRead>,
    states: HashMap<String, FeedStationState>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    track_info: Option<String>,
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
            states: HashMap::new(),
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
                            track_info: s.track_info,
                        },
                        Some(_) => return None,
                    };
                    Some(Station { id: s.id, source })
                })
                .collect()
        };
        let stations = parse().ok_or_else(|| StationReadError {
            detail: "The stored station list cannot be read.".into(),
        })?;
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
                        track_info,
                    } => {
                        row.name = Some(name.clone());
                        row.stream = Some(stream.clone());
                        row.alternate_stream.clone_from(alternate_stream);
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
                        Ok(source) => {
                            if let Some(i) = position {
                                result.changed = self.stations[i].source != source;
                                self.stations[i].source = source;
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
            StationEvent::Restore { deletion } => result.changed = self.restore(deletion),
            StationEvent::Select { id } => {
                if self.stations.iter().any(|s| s.id == id) && self.selected.as_ref() != Some(&id) {
                    self.selected = Some(id);
                    result.changed = true;
                }
            }
            StationEvent::Open { now_ms } => {
                for station in &self.stations {
                    if matches!(station.source, StationSource::Feed { .. }) {
                        self.reads
                            .entry(station.id.clone())
                            .or_insert_with(FeedRead::new);
                    }
                }
                // The clock runs after the reads start, so a 429 pause gives a wake time for them.
                self.clock(now_ms, &mut result.effects);
            }
            StationEvent::Play { id, now_ms } => {
                if let Some(row) = self.view().rows.into_iter().find(|s| s.id == id) {
                    if row.kind == StationKind::Typed {
                        result.play = Some(play(row));
                        return result;
                    }
                    self.reads.entry(id).or_insert_with(FeedRead::new).play = true;
                    self.clock(now_ms, &mut result.effects);
                }
            }
            StationEvent::Clock { now_ms } => self.clock(now_ms, &mut result.effects),
            StationEvent::Close => self.reads.clear(),
            StationEvent::NetworkFailed { request } => {
                if let Some(read) = self.reads.values_mut().find(|r| r.page.sending(request)) {
                    read.page.fail(UNAVAILABLE_TEXT);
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
        self.states.remove(id);
        Some(StationDeletion {
            station,
            index: u32::try_from(index).expect("station index"),
            was_selected,
        })
    }
    fn restore(&mut self, deletion: StationDeletion) -> bool {
        if self.stations.len() >= MAXIMUM_STATION_COUNT
            || self.stations.iter().any(|s| s.id == deletion.station.id)
        {
            return false;
        }
        if deletion.was_selected {
            self.selected = Some(deletion.station.id.clone());
        }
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
            self.states
                .insert(id.clone(), FeedStationState::empty(StationState::OffAir));
            self.reads.remove(&id);
        } else if let Some(feeds) = self.requests.response::<FeedDetailPage>(
            &mut read.page,
            response,
            UNAVAILABLE_TEXT,
            &mut result.effects,
        ) {
            if let Some(Station {
                source: StationSource::Feed { live_item_guid, .. },
                ..
            }) = self.stations.iter().find(|s| s.id == id)
                && let Some(feed) = feeds.first()
            {
                self.states
                    .insert(id.clone(), feed_station_state(live_item_guid, feed));
            }
            let should_play = read.play;
            self.reads.remove(&id);
            if should_play {
                result.play = self
                    .view()
                    .rows
                    .into_iter()
                    .find(|s| s.id == id && s.can_play)
                    .map(play);
            }
        }
    }
    fn add(&mut self, station: Station, result: &mut StationResult) {
        if self.stations.len() >= MAXIMUM_STATION_COUNT {
            result.error = Some(StationError::ListFull);
        } else {
            self.stations.push(station);
            result.changed = true;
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
                ListState::Failed { text } => Some((id.clone(), text)),
                _ => None,
            })
            .collect();
        for (id, text) in failed {
            self.reads.remove(&id);
            self.states.insert(
                id,
                FeedStationState {
                    state: StationState::Failed { text },
                    candidates: vec![],
                    live_values: vec![],
                },
            );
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
    pub fn view(&self) -> StationListView {
        let rows = self
            .stations
            .iter()
            .map(|station| self.row(station))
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
    fn row(&self, station: &Station) -> StationRow {
        let (kind, name, image_url, data, track_info) = match &station.source {
            StationSource::Typed {
                name,
                stream,
                alternate_stream,
                track_info,
            } => {
                let candidates: Vec<_> = std::iter::once(stream.as_str())
                    .chain(alternate_stream.as_deref())
                    .filter_map(MediaCandidate::from_url)
                    .collect();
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
                    live_values: vec![],
                };
                (
                    StationKind::Typed,
                    name.clone(),
                    None,
                    data,
                    track_info.clone(),
                )
            }
            StationSource::Feed {
                feed_guid,
                group,
                title,
                image_url,
                ..
            } => {
                let data = if self.reads.contains_key(&station.id) {
                    FeedStationState::empty(StationState::Loading)
                } else {
                    self.states
                        .get(&station.id)
                        .cloned()
                        .unwrap_or_else(|| FeedStationState::empty(StationState::Unread))
                };
                (
                    StationKind::Feed {
                        group: *group,
                        feed_guid: feed_guid.clone(),
                    },
                    title.clone(),
                    image_url.clone(),
                    data,
                    None,
                )
            }
        };
        StationRow {
            id: station.id.clone(),
            kind,
            name,
            image_url,
            shows_live_dot: matches!(&data.state, StationState::Ready { status, .. } if status == "live"),
            can_play: !data.candidates.is_empty(),
            state: data.state,
            candidates: data.candidates,
            live_values: data.live_values,
            track_info,
        }
    }
}
fn play(row: StationRow) -> StationPlay {
    StationPlay {
        id: row.id,
        candidates: row.candidates,
        live_values: row.live_values,
        track_info: row.track_info,
    }
}

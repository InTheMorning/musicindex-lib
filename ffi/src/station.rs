//! Station bindings. The crate owns the rules (musicindex ADR 0140).
use crate::api::ListEffect;
use crate::feed::MediaCandidate;
use crate::relay::LiveValueTag;
use musicindex_api::station as api;
use musicindex_language::Language;
use std::sync::Mutex;

/// The binding of `MediumGroup`
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum MediumGroup {
    Music,
    Podcast,
}
impl From<api::MediumGroup> for MediumGroup {
    fn from(value: api::MediumGroup) -> Self {
        match value {
            api::MediumGroup::Music => MediumGroup::Music,
            api::MediumGroup::Podcast => MediumGroup::Podcast,
        }
    }
}
impl From<MediumGroup> for api::MediumGroup {
    fn from(value: MediumGroup) -> Self {
        match value {
            MediumGroup::Music => api::MediumGroup::Music,
            MediumGroup::Podcast => api::MediumGroup::Podcast,
        }
    }
}
/// The binding of `TypedStream`
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum TypedStream {
    Stream,
    Alternate,
}
impl From<api::TypedStream> for TypedStream {
    fn from(value: api::TypedStream) -> Self {
        match value {
            api::TypedStream::Stream => Self::Stream,
            api::TypedStream::Alternate => Self::Alternate,
        }
    }
}
impl From<TypedStream> for api::TypedStream {
    fn from(value: TypedStream) -> Self {
        match value {
            TypedStream::Stream => Self::Stream,
            TypedStream::Alternate => Self::Alternate,
        }
    }
}
/// The binding of `StationSource`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum StationSource {
    Feed {
        feed_guid: String,
        group: MediumGroup,
        live_item_guid: String,
        title: String,
        image_url: Option<String>,
    },
    Typed {
        name: String,
        stream: String,
        alternate_stream: Option<String>,
        selected_stream: Option<TypedStream>,
        selected_bandwidth: Option<i64>,
        track_info: Option<String>,
    },
}
impl From<api::StationSource> for StationSource {
    fn from(value: api::StationSource) -> Self {
        match value {
            api::StationSource::Feed {
                feed_guid,
                group,
                live_item_guid,
                title,
                image_url,
            } => StationSource::Feed {
                feed_guid,
                group: group.into(),
                live_item_guid,
                title,
                image_url,
            },
            api::StationSource::Typed {
                name,
                stream,
                alternate_stream,
                selected_stream,
                selected_bandwidth,
                track_info,
            } => StationSource::Typed {
                name,
                stream,
                alternate_stream,
                selected_stream: selected_stream.map(Into::into),
                selected_bandwidth,
                track_info,
            },
        }
    }
}
impl From<StationSource> for api::StationSource {
    fn from(value: StationSource) -> Self {
        match value {
            StationSource::Feed {
                feed_guid,
                group,
                live_item_guid,
                title,
                image_url,
            } => api::StationSource::Feed {
                feed_guid,
                group: group.into(),
                live_item_guid,
                title,
                image_url,
            },
            StationSource::Typed {
                name,
                stream,
                alternate_stream,
                selected_stream,
                selected_bandwidth,
                track_info,
            } => api::StationSource::Typed {
                name,
                stream,
                alternate_stream,
                selected_stream: selected_stream.map(Into::into),
                selected_bandwidth,
                track_info,
            },
        }
    }
}
/// The binding of `Station`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Station {
    pub id: String,
    pub source: StationSource,
}
impl From<api::Station> for Station {
    fn from(value: api::Station) -> Self {
        Self {
            id: value.id,
            source: value.source.into(),
        }
    }
}
impl From<Station> for api::Station {
    fn from(value: Station) -> Self {
        Self {
            id: value.id,
            source: value.source.into(),
        }
    }
}
/// The binding of `AddressError`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum AddressError {
    Empty,
    InvalidUrl,
    Credentials,
    Fragment,
}
impl From<api::AddressError> for AddressError {
    fn from(value: api::AddressError) -> Self {
        match value {
            api::AddressError::Empty => AddressError::Empty,
            api::AddressError::InvalidUrl => AddressError::InvalidUrl,
            api::AddressError::Credentials => AddressError::Credentials,
            api::AddressError::Fragment => AddressError::Fragment,
        }
    }
}
impl From<AddressError> for api::AddressError {
    fn from(value: AddressError) -> Self {
        match value {
            AddressError::Empty => api::AddressError::Empty,
            AddressError::InvalidUrl => api::AddressError::InvalidUrl,
            AddressError::Credentials => api::AddressError::Credentials,
            AddressError::Fragment => api::AddressError::Fragment,
        }
    }
}
/// The binding of `StationError`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum StationError {
    Stream { error: AddressError },
    AlternateStream { error: AddressError },
    SameStreams,
    TrackInfo,
    ListFull,
}
impl From<api::StationError> for StationError {
    fn from(value: api::StationError) -> Self {
        match value {
            api::StationError::Stream(error) => StationError::Stream {
                error: error.into(),
            },
            api::StationError::AlternateStream(error) => StationError::AlternateStream {
                error: error.into(),
            },
            api::StationError::SameStreams => StationError::SameStreams,
            api::StationError::TrackInfo => StationError::TrackInfo,
            api::StationError::ListFull => StationError::ListFull,
        }
    }
}
impl From<StationError> for api::StationError {
    fn from(value: StationError) -> Self {
        match value {
            StationError::Stream { error } => api::StationError::Stream(error.into()),
            StationError::AlternateStream { error } => {
                api::StationError::AlternateStream(error.into())
            }
            StationError::SameStreams => api::StationError::SameStreams,
            StationError::TrackInfo => api::StationError::TrackInfo,
            StationError::ListFull => api::StationError::ListFull,
        }
    }
}
/// The binding of `StationState`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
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
        failure: crate::api::ReadFailure,
    },
}
impl From<api::StationState> for StationState {
    fn from(value: api::StationState) -> Self {
        match value {
            api::StationState::Unread => StationState::Unread,
            api::StationState::Loading => StationState::Loading,
            api::StationState::Ready {
                live_item_guid,
                status,
            } => StationState::Ready {
                live_item_guid,
                status,
            },
            api::StationState::OffAir => StationState::OffAir,
            api::StationState::Failed { text, failure } => StationState::Failed {
                text,
                failure: failure.into(),
            },
        }
    }
}
impl From<StationState> for api::StationState {
    fn from(value: StationState) -> Self {
        match value {
            StationState::Unread => Self::Unread,
            StationState::Loading => Self::Loading,
            StationState::Ready {
                live_item_guid,
                status,
            } => Self::Ready {
                live_item_guid,
                status,
            },
            StationState::OffAir => Self::OffAir,
            StationState::Failed { text, failure } => Self::Failed {
                text,
                failure: failure.into(),
            },
        }
    }
}
/// The binding of `FeedStationState`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct FeedStationState {
    pub state: StationState,
    /// The media candidates in trial sequence.
    pub candidates: Vec<crate::feed::MediaCandidate>,
    pub versions: Vec<crate::feed::MediaCandidate>,
    pub live_values: Vec<LiveValueTag>,
}
impl From<api::FeedStationState> for FeedStationState {
    fn from(value: api::FeedStationState) -> Self {
        Self {
            state: value.state.into(),
            candidates: value.candidates.into_iter().map(Into::into).collect(),
            versions: value.versions.into_iter().map(Into::into).collect(),
            live_values: value
                .live_values
                .into_iter()
                .map(|v| LiveValueTag {
                    uri: v.uri,
                    protocol: v.protocol,
                })
                .collect(),
        }
    }
}
/// The binding of `StationDeletion`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct StationDeletion {
    pub station: Station,
    pub index: u32,
    pub was_selected: bool,
}
impl From<api::StationDeletion> for StationDeletion {
    fn from(value: api::StationDeletion) -> Self {
        Self {
            station: value.station.into(),
            index: value.index,
            was_selected: value.was_selected,
        }
    }
}
impl From<StationDeletion> for api::StationDeletion {
    fn from(value: StationDeletion) -> Self {
        Self {
            station: value.station.into(),
            index: value.index,
            was_selected: value.was_selected,
        }
    }
}
/// The binding of `StationPlay`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct StationPlay {
    pub id: String,
    /// The media candidates in trial sequence.
    pub candidates: Vec<crate::feed::MediaCandidate>,
    pub versions: Vec<crate::feed::MediaCandidate>,
    pub live_values: Vec<LiveValueTag>,
    pub track_info: Option<String>,
    pub selected_bandwidth: Option<i64>,
}
impl From<api::StationPlay> for StationPlay {
    fn from(value: api::StationPlay) -> Self {
        Self {
            id: value.id,
            candidates: value.candidates.into_iter().map(Into::into).collect(),
            versions: value.versions.into_iter().map(Into::into).collect(),
            live_values: value
                .live_values
                .into_iter()
                .map(|v| LiveValueTag {
                    uri: v.uri,
                    protocol: v.protocol,
                })
                .collect(),
            track_info: value.track_info,
            selected_bandwidth: value.selected_bandwidth,
        }
    }
}
/// The binding of `StationEvent`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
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
        /// The current time in Unix seconds.
        unix_secs: i64,
    },
    Play {
        id: String,
        now_ms: u64,
        /// The current time in Unix seconds.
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
        /// The current time in Unix seconds.
        unix_secs: i64,
    },
    /// The app leaves the station list or ends the wait for a play. Each pending read ends.
    Close,
}
impl From<api::StationEvent> for StationEvent {
    fn from(value: api::StationEvent) -> Self {
        match value {
            api::StationEvent::AddFeed {
                id,
                feed_guid,
                group,
                live_item_guid,
                title,
                image_url,
            } => StationEvent::AddFeed {
                id,
                feed_guid,
                group: group.into(),
                live_item_guid,
                title,
                image_url,
            },
            api::StationEvent::AddTyped {
                id,
                name,
                stream,
                alternate_stream,
                track_info,
            } => StationEvent::AddTyped {
                id,
                name,
                stream,
                alternate_stream,
                track_info,
            },
            api::StationEvent::UpdateTyped {
                id,
                name,
                stream,
                alternate_stream,
                track_info,
            } => StationEvent::UpdateTyped {
                id,
                name,
                stream,
                alternate_stream,
                track_info,
            },
            api::StationEvent::Delete { id } => StationEvent::Delete { id },
            api::StationEvent::Restore { deletion } => StationEvent::Restore {
                deletion: deletion.into(),
            },
            api::StationEvent::Select { id } => StationEvent::Select { id },
            api::StationEvent::SelectStream { id, candidate } => StationEvent::SelectStream {
                id,
                candidate: candidate.into(),
            },
            api::StationEvent::SelectQuality { id, bandwidth } => {
                StationEvent::SelectQuality { id, bandwidth }
            }
            api::StationEvent::Open { now_ms, unix_secs } => {
                StationEvent::Open { now_ms, unix_secs }
            }
            api::StationEvent::Play {
                id,
                now_ms,
                unix_secs,
            } => StationEvent::Play {
                id,
                now_ms,
                unix_secs,
            },
            api::StationEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            } => StationEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            },
            api::StationEvent::NetworkFailed { request } => StationEvent::NetworkFailed { request },
            api::StationEvent::Clock { now_ms, unix_secs } => {
                StationEvent::Clock { now_ms, unix_secs }
            }
            api::StationEvent::Close => StationEvent::Close,
        }
    }
}
impl From<StationEvent> for api::StationEvent {
    fn from(value: StationEvent) -> Self {
        match value {
            StationEvent::AddFeed {
                id,
                feed_guid,
                group,
                live_item_guid,
                title,
                image_url,
            } => api::StationEvent::AddFeed {
                id,
                feed_guid,
                group: group.into(),
                live_item_guid,
                title,
                image_url,
            },
            StationEvent::AddTyped {
                id,
                name,
                stream,
                alternate_stream,
                track_info,
            } => api::StationEvent::AddTyped {
                id,
                name,
                stream,
                alternate_stream,
                track_info,
            },
            StationEvent::UpdateTyped {
                id,
                name,
                stream,
                alternate_stream,
                track_info,
            } => api::StationEvent::UpdateTyped {
                id,
                name,
                stream,
                alternate_stream,
                track_info,
            },
            StationEvent::Delete { id } => api::StationEvent::Delete { id },
            StationEvent::Restore { deletion } => api::StationEvent::Restore {
                deletion: deletion.into(),
            },
            StationEvent::Select { id } => api::StationEvent::Select { id },
            StationEvent::SelectStream { id, candidate } => api::StationEvent::SelectStream {
                id,
                candidate: candidate.into(),
            },
            StationEvent::SelectQuality { id, bandwidth } => {
                api::StationEvent::SelectQuality { id, bandwidth }
            }
            StationEvent::Open { now_ms, unix_secs } => {
                api::StationEvent::Open { now_ms, unix_secs }
            }
            StationEvent::Play {
                id,
                now_ms,
                unix_secs,
            } => api::StationEvent::Play {
                id,
                now_ms,
                unix_secs,
            },
            StationEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            } => api::StationEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            },
            StationEvent::NetworkFailed { request } => api::StationEvent::NetworkFailed { request },
            StationEvent::Clock { now_ms, unix_secs } => {
                api::StationEvent::Clock { now_ms, unix_secs }
            }
            StationEvent::Close => api::StationEvent::Close,
        }
    }
}
/// The binding of `StationResult`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct StationResult {
    pub changed: bool,
    pub error: Option<StationError>,
    pub deletion: Option<StationDeletion>,
    pub play: Option<StationPlay>,
    pub effects: Vec<ListEffect>,
}
impl From<api::StationResult> for StationResult {
    fn from(value: api::StationResult) -> Self {
        Self {
            changed: value.changed,
            error: value.error.map(Into::into),
            deletion: value.deletion.map(Into::into),
            play: value.play.map(Into::into),
            effects: value.effects.into_iter().map(Into::into).collect(),
        }
    }
}
/// The binding of `StationKind`
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum StationKind {
    Feed {
        group: MediumGroup,
        feed_guid: String,
    },
    Typed,
}
impl From<api::StationKind> for StationKind {
    fn from(value: api::StationKind) -> Self {
        match value {
            api::StationKind::Feed { group, feed_guid } => StationKind::Feed {
                group: group.into(),
                feed_guid,
            },
            api::StationKind::Typed => StationKind::Typed,
        }
    }
}
impl From<StationKind> for api::StationKind {
    fn from(value: StationKind) -> Self {
        match value {
            StationKind::Feed { group, feed_guid } => Self::Feed {
                group: group.into(),
                feed_guid,
            },
            StationKind::Typed => Self::Typed,
        }
    }
}
/// The binding of the state for the second line of a station row.
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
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
impl From<api::StationRowState> for StationRowState {
    fn from(value: api::StationRowState) -> Self {
        match value {
            api::StationRowState::LiveNow => Self::LiveNow,
            api::StationRowState::Next { start_unix } => Self::Next { start_unix },
            api::StationRowState::Stream => Self::Stream,
            api::StationRowState::OffAir => Self::OffAir,
        }
    }
}
impl From<StationRowState> for api::StationRowState {
    fn from(value: StationRowState) -> Self {
        match value {
            StationRowState::LiveNow => Self::LiveNow,
            StationRowState::Next { start_unix } => Self::Next { start_unix },
            StationRowState::Stream => Self::Stream,
            StationRowState::OffAir => Self::OffAir,
        }
    }
}
/// The binding of `StationRow`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct StationRow {
    pub id: String,
    pub kind: StationKind,
    pub name: String,
    pub image_url: Option<String>,
    /// The state of the last read. The apps use it to stop the wait for a play.
    pub state: StationState,
    /// The state for the second line, if the row has one.
    #[uniffi(default = None)]
    pub row_state: Option<StationRowState>,
    /// The GUID of the live item that supplied the candidates.
    #[uniffi(default = None)]
    pub live_item_guid: Option<String>,
    /// The media candidates in trial sequence.
    pub candidates: Vec<crate::feed::MediaCandidate>,
    pub versions: Vec<crate::feed::MediaCandidate>,
    pub live_values: Vec<LiveValueTag>,
    pub stream: Option<String>,
    pub alternate_stream: Option<String>,
    pub track_info: Option<String>,
    pub can_play: bool,
    pub shows_live_dot: bool,
}
impl From<api::StationRow> for StationRow {
    fn from(value: api::StationRow) -> Self {
        Self {
            id: value.id,
            kind: value.kind.into(),
            name: value.name,
            image_url: value.image_url,
            state: value.state.into(),
            row_state: value.row_state.map(Into::into),
            live_item_guid: value.live_item_guid,
            candidates: value.candidates.into_iter().map(Into::into).collect(),
            versions: value.versions.into_iter().map(Into::into).collect(),
            live_values: value
                .live_values
                .into_iter()
                .map(|v| LiveValueTag {
                    uri: v.uri,
                    protocol: v.protocol,
                })
                .collect(),
            stream: value.stream,
            alternate_stream: value.alternate_stream,
            track_info: value.track_info,
            can_play: value.can_play,
            shows_live_dot: value.shows_live_dot,
        }
    }
}
impl From<StationRow> for api::StationRow {
    fn from(value: StationRow) -> Self {
        Self {
            id: value.id,
            kind: value.kind.into(),
            name: value.name,
            image_url: value.image_url,
            state: value.state.into(),
            row_state: value.row_state.map(Into::into),
            live_item_guid: value.live_item_guid,
            candidates: value.candidates.into_iter().map(Into::into).collect(),
            versions: value.versions.into_iter().map(Into::into).collect(),
            live_values: value.live_values.into_iter().map(Into::into).collect(),
            stream: value.stream,
            alternate_stream: value.alternate_stream,
            track_info: value.track_info,
            can_play: value.can_play,
            shows_live_dot: value.shows_live_dot,
        }
    }
}
/// The binding of `StationListView`
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct StationListView {
    pub rows: Vec<StationRow>,
    pub selected: Option<String>,
    pub feed_guids: Vec<String>,
    pub is_full: bool,
}
impl From<api::StationListView> for StationListView {
    fn from(value: api::StationListView) -> Self {
        Self {
            rows: value.rows.into_iter().map(Into::into).collect(),
            selected: value.selected,
            feed_guids: value.feed_guids,
            is_full: value.is_full,
        }
    }
}

/// An unreadable station list or feed answer
#[derive(Debug, uniffi::Error)]
pub enum StationReadError {
    Invalid { detail: String },
}
impl std::fmt::Display for StationReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for StationReadError {}
/// Gives the text for the next show.
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn station_next_text(start: crate::api::StartTime, language: String) -> String {
    api::station_next_text(&start.into(), Language::from_tag(&language))
}

/// Gives the text for a stream.
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn station_stream_text(language: String) -> String {
    api::station_stream_text(Language::from_tag(&language))
}

/// Gives the text for `LiveNow`
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn station_live_now_text(language: String) -> String {
    api::station_live_now_text(Language::from_tag(&language))
}

/// Gives the station editor text
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn station_error_text(error: StationError, language: String) -> String {
    api::station_error_text(&error.into(), Language::from_tag(&language))
}
/// Selects playback data from a feed answer
///
/// # Errors
/// Returns an error when the feed body cannot be read.
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes an owned byte array."
)]
pub fn feed_station_state(
    live_item_guid: &str,
    body: Vec<u8>,
) -> Result<FeedStationState, StationReadError> {
    let feed = serde_json::from_slice(&body).map_err(|error| StationReadError::Invalid {
        detail: error.to_string(),
    })?;
    Ok(api::feed_station_state(live_item_guid, &feed).into())
}
/// The binding of the station list
#[derive(Debug, uniffi::Object)]
pub struct StationList {
    list: Mutex<api::StationList>,
}
#[uniffi::export]
impl StationList {
    /// Makes an empty station list
    #[uniffi::constructor]
    #[must_use]
    pub fn new(base_url: &str) -> Self {
        Self {
            list: Mutex::new(api::StationList::new(base_url)),
        }
    }
    /// Reads the stored station array
    ///
    /// # Errors
    /// Returns an error for an unreadable stored array.
    #[uniffi::constructor]
    #[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
    pub fn read(
        base_url: &str,
        json: &str,
        selected: Option<String>,
        language: String,
    ) -> Result<Self, StationReadError> {
        Ok(Self {
            list: Mutex::new(api::StationList::read(base_url, json, selected).map_err(
                |error| StationReadError::Invalid {
                    detail: error.text(Language::from_tag(&language)),
                },
            )?),
        })
    }
    /// Applies one event and gives the app commands
    pub fn update(&self, event: StationEvent) -> StationResult {
        crate::lock(&self.list).update(event.into()).into()
    }
    /// Gives the station rows and selection
    #[must_use]
    #[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
    pub fn view(&self, language: String) -> StationListView {
        crate::lock(&self.list)
            .view(Language::from_tag(&language))
            .into()
    }
    /// Gives the stored JSON array
    #[must_use]
    pub fn to_json(&self) -> String {
        crate::lock(&self.list).to_json()
    }
}

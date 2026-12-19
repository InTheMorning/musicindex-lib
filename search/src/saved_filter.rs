//! The saved catalog filter (musicindex ADR 0128 R-QUERY-24 to R-QUERY-27).

use std::collections::{BTreeMap, BTreeSet};

use crate::host::{host_keeps_row, host_matches};
use crate::kind::{ReleaseKind, index_kind_pairs};
use crate::library_match::{FoldedItem, LibraryItem, TextTerm};
use crate::plan::{INDEX_EXCLUSION_MAX, IndexEntity, IndexFilters, token_list};
use crate::query::{
    FieldValue, FieldValueError, FieldValueState, KindValue, QueryFieldName, SearchQuery, TermKind,
};
use crate::request::index_filter_pairs;

/// A parsed saved filter
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SavedFilter {
    filters: Box<IndexFilters>,
    text_terms: Vec<TextTerm>,
}

/// A cause that prevents a saved filter
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SavedFilterError {
    /// A field value that the query parser refuses.
    Field(FieldValueError),
    /// A word or phrase without an exclusion.
    PositiveWord { text: String },
    /// A scope or Library field.
    LibraryField { token: String },
    /// A playlist kind that would change the request medium.
    Playlist,
    /// An exclusion that the catalog cannot apply.
    UnsupportedExclusion { token: String },
    /// Kind terms with no kind in their intersection.
    NoCommonKind,
    /// Kind terms with no catalog parameter.
    NoCatalogKind,
    /// More than ten exclusions.
    TooManyExclusions,
}

impl SavedFilterError {
    /// Gives the error text for the app
    #[must_use]
    pub fn message(&self) -> String {
        match self {
            Self::Field(error) => error.message(),
            Self::PositiveWord { text } => {
                format!("The saved filter cannot use \"{text}\". Put - before it to hide it.")
            }
            Self::LibraryField { token } => format!("The saved filter cannot use {token}"),
            Self::Playlist => "The saved filter cannot use kind:playlist".into(),
            Self::UnsupportedExclusion { token } => {
                format!("The saved filter cannot exclude {token}")
            }
            Self::NoCommonKind => "The kind: terms have no common kind".into(),
            Self::NoCatalogKind => "The kind: terms give no catalog filter".into(),
            Self::TooManyExclusions => "Music Index takes up to 10 exclusions".into(),
        }
    }
}

impl std::fmt::Display for SavedFilterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message())
    }
}
impl std::error::Error for SavedFilterError {}

/// A saved value that can show an input error
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SavedFilterWarning {
    /// A host with no dot and no square brackets.
    NotAFullHost { value: String },
}
impl SavedFilterWarning {
    /// Gives the warning text for the app
    #[must_use]
    pub fn message(&self) -> String {
        match self {
            Self::NotAFullHost { value } => {
                format!("Use a full host name for {value}, for example wavlake.com")
            }
        }
    }
}

/// Gives the first error of one term in the sequence of R-QUERY-24 item 3.
fn term_error(term: &crate::query::QueryTerm) -> Option<SavedFilterError> {
    match &term.kind {
        TermKind::Word(text) | TermKind::Phrase(text) if !term.excluded => {
            Some(SavedFilterError::PositiveWord { text: text.clone() })
        }
        TermKind::Field(field) => {
            if let FieldValueState::Invalid(error) = &field.value {
                return Some(SavedFilterError::Field(error.clone()));
            }
            if matches!(
                field.name,
                QueryFieldName::In
                    | QueryFieldName::Is
                    | QueryFieldName::Playlist
                    | QueryFieldName::Has
            ) {
                return Some(SavedFilterError::LibraryField {
                    token: field.name.info().token.into(),
                });
            }
            if let FieldValueState::Valid(FieldValue::Kinds(values)) = &field.value
                && values.contains(&KindValue::Playlist)
            {
                return Some(SavedFilterError::Playlist);
            }
            (term.excluded && !term.index_can_exclude()).then(|| {
                SavedFilterError::UnsupportedExclusion {
                    token: field.name.info().token.into(),
                }
            })
        }
        _ => None,
    }
}

impl SavedFilter {
    /// Parses the saved text
    ///
    /// # Examples
    /// ```
    /// use musicindex_search::saved_filter::SavedFilter;
    /// let filter = SavedFilter::parse("-host:wavlake.com").expect("valid filter");
    /// assert_eq!(filter.filters().not_host, ["wavlake.com"]);
    /// ```
    ///
    /// # Errors
    /// Gives each refused term in text sequence.
    pub fn parse(text: &str) -> Result<Self, Vec<SavedFilterError>> {
        let query = SearchQuery::parse(text);
        let mut errors = Vec::new();
        let mut kinds: Option<Vec<KindValue>> = None;
        let mut kind_position = 0;
        let mut exclusions = 0;
        for term in query.terms() {
            let position = term.span.start;
            if let Some(error) = term_error(term) {
                errors.push((position, error));
                continue;
            }
            if let TermKind::Field(field) = &term.kind
                && !term.excluded
                && let FieldValueState::Valid(FieldValue::Kinds(values)) = &field.value
            {
                kind_position = position;
                if let Some(common) = &mut kinds {
                    common.retain(|kind| values.contains(kind));
                    if common.is_empty() {
                        errors.push((position, SavedFilterError::NoCommonKind));
                    }
                } else {
                    kinds = Some(values.clone());
                }
            }
            if term.excluded {
                let single = SearchQuery::parse(&text[term.span.clone()]);
                exclusions += IndexFilters::from_query(&single)
                    .map_or(0, |filters| filters.exclusion_count());
                if exclusions == INDEX_EXCLUSION_MAX + 1 {
                    errors.push((position, SavedFilterError::TooManyExclusions));
                }
            }
        }
        if kinds
            .as_ref()
            .is_some_and(|kinds| !kinds.is_empty() && index_kind_pairs(kinds).is_none())
        {
            errors.push((kind_position, SavedFilterError::NoCatalogKind));
        }
        if errors.is_empty() {
            Ok(Self {
                filters: Box::new(IndexFilters::from_query(&query).unwrap_or_default()),
                text_terms: query.terms().iter().filter_map(TextTerm::of).collect(),
            })
        } else {
            errors.sort_by_key(|(position, _)| *position);
            Err(errors.into_iter().map(|(_, error)| error).collect())
        }
    }

    /// Gives if the filter has no parameter
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self.filters == IndexFilters::default()
    }

    /// Gives the parsed filter fields
    #[must_use]
    pub fn filters(&self) -> &IndexFilters {
        &self.filters
    }

    /// Gives warnings about host values
    #[must_use]
    pub fn warnings(&self) -> Vec<SavedFilterWarning> {
        self.filters
            .host
            .iter()
            .chain(&self.filters.not_host)
            .filter(|value| {
                !(value.contains('.') || value.starts_with('[') && value.ends_with(']'))
            })
            .map(|value| SavedFilterWarning::NotAFullHost {
                value: value.clone(),
            })
            .collect()
    }

    /// Gives the fields that a Library row cannot apply
    #[must_use]
    pub fn library_missing(&self) -> Vec<String> {
        let mut missing = Vec::new();
        if self.filters.role.is_some() {
            missing.push("role:".into());
        }
        if !self.filters.not_role.is_empty() {
            missing.push("-role:".into());
        }
        missing
    }

    /// Gives if the saved filter keeps a Library row
    #[must_use]
    pub fn keeps_library_row(&self, row: &LibraryItem) -> bool {
        let filters = &self.filters;
        let folded = FoldedItem::new(row);
        if !self.text_terms.iter().all(|term| term.keeps(&folded)) {
            return false;
        }
        // musicindex ADR 0062 R-QUERY-16 item 3, ADR 0128 R-QUERY-27 item 4.
        let host = row.feed_host.as_deref();
        let host_terms = filters
            .host
            .iter()
            .map(|value| (value, false))
            .chain(filters.not_host.iter().map(|value| (value, true)));
        for (value, excluded) in host_terms {
            if !host_keeps_row(value, excluded, host) {
                return false;
            }
        }
        if !filters.kinds.is_empty()
            && !row.kind.is_some_and(|kind| {
                filters
                    .kinds
                    .iter()
                    .any(|value| ReleaseKind::from_query_kind(*value) == Some(kind))
            })
        {
            return false;
        }
        let day = row
            .release_date
            .and_then(|secs| chrono::DateTime::from_timestamp(secs, 0))
            .map(|date| date.date_naive());
        if filters
            .after
            .is_some_and(|after| day.is_none_or(|day| day < after))
            || filters
                .before
                .is_some_and(|before| day.is_none_or(|day| day > before))
        {
            return false;
        }
        !(filters
            .min_duration
            .is_some_and(|min| row.duration_secs.is_none_or(|secs| secs < min))
            || filters
                .max_duration
                .is_some_and(|max| row.duration_secs.is_none_or(|secs| secs > max)))
    }
}

/// A catalog list route
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ListRoute {
    /// The recent feeds list.
    FeedsRecent,
    /// The feeds in name sequence.
    FeedsByName,
    /// The publishers of playlists.
    PlaylistPublishers,
    /// The artist names list.
    ArtistNames,
    /// The live items list.
    LiveItems,
    /// The newest tracks list.
    RecentTracks,
}
impl ListRoute {
    /// Gives the capabilities key of this route
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::FeedsRecent => "feeds/recent",
            Self::FeedsByName => "feeds/by-name",
            Self::PlaylistPublishers => "feeds/playlist-publishers",
            Self::ArtistNames => "artist-names",
            Self::LiveItems => "live-items",
            Self::RecentTracks => "recent-tracks",
        }
    }
}

/// The supported parameters of each route and row type
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FilterFields {
    /// Search parameters for each entity type.
    pub search: BTreeMap<String, BTreeSet<String>>,
    /// List parameters for each route and row type.
    pub lists: BTreeMap<String, BTreeMap<String, BTreeSet<String>>>,
}

// Stophammer ADR 0110 §1 and §6 give these index feed mediums.
const FEED_MEDIA: [&str; 4] = ["music", "musicL", "podcast", "podcastL"];
impl FilterFields {
    /// Reads the filter maps of a capabilities answer
    #[must_use]
    pub fn from_capabilities(value: &serde_json::Value) -> Self {
        fn fields(value: &serde_json::Value) -> BTreeMap<String, BTreeSet<String>> {
            value
                .as_object()
                .into_iter()
                .flatten()
                .filter_map(|(key, values)| {
                    let values = values
                        .as_array()?
                        .iter()
                        .map(|v| v.as_str().map(str::to_owned))
                        .collect::<Option<BTreeSet<_>>>()?;
                    Some((key.clone(), values))
                })
                .collect()
        }
        Self {
            search: fields(&value["search_filters"]),
            lists: value["list_filters"]
                .as_object()
                .into_iter()
                .flatten()
                .map(|(route, value)| (route.clone(), fields(value)))
                .collect(),
        }
    }
    /// Gives the supported search parameters for one entity
    ///
    /// A podcast request has no `type` and gives shows and episodes, so it
    /// takes only the fields of both `feed` and `track` (musicindex ADR 0149).
    #[must_use]
    pub fn search_fields(&self, entity: IndexEntity) -> BTreeSet<&str> {
        let fields = |key: &str| -> BTreeSet<&str> {
            self.search
                .get(key)
                .into_iter()
                .flatten()
                .map(String::as_str)
                .collect()
        };
        match entity {
            IndexEntity::Feed => fields("feed"),
            IndexEntity::Track => fields("track"),
            IndexEntity::Publisher => fields("publisher"),
            IndexEntity::Podcast => fields("feed")
                .intersection(&fields("track"))
                .copied()
                .collect(),
        }
    }
    /// Gives the supported list parameters for its row types
    #[must_use]
    pub fn list_fields(&self, route: ListRoute, medium: Option<&str>) -> BTreeSet<&str> {
        let Some(types) = self.lists.get(route.key()) else {
            return BTreeSet::new();
        };
        let fields = |key: &str| -> BTreeSet<&str> {
            types
                .get(key)
                .into_iter()
                .flatten()
                .map(String::as_str)
                .collect()
        };
        match route {
            ListRoute::ArtistNames => {
                let feed = fields("feed");
                let publisher = fields("publisher");
                feed.intersection(&publisher).copied().collect()
            }
            ListRoute::PlaylistPublishers => fields("publisher"),
            ListRoute::LiveItems => fields("feed"),
            ListRoute::RecentTracks => fields("track"),
            ListRoute::FeedsRecent | ListRoute::FeedsByName => match medium {
                Some("publisher") => fields("publisher"),
                None => fields("feed"),
                Some(value) if value.split(',').all(|value| FEED_MEDIA.contains(&value)) => {
                    fields("feed")
                }
                Some(_) => BTreeSet::new(),
            },
        }
    }
}

/// The result of applying a saved filter to one request
#[derive(Clone, Debug, Eq, PartialEq)]
#[expect(
    clippy::large_enum_variant,
    reason = "Task 005 specifies the public filter value without a box."
)]
pub enum FilteredRequest {
    /// The merged filters and the saved tokens that did not apply.
    Send {
        filters: IndexFilters,
        missing: Vec<String>,
    },
    /// No catalog row can match the two filters.
    NoRow,
    /// The merged filters have more than ten exclusions.
    TooManyExclusions,
}

/// Gives the token that owns one filter parameter
fn parameter_token(name: &str, value: &str) -> String {
    match name {
        "not_q" => format!("-{value}"),
        "kind" | "tracks" | "min_tracks" | "max_tracks" => "kind:".into(),
        "min_duration" | "max_duration" => "duration:".into(),
        _ => name
            .strip_prefix("not_")
            .map_or_else(|| format!("{name}:"), |name| format!("-{name}:")),
    }
}

impl IndexFilters {
    /// Keeps the intersection of the dates and durations of the two filters.
    fn intersect_limits(&mut self, saved: &Self) -> bool {
        self.after = self.after.into_iter().chain(saved.after).max();
        self.before = self.before.into_iter().chain(saved.before).min();
        self.min_duration = self
            .min_duration
            .into_iter()
            .chain(saved.min_duration)
            .max();
        self.max_duration = self
            .max_duration
            .into_iter()
            .chain(saved.max_duration)
            .min();
        self.after
            .zip(self.before)
            .is_none_or(|(after, before)| after <= before)
            && self
                .min_duration
                .zip(self.max_duration)
                .is_none_or(|(min, max)| min <= max)
    }

    /// Removes each saved field if the route cannot apply its parameters.
    fn supported_saved_fields(&self, fields: &BTreeSet<&str>) -> (Self, Vec<String>) {
        let mut saved = self.clone();
        let pairs = index_filter_pairs(&saved);
        let mut missing = Vec::new();
        for (name, value) in &pairs {
            if !fields.contains(name) {
                let token = parameter_token(name, value);
                if !missing.contains(&token) {
                    missing.push(token);
                }
            }
        }
        macro_rules! select {
            ($name:ident) => {
                if !fields.contains(stringify!($name)) {
                    saved.$name = Default::default();
                }
            };
        }
        select!(artist);
        select!(title);
        select!(release);
        select!(host);
        select!(role);
        select!(not_artist);
        select!(not_title);
        select!(not_release);
        select!(not_host);
        select!(not_q);
        select!(not_role);
        select!(after);
        select!(before);
        if missing.iter().any(|t| t == "kind:") {
            saved.kinds.clear();
        }
        if missing.iter().any(|t| t == "duration:") {
            saved.min_duration = None;
            saved.max_duration = None;
        }
        (saved, missing)
    }
}

/// Applies the supported saved fields and merges the two filters
#[must_use]
pub fn apply_saved_filter(
    request: &IndexFilters,
    saved: &SavedFilter,
    fields: &BTreeSet<&str>,
) -> FilteredRequest {
    let pairs = index_filter_pairs(&saved.filters);
    let (saved, mut missing) = saved.filters.supported_saved_fields(fields);
    let mut merged = request.clone();
    if !merged.intersect_limits(&saved) {
        return FilteredRequest::NoRow;
    }
    for (slot, value) in [
        (&mut merged.artist, saved.artist),
        (&mut merged.title, saved.title),
        (&mut merged.release, saved.release),
    ] {
        if let Some(value) = value {
            *slot = Some(
                slot.take()
                    .map_or_else(|| value.clone(), |old| format!("{old} {value}")),
            );
        }
    }
    if !saved.kinds.is_empty() {
        if merged.kinds.is_empty() {
            merged.kinds = saved.kinds;
        } else {
            merged.kinds.retain(|kind| saved.kinds.contains(kind));
            if merged.kinds.is_empty() {
                return FilteredRequest::NoRow;
            }
        }
    }
    if !merged.kinds.is_empty() && index_kind_pairs(&merged.kinds).is_none() {
        return FilteredRequest::NoRow;
    }
    if let Some(host) = saved.host {
        if let Some(old) = &merged.host {
            if host_matches(old, &host) || host_matches(&host, old) {
                if host.len() > old.len() {
                    merged.host = Some(host);
                }
            } else if old.is_ascii() && host.is_ascii() {
                return FilteredRequest::NoRow;
            } else {
                missing.push("host:".into());
            }
        } else {
            merged.host = Some(host);
        }
    }
    if let Some(role) = saved.role {
        if merged.role.is_some_and(|old| old != role) {
            missing.push("role:".into());
        } else {
            merged.role = Some(role);
        }
    }
    macro_rules! merge {
        ($name:ident) => {
            let mut values = std::mem::take(&mut merged.$name);
            values.extend(saved.$name);
            for value in values {
                if !merged.$name.contains(&value) {
                    merged.$name.push(value);
                }
            }
        };
    }
    merge!(not_artist);
    merge!(not_title);
    merge!(not_release);
    merge!(not_host);
    merge!(not_q);
    merge!(not_role);
    // ADR 0128 R-QUERY-25 item 3: an exclusion that holds the positive host
    // removes each row. A value that is not ASCII has the IDNA rules of the node,
    // so the crate does not compare it.
    if let Some(host) = merged.host.as_deref().filter(|host| host.is_ascii())
        && merged
            .not_host
            .iter()
            .any(|value| value.is_ascii() && host_matches(value, host))
    {
        return FilteredRequest::NoRow;
    }
    if merged.exclusion_count() > INDEX_EXCLUSION_MAX {
        return FilteredRequest::TooManyExclusions;
    }
    let missing = pairs
        .iter()
        .map(|(name, value)| parameter_token(name, value))
        .filter(|token| missing.contains(token))
        .fold(Vec::new(), |mut tokens, token| {
            if !tokens.contains(&token) {
                tokens.push(token);
            }
            tokens
        });
    FilteredRequest::Send {
        filters: merged,
        missing,
    }
}

/// Gives the note for fields that a list cannot apply
#[must_use]
pub fn not_fully_filtered_note(missing: &[String]) -> String {
    let tokens: Vec<_> = missing.iter().map(String::as_str).collect();
    format!(
        "This list does not apply {} of the saved filter",
        token_list(&tokens)
    )
}

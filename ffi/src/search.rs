//! The search subject: the crate `musicindex-search` (musicindex ADR 0049,
//! ADR 0118 and Stophammer ADR 0090).
//!
//! Each function reads the query text again, because a parse is fast and the
//! binding then keeps no state. Each text position is in UTF-16 code units,
//! which is the unit of Swift and Kotlin. The crate counts bytes, so the binding
//! changes each position (Rainbrook ADR 0042 item 14).

use musicindex_language::Language;
use musicindex_search::examples;
use musicindex_search::field_list::{self, FieldListChoice, FieldListRow, Library};
use musicindex_search::kind::ReleaseKind as CrateReleaseKind;
use musicindex_search::library_match::{self, LibraryItem};
use musicindex_search::name_order;
use musicindex_search::note::{self, SearchNote as CrateNote};
use musicindex_search::plan::{
    IndexEntity, IndexSearchPlan, IndexSearchRequest, IndexSkip, PlanOptions,
};
use musicindex_search::query::{
    FieldValueKind, FixedValueInfo, QUERY_FIELDS, QueryFieldInfo, SearchQuery,
};
use musicindex_search::request::index_filter_pairs;
use musicindex_search::window_groups::{
    self, WindowEntry, WindowItem, WindowLength, WindowOptions,
};

/// The options of a plan. The crate does not read the node, so the app gives
/// each capability of the node here (musicindex ADR 0112 R-QUERY-18).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, uniffi::Record)]
pub struct SearchPlanOptions {
    /// `true` when the node runs a request with only `not_` parameters.
    pub send_exclusions_only: bool,
    /// `true` when the node states the capability `search_medium`. Then the
    /// feed request also finds the playlists (Stophammer ADR 0100 item 9), and
    /// `kind:playlist` sends a request (musicindex ADR 0118 R-QUERY-22).
    pub search_medium: bool,
    /// `true` when the node states the capability `search_role_filter`
    /// (musicindex ADR 0118 R-QUERY-23 item 5, Stophammer ADR 0124 §5). Then the
    /// field list shows `role:`, and the publisher request gets `role` and
    /// `not_role`.
    pub search_role_filter: bool,
}

impl From<SearchPlanOptions> for PlanOptions {
    fn from(options: SearchPlanOptions) -> Self {
        Self {
            send_exclusions_only: options.send_exclusions_only,
            search_medium: options.search_medium,
            search_role_filter: options.search_role_filter,
        }
    }
}

/// The entity types of `GET /v1/search`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SearchEntity {
    /// A release: an album, an EP, a single or a playlist.
    Feed,
    /// A track.
    Track,
    /// An artist or a label.
    Publisher,
}

impl From<SearchEntity> for IndexEntity {
    fn from(entity: SearchEntity) -> Self {
        match entity {
            SearchEntity::Feed => Self::Feed,
            SearchEntity::Track => Self::Track,
            SearchEntity::Publisher => Self::Publisher,
        }
    }
}

/// Whether the app has a Library (musicindex ADR 0118 R-QUERY-7 item 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SearchLibrary {
    /// The app has a Library, and the field list shows the Library rows.
    Present,
    /// The app has no Library. The field list shows no row of `is:`,
    /// `playlist:`, `has:` or `in:`.
    Absent,
}

impl From<SearchLibrary> for Library {
    fn from(library: SearchLibrary) -> Self {
        match library {
            SearchLibrary::Present => Self::Present,
            SearchLibrary::Absent => Self::Absent,
        }
    }
}

/// One parameter of a request, as a name and a value.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SearchParam {
    /// The name of the parameter, for example `artist` or `not_host`.
    pub name: String,
    /// The value of the parameter.
    pub value: String,
}

/// The parameters of one `GET /v1/search` request for one entity type. The app
/// sends the request with its own HTTP code. It adds the entity type, the page
/// and the sequence parameters.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SearchRequest {
    /// The words and the phrases, or `None` when the query has none.
    pub q: Option<String>,
    /// The filter parameters, in the sequence of the crate.
    pub params: Vec<SearchParam>,
}

impl SearchRequest {
    fn for_entity(request: &IndexSearchRequest, entity: IndexEntity) -> Option<Self> {
        let request = request.for_entity(entity)?;
        Some(Self {
            params: index_filter_pairs(&request.filters)
                .into_iter()
                .map(|(name, value)| SearchParam {
                    name: name.to_owned(),
                    value,
                })
                .collect(),
            q: request.q,
        })
    }
}

/// The cause of a plan that sends no Index request.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SearchSkip {
    /// The Index has nothing to search.
    NoIndexPart,
    /// The query has only exclusions, and the options do not send them.
    ExclusionsOnly,
    /// The query asks for the Library only.
    LibraryOnly,
    /// The query asks for the Library only and for the Index only.
    Conflict,
    /// The Index cannot apply these excluded fields, for example `after:`.
    Unsupported { tokens: Vec<String> },
    /// The query has `role:`, and the node does not state `search_role_filter` (musicindex
    /// ADR 0118 R-QUERY-23 item 5).
    RoleUnavailable,
    /// A request has more than 10 exclusions, and the node refuses it.
    TooManyExclusions,
}

/// The plan of the Index part of one query (musicindex ADR 0049 R-QUERY-1).
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SearchPlan {
    /// Send a request for each entity type that is not `None`. A `None` type
    /// gets the note of [`scope_note`].
    Send {
        feed: Option<SearchRequest>,
        track: Option<SearchRequest>,
        publisher: Option<SearchRequest>,
    },
    /// Send no request. [`search_note`] gives the note.
    Skip { skip: SearchSkip },
}

/// The title and the text of one note (musicindex ADR 0118 R-QUERY-8).
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SearchNote {
    /// The title of the note.
    pub title: String,
    /// The text under the title.
    pub text: String,
}

impl From<CrateNote> for SearchNote {
    fn from(note: CrateNote) -> Self {
        Self {
            title: note.title,
            text: note.text,
        }
    }
}

/// The kind of value that one field reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SearchValueKind {
    /// A text that is not empty, bare or in quotes.
    Text,
    /// One or more release kinds, with commas.
    KindList,
    /// `library` or `index`.
    Scope,
    /// A date or a month.
    Date,
    /// A comparison or a range of durations.
    Duration,
    /// One Library state of a track.
    LibraryState,
    /// One kind of content.
    Content,
    /// One role of a publisher feed.
    Role,
}

impl From<FieldValueKind> for SearchValueKind {
    fn from(kind: FieldValueKind) -> Self {
        match kind {
            FieldValueKind::Text => Self::Text,
            FieldValueKind::KindList => Self::KindList,
            FieldValueKind::Scope => Self::Scope,
            FieldValueKind::Date => Self::Date,
            FieldValueKind::Duration => Self::Duration,
            FieldValueKind::LibraryState => Self::LibraryState,
            FieldValueKind::Content => Self::Content,
            FieldValueKind::Role => Self::Role,
        }
    }
}

/// One fixed value of a field.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SearchFixedValue {
    /// The value word, in lowercase.
    pub word: String,
    /// What the value means.
    pub description: String,
}

impl SearchFixedValue {
    fn from_info(value: &FixedValueInfo, language: Language) -> Self {
        Self {
            word: value.word.to_owned(),
            description: value.description(language),
        }
    }
}

/// One field of a field row (musicindex ADR 0118 R-QUERY-7).
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SearchField {
    /// The field name in lowercase with its colon, for example `artist:`.
    pub token: String,
    /// The kind of value that the field reads.
    pub value_kind: SearchValueKind,
    /// A short text that names the correct values.
    pub values_text: String,
    /// One example of the field, with its token.
    pub example: String,
    /// The placeholder text of a text field, which the app selects after a tap
    /// on the example. `None` when the example runs (musicindex ADR 0118
    /// R-QUERY-11).
    pub placeholder: Option<String>,
    /// What the field matches.
    pub description: String,
    /// `true` when only the Library can apply the field.
    pub library_only: bool,
    /// The fixed values of the field. Empty for a field with free values.
    pub fixed_values: Vec<SearchFixedValue>,
}

impl SearchField {
    fn from_info(info: &QueryFieldInfo, language: Language) -> Self {
        Self {
            token: info.token.to_owned(),
            value_kind: info.value_kind.into(),
            values_text: info.values_text(language),
            example: info.example(language),
            placeholder: info.placeholder(language),
            description: info.description(language),
            library_only: info.library_only,
            fixed_values: info
                .name
                .fixed_values()
                .iter()
                .map(|value| SearchFixedValue::from_info(value, language))
                .collect(),
        }
    }
}

/// One row of the field list.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SearchFieldListRow {
    /// A field.
    Field { field: SearchField },
    /// A fixed value of the field `token`.
    Value {
        token: String,
        value: SearchFixedValue,
    },
}

/// The field and the typed prefix of the name rows. The app gives the names.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SearchNameRequest {
    /// `artist:`, `release:`, `playlist:` or `host:`.
    pub token: String,
    /// The typed text of the value, with its quotes and its escapes read.
    pub prefix: String,
}

/// A range of a text, in UTF-16 code units.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SearchTextRange {
    /// The first code unit of the range.
    pub start: u32,
    /// The code unit after the range.
    pub end: u32,
}

/// The field list for one text and one cursor.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SearchFieldList {
    /// The range that a row replaces, or `None` when no row replaces text.
    pub edit: Option<SearchTextRange>,
    /// The field rows or the fixed value rows.
    pub rows: Vec<SearchFieldListRow>,
    /// The name rows that the app adds after `rows`.
    pub names: Option<SearchNameRequest>,
    /// The message of the field under the cursor, when its value is not
    /// correct.
    pub error: Option<String>,
}

/// The byte offset of the UTF-16 position `units` in `text`. A position in a
/// surrogate pair moves back to the start of the pair. A position after the end
/// gives the end.
fn byte_offset(text: &str, units: u32) -> usize {
    let units = units as usize;
    let mut count = 0;
    for (offset, character) in text.char_indices() {
        count += character.len_utf16();
        if count > units {
            return offset;
        }
    }
    text.len()
}

/// The UTF-16 position of the byte offset `offset` on a character boundary of
/// `text`.
fn utf16_offset(text: &str, offset: usize) -> u32 {
    let units = text[..offset].encode_utf16().count();
    u32::try_from(units).unwrap_or(u32::MAX)
}

fn plan_of(text: &str, options: SearchPlanOptions) -> (SearchQuery, IndexSearchPlan) {
    let query = SearchQuery::parse(text);
    let plan = IndexSearchPlan::for_query_with(&query, options.into());
    (query, plan)
}

/// The plan of the Index part of `text` with `options` (musicindex ADR 0049
/// R-QUERY-1). The crate functions `IndexSearchPlan::for_query_with`,
/// `IndexSearchRequest::for_entity` and `index_filter_pairs` give the rules.
#[uniffi::export]
#[must_use]
pub fn search_plan(text: &str, options: SearchPlanOptions) -> SearchPlan {
    match plan_of(text, options).1 {
        IndexSearchPlan::Send(request) => SearchPlan::Send {
            feed: SearchRequest::for_entity(&request, IndexEntity::Feed),
            track: SearchRequest::for_entity(&request, IndexEntity::Track),
            publisher: SearchRequest::for_entity(&request, IndexEntity::Publisher),
        },
        IndexSearchPlan::Skip(skip) => SearchPlan::Skip {
            skip: match skip {
                IndexSkip::NoIndexPart => SearchSkip::NoIndexPart,
                IndexSkip::ExclusionsOnly => SearchSkip::ExclusionsOnly,
                IndexSkip::LibraryOnly => SearchSkip::LibraryOnly,
                IndexSkip::Conflict => SearchSkip::Conflict,
                IndexSkip::Unsupported(terms) => SearchSkip::Unsupported {
                    tokens: terms.field_tokens.iter().map(|&t| t.to_owned()).collect(),
                },
                IndexSkip::RoleUnavailable => SearchSkip::RoleUnavailable,
                IndexSkip::TooManyExclusions => SearchSkip::TooManyExclusions,
            },
        },
    }
}

/// The note of `text`, or `None` when the Index part has no note (musicindex
/// ADR 0118 R-QUERY-8). The crate function `note::search_note_with` gives the
/// rules.
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn search_note(
    text: &str,
    options: SearchPlanOptions,
    library: SearchLibrary,
    language: String,
) -> Option<SearchNote> {
    let language = Language::from_tag(&language);
    let (query, plan) = plan_of(text, options);
    note::search_note_with(&query, &plan, library.into(), options.into(), language).map(Into::into)
}

/// The note of the scope `entity` when it gets no request, or `None`
/// (musicindex ADR 0118 R-QUERY-8). The app shows [`search_note`] first. The
/// crate function `note::scope_note` gives the rules.
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn scope_note(
    text: &str,
    options: SearchPlanOptions,
    entity: SearchEntity,
    language: String,
) -> Option<SearchNote> {
    let language = Language::from_tag(&language);
    let (query, plan) = plan_of(text, options);
    note::scope_note(&query, &plan, entity.into(), language).map(Into::into)
}

/// The rows of the field list for `text` and the cursor `cursor`, in UTF-16
/// code units (musicindex ADR 0118 R-QUERY-7 item 2). `options` are the options
/// of the plan. The crate function `field_list::field_list_rows_with` gives the
/// rules. An empty field name prefix gives no field row.
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn field_list_rows(
    text: &str,
    cursor: u32,
    library: SearchLibrary,
    options: SearchPlanOptions,
    language: String,
) -> SearchFieldList {
    let language = Language::from_tag(&language);
    let result = field_list::field_list_rows_with(
        text,
        byte_offset(text, cursor),
        library.into(),
        options.into(),
        language,
    );
    SearchFieldList {
        edit: result.edit.map(|edit| SearchTextRange {
            start: utf16_offset(text, edit.start),
            end: utf16_offset(text, edit.end),
        }),
        rows: result
            .rows
            .into_iter()
            .map(|row| match row {
                FieldListRow::Field(info) => SearchFieldListRow::Field {
                    field: SearchField::from_info(info, language),
                },
                FieldListRow::Value { field, value } => SearchFieldListRow::Value {
                    token: field.info().token.to_owned(),
                    value: SearchFixedValue::from_info(value, language),
                },
            })
            .collect(),
        names: result.names.map(|names| SearchNameRequest {
            token: names.field.info().token.to_owned(),
            prefix: names.prefix,
        }),
        error: result.error,
    }
}

/// A row that the listener selects in the field list.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SearchFieldChoice {
    /// A row of [`SearchFieldList::rows`].
    Row { row: SearchFieldListRow },
    /// A name that the app gives for [`SearchFieldList::names`].
    Name { name: String },
}

/// The text and the cursor after the app applies a row.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SearchTextEdit {
    /// The new text.
    pub text: String,
    /// The new cursor, in UTF-16 code units.
    pub cursor: u32,
}

/// The crate row of a row of the binding, or `None` when its field token or its
/// value word is not in the field table.
fn crate_row(row: &SearchFieldListRow) -> Option<FieldListRow> {
    let token = match row {
        SearchFieldListRow::Field { field } => &field.token,
        SearchFieldListRow::Value { token, .. } => token,
    };
    let info = QUERY_FIELDS.iter().find(|info| info.token == token)?;
    match row {
        SearchFieldListRow::Field { .. } => Some(FieldListRow::Field(info)),
        SearchFieldListRow::Value { value, .. } => Some(FieldListRow::Value {
            field: info.name,
            value: info
                .name
                .fixed_values()
                .iter()
                .find(|fixed| fixed.word == value.word)?,
        }),
    }
}

/// Replaces the edit range of the field list for `text` and the UTF-16
/// position `cursor` with the text of `choice` (musicindex ADR 0117 R-CORE-1,
/// ADR 0042 item 17). `None` when the list has no edit range, or when the row
/// is not in the field table. The crate function `field_list::apply_field_row`
/// gives the rules.
#[uniffi::export]
#[must_use]
pub fn apply_field_row(
    text: &str,
    cursor: u32,
    choice: SearchFieldChoice,
) -> Option<SearchTextEdit> {
    let offset = byte_offset(text, cursor);
    let edit = match choice {
        SearchFieldChoice::Row { row } => {
            field_list::apply_field_row(text, offset, FieldListChoice::Row(crate_row(&row)?))
        }
        SearchFieldChoice::Name { name } => {
            field_list::apply_field_row(text, offset, FieldListChoice::Name(&name))
        }
    }?;
    Some(SearchTextEdit {
        cursor: utf16_offset(&edit.text, edit.cursor),
        text: edit.text,
    })
}

/// The example queries whose plan with `options` sends an Index request, in the
/// order that the app shows them (musicindex ADR 0118 R-QUERY-21 item 7). The
/// crate function `examples::example_queries` gives the rules.
#[uniffi::export]
#[must_use]
pub fn example_queries(options: SearchPlanOptions) -> Vec<String> {
    examples::example_queries(options.into())
        .into_iter()
        .map(str::to_owned)
        .collect()
}

/// One local Library row for [`library_match`]. The app gives the text values
/// and an id that the crate does not read.
#[derive(Clone, Debug, Default, PartialEq, Eq, uniffi::Record)]
pub struct SearchLibraryItem {
    /// The id of the row in the app.
    pub id: String,
    /// The title of the track or of the release.
    pub title: String,
    /// The artist name.
    pub artist: String,
    /// The release title of a track. It is empty for a release.
    pub release_title: String,
}

/// The ids of the Library rows that match the query text, in the sequence of
/// `items` (musicindex ADR 0117 R-CORE-1, design B item P-9). The app sorts and
/// groups them, and it applies the fields other than `title:`, `artist:` and
/// `release:`. The crate function `library_match::library_match` gives the
/// rules.
#[uniffi::export]
#[must_use]
pub fn library_match(text: &str, items: Vec<SearchLibraryItem>) -> Vec<String> {
    let items: Vec<LibraryItem> = items.into_iter().map(Into::into).collect();
    library_match::library_match(&SearchQuery::parse(text), &items)
        .into_iter()
        .map(str::to_owned)
        .collect()
}

/// The identity key of a name (Stophammer ADR 0070 §1, ADR 0090 §1). The crate
/// function `name_order::sort_key` gives the rules.
#[uniffi::export]
#[must_use]
pub fn sort_key(text: &str) -> String {
    name_order::sort_key(text)
}

/// The key of a sequence of names (Stophammer ADR 0090 §2). The crate function
/// `name_order::order_key` gives the rules.
#[uniffi::export]
#[must_use]
pub fn order_key(text: &str) -> String {
    name_order::order_key(text)
}

/// The heading letter of the order key `sort_name`: `A` to `Z`, or `#`. The
/// crate function `name_order::heading_letter` gives the rules.
#[uniffi::export]
#[must_use]
pub fn heading_letter(sort_name: &str) -> String {
    name_order::heading_letter(sort_name).to_string()
}

#[cfg(test)]
mod tests {
    use super::{byte_offset, utf16_offset};

    #[test]
    fn a_utf16_position_gives_the_byte_offset_of_its_character() {
        let text = "a🖖é";
        assert_eq!(byte_offset(text, 0), 0);
        assert_eq!(byte_offset(text, 1), 1);
        assert_eq!(
            byte_offset(text, 2),
            1,
            "a position in a surrogate pair moves back"
        );
        assert_eq!(byte_offset(text, 3), 5);
        assert_eq!(byte_offset(text, 4), 7);
        assert_eq!(byte_offset(text, 99), 7);
        assert_eq!(utf16_offset(text, 5), 3);
        assert_eq!(utf16_offset(text, 7), 4);
    }
}

impl From<SearchLibraryItem> for LibraryItem {
    fn from(item: SearchLibraryItem) -> Self {
        Self {
            id: item.id,
            title: item.title,
            artist: item.artist,
            release_title: item.release_title,
        }
    }
}

/// The errors and warnings of a saved filter
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct SavedFilterCheck {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// Checks the saved filter text for the settings field (musicindex ADR 0128
/// R-QUERY-24). The app saves the text only when it has no error.
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn saved_filter_check(text: &str, language: String) -> SavedFilterCheck {
    let language = Language::from_tag(&language);
    match musicindex_search::saved_filter::SavedFilter::parse(text) {
        Ok(filter) => SavedFilterCheck {
            errors: Vec::new(),
            warnings: filter
                .warnings()
                .iter()
                .map(|item| item.message(language))
                .collect(),
        },
        Err(errors) => SavedFilterCheck {
            errors: errors.iter().map(|item| item.message(language)).collect(),
            warnings: Vec::new(),
        },
    }
}

/// The resolved kind of a release
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum ReleaseKind {
    Album,
    Ep,
    Single,
}

impl From<ReleaseKind> for CrateReleaseKind {
    fn from(kind: ReleaseKind) -> Self {
        match kind {
            ReleaseKind::Album => Self::Album,
            ReleaseKind::Ep => Self::Ep,
            ReleaseKind::Single => Self::Single,
        }
    }
}

impl From<CrateReleaseKind> for ReleaseKind {
    fn from(kind: CrateReleaseKind) -> Self {
        match kind {
            CrateReleaseKind::Album => Self::Album,
            CrateReleaseKind::Ep => Self::Ep,
            CrateReleaseKind::Single => Self::Single,
        }
    }
}

/// One row for the window groups of singles
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct WindowGroupEntry {
    pub group_key: Option<String>,
    pub kind: Option<ReleaseKind>,
    /// The date of the group rule in Unix seconds. For an index release it is `newest_item_at`, not `release_date`
    /// (musicindex ADR 0169 R-SINGLES-1 item 5).
    pub date: Option<i64>,
    /// The date that sets the list sequence, in Unix seconds.
    pub order_date: Option<i64>,
}

/// The window length and list options
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Record)]
pub struct WindowGroupOptions {
    /// The window length in days. `None` gives the default.
    pub days: Option<u32>,
    pub newest_first: bool,
    pub list_end: bool,
}

/// Two or more singles of one key in one window
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct SinglesWindowGroup {
    pub members: Vec<u32>,
    pub anchor_date: i64,
    pub oldest_date: i64,
    pub window_start: i64,
    pub open: bool,
}

/// One item in the list after grouping
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum WindowGroupItem {
    Plain { position: u32 },
    Group { group: SinglesWindowGroup },
}

/// The list after grouping
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct WindowGroupList {
    pub items: Vec<WindowGroupItem>,
    pub any_open: bool,
}

/// Groups singles by date (musicindex ADR 0169 R-SINGLES-1)
///
/// Returns `None` if the window length is invalid or an output position exceeds `u32::MAX`.
#[uniffi::export]
#[must_use]
pub fn window_groups(
    entries: Vec<WindowGroupEntry>,
    options: WindowGroupOptions,
) -> Option<WindowGroupList> {
    let length = match options.days {
        Some(days) => WindowLength::from_days(days)?,
        None => WindowLength::default(),
    };
    let entries: Vec<_> = entries
        .into_iter()
        .map(|entry| WindowEntry {
            group_key: entry.group_key,
            kind: entry.kind.map(Into::into),
            date: entry.date,
            order_date: entry.order_date,
        })
        .collect();
    let result = window_groups::window_groups(
        &entries,
        WindowOptions {
            length,
            newest_first: options.newest_first,
            list_end: options.list_end,
        },
    );
    let items = result
        .items
        .into_iter()
        .map(|item| match item {
            WindowItem::Plain(position) => Some(WindowGroupItem::Plain {
                position: u32::try_from(position).ok()?,
            }),
            WindowItem::Group(group) => Some(WindowGroupItem::Group {
                group: SinglesWindowGroup {
                    members: group
                        .members
                        .into_iter()
                        .map(|position| u32::try_from(position).ok())
                        .collect::<Option<_>>()?,
                    anchor_date: group.anchor_date,
                    oldest_date: group.oldest_date,
                    window_start: group.window_start,
                    open: group.open,
                },
            }),
        })
        .collect::<Option<_>>()?;
    Some(WindowGroupList {
        items,
        any_open: result.any_open,
    })
}

/// Gives the maximum number of extra pages for one page request
///
/// # Panics
///
/// Panics if the crate sets a page cap above `u32::MAX`.
#[uniffi::export]
#[must_use]
pub fn window_extra_page_cap() -> u32 {
    u32::try_from(window_groups::EXTRA_PAGE_CAP).expect("the page cap fits in u32")
}

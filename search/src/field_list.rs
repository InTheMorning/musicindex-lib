//! The rows of the field list for a text and a cursor (musicindex ADR 0118
//! R-QUERY-7).
//!
//! The crate gives the rows, and the app gives the list, the keys and the names.
//! A name row needs a request or the Library of an app, so this module gives only
//! the field and the typed prefix of a name. Each range is a byte range on a
//! character boundary of the text. The JavaScript module gives the same rows with
//! UTF-16 ranges.
//!
//! The module has no I/O.

use std::ops::Range;

use musicindex_language::Language;

use crate::plan::PlanOptions;
use crate::query::{
    CursorPartial, CursorTerm, FieldValueState, FixedValueInfo, QueryFieldInfo, QueryFieldName,
    SearchQuery, TermKind, cursor_at_boundary, cursor_term, fields_with_prefix, quote_field_value,
    unquote_field_value_prefix,
};

/// Whether the app has a Library (musicindex ADR 0118 R-QUERY-7 item 3).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Library {
    /// The app has a Library, and the list shows the Library rows.
    Present,
    /// The app has no Library. The list shows no row of `is:`, `playlist:`,
    /// `has:` or `in:`. A typed Library field gives the note of musicindex ADR
    /// 0049 R-QUERY-2 and no row.
    Absent,
}

impl Library {
    /// `true` when the list shows the rows of `field` in this app. With no
    /// Library, `in:` has no row, because `in:index` alone changes nothing. With
    /// no [`PlanOptions::search_role_filter`], `role:` has no row (musicindex ADR 0118
    /// R-QUERY-7 item 6).
    fn shows(self, field: QueryFieldName, options: PlanOptions) -> bool {
        if field == QueryFieldName::Role && !options.search_role_filter {
            return false;
        }
        match self {
            Self::Present => true,
            Self::Absent => !field.is_library_only() && field != QueryFieldName::In,
        }
    }
}

/// One row of the field list.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FieldListRow {
    /// A field, with its values and its example.
    Field(&'static QueryFieldInfo),
    /// A fixed value of a field, with its text.
    Value {
        field: QueryFieldName,
        value: &'static FixedValueInfo,
    },
}

/// The field and the typed prefix of the name rows. The prefix has its quotes and
/// its escapes read. The app gives the names from its Library or from the Index.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NameRequest {
    /// `artist:`, `release:` or `playlist:`.
    pub field: QueryFieldName,
    /// The typed text of the value, maybe empty.
    pub prefix: String,
}

/// The field list for one text and one cursor.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FieldListRows {
    /// The byte range that a row replaces: the typed field name, or the typed
    /// value item with its quotes. `None` when the cursor is in a phrase or in a
    /// word whose colon name is not a field.
    pub edit: Option<Range<usize>>,
    /// The field rows or the fixed value rows, in the order of the field table.
    pub rows: Vec<FieldListRow>,
    /// The name rows that the app adds after `rows`.
    pub names: Option<NameRequest>,
    /// The message of the field under the cursor, when its value is not correct.
    pub error: Option<String>,
}

/// The fields whose value rows are names. The app gives the host values of
/// `host:` (musicindex ADR 0112 R-QUERY-20).
const NAME_FIELDS: [QueryFieldName; 4] = [
    QueryFieldName::Artist,
    QueryFieldName::Release,
    QueryFieldName::Playlist,
    QueryFieldName::Host,
];

/// The rows of the field list for `text` and the byte offset `cursor`, with the
/// default [`PlanOptions`] (musicindex ADR 0118 R-QUERY-7 item 2).
#[must_use]
pub fn field_list_rows(
    text: &str,
    cursor: usize,
    library: Library,
    language: Language,
) -> FieldListRows {
    field_list_rows_with(text, cursor, library, PlanOptions::default(), language)
}

/// The rows of the field list for `text` and the byte offset `cursor`
/// (musicindex ADR 0118 R-QUERY-7 item 2). `options` are the options of the
/// plan.
///
/// An offset that is not on a character boundary moves back to the boundary. In
/// a term with no colon, the rows are the fields whose token starts with the
/// term. After the colon of a field, the rows are the fixed values that start
/// with the typed value. A Library field and `in:` give no row when `library` is
/// [`Library::Absent`], and `role:` gives no row with no
/// [`PlanOptions::search_role_filter`]. An empty field name prefix gives no field row.
#[must_use]
pub fn field_list_rows_with(
    text: &str,
    cursor: usize,
    library: Library,
    options: PlanOptions,
    language: Language,
) -> FieldListRows {
    let cursor = cursor_at_boundary(text, cursor);
    let term = cursor_term(text, cursor);
    let edit = edit_range(&term, cursor);
    let error = error_under_cursor(text, cursor, library, options, language);
    match term.partial {
        CursorPartial::FieldName { prefix } => FieldListRows {
            edit,
            rows: if prefix.is_empty() {
                Vec::new()
            } else {
                fields_with_prefix(&prefix)
                    .into_iter()
                    .filter(|info| library.shows(info.name, options))
                    .map(FieldListRow::Field)
                    .collect()
            },
            names: None,
            error,
        },
        CursorPartial::FieldValue { field, prefix, .. } => {
            let shown = library.shows(field, options);
            let typed = unquote_field_value_prefix(&prefix);
            let rows = if shown {
                field
                    .values_with_prefix(&typed)
                    .into_iter()
                    .map(|value| FieldListRow::Value { field, value })
                    .collect()
            } else {
                Vec::new()
            };
            let names = (shown && NAME_FIELDS.contains(&field)).then_some(NameRequest {
                field,
                prefix: typed,
            });
            FieldListRows {
                edit,
                rows,
                names,
                error,
            }
        }
        CursorPartial::Other => FieldListRows {
            error,
            ..FieldListRows::default()
        },
    }
}

fn edit_range(term: &CursorTerm, cursor: usize) -> Option<Range<usize>> {
    match &term.partial {
        CursorPartial::FieldName { .. } => Some(term.range.start..cursor.max(term.range.start)),
        CursorPartial::FieldValue { value_range, .. } => Some(value_range.clone()),
        CursorPartial::Other => None,
    }
}

/// A row that the listener selects in the field list.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FieldListChoice<'a> {
    /// A row of [`FieldListRows::rows`].
    Row(FieldListRow),
    /// A name that the app gives for a [`NameRequest`].
    Name(&'a str),
}

/// The text and the cursor after the app applies a row.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FieldTextEdit {
    /// The new text.
    pub text: String,
    /// The byte offset of the new cursor, after the replacement.
    pub cursor: usize,
}

/// Replaces the edit range of the field list for `text` and the byte offset
/// `cursor` with the text of `choice` (musicindex ADR 0117 R-CORE-1, ADR 0042
/// item 17).
///
/// A field row writes its token. A value row writes its word and a space, and
/// the range of a value does not include the field token. A name writes
/// [`quote_field_value`] of the name and a space, so the parser reads the same
/// name. The new cursor is after the replacement. The function gives `None` when
/// the list has no edit range, as [`FieldListRows::edit`] gives it. The range
/// does not change with the Library or the options of the plan.
///
/// # Examples
///
/// ```
/// use musicindex_search::field_list::{FieldListChoice, apply_field_row};
///
/// let edit = apply_field_row("artist:ana", 10, FieldListChoice::Name("Ana Lu")).unwrap();
/// assert_eq!(edit.text, "artist:\"Ana Lu\" ");
/// assert_eq!(edit.cursor, edit.text.len());
/// ```
#[must_use]
pub fn apply_field_row(
    text: &str,
    cursor: usize,
    choice: FieldListChoice<'_>,
) -> Option<FieldTextEdit> {
    let cursor = cursor_at_boundary(text, cursor);
    let range = edit_range(&cursor_term(text, cursor), cursor)?;
    let replacement = match choice {
        FieldListChoice::Row(FieldListRow::Field(info)) => info.token.to_owned(),
        FieldListChoice::Row(FieldListRow::Value { value, .. }) => format!("{} ", value.word),
        FieldListChoice::Name(name) => format!("{} ", quote_field_value(name)),
    };
    let cursor = range.start + replacement.len();
    let mut text = text.to_owned();
    text.replace_range(range, &replacement);
    Some(FieldTextEdit { text, cursor })
}

/// The message of the field term that holds the cursor or ends at it, when its
/// value is not correct and the app shows that field.
fn error_under_cursor(
    text: &str,
    cursor: usize,
    library: Library,
    options: PlanOptions,
    language: Language,
) -> Option<String> {
    SearchQuery::parse(text).terms().iter().find_map(|term| {
        let under_cursor = term.span.start <= cursor && cursor <= term.span.end;
        match &term.kind {
            TermKind::Field(field) if under_cursor && library.shows(field.name, options) => {
                match &field.value {
                    FieldValueState::Invalid(error) => Some(error.message(language)),
                    FieldValueState::Valid(_) | FieldValueState::Incomplete => None,
                }
            }
            _ => None,
        }
    })
}

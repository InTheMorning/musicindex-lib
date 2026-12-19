//! The words of a note for a text that sends no Index request (musicindex ADR
//! 0118 R-QUERY-8).
//!
//! Each app shows these words, and it writes no words of its own for these
//! causes. An app with a Library adds one sentence about its Library rows.
//!
//! The module has no I/O.

use crate::field_list::Library;
use crate::plan::{
    IndexEntity, IndexSearchPlan, IndexSkip, PlanOptions, dropped_tokens, refused_tokens,
    token_list,
};
use crate::query::SearchQuery;

/// The title and the text of one note.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SearchNote {
    /// The title of the note.
    pub title: String,
    /// The text under the title.
    pub text: String,
}

impl SearchNote {
    fn new(title: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            text: text.into(),
        }
    }

    /// The note of a text with no term that can run.
    fn needs_a_word() -> Self {
        Self::new(
            "Music Index needs a word or a field to search for",
            "Add a word, a phrase or a field.",
        )
    }
}

/// The title of the note for more than 10 exclusions (musicindex ADR 0118
/// R-QUERY-8). The search note and the saved filter state use it.
pub const EXCLUSION_LIMIT_TITLE: &str = "Music Index takes up to 10 exclusions";

/// The note of `query` and its `plan` with the default [`PlanOptions`], or `None`
/// when the Index part has no note (musicindex ADR 0118 R-QUERY-8).
#[must_use]
pub fn search_note(
    query: &SearchQuery,
    plan: &IndexSearchPlan,
    library: Library,
) -> Option<SearchNote> {
    search_note_with(query, plan, library, PlanOptions::default())
}

/// The note of `query` and its `plan`, or `None` when the Index part has no note
/// (musicindex ADR 0118 R-QUERY-8). `options` are the options of the plan.
///
/// The first field error in text order comes first. With [`Library::Present`], a
/// query for the Library only has no note, because the Library rows show. A plan
/// that sends a request has a note only when no term of the query can run with
/// `options` (musicindex ADR 0112 R-QUERY-18).
#[must_use]
pub fn search_note_with(
    query: &SearchQuery,
    plan: &IndexSearchPlan,
    library: Library,
    options: PlanOptions,
) -> Option<SearchNote> {
    if let Some((_, error)) = query.field_errors().first() {
        return Some(SearchNote::new("This search cannot run", error.message()));
    }
    let skip = match plan {
        IndexSearchPlan::Send(_) => {
            return (!query.has_runnable_content_with(options)).then(SearchNote::needs_a_word);
        }
        IndexSearchPlan::Skip(skip) => skip,
    };
    match skip {
        IndexSkip::LibraryOnly => match library {
            Library::Present => None,
            Library::Absent => Some(SearchNote::new(
                "This search uses a Library field",
                "Remove is:, playlist:, has: or in:library to search Music Index.",
            )),
        },
        IndexSkip::Conflict => Some(SearchNote::new(
            "No results",
            "The search asks for the Library and for Music Index only. Remove one of the fields.",
        )),
        IndexSkip::Unsupported(terms) => Some(SearchNote::new(
            terms.note_title(),
            "Remove the - from the field.",
        )),
        // The words of musicindex ADR 0118 R-QUERY-23 item 5.
        IndexSkip::RoleUnavailable => Some(SearchNote::new(
            "Music Index cannot search role: yet",
            "Remove the field to search Music Index.",
        )),
        IndexSkip::TooManyExclusions => Some(SearchNote::new(
            EXCLUSION_LIMIT_TITLE,
            "Remove a - term to search Music Index.",
        )),
        // A term that can run, with no request: the `kind:` values send none.
        // `kind:playlist` alone has a request form with no positive term, so it
        // needs a word (Stophammer ADR 0123 §1).
        IndexSkip::NoIndexPart
            if query.has_runnable_content_with(options)
                && !crate::plan::playlists_need_a_word(query, options) =>
        {
            Some(SearchNote::new(
                "No results",
                "Music Index has no rows for these fields.",
            ))
        }
        IndexSkip::ExclusionsOnly | IndexSkip::NoIndexPart => Some(SearchNote::needs_a_word()),
    }
}

/// The note of a scope that gets no request, or `None` (musicindex ADR 0118
/// R-QUERY-8).
///
/// The note names each field that `entity` does not take. It shows only when the
/// plan sends a request and `entity` gets none, so an app gives [`search_note`]
/// first. A track gets this note only for `kind:playlist` (musicindex ADR 0118
/// R-QUERY-22 item 2). When no positive
/// field is the cause, the note names each excluded field that `entity` drops
/// (musicindex ADR 0112 R-QUERY-18 item 5).
#[must_use]
pub fn scope_note(
    query: &SearchQuery,
    plan: &IndexSearchPlan,
    entity: IndexEntity,
) -> Option<SearchNote> {
    let IndexSearchPlan::Send(request) = plan else {
        return None;
    };
    if request.for_entity(entity).is_some() {
        return None;
    }
    let mut tokens = refused_tokens(query, entity);
    if tokens.is_empty() {
        tokens = dropped_tokens(query, entity);
    }
    let (verb, field) = if tokens.len() == 1 {
        ("does", "field")
    } else {
        ("do", "fields")
    };
    let scope = match entity {
        IndexEntity::Publisher => "artists and labels",
        IndexEntity::Feed => "releases",
        IndexEntity::Track => "tracks",
        IndexEntity::Podcast => "podcasts",
    };
    Some(SearchNote::new(
        format!("{} {verb} not apply to {scope}", token_list(&tokens)),
        format!("Remove the {field} to search {scope}."),
    ))
}

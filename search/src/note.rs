//! The words of a note for a text that sends no Index request (musicindex ADR
//! 0118 R-QUERY-8).
//!
//! Each app shows these words, and it writes no words of its own for these
//! causes. An app with a Library adds one sentence about its Library rows.
//!
//! The module has no I/O.

use musicindex_language::{Language, Message, Value};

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
    fn new(title: String, text: String) -> Self {
        Self { title, text }
    }

    /// The note of a text with no term that can run.
    fn needs_a_word(language: Language) -> Self {
        Self::new(
            language.text(Message::SearchNeedsWordTitle, &[]),
            language.text(Message::SearchNeedsWordText, &[]),
        )
    }
}

/// The title of the note for more than 10 exclusions (musicindex ADR 0118
/// R-QUERY-8). The search note and the saved filter state use it.
#[must_use]
pub fn exclusion_limit_title(language: Language) -> String {
    language.text(
        Message::SearchExclusionLimitTitle,
        &[(
            "count",
            Value::WideCount(crate::plan::INDEX_EXCLUSION_MAX as i128),
        )],
    )
}

/// The note of `query` and its `plan` with the default [`PlanOptions`], or `None`
/// when the Index part has no note (musicindex ADR 0118 R-QUERY-8).
#[must_use]
pub fn search_note(
    query: &SearchQuery,
    plan: &IndexSearchPlan,
    library: Library,
    language: Language,
) -> Option<SearchNote> {
    search_note_with(query, plan, library, PlanOptions::default(), language)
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
    language: Language,
) -> Option<SearchNote> {
    if let Some((_, error)) = query.field_errors().first() {
        return Some(SearchNote::new(
            language.text(Message::SearchCannotRun, &[]),
            error.message(language),
        ));
    }
    let skip = match plan {
        IndexSearchPlan::Send(_) => {
            return (!query.has_runnable_content_with(options))
                .then(|| SearchNote::needs_a_word(language));
        }
        IndexSearchPlan::Skip(skip) => skip,
    };
    match skip {
        IndexSkip::LibraryOnly => match library {
            Library::Present => None,
            Library::Absent => Some(SearchNote::new(
                language.text(Message::SearchLibraryOnlyTitle, &[]),
                language.text(Message::SearchLibraryOnlyText, &[]),
            )),
        },
        IndexSkip::Conflict => Some(SearchNote::new(
            language.text(Message::SearchNoResultsTitle, &[]),
            language.text(Message::SearchConflictText, &[]),
        )),
        IndexSkip::Unsupported(terms) => Some(SearchNote::new(
            terms.note_title(language),
            language.text(Message::SearchUnsupportedText, &[]),
        )),
        // The words of musicindex ADR 0118 R-QUERY-23 item 5.
        IndexSkip::RoleUnavailable => Some(SearchNote::new(
            language.text(Message::SearchRoleUnavailableTitle, &[]),
            language.text(Message::SearchRoleUnavailableText, &[]),
        )),
        IndexSkip::TooManyExclusions => Some(SearchNote::new(
            exclusion_limit_title(language),
            language.text(Message::SearchExclusionLimitText, &[]),
        )),
        // A term that can run, with no request: the `kind:` values send none.
        // `kind:playlist` alone has a request form with no positive term, so it
        // needs a word (Stophammer ADR 0123 §1).
        IndexSkip::NoIndexPart
            if query.has_runnable_content_with(options)
                && !crate::plan::playlists_need_a_word(query, options) =>
        {
            Some(SearchNote::new(
                language.text(Message::SearchNoResultsTitle, &[]),
                language.text(Message::SearchNoIndexRowsText, &[]),
            ))
        }
        IndexSkip::ExclusionsOnly | IndexSkip::NoIndexPart => {
            Some(SearchNote::needs_a_word(language))
        }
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
    language: Language,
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
    let (title, text) = match entity {
        IndexEntity::Publisher => (
            Message::SearchScopePublisherTitle,
            Message::SearchScopePublisherText,
        ),
        IndexEntity::Feed => (Message::SearchScopeFeedTitle, Message::SearchScopeFeedText),
        IndexEntity::Track => (
            Message::SearchScopeTrackTitle,
            Message::SearchScopeTrackText,
        ),
        IndexEntity::Podcast => (
            Message::SearchScopePodcastTitle,
            Message::SearchScopePodcastText,
        ),
    };
    let count = Value::WideCount(tokens.len() as i128);
    Some(SearchNote::new(
        language.text(
            title,
            &[
                ("count", count),
                ("tokens", Value::Text(&token_list(&tokens, language))),
            ],
        ),
        language.text(text, &[("count", count)]),
    ))
}

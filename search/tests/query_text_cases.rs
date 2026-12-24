//! Runs the case file against the crate (musicindex ADR 0049 R-QUERY-3).
//!
//! The JavaScript module runs the same file. A case holds the raw text of a term
//! and no offset, because the two languages have different offsets.

use musicindex_language::Language;
use std::fs;
use std::path::Path;

use musicindex_search::examples::{EXAMPLE_QUERIES, example_queries};
use musicindex_search::field_list::{
    FieldListChoice, FieldListRow, Library, apply_field_row, field_list_rows_with,
};
use musicindex_search::host::{host_keeps_row, host_matches};
use musicindex_search::kind::ReleaseKind;
use musicindex_search::note::{scope_note, search_note_with};
use musicindex_search::plan::{
    IndexEntity, IndexSearchPlan, IndexSearchRequest, IndexSkip, PlanOptions,
};
use musicindex_search::query::{
    ContentValue, FieldValue, FieldValueError, FieldValueKind, FieldValueState, LibraryStateValue,
    QUERY_FIELDS, QueryScope, QueryTerm, RoleValue, ScopeValue, SearchQuery, TermKind,
    quote_field_value,
};
use musicindex_search::request::{IndexOrder, IndexRun, index_filter_pairs, index_order_pairs};
use serde_json::{Value, json};

fn case_file() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("cases/query-text-cases.json");
    let text = fs::read_to_string(path).expect("the case file reads");
    serde_json::from_str(&text).expect("the case file is JSON")
}

fn value_json(value: &FieldValue) -> Value {
    match value {
        FieldValue::Text(text) => json!({ "text": text }),
        FieldValue::Kinds(kinds) => {
            json!({ "kinds": kinds.iter().map(|kind| kind.word()).collect::<Vec<_>>() })
        }
        FieldValue::Scope(scope) => json!({ "scope": match scope {
            ScopeValue::Library => "library",
            ScopeValue::Index => "index",
        }}),
        FieldValue::Date(date) => json!({
            "first_day": date.first_day.format("%Y-%m-%d").to_string(),
            "last_day": date.last_day.format("%Y-%m-%d").to_string(),
        }),
        FieldValue::Duration(range) => {
            json!({ "min_secs": range.min_secs, "max_secs": range.max_secs })
        }
        FieldValue::LibraryState(state) => json!({ "state": match state {
            LibraryStateValue::Downloaded => "downloaded",
            LibraryStateValue::Partial => "partial",
            LibraryStateValue::Ready => "ready",
            LibraryStateValue::Removed => "removed",
        }}),
        FieldValue::Content(content) => json!({ "content": match content {
            ContentValue::Split => "split",
            ContentValue::Image => "image",
        }}),
        FieldValue::Role(role) => json!({ "role": match role {
            RoleValue::Artist => "artist",
            RoleValue::Label => "label",
            RoleValue::Curator => "curator",
        }}),
    }
}

fn error_code(error: &FieldValueError) -> &'static str {
    match error {
        FieldValueError::UnknownValue { .. } => "unknown_value",
        FieldValueError::OneValueOnly { .. } => "one_value_only",
        FieldValueError::NotADate { .. } => "not_a_date",
        FieldValueError::NotADuration => "not_a_duration",
        FieldValueError::ExcludedScope => "excluded_scope",
        FieldValueError::NotAHost => "not_a_host",
        FieldValueError::OneHostOnly => "one_host_only",
        FieldValueError::OneRoleOnly => "one_role_only",
    }
}

fn term_json(text: &str, term: &QueryTerm) -> Value {
    let raw = &text[term.span.clone()];
    match &term.kind {
        TermKind::Word(word) => {
            json!({ "raw": raw, "excluded": term.excluded, "kind": "word", "text": word })
        }
        TermKind::Phrase(phrase) => {
            json!({ "raw": raw, "excluded": term.excluded, "kind": "phrase", "text": phrase })
        }
        TermKind::Field(field) => {
            let (state, value, error) = match &field.value {
                FieldValueState::Valid(value) => ("valid", value_json(value), Value::Null),
                FieldValueState::Incomplete => ("incomplete", Value::Null, Value::Null),
                FieldValueState::Invalid(error) => (
                    "invalid",
                    Value::Null,
                    json!({ "code": error_code(error), "message": error.message(Language::En) }),
                ),
            };
            json!({
                "raw": raw,
                "excluded": term.excluded,
                "kind": "field",
                "field": field.name.info().token,
                "state": state,
                "value": value,
                "error": error,
            })
        }
    }
}

fn scope_word(scope: QueryScope) -> &'static str {
    match scope {
        QueryScope::Everything => "everything",
        QueryScope::LibraryOnly => "library_only",
        QueryScope::IndexOnly => "index_only",
        QueryScope::Conflict => "conflict",
    }
}

fn entity_json(request: &IndexSearchRequest, entity: IndexEntity) -> Value {
    let Some(request) = request.for_entity(entity) else {
        return Value::Null;
    };
    let params: Vec<Value> = index_filter_pairs(&request.filters)
        .into_iter()
        .map(|(name, value)| json!([name, value]))
        .collect();
    json!({ "q": request.q, "params": params })
}

/// The plan options of a case. A case with no `options` has the default options
/// (musicindex ADR 0112 R-QUERY-18 item 4).
fn options_of(case: &Value) -> PlanOptions {
    let Some(options) = case.get("options") else {
        return PlanOptions::default();
    };
    let options = options
        .as_object()
        .expect("the options of a case are an object");
    for key in options.keys() {
        assert!(
            [
                "send_exclusions_only",
                "search_medium",
                "search_role_filter"
            ]
            .contains(&key.as_str()),
            "musicindex ADR 0112 R-QUERY-18: the case file has an unknown option {key:?}. Add it to PlanOptions."
        );
    }
    let flag = |name: &str| {
        options
            .get(name)
            .is_some_and(|value| value.as_bool().expect("an option is a bool"))
    };
    PlanOptions {
        send_exclusions_only: flag("send_exclusions_only"),
        search_medium: flag("search_medium"),
        search_role_filter: flag("search_role_filter"),
    }
}

fn plan_json(query: &SearchQuery, options: PlanOptions) -> Value {
    match IndexSearchPlan::for_query_with(query, options) {
        IndexSearchPlan::Send(request) => json!({
            "feed": entity_json(&request, IndexEntity::Feed),
            "track": entity_json(&request, IndexEntity::Track),
            "publisher": entity_json(&request, IndexEntity::Publisher),
        }),
        IndexSearchPlan::Skip(IndexSkip::Conflict) => json!({ "skip": "conflict" }),
        IndexSearchPlan::Skip(IndexSkip::LibraryOnly) => json!({ "skip": "library_only" }),
        IndexSearchPlan::Skip(IndexSkip::NoIndexPart) => json!({ "skip": "no_index_part" }),
        IndexSearchPlan::Skip(IndexSkip::ExclusionsOnly) => json!({ "skip": "exclusions_only" }),
        IndexSearchPlan::Skip(IndexSkip::Unsupported(terms)) => {
            json!({ "skip": "unsupported", "tokens": terms.field_tokens })
        }
        IndexSearchPlan::Skip(IndexSkip::RoleUnavailable) => json!({ "skip": "role_unavailable" }),
        IndexSearchPlan::Skip(IndexSkip::TooManyExclusions) => {
            json!({ "skip": "too_many_exclusions" })
        }
    }
}

fn case_json(case: &Value) -> Value {
    let text = case["text"].as_str().expect("a case has a text");
    let options = options_of(case);
    let query = SearchQuery::parse(text);
    let mut actual = json!({
        "text": text,
        "terms": query.terms().iter().map(|term| term_json(text, term)).collect::<Vec<_>>(),
        "scope": scope_word(query.scope()),
        "index_q": query.index_q(),
        "runnable": query.has_runnable_content_with(options),
        "plan": plan_json(&query, options),
    });
    if let Some(given) = case.get("options") {
        actual["options"] = given.clone();
    }
    actual
}

#[test]
fn adr_0049_r_query_3_the_crate_gives_each_result_of_the_case_file() {
    let file = case_file();
    let cases = file["cases"].as_array().expect("the file has cases");
    assert_ne!(cases.len(), 0);
    let mut differences = Vec::new();
    for case in cases {
        let text = case["text"].as_str().expect("a case has a text");
        let actual = case_json(case);
        if &actual != case {
            differences.push(format!("{text:?}\n  case:  {case}\n  crate: {actual}"));
        }
    }
    assert!(
        differences.is_empty(),
        "musicindex ADR 0049 R-QUERY-3: {} of {} cases differ. Correct the crate, or change the \
         case with the ADR that owns the rule.\n{}",
        differences.len(),
        cases.len(),
        differences.join("\n")
    );
}

/// The two languages differ on these texts (musicindex ADR 0049 R-QUERY-3 item 3).
#[test]
fn adr_0049_r_query_3_item_3_the_file_holds_the_language_differences() {
    let file = case_file();
    let cases = file["cases"].as_array().expect("the file has cases");
    for part in [
        "\u{85}",
        "\u{feff}",
        "\u{212a}",
        "after:2026-02-30",
        "after:0000-01-01",
    ] {
        assert!(
            cases
                .iter()
                .any(|case| case["text"].as_str().is_some_and(|t| t.contains(part))),
            "musicindex ADR 0049 R-QUERY-3 item 3: add a case with {part:?} to the case file."
        );
    }
}

fn order_of(case: &Value) -> IndexOrder {
    let reverse = case["reverse"].as_bool().expect("a case has a direction");
    match case["sort"].as_str() {
        Some("relevance") => {
            assert!(
                !reverse,
                "Stophammer ADR 0084 section 5: relevance has no reverse"
            );
            IndexOrder::Relevance
        }
        Some("name") => IndexOrder::Name { reverse },
        Some("date") => IndexOrder::Date { reverse },
        other => panic!("a case has no sort: {other:?}"),
    }
}

#[test]
fn adr_0084_the_crate_gives_each_order_of_the_case_file() {
    let file = case_file();
    let cases = file["order_cases"]
        .as_array()
        .expect("the file has order cases");
    assert_ne!(cases.len(), 0);
    for case in cases {
        let run = match case["run"].as_str() {
            Some("live") => IndexRun::Live,
            Some("command") => IndexRun::Command,
            other => panic!("a case has no run: {other:?}"),
        };
        let capabilities: Vec<&str> = case["capabilities"]
            .as_array()
            .expect("a case has capabilities")
            .iter()
            .map(|name| name.as_str().expect("a capability is text"))
            .collect();
        let actual: Vec<Value> = index_order_pairs(order_of(case), run, &capabilities)
            .into_iter()
            .map(|(name, value)| json!([name, value]))
            .collect();
        assert_eq!(
            &Value::Array(actual),
            &case["params"],
            "Stophammer ADR 0084: {case}. Correct request::index_order_pairs, or change the case \
             with the ADR that owns the rule."
        );
    }
}

#[test]
fn adr_0049_r_query_6_the_crate_gives_each_label_of_the_case_file() {
    let file = case_file();
    let cases = file["label_cases"]
        .as_array()
        .expect("the file has label cases");
    assert_ne!(cases.len(), 0);
    for case in cases {
        let count = case["track_count"]
            .as_u64()
            .expect("a case has a track count");
        let count = usize::try_from(count).expect("a track count fits");
        let label = ReleaseKind::resolve(case["stated"].as_str(), count).label(Language::En);
        assert_eq!(
            Some(label.as_str()),
            case["label"].as_str(),
            "musicindex ADR 0020 R-WORD-1: {case}. Correct kind::ReleaseKind::resolve, or change \
             the case with the ADR that owns the rule."
        );
    }
}

fn library_of(case: &Value) -> Library {
    match case["library"].as_str() {
        Some("present") => Library::Present,
        Some("absent") => Library::Absent,
        other => panic!("a case has no library: {other:?}"),
    }
}

fn value_kind_word(kind: FieldValueKind) -> &'static str {
    match kind {
        FieldValueKind::Text => "text",
        FieldValueKind::KindList => "kind_list",
        FieldValueKind::Scope => "scope",
        FieldValueKind::Date => "date",
        FieldValueKind::Duration => "duration",
        FieldValueKind::LibraryState => "library_state",
        FieldValueKind::Content => "content",
        FieldValueKind::Role => "role",
    }
}

#[test]
fn adr_0118_r_query_7_the_crate_gives_the_field_table_of_the_case_file() {
    let table: Vec<Value> = QUERY_FIELDS
        .iter()
        .map(|info| {
            let fixed: Vec<Value> = info
                .name
                .fixed_values()
                .iter()
                .map(|value| json!({ "word": value.word, "description": value.description(Language::En) }))
                .collect();
            json!({
                "token": info.token,
                "value_kind": value_kind_word(info.value_kind),
                "values": info.values_text(Language::En),
                "example": info.example(Language::En),
                "description": info.description(Language::En),
                "library_only": info.library_only,
                "placeholder": info.placeholder(Language::En),
                "fixed_values": fixed,
            })
        })
        .collect();
    assert_eq!(
        Value::Array(table),
        case_file()["field_table"],
        "musicindex ADR 0118 R-QUERY-7: the field table of the crate differs from the case file. \
         Correct query::QUERY_FIELDS, or change the case with the ADR that owns the rule."
    );
}

#[test]
fn adr_0118_r_query_7_the_crate_gives_each_cursor_case() {
    let file = case_file();
    let cases = file["cursor_cases"]
        .as_array()
        .expect("the file has cursor cases");
    assert_ne!(cases.len(), 0);
    for case in cases {
        let text = case["text"].as_str().expect("a case has a text");
        let before = case["before"]
            .as_str()
            .expect("a case has the text before the cursor");
        let result = field_list_rows_with(
            text,
            before.len(),
            library_of(case),
            options_of(case),
            Language::En,
        );
        let rows: Vec<Value> = result
            .rows
            .iter()
            .map(|row| match row {
                FieldListRow::Field(info) => json!({ "field": info.token }),
                FieldListRow::Value { field, value } => {
                    json!({ "field": field.info().token, "value": value.word })
                }
            })
            .collect();
        let mut actual = json!({
            "text": text,
            "before": before,
            "library": case["library"],
            "edit": result.edit.map(|edit| json!({ "before": &text[..edit.start], "text": &text[edit] })),
            "rows": rows,
            "names": result.names.map(|names| json!({ "field": names.field.info().token, "prefix": names.prefix })),
            "error": result.error,
        });
        if let Some(given) = case.get("options") {
            actual["options"] = given.clone();
        }
        assert_eq!(
            &actual, case,
            "musicindex ADR 0118 R-QUERY-7: a cursor case differs. Correct field_list::field_list_rows, \
             or change the case with the ADR that owns the rule."
        );
    }
}

#[test]
fn adr_0118_r_query_8_the_crate_gives_each_note_case() {
    let file = case_file();
    let cases = file["note_cases"]
        .as_array()
        .expect("the file has note cases");
    assert_ne!(cases.len(), 0);
    for case in cases {
        let text = case["text"].as_str().expect("a case has a text");
        let query = SearchQuery::parse(text);
        let options = options_of(case);
        let plan = IndexSearchPlan::for_query_with(&query, options);
        let note = search_note_with(&query, &plan, library_of(case), options, Language::En)
            .map(|note| json!({ "title": note.title, "text": note.text }));
        assert_eq!(
            note.as_ref().unwrap_or(&Value::Null),
            &case["note"],
            "musicindex ADR 0118 R-QUERY-8: the note of {text:?} differs. Correct note::search_note, \
             or change the case with the ADR that owns the rule."
        );
    }
}

#[test]
fn adr_0118_r_query_8_the_crate_gives_each_scope_note_case() {
    let file = case_file();
    let cases = file["scope_note_cases"]
        .as_array()
        .expect("the file has scope note cases");
    assert_ne!(cases.len(), 0);
    for case in cases {
        let text = case["text"].as_str().expect("a case has a text");
        let entity = match case["entity"].as_str() {
            Some("feed") => IndexEntity::Feed,
            Some("track") => IndexEntity::Track,
            Some("publisher") => IndexEntity::Publisher,
            other => panic!("a case has no entity: {other:?}"),
        };
        let query = SearchQuery::parse(text);
        let plan = IndexSearchPlan::for_query_with(&query, options_of(case));
        let note = scope_note(&query, &plan, entity, Language::En)
            .map(|note| json!({ "title": note.title, "text": note.text }));
        assert_eq!(
            note.as_ref().unwrap_or(&Value::Null),
            &case["note"],
            "musicindex ADR 0118 R-QUERY-8: the scope note of {text:?} for {entity:?} differs. \
             Correct note::scope_note, or change the case with the ADR that owns the rule."
        );
    }
}

/// The example of a field with a placeholder is the token and the quoted
/// placeholder, so the range that an app selects is always correct.
#[test]
fn adr_0118_r_query_11_a_placeholder_is_the_quoted_value_of_its_example() {
    for info in &QUERY_FIELDS {
        if let Some(placeholder) = info.placeholder(Language::En) {
            assert_eq!(
                info.example(Language::En),
                format!("{}{}", info.token, quote_field_value(&placeholder)),
                "musicindex ADR 0118 R-QUERY-11: the example of {} must be its token and its quoted \
                 placeholder. Correct the row of query::QUERY_FIELDS.",
                info.token
            );
        }
    }
}

#[test]
fn adr_0118_r_query_11_the_crate_gives_each_quote_case() {
    let file = case_file();
    let cases = file["quote_cases"]
        .as_array()
        .expect("the file has quote cases");
    assert_ne!(cases.len(), 0);
    for case in cases {
        let text = case["text"].as_str().expect("a case has a text");
        assert_eq!(
            Some(quote_field_value(text).as_str()),
            case["value"].as_str(),
            "musicindex ADR 0118 R-QUERY-11: the form of {text:?} differs. Correct \
             query::quote_field_value, or change the case with the ADR that owns the rule."
        );
    }
}

#[test]
fn adr_0062_r_query_16_the_crate_gives_each_host_case() {
    let file = case_file();
    let cases = file["host_cases"]
        .as_array()
        .expect("the file has host cases");
    assert_ne!(cases.len(), 0);
    for case in cases {
        let value = case["value"].as_str().expect("a case has a value");
        let feed_host = case["feed_host"].as_str();
        let actual = json!({
            "value": value,
            "feed_host": feed_host,
            "matches": feed_host.map(|feed_host| host_matches(value, feed_host)),
            "host_keeps": host_keeps_row(value, false, feed_host),
            "not_host_keeps": host_keeps_row(value, true, feed_host),
        });
        assert_eq!(
            &actual, case,
            "musicindex ADR 0062 R-QUERY-16: a host case differs. Correct host::host_matches or \
             host::host_keeps_row, or change the case with the ADR that owns the rule."
        );
    }
}

/// The list and the examples of each set of options (musicindex ADR 0118
/// R-QUERY-21 items 4 and 7). The case file holds each set of options.
#[test]
fn adr_0118_r_query_21_the_crate_gives_the_examples_of_the_case_file() {
    let file = case_file();
    let list: Vec<&str> = file["example_queries"]
        .as_array()
        .expect("the file has the example queries")
        .iter()
        .map(|text| text.as_str().expect("an example is text"))
        .collect();
    assert_eq!(
        list, EXAMPLE_QUERIES,
        "musicindex ADR 0118 R-QUERY-21 item 4: the list of the crate differs from the case file. \
         Change examples::EXAMPLE_QUERIES and the case file together."
    );
    let cases = file["example_cases"]
        .as_array()
        .expect("the file has example cases");
    assert_eq!(
        cases.len(),
        8,
        "the example cases hold each set of the three options"
    );
    for case in cases {
        let actual: Vec<Value> = example_queries(options_of(case))
            .into_iter()
            .map(Value::from)
            .collect();
        assert_eq!(
            &Value::Array(actual),
            &case["examples"],
            "musicindex ADR 0118 R-QUERY-21 item 7: the examples for {} differ. Correct \
             examples::example_queries, or change the case with the ADR that owns the rule.",
            case["options"]
        );
    }
}

/// The rule of Stophammer ADR 0124 §3 and ADR 0100 §The Filters that `request` of
/// `entity` breaks, or `None`. Only a publisher request takes `role` and
/// `not_role`. `role` comes one time at most. Each value is one role token of
/// musicindex ADR 0118 R-QUERY-23. A request has 10 exclusions at most.
fn filter_rule_break(entity: &str, request: &Value) -> Option<&'static str> {
    let pairs = request["params"].as_array().expect("a request has params");
    let values = |wanted: &str| -> Vec<&str> {
        pairs
            .iter()
            .filter(|pair| pair[0] == wanted)
            .map(|pair| pair[1].as_str().expect("a param has a value"))
            .collect()
    };
    let roles = values("role");
    let not_roles = values("not_role");
    if entity != "publisher" && !(roles.is_empty() && not_roles.is_empty()) {
        return Some("role or not_role with a type other than publisher gives unsupported_filter");
    }
    if roles.len() > 1 {
        return Some("a second role gives invalid_filter");
    }
    let tokens = ["artist", "label", "curator"];
    if roles
        .iter()
        .chain(&not_roles)
        .any(|role| !tokens.contains(role))
    {
        return Some("a role value is not one of artist, label and curator");
    }
    let exclusions = pairs
        .iter()
        .filter(|pair| {
            pair[0]
                .as_str()
                .is_some_and(|name| name.starts_with("not_"))
        })
        .count();
    if exclusions > 10 {
        return Some("more than 10 exclusions give invalid_filter");
    }
    None
}

/// Stophammer ADR 0123 §1: the node runs a request only with a word, a positive
/// filter, or an exclusion. `medium` is none of them. A request with only
/// exclusions is in the file only for a case with `send_exclusions_only`. Each
/// request also keeps the role rules of Stophammer ADR 0124 §3 and has 10
/// exclusions at most. The crate and
/// the module give each plan of the file, so this check covers both.
#[test]
fn stophammer_adr_0123_and_0124_each_request_of_the_case_file_keeps_the_node_rules() {
    let positive = [
        "artist",
        "title",
        "release",
        "host",
        "kind",
        "tracks",
        "min_tracks",
        "max_tracks",
        "after",
        "before",
        "min_duration",
        "max_duration",
        "role",
    ];
    let file = case_file();
    let mut differences = Vec::new();
    for case in file["cases"].as_array().expect("the file has cases") {
        let exclusions = options_of(case).send_exclusions_only;
        for entity in ["feed", "track", "publisher"] {
            let request = &case["plan"][entity];
            if request.is_null() {
                continue;
            }
            let names: Vec<&str> = request["params"]
                .as_array()
                .expect("a request has params")
                .iter()
                .map(|pair| pair[0].as_str().expect("a param has a name"))
                .collect();
            let takes = !request["q"].is_null()
                || names.iter().any(|name| positive.contains(name))
                || (exclusions && names.iter().any(|name| name.starts_with("not_")));
            if !takes {
                differences.push(format!("{entity} request of {}", case["text"]));
            }
            if let Some(rule) = filter_rule_break(entity, request) {
                differences.push(format!("{entity} request of {}: {rule}", case["text"]));
            }
        }
    }
    assert!(
        differences.is_empty(),
        "Stophammer ADR 0123 §1: these requests have no word, no positive filter and no \
         exclusion, or they break a role rule of Stophammer ADR 0124 §3 or the limit of 10 \
         exclusions, so the node gives 400. \
         Correct the plan so that it gives a skip or drops the parameter, and change the case: \
         {differences:#?}"
    );
}

/// The row of an apply case: a field token, a field token and a value word, or a
/// name.
fn choice_of(choice: &Value) -> FieldListChoice<'_> {
    if let Some(name) = choice["name"].as_str() {
        return FieldListChoice::Name(name);
    }
    let token = choice["field"]
        .as_str()
        .expect("a choice has a field or a name");
    let info = QUERY_FIELDS
        .iter()
        .find(|info| info.token == token)
        .expect("the field is in the table");
    match choice["value"].as_str() {
        None => FieldListChoice::Row(FieldListRow::Field(info)),
        Some(word) => FieldListChoice::Row(FieldListRow::Value {
            field: info.name,
            value: info
                .name
                .fixed_values()
                .iter()
                .find(|value| value.word == word)
                .expect("the value is a fixed value of the field"),
        }),
    }
}

#[test]
fn adr_0117_r_core_1_the_crate_applies_each_field_list_row() {
    let file = case_file();
    let cases = file["apply_cases"]
        .as_array()
        .expect("the file has apply cases");
    assert_ne!(cases.len(), 0);
    for case in cases {
        let text = case["text"].as_str().expect("a case has a text");
        let before = case["before"]
            .as_str()
            .expect("a case has the text before the cursor");
        let edit = apply_field_row(text, before.len(), choice_of(&case["choice"]));
        let actual = edit
            .as_ref()
            .map(|edit| json!({ "text": edit.text, "before": &edit.text[..edit.cursor] }));
        assert_eq!(
            actual.unwrap_or(Value::Null),
            case["edit"],
            "musicindex ADR 0117 R-CORE-1 and ADR 0042 item 17: the apply of {case} differs. \
             Correct field_list::apply_field_row, or change the case with the ADR that owns the rule."
        );
        let Some(read_back) = case.get("read_back") else {
            continue;
        };
        let edit = edit.expect("a read back case has an edit");
        // The replacement ends in a space, so the applied term ends one byte
        // before the new cursor.
        let query = SearchQuery::parse(&edit.text);
        let term = query
            .terms()
            .iter()
            .find(|term| term.span.end + 1 == edit.cursor)
            .expect("a term ends before the new cursor");
        let TermKind::Field(field) = &term.kind else {
            panic!("the applied term of {case} is not a field");
        };
        assert_eq!(
            (field.name.info().token, &field.value),
            (
                read_back["field"]
                    .as_str()
                    .expect("a read back has a field"),
                &FieldValueState::Valid(FieldValue::Text(
                    read_back["value"]
                        .as_str()
                        .expect("a read back has a value")
                        .to_owned()
                ))
            ),
            "musicindex ADR 0117 R-CORE-1: the parser must read the applied name of {case} as \
             the same value. Correct field_list::apply_field_row or query::quote_field_value."
        );
    }
}

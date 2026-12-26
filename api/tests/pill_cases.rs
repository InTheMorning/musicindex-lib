//! Runs the pill cases of musicindex ADR 0139 R-NOTICE-2 and R-NOTICE-4.

use musicindex_api::{PillEvent, PillModel, PillView, UndoEnd};
use musicindex_language::Language;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Cases {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    owner: String,
    source: String,
    language: Option<String>,
    steps: Vec<Step>,
}

#[derive(Deserialize)]
struct Step {
    event: PillEvent,
    result: Option<UndoEnd>,
    view: Value,
}

#[test]
fn pill_cases() {
    let cases: Cases = serde_json::from_str(include_str!("../cases/pill-cases.json")).unwrap();
    assert!(!cases.cases.is_empty());
    for case in cases.cases {
        assert!(!case.name.is_empty() && !case.owner.is_empty() && !case.source.is_empty());
        assert!(!case.steps.is_empty());
        let language = Language::from_tag(case.language.as_deref().unwrap_or("en"));
        let mut model = PillModel::new();
        assert_eq!(model.view(language), PillView::default());
        for (index, step) in case.steps.into_iter().enumerate() {
            let label = format!("{}: {} step {index}", case.owner, case.name);
            assert_eq!(model.update(step.event), step.result, "{label}: result");
            assert_eq!(json!(model.view(language)), step.view, "{label}: view");
        }
    }
}

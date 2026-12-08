//! The check of musicindex ADR 0125 R-API-3 item 3: the generated Rust is the
//! output of the generator for the pinned document.

use std::path::Path;

use musicindex_api_codegen::{DOCUMENT_PATH, GENERATED_PATH, generate};

fn workspace_file(path: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
}

#[test]
fn generated_file_is_the_output_for_the_pinned_document() {
    let expected = generate(&workspace_file(DOCUMENT_PATH)).expect("the pinned document generates");
    let actual = workspace_file(GENERATED_PATH);
    assert!(
        actual == expected,
        "ADR 0125 R-API-3: {GENERATED_PATH} is not the generator output for {DOCUMENT_PATH}. \
         Run `cargo run -p musicindex-api-codegen` and commit the result."
    );
}

#[test]
fn a_changed_document_gives_a_different_output() {
    let document = workspace_file(DOCUMENT_PATH);
    let mut value: serde_json::Value = serde_json::from_str(&document).expect("JSON");
    value["components"]["schemas"]["Pagination"]["properties"]["added_for_the_test"] =
        serde_json::json!({ "type": "string" });
    let changed = generate(&value.to_string()).expect("the changed document generates");
    assert_ne!(
        changed,
        generate(&document).expect("the pinned document generates")
    );
    assert!(changed.contains("added_for_the_test"));
}

#[test]
fn the_output_does_not_change_from_run_to_run() {
    let document = workspace_file(DOCUMENT_PATH);
    assert_eq!(generate(&document), generate(&document));
}

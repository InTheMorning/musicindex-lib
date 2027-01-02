use musicindex_publisher::names::is_placeholder_text;
use serde_json::Value;

#[test]
fn placeholder_text_matches_the_cases() {
    let file: Value = serde_json::from_str(include_str!("../cases/placeholder-text.json")).unwrap();

    for case in file["cases"].as_array().unwrap() {
        let text = case["text"].as_str().unwrap();
        let expected = case["expected"].as_bool().unwrap();
        assert_eq!(is_placeholder_text(text), expected, "{text:?}");
    }
}

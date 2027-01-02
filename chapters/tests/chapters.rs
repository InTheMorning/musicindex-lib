use std::error::Error;

use musicindex_chapters::{ChapterError, ChapterFile, TimedEntry};
use serde_json::{Value, json};

fn cases() -> Value {
    serde_json::from_str(include_str!("../cases/chapters.json")).unwrap()
}

fn read(value: &Value) -> ChapterFile {
    ChapterFile::read(&serde_json::to_vec(value).unwrap()).unwrap()
}

fn assert_round_trip(input: &Value) -> ChapterFile {
    let file = read(input);
    let bytes = file.write().unwrap();
    assert_eq!(serde_json::from_slice::<Value>(&bytes).unwrap(), *input);
    assert_eq!(ChapterFile::read(&bytes).unwrap(), file);
    file
}

#[test]
fn namespace_examples_round_trip() {
    let cases = cases();
    let examples = cases["examples"].as_object().unwrap();
    for example in examples.values() {
        assert_round_trip(example);
    }
    let complex = read(&examples["exampleComplex.json"]);
    assert_eq!(complex.other["author"], "John Doe");
    assert_eq!(
        complex.chapters[1].other["value"],
        examples["exampleComplex.json"]["chapters"][1]["value"]
    );
    assert_eq!(complex.chapters[2].toc, Some(false));
    assert_eq!(
        complex.chapters[2].other["location"]["name"],
        "Eiffel Tower, Paris"
    );
}

#[test]
fn read_moves_typed_fields_out_of_other() {
    let file = read(&json!({
        "version": "1.2.0",
        "chapters": [{
            "startTime": 0,
            "title": "Intro",
            "img": "https://example.com/img.png",
            "url": "https://example.com/intro",
            "toc": false,
            "endTime": 2.5
        }]
    }));
    assert_eq!(file.version.as_deref(), Some("1.2.0"));
    assert!(file.other.is_empty());
    let chapter = &file.chapters[0];
    assert_eq!(chapter.title.as_deref(), Some("Intro"));
    assert_eq!(chapter.img.as_deref(), Some("https://example.com/img.png"));
    assert_eq!(chapter.url.as_deref(), Some("https://example.com/intro"));
    assert_eq!(chapter.toc, Some(false));
    assert_eq!(chapter.end_time, Some(2.5));
    assert!(chapter.other.is_empty());
}

#[test]
fn nested_unknown_objects_accept_repeated_names() {
    let file =
        ChapterFile::read(br#"{"chapters":[{"startTime":0,"extra":{"name":"A","name":"B"}}]}"#)
            .unwrap();
    assert_eq!(file.chapters[0].other["extra"], json!({"name": "B"}));
}

#[test]
fn untyped_values_round_trip_and_typed_values_override_them() {
    let cases = cases();
    for input in cases["untyped"].as_array().unwrap() {
        let mut file = assert_round_trip(input);
        assert_eq!(file.version, None);
        assert_eq!(file.other["version"], input["version"]);
        file.version = Some("custom".into());
        file.other.insert("chapters".into(), Value::Null);
        let mut expected = input.clone();
        expected["version"] = json!("custom");
        for (chapter, expected) in file
            .chapters
            .iter_mut()
            .zip(expected["chapters"].as_array_mut().unwrap())
        {
            assert!(chapter.title.is_none());
            assert!(chapter.img.is_none());
            assert!(chapter.url.is_none());
            assert!(chapter.toc.is_none());
            assert!(chapter.end_time.is_none());
            for key in ["title", "img", "url", "toc", "endTime"] {
                assert_eq!(chapter.other.get(key), expected.get(key));
            }
            chapter.other.insert("startTime".into(), json!(999));
            chapter.title = Some("Title".into());
            chapter.img = Some("Image".into());
            chapter.url = Some("Page".into());
            chapter.toc = Some(true);
            chapter.end_time = Some(4.0);
            expected["title"] = json!("Title");
            expected["img"] = json!("Image");
            expected["url"] = json!("Page");
            expected["toc"] = json!(true);
            expected["endTime"] = json!(4);
        }
        let output: Value = serde_json::from_slice(&file.write().unwrap()).unwrap();
        assert_eq!(output, expected);
    }
}

#[test]
fn times_and_version_normalize_without_reordering_chapters() {
    let cases = cases();
    let input = &cases["normalized"]["input"];
    let mut bytes = b"\xef\xbb\xbf".to_vec();
    bytes.extend(serde_json::to_vec(input).unwrap());
    let file = ChapterFile::read(&bytes).unwrap();
    assert_eq!(file, read(input));
    assert_eq!(file.version, None);
    let output = String::from_utf8(file.write().unwrap()).unwrap();
    assert!(output.contains("\n  \"chapters\": [\n    {\n"));
    assert!(output.contains("\"startTime\": 10\n"));
    assert!(output.contains("\"endTime\": 12,\n"));
    assert_eq!(
        serde_json::from_str::<Value>(&output).unwrap(),
        cases["normalized"]["output"],
    );
    assert_eq!(
        ChapterFile::read(output.as_bytes()).unwrap().chapters,
        file.chapters
    );

    let file = ChapterFile::read(br#"{"chapters":[{"startTime":1e100,"endTime":1.7976931348623157e308},{"startTime":5e-324}]}"#).unwrap();
    let output = String::from_utf8(file.write().unwrap()).unwrap();
    assert!(!output.contains("1.0e"));
    assert_eq!(
        ChapterFile::read(output.as_bytes()).unwrap().chapters,
        file.chapters
    );
}

#[test]
fn invalid_files_report_the_error_and_chapter_position() {
    for case in cases()["refused"].as_array().unwrap() {
        let input = case["input"].as_str().unwrap();
        let error = ChapterFile::read(input.as_bytes()).unwrap_err();
        let (kind, index) = match error {
            ChapterError::Json(_) => ("json", None),
            ChapterError::RootObject => ("root", None),
            ChapterError::ChaptersArray => ("chapters", None),
            ChapterError::ChapterObject { index } => ("chapter", Some(index)),
            ChapterError::StartTime { index } => ("start", Some(index)),
            ChapterError::ChapterJson { index, .. } => ("chapter-json", Some(index)),
            ChapterError::EndTime { .. } => panic!("{error}"),
        };
        assert_eq!(case["error"], kind, "{input}");
        assert_eq!(case["index"], json!(index), "{input}");
        if let Some(field) = case["field"].as_str() {
            assert!(
                error
                    .source()
                    .unwrap()
                    .to_string()
                    .contains(&format!("{field:?}")),
                "{error}"
            );
        }
        if let Some(index) = index {
            assert!(error.to_string().contains(&index.to_string()), "{error}");
        }
        assert_eq!(
            error.source().is_some(),
            matches!(kind, "json" | "chapter-json")
        );
    }
    assert!(matches!(
        ChapterFile::read(b"\"\xff\""),
        Err(ChapterError::Json(_))
    ));
}

#[test]
fn invalid_typed_times_fail_before_serialization() {
    let input = json!({"chapters": [{"startTime": 0}, {"startTime": 1, "endTime": -1}]});
    assert!(matches!(
        read(&input).write(),
        Err(ChapterError::EndTime { index: 1 })
    ));

    for time in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut file = read(&input);
        file.chapters[1].start_time = time;
        assert!(matches!(
            file.write(),
            Err(ChapterError::StartTime { index: 1 })
        ));
        file.chapters[1].start_time = 1.0;
        file.chapters[1].end_time = Some(time);
        assert!(matches!(
            file.write(),
            Err(ChapterError::EndTime { index: 1 })
        ));
    }
}

#[test]
fn timed_entries_use_snake_case_and_allow_missing_optional_fields() {
    let entries: Vec<TimedEntry> = serde_json::from_value(cases()["entries"].clone()).unwrap();
    let song = entries[0].song.as_ref().unwrap();
    assert_eq!(song.ids.item_guid, None);
    assert_eq!(song.feed_url, None);
    assert_eq!(song.length, None);
    assert_eq!(song.typed_end, None);
    assert_eq!(entries[1].song, None);

    let encoded = serde_json::to_value(&entries).unwrap();
    assert_eq!(
        encoded[0]["song"],
        json!({
            "ids": {"feed_guid": "feed", "item_guid": null},
            "feed_url": null,
            "length": null,
            "typed_end": null,
        })
    );
    assert_eq!(
        serde_json::from_value::<Vec<TimedEntry>>(encoded).unwrap(),
        entries
    );
}

#[test]
fn timed_entries_make_chapters_in_stable_start_time_order() {
    let mut entries: Vec<TimedEntry> = serde_json::from_value(cases()["entries"].clone()).unwrap();
    let file = ChapterFile::from_entries(&entries).unwrap();
    let output: Value = serde_json::from_slice(&file.write().unwrap()).unwrap();
    assert_eq!(
        output,
        json!({
            "version": "1.2.0",
            "chapters": [
                {"startTime": 0, "title": "First"},
                {"startTime": 0, "title": "Second"},
                {"startTime": 1},
                {"startTime": 12.5, "title": "Later"},
            ]
        })
    );
    assert_eq!(ChapterFile::read(&file.write().unwrap()).unwrap(), file);
    assert_eq!(ChapterFile::from_entries(&[]).unwrap().chapters, []);

    for time in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        entries[2].start_time = time;
        assert!(matches!(
            ChapterFile::from_entries(&entries),
            Err(ChapterError::StartTime { index: 2 })
        ));
    }
}

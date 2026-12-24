use musicindex_api::{
    ReportKind, ReportSubject, content_concern_label, live_statement, report_label, report_message,
};
use musicindex_language::Language;
use serde_json::{Value, json};

#[test]
fn report_cases() {
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("../cases/report-cases.json")).expect("report cases");
    for case in cases {
        let text = |key: &str| case[key].as_str().expect(key);
        let optional_text = |key: &str| case[key].as_str().map(str::to_owned);
        for key in ["owner", "source"] {
            assert_ne!(text(key), "");
        }
        let language = Language::from_tag(text("language"));
        assert_eq!(report_label(language), text("label"), "{}", text("name"));
        assert_eq!(
            live_statement(language),
            text("live_statement"),
            "{}",
            text("name")
        );
        assert_eq!(
            content_concern_label(language),
            text("content_concern_label"),
            "{}",
            text("name")
        );
        let kind = match text("kind") {
            "release" => ReportKind::Release,
            "podcast" => ReportKind::Podcast,
            "artist" => ReportKind::Artist,
            "playlist" => ReportKind::Playlist,
            "track" => ReportKind::Track,
            "episode" => ReportKind::Episode,
            "live_item" => ReportKind::LiveItem,
            kind => panic!("Unknown report kind: {kind}"),
        };
        let subject = ReportSubject {
            kind,
            title: text("title").into(),
            feed_guid: optional_text("feed_guid"),
            track_guid: optional_text("track_guid"),
        };
        let actual = report_message(&subject, text("app_version"), language).map_or(
            Value::Null,
            |message| json!({"subject": message.subject, "text": message.text}),
        );
        assert_eq!(actual, case["expected"], "{}", text("name"));
    }
}

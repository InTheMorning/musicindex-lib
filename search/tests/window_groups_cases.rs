//! Runs the window group cases of musicindex ADR 0169 R-SINGLES-1.

use musicindex_search::kind::ReleaseKind;
use musicindex_search::window_groups::{
    EXTRA_PAGE_CAP, WindowEntry, WindowItem, WindowLength, WindowOptions, window_groups,
};
use serde_json::{Value, json};

#[test]
fn window_group_cases() {
    let file: Value =
        serde_json::from_str(include_str!("../cases/window-groups-cases.json")).expect("JSON");
    assert_eq!(json!(EXTRA_PAGE_CAP), file["extra_page_cap"]);
    let cases = file["cases"].as_array().expect("cases");
    assert_ne!(cases.as_slice(), &[] as &[Value]);
    for case in cases {
        let name = case["name"].as_str().expect("case name");
        let options = &case["options"];
        let length = match options["days"].as_u64() {
            Some(days) => WindowLength::from_days(u32::try_from(days).expect("days fit in u32")),
            None => Some(WindowLength::default()),
        };
        let Some(length) = length else {
            assert!(case["expected"].is_null(), "{name}");
            continue;
        };
        assert_eq!(
            json!(length.days()),
            options.get("days").cloned().unwrap_or_else(|| json!(14)),
            "{name}"
        );

        let entries: Vec<_> = case["entries"]
            .as_array()
            .expect("entries")
            .iter()
            .map(|entry| WindowEntry {
                group_key: entry["group_key"].as_str(),
                kind: match entry["kind"].as_str() {
                    Some("album") => Some(ReleaseKind::Album),
                    Some("ep") => Some(ReleaseKind::Ep),
                    Some("single") => Some(ReleaseKind::Single),
                    None => None,
                    Some(kind) => panic!("Unknown release kind {kind}."),
                },
                date: entry["date"].as_i64(),
                order_date: entry["order_date"].as_i64(),
            })
            .collect();
        let result = window_groups(
            &entries,
            WindowOptions {
                length,
                newest_first: options["newest_first"].as_bool().expect("newest first"),
                list_end: options["list_end"].as_bool().expect("list end"),
            },
        );
        let items: Vec<_> = result
            .items
            .into_iter()
            .map(|item| match item {
                WindowItem::Plain(position) => json!({ "position": position }),
                WindowItem::Group(group) => {
                    assert_eq!(group.anchor(), group.members[0], "{name}");
                    json!({
                        "group": {
                            "members": group.members,
                            "anchor_date": group.anchor_date,
                            "oldest_date": group.oldest_date,
                            "window_start": group.window_start,
                            "open": group.open,
                        }
                    })
                }
            })
            .collect();
        assert_eq!(
            json!({ "items": items, "any_open": result.any_open }),
            case["expected"],
            "{name}"
        );
    }
}

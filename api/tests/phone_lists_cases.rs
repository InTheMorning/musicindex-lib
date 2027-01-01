//! Runs the phone list cases through the Rust API
#[path = "common/library_revision.rs"]
mod library_revision;
use library_revision::RevisionChecks;
#[path = "common/phone_lists.rs"]
mod phone_lists;
use musicindex_api::{ListLayout, ListRowFacts, ListSelections, list_arrangement};
use musicindex_language::Language;
use phone_lists::{arrangement_json, menu_json};
use serde_json::{Value, from_value, json};

#[test]
fn phone_lists_cases() {
    let file: Value =
        serde_json::from_str(include_str!("../cases/phone-lists-cases.json")).unwrap();
    let rows: Vec<_> = file["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| ListRowFacts {
            name: row["name"].as_str().unwrap().to_owned(),
            date: row["date"].as_i64(),
        })
        .collect();
    for case in file["cases"].as_array().unwrap() {
        let browse_layout = case
            .get("browse_layout")
            .map_or(ListLayout::Tiles, |layout| {
                from_value(layout.clone()).unwrap()
            });
        let mut selections = ListSelections::read(
            case["saved_json"].as_str().map(str::as_bytes),
            browse_layout,
        );
        for (list, settings) in case["changes"].as_object().into_iter().flatten() {
            let list = from_value(json!(list)).unwrap();
            if let Some(sort) = settings.get("sort") {
                selections.select_sort(list, from_value(sort.clone()).unwrap());
            }
            if let Some(layout) = settings.get("layout") {
                selections.select_layout(list, from_value(layout.clone()).unwrap());
            }
        }
        let stored = selections.write();
        assert_eq!(
            ListSelections::read(Some(&stored), browse_layout),
            selections
        );
        for (list, settings) in case["state"].as_object().into_iter().flatten() {
            let list = from_value(json!(list)).unwrap();
            assert_eq!(json!(selections.sort(list)), settings["sort"]);
            assert_eq!(json!(selections.layout(list)), settings["layout"]);
        }
        let count = usize::try_from(case["count"].as_u64().unwrap()).unwrap();
        let arrangement = list_arrangement(
            from_value(case["list"].clone()).unwrap(),
            &rows[..count],
            case["complete"].as_bool().unwrap_or(true),
            case["page_order"].as_bool().unwrap_or(false),
            &selections,
            Language::from_tag(case["language"].as_str().unwrap_or("en")),
        );
        assert_eq!(
            arrangement_json(&arrangement),
            case["expected"],
            "{}",
            case["name"]
        );
    }
    let bytes = ListSelections::read(None, ListLayout::Tiles).write();
    assert_eq!(
        ListSelections::read(Some(&bytes), ListLayout::Rows)
            .layout(musicindex_api::PhoneList::BrowseReleases),
        ListLayout::Rows
    );
}

#[test]
fn library_list_keeps_its_sort_when_it_cannot_use_page_order() {
    use musicindex_api::library::{LibraryEvent, LibraryList, LibraryModel, ListSort};

    let mut model = LibraryModel::new();
    let mut revisions = RevisionChecks::default();
    let case = "Unsupported Library sorts";
    revisions.update(
        &mut model,
        case,
        0,
        LibraryEvent::Sort {
            list: LibraryList::Releases,
            sort: ListSort::Oldest,
        },
    );
    let before = model.view(Language::En).lists.sorts;
    for (index, sort) in [ListSort::PageOrder, ListSort::PageOrderReversed]
        .into_iter()
        .enumerate()
    {
        let effects = revisions.update(
            &mut model,
            case,
            index + 1,
            LibraryEvent::Sort {
                list: LibraryList::Releases,
                sort,
            },
        );
        assert_eq!(effects, []);
        assert_eq!(model.view(Language::En).lists.sorts, before);
    }
    revisions.report();
}

#[test]
fn library_menu_cases() {
    use musicindex_api::library::{LibraryEvent, LibraryModel};
    use musicindex_api::{LibraryMenuState, ListShow, library_list_menu};

    let file: Value =
        serde_json::from_str(include_str!("../cases/phone-lists-cases.json")).unwrap();
    for case in file["library_cases"].as_array().unwrap() {
        let list = from_value(case["list"].clone()).unwrap();
        let state = LibraryMenuState {
            sort: from_value(case["sort"].clone()).unwrap(),
            show: match case["show"].as_str().unwrap() {
                "AllReleases" => ListShow::AllReleases,
                "DownloadedOnly" => ListShow::DownloadedOnly,
                "PrivateFeedsOnly" => ListShow::PrivateFeedsOnly,
                other => panic!("Unknown Show choice {other}"),
            },
            layout: from_value(case["layout"].clone()).unwrap(),
            row_count: from_value(case["row_count"].clone()).unwrap(),
            selectable_count: from_value(case["selectable_count"].clone()).unwrap(),
            selecting: from_value(case["selecting"].clone()).unwrap(),
        };
        let language = Language::from_tag(case["language"].as_str().unwrap_or("en"));
        let menu = library_list_menu(list, &state, language);
        assert_eq!(
            json!(menu.as_ref().map(menu_json)),
            case["expected"],
            "{}",
            case["name"]
        );
        if let Some(sort) = case.get("ignored_sort") {
            let mut model = LibraryModel::new();
            model.update(LibraryEvent::Sort {
                list,
                sort: state.sort,
            });
            let before = model.view(language).lists.sorts;
            let effects = model.update(LibraryEvent::Sort {
                list,
                sort: from_value(sort.clone()).unwrap(),
            });
            assert_eq!(effects, []);
            assert_eq!(model.view(language).lists.sorts, before);
        }
    }
}

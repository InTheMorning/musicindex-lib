use musicindex_api::{ListArrangement, ListMenu, ListMenuChoice, ListShow};
use serde_json::{Value, json};

pub fn arrangement_json(value: &ListArrangement) -> Value {
    json!({"order": value.order, "layout": value.layout, "menu": value.menu.as_ref().map(menu_json)})
}

pub fn menu_json(menu: &ListMenu) -> Value {
    let groups: Vec<_> = menu
        .groups
        .iter()
        .map(|group| {
            let entries: Vec<_> = group
                .entries
                .iter()
                .map(|entry| {
                    let choice = match entry.choice {
                        ListMenuChoice::Sort { sort } => json!({"type": "sort", "sort": sort}),
                        ListMenuChoice::Show { show } => {
                            let name = match show {
                                ListShow::AllReleases => "AllReleases",
                                ListShow::DownloadedOnly => "DownloadedOnly",
                                ListShow::PrivateFeedsOnly => "PrivateFeedsOnly",
                            };
                            json!({"type": "show", "show": name})
                        }
                        ListMenuChoice::View { layout } => {
                            json!({"type": "view", "layout": layout})
                        }
                        ListMenuChoice::Shuffle => json!({"type": "shuffle"}),
                        ListMenuChoice::Clear => json!({"type": "clear"}),
                        ListMenuChoice::Select => json!({"type": "select"}),
                    };
                    json!({"choice": choice, "label": entry.label, "checked": entry.checked})
                })
                .collect();
            json!({"title": group.title, "entries": entries})
        })
        .collect();
    json!({
        "groups": groups,
        "filter_active": menu.filter_active,
        "accessible_name": menu.accessible_name,
    })
}

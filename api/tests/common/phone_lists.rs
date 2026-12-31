use musicindex_api::{ListArrangement, ListMenu};
use serde_json::{Value, json};

pub fn arrangement_json(value: &ListArrangement) -> Value {
    json!({"order": value.order, "layout": value.layout, "menu": value.menu.as_ref().map(menu_json)})
}

pub fn menu_json(menu: &ListMenu) -> Value {
    json!({
            "sort_title": menu.sort_title,
            "sorts": menu.sorts.iter().map(|entry| json!({
                "sort": entry.sort, "label": entry.label, "checked": entry.checked,
            })).collect::<Vec<_>>(),
            "view_title": menu.view_title,
            "layouts": menu.layouts.iter().map(|entry| json!({
                "layout": entry.layout, "label": entry.label, "checked": entry.checked,
            })).collect::<Vec<_>>(),
            "sort_name": menu.sort_name,
            "layout": menu.layout,
            "accessible_name": menu.accessible_name,
    })
}

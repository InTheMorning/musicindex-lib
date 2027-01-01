import Foundation

let phoneSorts: [String: ListSort] = [
    "Newest": .newest, "Oldest": .oldest, "AToZ": .aToZ, "ZToA": .zToA,
    "Relevance": .relevance, "PageOrder": .pageOrder, "PageOrderReversed": .pageOrderReversed,
]
let phoneLayouts: [String: ListLayout] = ["Rows": .rows, "Tiles": .tiles]
let listShows: [String: ListShow] = [
    "AllReleases": .allReleases, "DownloadedOnly": .downloadedOnly, "PrivateFeedsOnly": .privateFeedsOnly,
]

func listMenuJSON(_ menu: ListMenu?) -> Any {
    guard let menu else { return NSNull() }
    let groups: [Object] = menu.groups.map { group in
        let entries: [Object] = group.entries.map { entry in
            let choice: Object
            switch entry.choice {
            case .sort(let sort): choice = ["type": "sort", "sort": phoneSorts.first { $0.value == sort }!.key]
            case .show(let show): choice = ["type": "show", "show": listShows.first { $0.value == show }!.key]
            case .view(let layout): choice = ["type": "view", "layout": phoneLayouts.first { $0.value == layout }!.key]
            case .shuffle: choice = ["type": "shuffle"]
            case .clear: choice = ["type": "clear"]
            case .select: choice = ["type": "select"]
            }
            return ["choice": choice, "label": entry.label, "checked": entry.checked]
        }
        return ["title": group.title as Any? ?? NSNull(), "entries": entries]
    }
    return ["groups": groups, "filter_active": menu.filterActive, "accessible_name": menu.accessibleName] as Object
}

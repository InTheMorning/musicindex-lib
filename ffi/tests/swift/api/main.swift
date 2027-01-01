// Runs api/cases/search-list-cases.json through the Swift binding of musicindex-ffi
// (musicindex ADR 0117 R-CORE-5 item 2 and ADR 0125 §How This Decision Is Checked).
// ffi/tests/swift/run.sh compiles and runs this file. A difference is a defect.
// Correct the crate, or change the case with the record that the case names in "owner".
import Foundation
import CoreFoundation

typealias Object = [String: Any]

let phoneLists: [String: PhoneList] = [
    "AlbumsAndEps": .albumsAndEps, "Singles": .singles, "SinglesGroup": .singlesGroup, "Episodes": .episodes,
    "BrowseReleases": .browseReleases, "BrowsePodcasts": .browsePodcasts,
    "BrowseArtists": .browseArtists, "BrowseBackstage": .browseBackstage,
]
let pageButtonActions: [String: PageButtonAction] = [
    "add_to_library": .addToLibrary, "not_available": .notAvailable,
    "remove_from_library": .removeFromLibrary, "remove_downloads": .removeDownloads,
    "follow": .follow, "unfollow": .unfollow
]

func candidateJSON(_ candidate: MediaCandidate) -> Object {
    let kind: String
    switch candidate.kind {
    case .defaultAlternate: kind = "defaultAlternate"
    case .enclosure: kind = "enclosure"
    case .alternate: kind = "alternate"
    }
    return ["kind": kind, "mimeType": candidate.mimeType.map { $0 as Any } ?? NSNull(), "sources": candidate.sources]
}

func readCandidates(_ value: Object, url: String) -> [MediaCandidate] {
    if let candidates = value["candidates"] as? [Object], !candidates.isEmpty {
        return candidates.map {
            let kind: MediaCandidateKind
            switch $0["kind"] as? String {
            case "defaultAlternate": kind = .defaultAlternate
            case "enclosure": kind = .enclosure
            case "alternate": kind = .alternate
            default: preconditionFailure("Unknown media candidate kind.")
            }
            return MediaCandidate(kind: kind, mimeType: $0["mimeType"] as? String, sources: $0["sources"] as! [String],
                                  title: $0["title"] as? String, bitrate: ($0["bitrate"] as? NSNumber)?.int64Value,
                                  height: ($0["height"] as? NSNumber)?.int64Value, lang: $0["lang"] as? String,
                                  codecs: $0["codecs"] as? String, rel: $0["rel"] as? String)
        }
    }
    return mediaCandidates(item: ItemMedia(enclosure: MediaEnclosureInput(url: url, mimeType: nil), alternates: []), playableTypes: nil)
}

let null = NSNull()
func nullable<T>(_ value: T?) -> Any { value.map { $0 as Any } ?? null }
func text(_ value: Object, _ key: String) -> String { value[key] as! String }
func number(_ value: Object, _ key: String) -> UInt64 { (value[key] as! NSNumber).uint64Value }
func flag(_ value: Object, _ key: String) -> Bool { (value[key] as? NSNumber)?.boolValue ?? false }
func checkKeys(_ value: Object, _ keys: Set<String>) {
    let unknown = Set(value.keys).subtracting(keys)
    precondition(unknown.isEmpty, "Unknown case fields \(unknown).")
}
func equal(_ actual: Any, _ expected: Any) -> Bool {
    if actual is NSNull { return expected is NSNull }
    if let left = actual as? Object, let right = expected as? Object {
        return Set(left.keys) == Set(right.keys) && left.allSatisfy { equal($0.value, right[$0.key]!) }
    }
    if let left = actual as? [Any], let right = expected as? [Any] {
        return left.count == right.count && zip(left, right).allSatisfy { equal($0.0, $0.1) }
    }
    if let left = actual as? Bool, let right = expected as? NSNumber {
        return CFGetTypeID(right) == CFBooleanGetTypeID() && left == right.boolValue
    }
    if let left = actual as? Int64, let right = expected as? NSNumber {
        return CFGetTypeID(right) != CFBooleanGetTypeID() && left == right.int64Value
    }
    if let left = actual as? UInt64, let right = expected as? NSNumber {
        return CFGetTypeID(right) != CFBooleanGetTypeID() && NSNumber(value: left).compare(right) == .orderedSame
    }
    if let left = actual as? UInt32 {
        return equal(Int64(left), expected)
    }
    if let left = actual as? Double, let right = expected as? NSNumber {
        return CFGetTypeID(right) != CFBooleanGetTypeID() && left == right.doubleValue
    }
    if let left = actual as? String, let right = expected as? String { return left == right }
    return false
}

let scopes: [(String, SearchListScope)] = [
    ("releases", .releases), ("tracks", .tracks), ("artists", .artists), ("backstage", .backstage),
    ("podcasts", .podcasts),
]
func scope(_ name: String) -> SearchListScope { scopes.first { $0.0 == name }!.1 }

let sorts: [(String, ListSort)] = [
    ("relevance", .relevance), ("a_to_z", .aToZ), ("z_to_a", .zToA), ("newest", .newest), ("oldest", .oldest), ("page_order", .pageOrder),
]
func event(_ value: Object) -> SearchListEvent {
    checkKeys(value, ["type", "text", "scope", "request", "status", "retry_after",
                      "body", "body_text", "now_ms", "sort", "capabilities"])
    switch text(value, "type") {
    case "filter":
        guard let saved = value["text"] as? String else { return .filter(filter: nil) }
        return .filter(filter: ListFilter(showExplicit: flag(value, "show_explicit"), text: saved, fields: filterFields(value["capabilities"] as! Object)))
    case "open": return .open(text: text(value, "text"))
    case "load_more": return .loadMore(scope: scope(text(value, "scope")))
    case "response":
        let body: Data
        if let given = value["body"] {
            body = try! JSONSerialization.data(withJSONObject: given)
        } else {
            body = Data(text(value, "body_text").utf8)
        }
        return .response(request: number(value, "request"), status: UInt16(number(value, "status")),
                         retryAfter: value["retry_after"] as? String, body: body, nowMs: number(value, "now_ms"))
    case "network_failed": return .networkFailed(request: number(value, "request"))
    case "clock": return .clock(nowMs: number(value, "now_ms"))
    case "closed": return .closed
    case "app_paused": return .appPaused
    case "app_resumed": return .appResumed(nowMs: number(value, "now_ms"))
    case "sort": return .sort(sort: sorts.first { $0.0 == text(value, "sort") }!.1)
    default: fatalError("unknown event \(value)")
    }
}
func effect(_ effect: ListEffect) -> Object {
    switch effect {
    case .send(let request, let url, let body):
        var value: Object = ["type": "send", "request": Int64(request), "url": url]
        if let body { value["body"] = try! JSONSerialization.jsonObject(with: Data(body.utf8)) }
        return value
    case .wakeAt(let atMs): return ["type": "wake_at", "at_ms": Int64(atMs)]
    }
}
func state(_ state: ListState) -> Any {
    switch state {
    case .idle: return "idle"
    case .loading: return "loading"
    case .paused(let untilMs): return "paused:\(untilMs)"
    case .failed(let text, let failure): return ["type":"failed","text":text,"failure":failure == .transport ? "transport" : "answer"]
    }
}
func row(_ row: SearchListRow) -> Object {
    let target: Object
    switch row.target {
    case .release(let feedGuid, let title): target = ["kind": "release", "feed_guid": feedGuid, "title": title]
    case .playlist(let feedGuid, let title): target = ["kind": "playlist", "feed_guid": feedGuid, "title": title]
    case .curator(let feedGuid, let name): target = ["kind": "curator", "feed_guid": feedGuid, "name": name]
    case .artistPublisher(let feedGuid, let name):
        target = ["kind": "artist_publisher", "feed_guid": feedGuid, "name": name]
    case .artistName(let artistKey, let name): target = ["kind": "artist_name", "artist_key": artistKey, "name": name]
    case .show(let feedGuid, let title): target = ["kind": "show", "feed_guid": feedGuid, "title": title]
    case .track(let feedGuid, let trackGuid, let title):
        target = ["kind": "track", "feed_guid": feedGuid, "track_guid": trackGuid, "title": title]
    case .episode(let feedGuid, let trackGuid, let title):
        target = ["kind": "episode", "feed_guid": feedGuid, "track_guid": trackGuid, "title": title]
    case .search: fatalError("unexpected search target")
    }
    return ["entity": "\(row.entity)", "entity_id": row.entityId, "feed_guid": nullable(row.feedGuid),
            "title": row.title, "dot": "\(row.dot)", "image_url": nullable(row.imageUrl),
            "cover_image_urls": row.coverImageUrls,
            "target": target,
            "link_state": row.linkState.map(linkStateText) ?? null]
}
func actualView(_ view: SearchListView) -> Object {
    let expectedScopeTitles = view.scopes.contains { $0.scope == .podcasts }
        ? ["All", "Releases", "Tracks", "Artists", "Backstage", "Podcasts"]
        : ["All", "Releases", "Tracks", "Artists", "Backstage"]
    let actualScopeTitles = ["All"] + view.scopes.map { searchScopeTitle(scope: $0.scope, language: "en") }
    if actualScopeTitles != expectedScopeTitles {
        let message = "musicindex ADR 0158 R-AGREED-3 item 7: search scopes must be All, Releases, Tracks, Artists, Backstage, Podcasts. Change SearchScope::ALL in api/src/search_list.rs.\n"
        FileHandle.standardError.write(Data(message.utf8))
        exit(1)
    }
    var result: Object = [:]
    for (key, value) in scopes {
        guard let scope = view.scopes.first(where: { $0.scope == value }) else {
            precondition(key == "podcasts", "each music scope is in the view")
            continue
        }
        result[key] = ["rows": scope.rows.map { $0.id }, "state": state(scope.state), "has_more": scope.hasMore,
                       "can_load_more": scope.canLoadMore,
                       "note": scope.note.map { ["title": $0.title, "text": $0.text] as Object } ?? null] as Object
    }
    let all: Object = [
        "releases": view.all.releases.map { $0.id }, "tracks": view.all.tracks.map { $0.id },
        "publishers": view.all.publishers.map { $0.id },
        "podcasts": view.all.podcasts.map { $0.map { $0.id } as Any } ?? null,
        "note": view.all.note.map { ["title": $0.title, "text": $0.text] as Object } ?? null,
    ]
    return ["scopes": result, "publishers": view.publishers.map { $0.id }, "all": all,
            "sort": sorts.first { $0.1 == view.sort }!.0]
}
func expectedView(_ step: Object, podcasts: Bool) -> Object {
    var result: Object = [:]
    let given = step["view"] as! Object
    checkKeys(given, Set(scopes.map { $0.0 }))
    let showsPodcasts = podcasts && !(given["podcasts"] is NSNull)
    for (key, _) in scopes {
        if key == "podcasts" && !showsPodcasts { continue }
        var scope: Object = ["rows": [Any](), "state": "idle", "has_more": false, "can_load_more": false, "note": null]
        for (name, value) in (given[key] as? Object) ?? [:] {
            precondition(scope[name] != nil, "unknown scope key \(name)")
            scope[name] = value
        }
        result[key] = scope
    }
    var all: Object = ["releases": [Any](), "tracks": [Any](), "publishers": [Any](),
                       "podcasts": showsPodcasts ? [Any]() as Any : null, "note": null]
    for (name, value) in (step["all"] as? Object) ?? [:] {
        precondition(all[name] != nil, "unknown all key \(name)")
        all[name] = value
    }
    return ["scopes": result, "publishers": step["publishers"] ?? [Any](), "all": all,
            "sort": step["sort"] ?? "relevance"]
}

precondition(CommandLine.arguments.count == 21, "Give the twenty API case files.")
precondition(scopes.map { searchScopeTitle(scope: $0.1, language: "en") } ==
    ["Releases", "Tracks", "Artists", "Backstage", "Podcasts"])
let tabs = browseTabs()
precondition(tabs == [.releases, .artists, .tracks, .podcasts, .backstage])
precondition(tabs.map { browseTabTitle(tab: $0, language: "en") } ==
    ["Releases", "Artists", "Tracks", "Podcasts", "Backstage"])
var differences: [String] = []
let searchCaseURL = URL(fileURLWithPath: CommandLine.arguments[1])
try runRowLines(searchCaseURL.deletingLastPathComponent().appendingPathComponent("row-lines-cases.json"))
try runStoredGroups(searchCaseURL.deletingLastPathComponent().appendingPathComponent("stored-group-cases.json"))
try runPlayFeed(searchCaseURL.deletingLastPathComponent().appendingPathComponent("play-feed-cases.json"))
try runInfoMenu(searchCaseURL.deletingLastPathComponent().appendingPathComponent("info-menu-cases.json"))
try runPlayerLines(searchCaseURL.deletingLastPathComponent().appendingPathComponent("player-line-cases.json"))
try runReportCases(searchCaseURL.deletingLastPathComponent().appendingPathComponent("report-cases.json"))
let data = try Data(contentsOf: searchCaseURL)
let file = try JSONSerialization.jsonObject(with: data) as! Object
let baseUrl = text(file, "base_url")
let cases = file["cases"] as! [Object]
precondition(!cases.isEmpty, "The case list is empty")
var stepCount = 0
for c in cases {
    checkKeys(c, ["name", "owner", "source", "base_url", "options", "steps", "expected_rows", "language"])
    for key in ["name", "owner", "source"] { precondition(!text(c, key).isEmpty) }
    let label = "\(text(c, "owner")): \(text(c, "name"))"
    let given = (c["options"] as? Object) ?? [:]
    checkKeys(given, ["send_exclusions_only", "search_medium", "search_role_filter",
                      "playlist_links", "podcasts", "search_agreed_role_other_than"])
    let plan = SearchPlanOptions(sendExclusionsOnly: flag(given, "send_exclusions_only"),
                                 searchMedium: flag(given, "search_medium"),
                                 searchRoleFilter: flag(given, "search_role_filter"))
    let playlistLinks = flag(given, "playlist_links")
    let searchAgreedRoleOtherThan = flag(given, "search_agreed_role_other_than")
    // A case with no option podcasts uses the default of the binding.
    let options = given["podcasts"] == nil
        ? SearchListOptions(plan: plan, playlistLinks: playlistLinks, searchAgreedRoleOtherThan: searchAgreedRoleOtherThan)
        : SearchListOptions(plan: plan, playlistLinks: playlistLinks, podcasts: flag(given, "podcasts"),
                            searchAgreedRoleOtherThan: searchAgreedRoleOtherThan)
    let expectedRows = (c["expected_rows"] as? Object) ?? [:]
    var rowsSeen = Set<String>()
    let list = SearchList(baseUrl: (c["base_url"] as? String) ?? baseUrl, options: options)
    for (index, step) in (c["steps"] as! [Object]).enumerated() {
        checkKeys(step, ["event", "effects", "view", "needs", "publishers", "all", "sort", "menus"])
        stepCount += 1
        let effects = list.update(event: event(step["event"] as! Object)).map(effect)
        if !equal(effects, step["effects"]!) {
            differences.append("\(label) step \(index): effects \(effects) differ from \(step["effects"]!)")
        }
        for check in (step["needs"] as? [Object]) ?? [] {
            checkKeys(check, ["edge", "scope", "row", "rows", "expected"])
            precondition(text(check, "edge") == "end")
            let actual = list.needsMore(scope: scope(text(check, "scope")), lastRow: check["row"] as? String,
                                        rows: UInt32(number(check, "rows")))
            precondition(actual == (check["expected"] as! Bool), "\(label) step \(index): needs \(check)")
        }
        let view = list.view(language: c["language"] as? String ?? "en")
        if let menus = step["menus"] as? Object {
            let releases = view.scopes.first { $0.scope == .releases }!
            precondition(equal(listMenuJSON(releases.menu), menus["releases"]!), "\(label) step \(index): Releases menu")
            precondition(equal(listMenuJSON(view.all.menu), menus["all"]!), "\(label) step \(index): All menu")
        }
        let actual = actualView(view)
        let expected = expectedView(step, podcasts: options.podcasts)
        if !equal(actual, expected) {
            differences.append("\(label) step \(index): view \(actual) differs from \(expected)")
        }
        let allRows = view.all.releases + view.all.tracks + view.all.publishers + (view.all.podcasts ?? [])
        for shown in view.scopes.flatMap({ $0.rows }) + view.publishers + allRows {
            guard var expectedRow = expectedRows[shown.id] as? Object else { continue }
            expectedRow["cover_image_urls"] = expectedRow["cover_image_urls"] ?? [String]()
            rowsSeen.insert(shown.id)
            var actualRow = row(shown)
            if expectedRow["lines"] != nil { actualRow["lines"] = shown.lines.map(rowLineJSON) }
            if !equal(actualRow, expectedRow) {
                differences.append("\(label) step \(index): row \(actualRow) differs from \(expectedRow)")
            }
        }
    }
    for id in expectedRows.keys where !rowsSeen.contains(id) {
        differences.append("\(label): the row \(id) never shows")
    }
}

if differences.isEmpty {
    print("Swift binding: \(cases.count) cases (\(stepCount) steps) of search-list-cases.json pass.")
} else {
    differences.forEach { print($0) }
    exit(1)
}


// Run each new list through the binding with complete row comparisons.
func body(_ value: Object) -> Data {
    if let given = value["body"] { return try! JSONSerialization.data(withJSONObject: given) }
    return Data(text(value, "body_text").utf8)
}
func nodeView(_ value: NodeOptions) -> Object {
    ["list": [
        "send_exclusions_only": value.list.plan.sendExclusionsOnly,
        "search_medium": value.list.plan.searchMedium,
        "search_role_filter": value.list.plan.searchRoleFilter,
        "search_agreed_role_other_than": value.list.searchAgreedRoleOtherThan,
        "playlist_links": value.list.playlistLinks,
    ] as Object, "track_batch": value.trackBatch, "link_facts": value.linkFacts, "artist_newest": value.artistNewest, "sort": value.sort,
     "recent_tracks": value.recentTracks, "host_list": value.hostList, "browse_agreed_role_other_than": value.browseAgreedRoleOtherThan]
}
func nodeReadEvent(_ value: Object) -> NodeOptionsEvent {
    checkKeys(value, ["type", "request", "status", "retry_after", "body", "body_text", "now_ms"])
    switch text(value, "type") {
    case "open": return .open
    case "refresh": return .refresh
    case "response":
        return .response(request: UInt64(number(value, "request")), status: UInt16(number(value, "status")),
                         retryAfter: value["retry_after"] as? String, body: body(value),
                         nowMs: UInt64(number(value, "now_ms")))
    case "network_failed": return .networkFailed(request: UInt64(number(value, "request")))
    case "clock": return .clock(nowMs: UInt64(number(value, "now_ms")))
    case "app_paused": return .appPaused
    case "app_resumed": return .appResumed(nowMs: UInt64(number(value, "now_ms")))
    case "closed": return .closed
    default: fatalError("Unknown node options event.")
    }
}
func nodeReadView(_ view: NodeOptionsView) -> Object {
    let shownState: Any
    switch view.state {
    case .idle: shownState = "idle"
    case .loading: shownState = "loading"
    case .known: shownState = "known"
    case .failed(let text, let failure): shownState = state(.failed(text: text, failure: failure))
    }
    let options = view.options.map { value in
        var result = nodeView(value)
        var list = result["list"] as! Object
        list["podcasts"] = value.list.podcasts
        result["list"] = list
        result["filter_fields"] = ["search": value.filterFields.search, "lists": value.filterFields.lists] as Object
        return result
    }
    return ["state": shownState, "options": nullable(options), "is_reading": view.isReading]
}
func runNodeReadCase(_ test: Object, _ base: String) -> Int {
    checkKeys(test, ["name", "owner", "source", "model", "steps"])
    let read = NodeOptionsRead(baseUrl: base)
    let steps = test["steps"] as! [Object]
    for (index, step) in steps.enumerated() {
        checkKeys(step, ["event", "effects", "view"])
        let effects = read.update(event: nodeReadEvent(step["event"] as! Object)).map(effect)
        let view = nodeReadView(read.view(language: "en"))
        precondition(equal(effects, step["effects"]!), "\(text(test, "name")) step \(index): effects \(effects)")
        precondition(equal(view, step["view"]!), "\(text(test, "name")) step \(index): view \(view)")
    }
    return steps.count
}
func listCaseFilter(_ value: Object) -> ListFilter? {
    guard let saved = value["text"] as? String else { return nil }
    let fields = filterFields(value["capabilities"] as! Object)
    return ListFilter(showExplicit: flag(value, "show_explicit"), text: saved, fields: fields)
}
func releaseFilter(_ value: String) -> ReleaseFilter {
    switch value {
    case "all": return .all
    case "albums_and_eps": return .albumsAndEps
    case "singles": return .singles
    default: fatalError("Unknown release filter.")
    }
}
func releaseFilterKey(_ value: ReleaseFilter) -> String {
    switch value {
    case .all: return "all"
    case .albumsAndEps: return "albums_and_eps"
    case .singles: return "singles"
    }
}
func recentEvent(_ value: Object) -> RecentFeedsEvent {
    switch text(value, "type") {
    case "node_options": return .nodeOptions(options: nodeOptions(status: 200, body: body(value)))
    case "lists": return .lists(selections: listSelections(value))
    case "filter": return .filter(filter: listCaseFilter(value))
    case "open":
        let query = value["query"] as! Object
        return .open(query: RecentFeedsQuery(artistKey: query["artist_key"] as? String,
            medium: query["medium"] as? String, limit: (query["limit"] as? NSNumber).map { $0.uint32Value },
            group: (query["group"] as? String).map { $0 == "podcast" ? MediumGroup.podcast : MediumGroup.music },
            releases: (query["releases"] as? String).map(releaseFilter)))
    case "load_more": return .loadMore
    case "response": return .response(request: number(value, "request"), status: UInt16(number(value, "status")),
        retryAfter: value["retry_after"] as? String, body: body(value), nowMs: number(value, "now_ms"))
    case "network_failed": return .networkFailed(request: number(value, "request"))
    case "clock": return .clock(nowMs: number(value, "now_ms"))
    case "closed": return .closed
    case "app_paused": return .appPaused
    case "app_resumed": return .appResumed(nowMs: number(value, "now_ms"))
    default: fatalError("unknown event")
    }
}
func namesEvent(_ value: Object) -> ArtistNamesEvent {
    switch text(value, "type") {
    case "filter": return .filter(filter: listCaseFilter(value))
    case "open": return .open(prefix: text(value, "prefix"))
    case "response": return .response(request: number(value, "request"), status: UInt16(number(value, "status")),
        retryAfter: value["retry_after"] as? String, body: body(value), nowMs: number(value, "now_ms"))
    case "network_failed": return .networkFailed(request: number(value, "request"))
    case "clock": return .clock(nowMs: number(value, "now_ms"))
    case "closed": return .closed
    case "app_paused": return .appPaused
    case "app_resumed": return .appResumed(nowMs: number(value, "now_ms"))
    default: fatalError("unknown event")
    }
}
let browseSorts: [(String, ListSort)] = [("a_to_z", .aToZ), ("z_to_a", .zToA), ("newest", .newest), ("oldest", .oldest)]
func browseEvent(_ value: Object) -> ArtistBrowseEvent {
    checkKeys(value, ["type", "text", "capabilities", "saved_json", "browse_layout", "letter", "request", "status",
                      "retry_after", "body", "body_text", "now_ms", "show_explicit"])
    switch text(value, "type") {
    case "filter": return .filter(filter: listCaseFilter(value))
    case "open": return .open
    case "lists": return .lists(selections: listSelections(value))
    case "jump": return .jump(letter: text(value, "letter"))
    case "load_more": return .loadMore
    case "load_earlier": return .loadEarlier
    case "response": return .response(request: number(value, "request"), status: UInt16(number(value, "status")),
        retryAfter: value["retry_after"] as? String, body: body(value), nowMs: number(value, "now_ms"))
    case "network_failed": return .networkFailed(request: number(value, "request"))
    case "clock": return .clock(nowMs: number(value, "now_ms"))
    case "closed": return .closed
    case "app_paused": return .appPaused
    case "app_resumed": return .appResumed(nowMs: number(value, "now_ms"))
    default: fatalError("unknown event")
    }
}
func tracksEvent(_ value: Object) -> RecentTracksEvent {
    switch text(value, "type") {
    case "filter":
        guard let saved = value["text"] as? String else { return .filter(filter: nil) }
        let options = nodeOptions(status: 200, body: try! JSONSerialization.data(withJSONObject: value["capabilities"]!))
        return .filter(filter: ListFilter(showExplicit: flag(value, "show_explicit"), text: saved, fields: options.filterFields))
    case "open": return .open
    case "load_more": return .loadMore
    case "response": return .response(request: number(value, "request"), status: UInt16(number(value, "status")),
        retryAfter: value["retry_after"] as? String, body: body(value), nowMs: number(value, "now_ms"))
    case "network_failed": return .networkFailed(request: number(value, "request"))
    case "clock": return .clock(nowMs: number(value, "now_ms"))
    case "closed": return .closed
    case "app_paused": return .appPaused
    case "app_resumed": return .appResumed(nowMs: number(value, "now_ms"))
    default: fatalError("unknown event")
    }
}
func addRowLines(_ actual: inout Object, _ expected: Object?, _ lines: [[RowLine]]) {
    guard let expectedRows = expected?["rows"] as? [Object] else { return }
    var actualRows = actual["rows"] as! [Object]
    for (index, pair) in zip(expectedRows, lines).enumerated() where index < actualRows.count {
        if pair.0["lines"] != nil { actualRows[index]["lines"] = pair.1.map(rowLineJSON) }
    }
    actual["rows"] = actualRows
}
func tracksView(_ view: RecentTracksView) -> Object {
    ["filter": filterState(view.filter), "rows": view.rows.map { row -> Object in
        guard case .release(let feedGuid, let title) = row.target else { fatalError("unexpected track target") }
        return ["id": row.id, "feed_guid": row.feedGuid, "track_guid": row.trackGuid, "title": row.title,
            "image_url": nullable(row.imageUrl),
            "target": ["kind": "release", "feed_guid": feedGuid, "title": title] as Object]
    }, "state": state(view.state), "has_more": view.hasMore, "can_load_more": view.canLoadMore]
}
func browseTarget(_ value: SearchListRowTarget) -> Object {
    switch value {
    case .curator(let feedGuid, let name): return ["kind": "curator", "feed_guid": feedGuid, "name": name]
    case .artistPublisher(let feedGuid, let name): return ["kind": "artist_publisher", "feed_guid": feedGuid, "name": name]
    case .artistName(let artistKey, let name): return ["kind": "artist_name", "artist_key": artistKey, "name": name]
    default: fatalError("unexpected artist target")
    }
}
func browseView(_ view: ArtistBrowseView) -> Object {
    ["filter": filterState(view.filter), "sort": browseSorts.first { $0.1 == view.sort }!.0,
     "rows": view.rows.map { row in [
        "id": row.id, "name": row.name, "image_url": nullable(row.imageUrl),
        "cover_image_urls": row.coverImageUrls, "dot": "\(row.dot)",
        "heading": nullable(row.heading), "target": browseTarget(row.target),
        "link_state": row.linkState.map(linkStateText) ?? null,
     ] as Object }, "state": state(view.state), "has_more": view.hasMore, "can_load_more": view.canLoadMore,
     "earlier_state": state(view.earlierState), "has_earlier": view.hasEarlier, "can_load_earlier": view.canLoadEarlier,
     "groups": view.groups.map { ["id": $0.id, "letter": $0.letter, "first_row": Int64($0.firstRow), "rows": Int64($0.rows)] as Object },
     "shows_letter_rail": view.showsLetterRail,
     "jump": view.jump.map { ["number": Int64($0.number), "row_id": $0.rowId] as Object } ?? null]
}
func sectionJSON(_ section: ReleaseSection) -> Object {
    let kind = section.kind == .albumsAndEps ? "albums_and_eps" : "singles"
    return ["kind": kind, "title": section.title, "count": nullable(section.count.map(Int64.init)),
            "rows": section.rows.map(Int64.init)]
}
func singlesTarget(_ target: SearchListRowTarget) -> Object {
    switch target {
    case let .artistPublisher(feedGuid, name): return ["feed_guid": feedGuid, "name": name]
    case let .artistName(artistKey, name): return ["artist_key": artistKey, "name": name]
    case let .search(query): return ["query": query]
    default: fatalError("Expected an artist or search target.")
    }
}
func recentItem(_ item: RecentFeedItem) -> Object {
    switch item {
    case let .release(row): return ["row": Int64(row)]
    case let .singles(group):
        return ["id": group.id, "artist": group.artist, "rows": group.rows.map(Int64.init),
            "newest_date": group.newestDate, "oldest_date": group.oldestDate, "open": group.open,
            "count_text": group.countText, "cover_image_urls": group.coverImageUrls, "target": singlesTarget(group.target)]
    }
}
func singlesPageJSON(_ page: SinglesPage) -> Object {
    ["artist": page.artist, "newest_date": page.newestDate, "oldest_date": page.oldestDate,
     "rows": page.rows.map(\.id), "play_label": page.playLabel, "all_label": page.allLabel,
     "all_target": singlesTarget(page.allTarget)]
}
func checkSingles(_ step: Object, _ list: RecentFeedsList, _ view: RecentFeedsView,
                  _ language: String, _ kept: inout SinglesPage?) {
    for item in step["pages"] as? [Object] ?? [] {
        let page = list.singlesPage(groupId: text(item, "id"),
            allCount: (item["count"] as? NSNumber)?.uint32Value, language: language)
        precondition(equal(nullable(page.map(singlesPageJSON)), item["expected"]!), "\(item)")
        if let expected = item["arrangement"] {
            let arrangement = singlesPageList(page: page!, selections: listSelections(item), language: language)
            precondition(equal(arrangementJSON(arrangement), expected), "\(item)")
        }
        if flag(item, "keep") { kept = page }
    }
    if let expected = step["kept_page"] { precondition(equal(singlesPageJSON(kept!), expected)) }
    for item in step["group_labels"] as? [Object] ?? [] {
        let group = view.items.compactMap { entry -> SinglesGroup? in
            if case let .singles(group) = entry, group.id == text(item, "id") { return group }
            return nil
        }.first!
        precondition(singlesGroupLabel(group: group, dates: text(item, "dates"), language: language) == text(item, "expected"))
    }
}
func spanDay(_ day: Object) -> SpanDay {
    SpanDay(year: (day["year"] as! NSNumber).int32Value, month: UInt32(number(day, "month")),
        day: UInt32(number(day, "day")), monthDayText: text(day, "month_day_text"), dateText: text(day, "date_text"))
}
func recentView(_ view: RecentFeedsView, expected: Object?) -> Object {
    let expectedRows = expected?["rows"] as? [Object] ?? []
    let rows: [Object] = view.rows.enumerated().map { index, row in
        var result: Object = [
            "id": row.id, "feed_guid": row.feedGuid, "title": row.title,
            "image_url": nullable(row.imageUrl), "release_date": nullable(row.releaseDate),
            "confirmed_publisher": link(row.confirmedPublisher), "unconfirmed_publisher": link(row.unconfirmedPublisher),
        ]
        if index < expectedRows.count {
            if expectedRows[index]["newest_item_at"] != nil { result["newest_item_at"] = nullable(row.newestItemAt) }
            if expectedRows[index]["kind"] != nil { result["kind"] = nullable(row.kind.map { "\($0)" }) }
        }
        return result
    }
    var result: Object = ["rows": rows, "state": state(view.state), "has_more": view.hasMore, "can_load_more": view.canLoadMore]
    if expected?["row_ids"] != nil {
        result.removeValue(forKey: "rows")
        result["row_ids"] = view.rows.map(\.id)
    }
    if expected?["filter_no_row"] != nil { result["filter_no_row"] = view.filter == .noRow }
    if expected?["layout"] != nil { result["layout"] = phoneLayouts.first { $0.value == view.layout }!.key }
    if expected?["menu"] != nil { result["menu"] = listMenuJSON(view.menu) }
    if expected?["items"] != nil { result["items"] = view.items.map(recentItem) }
    if expected?["release_filters"] != nil {
        result["release_filters"] = view.releaseFilters.map {
            ["filter": releaseFilterKey($0.filter), "label": $0.label, "selected": $0.selected] as Object
        }
    }
    if expected?["sections"] != nil { result["sections"] = view.sections.map(sectionJSON) }
    // A view with no note leaves out the key.
    if let note = view.note { result["note"] = note }
    return result
}
func link(_ link: PublisherLink?) -> Any {
    guard let link else { return null }
    return ["feed_guid": link.feedGuid, "title": nullable(link.title), "role": nullable(link.role),
            "role_agreement": nullable(link.roleAgreement), "is_explicit": link.isExplicit] as Object
}
func namesView(_ view: ArtistNamesView) -> Object {
    ["rows": view.rows.map { row in [
        "id": row.id, "name": row.name, "feed_guid": nullable(row.feedGuid), "image_url": nullable(row.imageUrl),
    ] as Object }, "state": state(view.state)]
}
for path in CommandLine.arguments.dropFirst(2).dropLast() {
    if path.contains("phone-lists-cases") { try runPhoneLists(path); continue }
    if path.contains("artwork-cases") { try runArtworkCases(path); continue }
    if path.contains("feed-page") { try runLibraryTracks(URL(fileURLWithPath: path).deletingLastPathComponent().appendingPathComponent("library-track-cases.json").path) }
    if path.contains("playlists-cases") { try runPlaylists028(path); continue }
    if path.contains("private-feed-cases") { try runPrivate028(path); continue }
    if path.contains("station-cases") { try runStationCases(path); continue }
    if path.contains("start-time-cases") { try runStartTimeCases(path); continue }
    if path.contains("pill-cases") { try runPillCases(path); continue }
    if path.contains("letter-rail") { try runRailCases(path); continue }
    if path.contains("page-header") { try runPageHeader(path); continue }
    if path.contains("information-cases") { try runInformation(path); continue }
    if path.contains("page-actions") { try runPageActions(path); continue }
    let file = try JSONSerialization.jsonObject(with: Data(contentsOf: URL(fileURLWithPath: path))) as! Object
    let base = text(file, "base_url")
    let cases = file["cases"] as! [Object]
    var count = 0
    for span in file["span_cases"] as? [Object] ?? [] {
        let oldest = spanDay(span["oldest"] as! Object)
        let newest = spanDay(span["newest"] as! Object)
        precondition(singlesSpanText(oldest: oldest, newest: newest, language: text(span, "language")) == text(span, "expected"))
    }
    for c in cases {
        if path.contains("node-options"), c["model"] as? String == "node_options_read" {
            count += runNodeReadCase(c, base)
            continue
        }
        if path.contains("artist-browse") {
            checkKeys(c, ["name", "owner", "source", "steps", "group", "artist_newest", "browse_agreed_role_other_than", "sort"])
        } else if path.contains("node-options") {
            checkKeys(c, ["name", "owner", "source", "steps"])
        }
        let recent = RecentFeedsList(baseUrl: base)
        var keptSinglesPage: SinglesPage?
        let names: ArtistNamesList
        switch c["list"] as? String ?? "artists" {
        case "artists": names = ArtistNamesList(baseUrl: base)
        case "releases": names = ArtistNamesList.releases(baseUrl: base)
        case "hosts": names = ArtistNamesList.hosts(baseUrl: base)
        default: fatalError("Unknown names list.")
        }
        let tracks = RecentTracksList(baseUrl: base)
        let live = LiveTabList(baseUrl: base)
        let feed = FeedPage(baseUrl: base)
        var browseOptions = nodeOptions(status: 0, body: Data())
        browseOptions.sort = c["sort"] as? Bool ?? true
        browseOptions.artistNewest = flag(c, "artist_newest")
        browseOptions.browseAgreedRoleOtherThan = flag(c, "browse_agreed_role_other_than")
        let browse: ArtistBrowseList
        switch c["group"] as? String ?? "artists" {
        case "artists":
            browse = ArtistBrowseList(baseUrl: base, options: browseOptions)
        case "backstage":
            browse = ArtistBrowseList.backstage(baseUrl: base, options: browseOptions)
        default:
            fatalError("Unknown browse group.")
        }
        for (index, step) in (c["steps"] as! [Object]).enumerated() {
            let event = step["event"] as! Object
            var actual: Object
            let expectedView = step["view"] as? Object
            let effects: [Object]
            if path.contains("feed-page") {
                effects = feed.update(event: feedEvent(event)).map(effect)
                let page = feed.view(language: "en")
                for expected in step["page_buttons"] as? [Object] ?? [] {
                    let language = text(expected, "language")
                    let view = feed.view(language: language)
                    let reason = expected["reason"] as? String
                    let button = pageButton(state: .release(state: .notInLibrary,
                        library: PageLibrary(inLibrary: false, canAdd: view.canAddRelease),
                        addReason: view.addReleaseReason, trackCount: 0), language: language)
                    precondition(view.addReleaseReason == reason && button.reason == reason
                        && button.hint == (expected["hint"] as? String)
                        && button.action == pageButtonActions[text(expected, "action")],
                        "feed page button: \(expected)")
                }
                var result = feedView(page)
                addRowLines(&result, step["expect"] as? Object ?? expectedView, page.rows.map(\.lines))
                if step["expect"] != nil || expectedView?["has_live_item"] != nil {
                    result["has_live_item"] = page.hasLiveItem
                }
                if (step["expect"] as? Object ?? expectedView)?["live_row"] != nil {
                    result["live_row"] = nullable(page.liveRow.map(feedLiveRow))
                }
                if let expected = step["expect"] as? Object {
                    result["explicit"] = explicitFeedView(page)
                    if expected["episodes"] != nil { result["episodes"] = nullable(page.episodes.map(arrangementJSON)) }
                    if expected["section_lists"] != nil { result["section_lists"] = page.works!.sections.map(sectionControls) }
                    if expected["artist_play"] != nil {
                        let releases = page.works!.listed.map { row in
                            ArtistRelease(releaseDate: row.newestItemAt, items: [headerItem([
                                "feed_guid": row.feedGuid, "track_guid": row.feedGuid, "title": row.title,
                                "audio_url": "https://audio.example/track.mp3",
                            ])])
                        }
                        result["artist_play"] = artistPlayItems(releases: releases).map(\.trackGuid)
                    }
                }
                actual = result
            } else if path.contains("node-options") {
                checkKeys(step, ["event", "effects", "view"])
                checkKeys(event, ["type", "status", "body", "body_text"])
                effects = []
                var result = nodeView(nodeOptions(status: UInt16(number(event, "status")), body: body(event)))
                result["url"] = nodeOptionsUrl(baseUrl: base)
                actual = result
            } else if path.contains("artist-browse") {
                checkKeys(step, ["event", "effects", "view", "needs"])
                effects = browse.update(event: browseEvent(event)).map(effect)
                let view = browse.view(language: "en")
                var result = browseView(view)
                addRowLines(&result, expectedView, view.rows.map(\.lines))
                actual = result
                if expectedView?["row_ids"] != nil {
                    actual.removeValue(forKey: "rows")
                    actual["row_ids"] = view.rows.map(\.id)
                }
                if expectedView?["layout"] != nil { actual["layout"] = phoneLayouts.first { $0.value == view.layout }!.key }
                if expectedView?["menu"] != nil { actual["menu"] = listMenuJSON(view.menu) }
                if expectedView?["explicit_unknown"] != nil { actual["explicit_unknown"] = view.explicitUnknown }
                if expectedView?["marks"] != nil { actual["marks"] = view.rows.map(\.isExplicit) }
            } else if path.contains("recent-tracks") {
                effects = tracks.update(event: tracksEvent(event)).map(effect)
                let view = tracks.view(language: "en")
                var result = tracksView(view)
                addRowLines(&result, expectedView, view.rows.map(\.lines))
                actual = result
            } else if path.contains("recent-feeds") {
                effects = recent.update(event: recentEvent(event)).map(effect)
                let language = step["language"] as? String ?? "en"
                let view = recent.view(language: language)
                checkSingles(step, recent, view, language, &keptSinglesPage)
                var result = recentView(view, expected: expectedView)
                addRowLines(&result, expectedView, view.rows.map(\.lines))
                actual = result
                if expectedView?["section_lists"] != nil { actual["section_lists"] = view.sections.map(sectionControls) }
                if expectedView?["marks"] != nil { actual["marks"] = view.rows.map(\.isExplicit) }
                if expectedView?["explicit_unknown"] != nil { actual["explicit_unknown"] = view.explicitUnknown }
            } else if path.contains("live-tab") {
                effects = live.update(event: liveEvent(event)).map(effect)
                actual = liveView(live.view(language: "en"))
            } else {
                effects = names.update(event: namesEvent(event)).map(effect)
                let view = names.view(language: "en")
                actual = namesView(view)
                if expectedView?["explicit_unknown"] != nil { actual["explicit_unknown"] = view.explicitUnknown }
                if expectedView?["marks"] != nil { actual["marks"] = view.rows.map(\.isExplicit) }
            }
            precondition(equal(effects, step["effects"]!), "\(path) \(text(c, "name")) step \(index): effects \(effects)")
            if let expected = step["expect"] as? Object { checkSubset(actual, expected) } else {
            var expected = step["view"] as! Object
            if path.contains("live-tab") { expected["filter"] = expected["filter"] ?? "off" }
            if path.contains("artist-browse"), let rows = expected["rows"] as? [Object] {
                expected["rows"] = rows.map { row in
                    var row = row
                    row["cover_image_urls"] = row["cover_image_urls"] ?? [String]()
                    return row
                }
            } else if path.contains("node-options") {
                var list = expected["list"] as! Object
                list["search_agreed_role_other_than"] = list["search_agreed_role_other_than"] ?? false
                expected["list"] = list
                expected["browse_agreed_role_other_than"] = expected["browse_agreed_role_other_than"] ?? false
            }
            precondition(equal(actual, expected), "\(path) \(text(c, "name")) step \(index): view \(actual)")
            }
            for check in (step["needs"] as? [Object]) ?? [] {
                let row = check["row"] as? String
                let actual: Bool
                if path.contains("artist-browse") {
                    checkKeys(check, ["edge", "row", "expected"])
                    switch text(check, "edge") {
                    case "start": actual = browse.needsEarlier(firstRow: row)
                    case "end": actual = browse.needsMore(lastRow: row)
                    default: fatalError("unknown edge")
                    }
                } else {
                    precondition(text(check, "edge") == "end")
                    actual = path.contains("recent-tracks") ? tracks.needsMore(lastRow: row) : recent.needsMore(lastRow: row)
                }
                precondition(actual == (check["expected"] as! Bool), "\(path) step \(index): needs \(check)")
            }
            count += 1
        }
    }
    print("Swift binding: \(cases.count) cases (\(count) steps) of \(path) pass.")
}

func liveEvent(_ value: Object) -> LiveTabEvent {
    let now = (value["now_ms"] as? NSNumber)?.uint64Value ?? 0
    let unix = (value["unix_secs"] as? NSNumber)?.int64Value ?? 0
    switch text(value, "type") {
    case "segment": return .segment(segment: liveSegment(text(value, "segment")), nowMs: now, unixSecs: unix)
    case "stations": return .stations(feedGuids: value["feed_guids"] as! [String])
    case "filter": return .filter(filter: (value["text"] as? String).map { ListFilter(showExplicit: flag(value, "show_explicit"), text: $0, fields: filterFields(value["capabilities"] as? Object ?? [:])) })
    case "open": return .open(feeds: value["feeds"] as! [String], nowMs: now, unixSecs: unix)
    case "follows": return .follows(feeds: value["feeds"] as! [String], nowMs: now, unixSecs: unix)
    case "response": return .response(request: number(value, "request"), status: UInt16(number(value, "status")),
        retryAfter: value["retry_after"] as? String, body: body(value), nowMs: now)
    case "network_failed": return .networkFailed(request: number(value, "request"))
    case "clock": return .clock(nowMs: now, unixSecs: unix)
    case "app_resumed": return .appResumed(nowMs: now, unixSecs: unix)
    case "app_paused": return .appPaused
    case "closed": return .closed
    default: fatalError("unknown event")
    }
}
func liveRow(_ row: LiveTabRow) -> Object {
    let section: String
    switch row.section {
    case .liveNow: section = "live_now"
    case .startingSoon: section = "starting_soon"
    case .recentlyLive: section = "recently_live"
    }
    return ["group": row.group == .music ? "music" : "podcast", "status": row.status, "added": row.added, "id": row.id, "section": section, "feed_guid": row.feedGuid, "title": row.title,
        "feed_title": nullable(row.feedTitle), "image_url": nullable(row.imageUrl),
        "scheduled_start": nullable(row.scheduledStart), "scheduled_end": nullable(row.scheduledEnd),
        "stream_url": nullable(row.streamUrl), "candidates": row.candidates.map(candidateJSON), "shows_live_dot": row.showsLiveDot, "can_play": row.canPlay,
        "live_values": row.liveValues.map { ["uri": $0.uri, "protocol": $0.protocol] as Object }]
}
func liveView(_ view: LiveTabView) -> Object {
    return ["segments": view.segments.map(liveSegmentText), "segment": liveSegmentText(view.segment), "music": catalogView(view.music), "podcasts": catalogView(view.podcasts), "filter": filterState(view.filter), "live_now": view.liveNow.map(liveRow), "starting_soon": view.startingSoon.map(liveRow),
        "recently_live": view.recentlyLive.map(liveRow),
        "state": state(view.state), "read_at_ms": nullable(view.readAtMs.map { Int64($0) })]
}

func filterState(_ value: FilterState) -> String {
    switch value {
    case .off: return "off"
    case .full: return "full"
    case .partial: return "partial"
    case .noRow: return "no_row"
    case .tooManyExclusions: return "too_many_exclusions"
    }
}
func filterRoute(_ key: String) -> ListRoute {
    switch key {
    case "feeds/recent": return .feedsRecent
    case "feeds/by-name": return .feedsByName
    case "feeds/playlist-publishers": return .playlistPublishers
    case "artist-names": return .artistNames
    case "live-items": return .liveItems
    case "recent-tracks": return .recentTracks
    default: fatalError("route")
    }
}
let filterPath = CommandLine.arguments.last!
let filterFile = try JSONSerialization.jsonObject(with: Data(contentsOf: URL(fileURLWithPath: filterPath))) as! Object
func filterFields(_ value: Object) -> FilterFields {
    nodeOptions(status: 200, body: try! JSONSerialization.data(withJSONObject: value)).filterFields
}
let fields = filterFields(filterFile["capabilities"] as! Object)
for item in filterFile["param_cases"] as! [Object] {
    let supported = (item["capabilities"] as? Object).map(filterFields) ?? fields
    let result = listFilterParams(filter: ListFilter(showExplicit: flag(item, "show_explicit"), text: text(item, "text"), fields: supported),
        route: filterRoute(text(item, "route")), medium: item["medium"] as? String, language: "en")
    precondition(filterState(result.state) == text(item, "state"), "filter state: \(item)")
    precondition(result.params.map { [$0.name, $0.value] } == item["params"] as! [[String]], "filter params: \(item)")
    let missing: [String]
    if case .partial(let tokens, let note) = result.state {
        missing = tokens
        precondition(note.hasPrefix("This list does not apply ") && note.hasSuffix(" of the saved filter"))
    } else { missing = [] }
    precondition(missing == item["missing"] as! [String])
}
let staleBody = Data("{\"data\":[],\"pagination\":{\"has_more\":false,\"cursor\":null}}".utf8)
for item in filterFile["list_cases"] as! [Object] {
    let recent = RecentFeedsList(baseUrl: "https://node.example")
    let names = text(item, "list") == "release_names"
        ? ArtistNamesList.releases(baseUrl: "https://node.example")
        : ArtistNamesList(baseUrl: "https://node.example")
    let browse = ArtistBrowseList.backstage(baseUrl: "https://node.example", options: nodeOptions(status: 0, body: Data()))
    let tracks = RecentTracksList(baseUrl: "https://node.example")
    let live = LiveTabList(baseUrl: "https://node.example")
    _ = live.update(event:.segment(segment:.myStations,nowMs:0,unixSecs:0))
    let search = SearchList(baseUrl: "https://node.example", options: SearchListOptions(
        plan: SearchPlanOptions(sendExclusionsOnly: false, searchMedium: false, searchRoleFilter: false), playlistLinks: false,
        podcasts: flag(item, "podcasts")))
    let supported = (item["capabilities"] as? Object).map(filterFields) ?? fields
    for step in item["steps"] as! [Object] {
        let event = step["event"] as! Object
        let kind = text(event, "type")
        let filter = ListFilter(showExplicit: flag(event, "show_explicit"), text: event["text"] as? String ?? "", fields: supported)
        let request = (event["request"] as? NSNumber)?.uint64Value ?? 0
        let responseBody = event["body"].map { try! JSONSerialization.data(withJSONObject: $0) } ?? staleBody
        let status: UInt16 = kind == "stale" ? 429 : 200
        let expectedRows = (step["rows"] as! NSNumber).intValue
        let effects: [ListEffect]
        let applied: FilterState
        func checkExplicit(_ unknown: Bool, _ marks: [Bool]) {
            if let expected = step["explicit_unknown"] as? Bool { precondition(unknown == expected, "\(step)") }
            if let expected = step["marks"] as? [Bool] { precondition(marks == expected, "\(step)") }
        }
        switch text(item, "list") {
        case "recent":
            let event: RecentFeedsEvent = kind == "load_more" ? .loadMore : kind == "open" ? .open(query: RecentFeedsQuery(artistKey: nil, medium: event["medium"] as? String, limit: nil))
                : kind == "filter" ? .filter(filter: filter) : .response(request: request, status: status, retryAfter: nil, body: responseBody, nowMs: 0)
            effects = recent.update(event: event)
            let view = recent.view(language: "en")
            precondition(view.rows.count == expectedRows)
            checkExplicit(view.explicitUnknown, view.rows.map(\.isExplicit))
            applied = view.filter
        case "names", "release_names":
            let event: ArtistNamesEvent = kind == "open" ? .open(prefix: "rain") : kind == "filter" ? .filter(filter: filter)
                : .response(request: request, status: status, retryAfter: nil, body: responseBody, nowMs: 0)
            effects = names.update(event: event)
            let view = names.view(language: "en")
            precondition(view.rows.count == expectedRows)
            checkExplicit(view.explicitUnknown, view.rows.map(\.isExplicit))
            applied = view.filter
        case "live":
            let event: LiveTabEvent = kind == "open" ? .open(feeds: ["feed"], nowMs: 0, unixSecs: 0)
                : kind == "filter" ? .filter(filter: filter) : .response(request: request, status: status, retryAfter: nil, body: responseBody, nowMs: 0)
            effects = live.update(event: event)
            let view = live.view(language: "en")
            let rows = view.liveNow + view.startingSoon + view.recentlyLive
            precondition(rows.count == expectedRows)
            checkExplicit(view.explicitUnknown, rows.map(\.isExplicit))
            applied = view.filter
        case "browse":
            let event: ArtistBrowseEvent = kind == "open" ? .open : kind == "load_more" ? .loadMore
                : kind == "filter" ? .filter(filter: filter) : .response(request: request, status: status, retryAfter: nil, body: responseBody, nowMs: 0)
            effects = browse.update(event: event)
            let view = browse.view(language: "en")
            precondition(view.rows.count == expectedRows)
            checkExplicit(view.explicitUnknown, view.rows.map(\.isExplicit))
            applied = view.filter
        case "tracks":
            let event: RecentTracksEvent = kind == "open" ? .open : kind == "load_more" ? .loadMore
                : kind == "filter" ? .filter(filter: filter) : .response(request: request, status: status, retryAfter: nil, body: responseBody, nowMs: 0)
            effects = tracks.update(event: event)
            let view = tracks.view(language: "en")
            precondition(view.rows.count == expectedRows)
            checkExplicit(view.explicitUnknown, view.rows.map(\.isExplicit))
            applied = view.filter
        default:
            let event: SearchListEvent = kind == "open" ? .open(text: event["text"] as? String ?? (text(item, "list") == "search_empty" ? "" : "rain"))
                : kind == "filter" ? .filter(filter: filter) : .response(request: request, status: status, retryAfter: nil, body: responseBody, nowMs: 0)
            effects = search.update(event: event)
            let view = search.view(language: "en")
            precondition(view.scopes.reduce(0) { $0 + $1.rows.count } == expectedRows)
            let rows = view.scopes.flatMap(\.rows) + view.publishers + view.all.releases
                + view.all.tracks + view.all.publishers + (view.all.podcasts ?? [])
            checkExplicit(view.explicitUnknown, rows.map(\.isExplicit))
            if let expected = step["search_unknown"] as? [Bool] {
                precondition(view.scopes.map(\.explicitUnknown) + [view.all.explicitUnknown] == expected)
            }
            if let states = step["scope_filters"] as? [String] {
                precondition(view.scopes.map { filterState($0.filter) } == states)
            }
            if filterState(view.filter) == "no_row" || filterState(view.filter) == "too_many_exclusions" {
                precondition(view.scopes.allSatisfy { $0.state == .idle })
            }
            applied = view.filter
        }
        let sent: [Object] = effects.map {
            switch $0 {
            case .send(let request, let url, let body):
                precondition(body == nil)
                return ["request": Int64(request), "url": url]
            case .wakeAt(let at): return ["wake": Int64(at)]
            }
        }
        precondition(equal(sent, step["sends"]!), "saved filter effects: \(sent)")
        precondition(filterState(applied) == text(step, "state"), "saved filter state: \(step)")
    }
}
print("Swift binding: list-filter-cases.json passes.")


func pageKind(_ name: String) -> PageKind {
    switch name {
    case "artist": return .artist
    case "release": return .release
    case "public_playlist": return .publicPlaylist
    case "curator": return .curator
    case "personal_playlist": return .personalPlaylist
    default: fatalError("unknown page kind")
    }
}
func pageKindText(_ kind: PageKind) -> String {
    switch kind {
    case .artist: return "artist"
    case .release: return "release"
    case .publicPlaylist: return "public_playlist"
    case .curator: return "curator"
    case .personalPlaylist: return "personal_playlist"
    }
}
func actionsJSON(_ actions: PageActions) -> Object {
    let play: String
    switch actions.play {
    case .none: play = "none"
    case .notAvailable: play = "not_available"
    case .available: play = "available"
    }
    let right = actions.right.map { $0 == .library ? "library" : "follow" }
    let menu = actions.menu.map { item -> String in
        switch item {
        case .playNext: return "play_next"
        case .addToQueue: return "add_to_queue"
        case .addToLibrary: return "add_to_library"
        case .download: return "download"
        case .stopDownloads: return "stop_downloads"
        case .removeDownloads: return "remove_downloads"
        case .addToPlaylist: return "add_to_playlist"
        case .follow: return "follow"
        case .autoBoost: return "auto_boost"
        case .supportLinks: return "support_links"
        case .select: return "select"
        case .reverseOrder: return "reverse_order"
        case .share: return "share"
        case .removeFromLibrary: return "remove_from_library"
        case .report: return "report"
        case .deletePlaylist: return "delete_playlist"
        }
    }
    return [
        "play":play, "right":nullable(right), "menu":menu,
        "download_word":nullable(actions.downloadWord),
        "remove_downloads_word":nullable(actions.removeDownloadsWord)
    ]
}
func pageDownloadState(_ value: Any) -> LibraryItemState? {
    if value is NSNull { return nil }
    let state = value as! Object
    switch text(state, "type") {
    case "not_in_library": return .notInLibrary
    case "in_library": return .inLibrary
    case "queued": return .queued
    case "downloading": return .downloading(fraction: state["fraction"] as! Double)
    case "partly": return .partly(downloaded: UInt32(number(state, "downloaded")), of: UInt32(number(state, "of")))
    case "downloaded": return .downloaded
    case "failed": return .failed
    default: fatalError("Unknown download state.")
    }
}
func runPageActions(_ path: String) throws {
    let file = try JSONSerialization.jsonObject(with: Data(contentsOf: URL(fileURLWithPath: path))) as! Object
    let cases = file["cases"] as! [Object]
    for c in cases {
        for key in ["owner", "source"] { precondition(!text(c, key).isEmpty) }
        let downloads = (c["downloads"] as? Object).map { downloads in
            PageDownloads(complete: flag(downloads, "complete"), states: (downloads["states"] as! [Any]).map { value in
                let track = value as? Object
                let block: PlayBlock? = track?["play_block"] as? String == "explicit_setting" ? .explicitSetting : nil
                return PageTrackDownload(state: pageDownloadState(track?["state"] ?? value), playBlock: block)
            })
        }
        let actual = pageActions(kind: pageKind(text(c, "kind")), group: c["group"] as? String == "podcast" ? .podcast : .music, canPlay: flag(c, "can_play"), hasFunding: flag(c, "has_funding"),
            hasInformation: c["has_information"] as? Bool ?? false,
            trackCount: UInt32(number(c, "track_count")), completeTracks: c["complete_tracks"] as? Bool ?? true, downloads: downloads,
            library: (c["library"] as? Object).map(pageLibrary),
            privateFeed: flag(c, "private_feed"), language: c["language"] as? String ?? "en")
        let expected = Object(uniqueKeysWithValues: ["play", "right", "menu", "download_word", "remove_downloads_word"].map { ($0, c[$0]!) })
        precondition(actual.information == (c["information"] as? Bool ?? false), "Information button: \(c)")
        precondition(actual.stopDownloadsWord == (c["stop_downloads_word"] as? String), "Stop downloads word: \(c)")
        precondition(equal(actionsJSON(actual), expected), "page actions: \(c)")
    }
    let buttonCases = file["page_button_cases"] as! [Object]
    for c in buttonCases {
        let input = c["state"] as! Object
        let state: PageButtonState = switch text(input, "type") {
        case "release": .release(state: pageDownloadState(input["state"]!)!,
            library: pageLibrary(input["library"] as! Object),
            addReason: input["add_reason"] as? String, trackCount: UInt32(number(input, "track_count")))
        case "follow": .follow(following: input["following"] as! Bool)
        default: fatalError("Unknown page button state.")
        }
        let actual = pageButton(state: state, language: text(c, "language"))
        let hint = c["hint"] is NSNull ? nil : text(c, "hint")
        precondition(actual.action == pageButtonActions[text(c, "action")]! && actual.hint == hint
                     && actual.reason == (c["reason"] as? String),
                     "page button: \(c)")
    }
    for c in file["follow_word_cases"] as! [Object] {
        precondition(pageFollowWord(following: flag(c, "following"), language: "en") == text(c, "word"), "follow word: \(c)")
    }
    // A show and an episode open in the group podcast (musicindex ADR 0149 R-PODSEARCH-1 item 5).
    precondition(rowTargetPageOpen(target: .show(feedGuid: "s", title: "Show"))
        == .open(kind: .release, feedGuid: "s", trackGuid: nil, group: .podcast))
    precondition(rowTargetPageOpen(target: .episode(feedGuid: "s", trackGuid: "e", title: "Episode"))
        == .open(kind: .release, feedGuid: "s", trackGuid: "e", group: .podcast))
    precondition(rowTargetPageOpen(target: .release(feedGuid: "r", title: "Album"))
        == .open(kind: .release, feedGuid: "r", trackGuid: nil, group: .music))
    precondition(rowTargetPageOpen(target: .search(query: "Band")) == nil)
    let reverseCases = file["reverse_cases"] as! [Object]
    precondition(!reverseCases.isEmpty)
    for c in reverseCases {
        for key in ["owner", "source"] { precondition(!text(c, key).isEmpty) }
        let kind = pageKind(text(c, "kind")), count = UInt32(number(c, "track_count")), reversed = flag(c, "reversed")
        let order: [Any] = pageTrackOrder(kind: kind, trackCount: count, reversed: reversed).map { Int64($0) }
        let item: Any = pageReverseItem(kind: kind, trackCount: count, reversed: reversed, language: "en").map {
            ["title": $0.title, "accessible_name": $0.accessibleName, "is_on": $0.isOn] as Object
        } ?? null
        precondition(canMoveRows(kind: kind, reversed: reversed) == flag(c, "can_move"), "page move: \(c)")
        precondition(pageHasReverse(kind: kind, trackCount: count) == !(c["item"] is NSNull), "page reverse: \(c)")
        precondition(equal(["order": order, "item": item] as Object, ["order": c["order"]!, "item": c["item"]!]), "page reverse: \(c)")
    }
    print("Swift binding: \(cases.count) page action cases, \(buttonCases.count) page button cases and \(reverseCases.count) reverse cases pass.")
}
func feedEvent(_ value: Object) -> FeedPageEvent {
    let unixSecs = (value["unix_secs"] as? NSNumber)?.int64Value ?? 0
    switch text(value, "type") {
    case "lists": return .lists(selections: listSelections(value))
    case "explicit_items":
        return .explicitItems(show: flag(value, "show"), saved: SavedItems(
            feedGuids: value["feed_guids"] as! [String], tracks: value["tracks"] as! [String: [String]]))
    case "node_options": return .nodeOptions(options: nodeOptions(status: 200, body: body(value)))
    case "open":
        // An open case with no group key is in the group music.
        return .open(kind: feedKind(text(value, "kind")), feedGuid: text(value, "feed_guid"), trackGuid: value["track_guid"] as? String,
            group: value["group"] as? String == "podcast" ? .podcast : .music)
    case "response": return .response(request: number(value, "request"), status: UInt16(number(value, "status")),
        retryAfter: value["retry_after"] as? String, body: body(value), nowMs: number(value, "now_ms"), unixSecs: unixSecs)
    case "network_failed": return .networkFailed(request: number(value, "request"))
    case "clock": return .clock(nowMs: number(value, "now_ms"), unixSecs: unixSecs)
    case "app_resumed": return .appResumed(nowMs: number(value, "now_ms"), unixSecs: unixSecs)
    case "app_paused": return .appPaused
    case "closed": return .closed
    default: fatalError("unknown feed event")
    }
}
func feedLiveRow(_ row: FeedLiveRow) -> Object {
    let playItem = row.playItem.map { item -> Object in
        var result = liveRow(item)
        result["versions"] = item.versions.map(candidateJSON)
        result["is_explicit"] = item.isExplicit
        return result
    }
    return ["state": stationRowState(row.state), "live_item_guid": row.liveItemGuid,
        "title": row.title, "candidates": row.candidates.map(candidateJSON),
        "play_item": nullable(playItem)]
}
func feedKind(_ name: String) -> FeedPageKind {
    switch name {
    case "release": return .release
    case "public_playlist": return .publicPlaylist
    case "artist": return .artistPublisher
    case "curator": return .curator
    default: fatalError("unknown feed page kind")
    }
}
func feedKindText(_ kind: FeedPageKind) -> String {
    switch kind {
    case .release: return "release"
    case .publicPlaylist: return "public_playlist"
    case .artistPublisher: return "artist"
    case .curator: return "curator"
    }
}
func linkStateText(_ state: LinkState) -> String {
    switch state {
    case .confirmed: return "confirmed"
    case .roleFromRelease: return "role_from_release"
    case .claim: return "claim"
    case .name: return "name"
    }
}
func workJSON(_ w: PageWork) -> Object {
    ["feed_guid":w.feedGuid, "title":w.title, "title_is_fallback":w.titleIsFallback, "image_url":nullable(w.imageUrl),
     "kind":nullable(w.kind.map { "\($0)" }),
     "newest_item_at":nullable(w.newestItemAt), "state":linkStateText(w.state),
     "line":nullable(w.line.map(rowLineJSON)), "target":feedTarget(w.target)]
}
func feedTarget(_ value: SearchListRowTarget) -> Object {
    switch value {
    case .release(let feedGuid, let title): return ["kind":"release", "feed_guid":feedGuid, "title":title]
    case .show(let feedGuid, let title): return ["kind":"show", "feed_guid":feedGuid, "title":title]
    case .track(let feedGuid, let trackGuid, let title):
        return ["kind":"track", "feed_guid":feedGuid, "track_guid":trackGuid, "title":title]
    case .episode(let feedGuid, let trackGuid, let title):
        return ["kind":"episode", "feed_guid":feedGuid, "track_guid":trackGuid, "title":title]
    case .playlist(let feedGuid, let title): return ["kind":"playlist", "feed_guid":feedGuid, "title":title]
    case .artistPublisher(let feedGuid, let name): return ["kind":"artist_publisher", "feed_guid":feedGuid, "name":name]
    case .artistName(let artistKey, let name): return ["kind":"artist_name", "artist_key":artistKey, "name":name]
    case .curator(let feedGuid, let name): return ["kind":"curator", "feed_guid":feedGuid, "name":name]
    case .search(let query): return ["kind":"search", "query":query]
    }
}
func pageLibrary(_ input: Object) -> PageLibrary {
    PageLibrary(inLibrary: flag(input, "in_library"), canAdd: flag(input, "can_add"))
}

func feedView(_ view: FeedPageView) -> Object {
    let header: Any = view.header.map { h -> Object in [
        "kind":pageKindText(h.kind), "title":h.title, "type_word":nullable(h.typeWord), "image_url":nullable(h.imageUrl),
        "subtitle":h.subtitle.map { s -> Object in ["text":s.text, "is_fallback":s.isFallback, "link":s.link.map(feedTarget) ?? null, "state":s.state.map(linkStateText) ?? null] } ?? null,
        "funding_links":h.fundingLinks.map { ["url":$0.url, "label":nullable($0.label), "shown_text":$0.shownText] as Object },
        "actions":actionsJSON(h.actions), "metadata_line":nullable(h.metadataLine.map(lineJSON)), "description":nullable(h.description),
    ] } ?? null
    let rows: [Object] = view.rows.map { r in [
        "id":Int64(r.id), "title":r.title, "title_is_fallback":r.titleIsFallback, "artist":nullable(r.artist),
        "image_url":nullable(r.imageUrl), "pending":r.pending,
        "queue_index":nullable(r.queueIndex.map(Int64.init)), "item":r.item.map { i -> Object in [
            "feed_guid":i.feedGuid, "track_guid":i.trackGuid, "title":i.title, "artist":nullable(i.artist),
            "duration_secs":nullable(i.durationSecs), "image_url":nullable(i.imageUrl), "audio_url":i.audioUrl, "candidates":i.candidates.map(candidateJSON),
        ] } ?? null,
    ] }
    return ["kind":nullable(view.kind.map(feedKindText)),
        "works":view.works.map { ["listed":$0.listed.map(workJSON), "claims":$0.claims.map(workJSON), "sections":$0.sections.map(sectionJSON)] as Object } ?? null,
        "state":state(view.state), "header":header, "release":view.release.map(releaseJSON) ?? null, "rows":rows, "can_play":view.canPlay,
        "can_add_release":view.canAddRelease, "footer":view.footer.map { ["date":nullable($0.date), "total":$0.total] as Object } ?? null]
}

func explicitFeedView(_ view: FeedPageView) -> Object {
    var added: Any = null
    if let release = view.release {
        do {
            if case .release(let saved) = try libraryAddItems(
                target: .releaseFeed(feedGuid: release.feedGuid, group: view.group), page: view
            ) {
                added = ["tracks": saved.tracks.map { [$0.trackGuid, $0.isExplicit] as [Any] }]
            }
        } catch LibraryAddError.HiddenTracks {
            added = ["error": "hidden_tracks"]
        } catch {}
    }
    return [
        "withheld": view.isWithheld,
        "note": nullable(view.explicitNote),
        "unknown": view.explicitUnknown,
        "hidden_count": Int64(view.hiddenCount),
        "header_mark": nullable(view.header?.isExplicit),
        "release_mark": nullable(view.release?.isExplicit),
        "has_information": view.header?.information != nil,
        "row_marks": view.rows.map(\.isExplicit),
        "release_add": added,
        "row_blocks": view.rows.map { nullable($0.playBlock == .explicitSetting ? "explicit_setting" : nil) },
        "queue_at_rows": view.rows.map { nullable(pageQueue(rows: view.rows, rowId: $0.id)?.start) },
        "item_marks": view.rows.compactMap { $0.item?.isExplicit },
        "queue": nullable(pageQueue(rows: view.rows, rowId: nil)?.items.map(\.trackGuid)),
    ]
}

func releaseJSON(_ r: FeedPageRelease) -> Object {
    [
        "feed_guid":r.feedGuid,
        "title":r.title,
        "release_date":nullable(r.releaseDate),
        "image_url":nullable(r.imageUrl),
        "release_kind":nullable(r.releaseKind),
        "track_count":Int64(r.trackCount),
        "type_word":nullable(r.typeWord),
        "release_artist":nullable(r.releaseArtist),
        "release_artist_source":nullable(r.releaseArtistSource),
        "publishers":r.publishers.map { p -> Object in [
            "feed_guid":p.feedGuid,
            "remote_feed_title":nullable(p.remoteFeedTitle),
            "remote_release_artist":nullable(p.remoteReleaseArtist),
            "remote_release_artist_source":nullable(p.remoteReleaseArtistSource),
            "two_way_validated":p.twoWayValidated,
            "role_agreement":nullable(p.roleAgreement),
            "publisher_rel":nullable(p.publisherRel),
            "music_rel":nullable(p.musicRel)
        ] },
    ]
}
func publisherInput(_ p: Object) -> ReleasePublisherLink {
    ReleasePublisherLink(
        feedGuid: text(p, "feed_guid"),
        remoteFeedTitle: p["remote_feed_title"] as? String,
        remoteReleaseArtist: p["remote_release_artist"] as? String,
        remoteReleaseArtistSource: p["remote_release_artist_source"] as? String,
        twoWayValidated: flag(p, "two_way_validated"),
        roleAgreement: p["role_agreement"] as? String,
        publisherRel: p["publisher_rel"] as? String,
        musicRel: p["music_rel"] as? String
    )
}
func runLibraryTracks(_ path: String) throws {
    let file = try JSONSerialization.jsonObject(with: Data(contentsOf: URL(fileURLWithPath: path))) as! Object
    let cases = file["cases"] as! [Object]
    for c in cases {
        for key in ["owner", "source"] { precondition(!text(c, key).isEmpty) }
        let i = c["item"] as! Object
        let r = c["release"] as! Object
        let item = FeedPageItem(
            isExplicit: false,
            group: .music,
            feedGuid: text(i, "feed_guid"),
            trackGuid: text(i, "track_guid"),
            title: text(i, "title"),
            artist: i["artist"] as? String,
            imageUrl: i["image_url"] as? String,
            audioUrl: text(i, "audio_url"),
            candidates: readCandidates(i, url: text(i, "audio_url")), versions: [],
            durationSecs: (i["duration_secs"] as? NSNumber)?.int64Value
        )
        let release = FeedPageRelease(
            isExplicit: false,
            feedGuid: text(r, "feed_guid"),
            title: text(r, "title"),
            releaseDate: (r["release_date"] as? NSNumber)?.int64Value,
            imageUrl: r["image_url"] as? String,
            releaseKind: r["release_kind"] as? String,
            trackCount: number(r, "track_count"),
            typeWord: r["type_word"] as? String,
            releaseArtist: r["release_artist"] as? String,
            releaseArtistSource: r["release_artist_source"] as? String,
            publishers: (r["publishers"] as! [Object]).map(publisherInput)
        )
        let result = feedPageLibraryTrack(item: item, release: release)
        let actual: Object = [
            "feed_guid":result.feedGuid,
            "track_guid":result.trackGuid,
            "title":result.title,
            "artist":nullable(result.artist),
            "image_url":nullable(result.imageUrl),
            "audio_url":result.audioUrl,
            "candidates":result.candidates.map(candidateJSON),
            "duration_secs":nullable(result.durationSecs)
        ]
        precondition(equal(actual, c["expected"]!), "Library track: \(c)")
    }
    print("Swift binding: \(cases.count) Library track cases pass.")
}

// Rainbrook ADR 0050 items 22, 23, 26, 27 and 29.
func runRailCases(_ path: String) throws {
    let file = try JSONSerialization.jsonObject(with: Data(contentsOf: URL(fileURLWithPath: path))) as! Object
    for key in ["letters", "at", "marked", "step"] {
        let cases = file[key] as! [Object]
        precondition(!cases.isEmpty)
        for c in cases {
            let reverse = flag(c, "reverse")
            let actual: Any
            switch key {
            case "letters": actual = railLetters(positions: UInt32(number(c, "positions")), reverse: reverse)
            case "at":
                let fraction: Double
                switch c["fraction"] as? String {
                case "nan": fraction = .nan
                case "infinity": fraction = .infinity
                case "-infinity": fraction = -.infinity
                default:
                    // NSDecimalNumber.doubleValue can change the f64 value at a letter boundary.
                    fraction = Double((c["fraction"] as! NSNumber).stringValue)!
                }
                actual = railLetterAt(fraction: fraction, reverse: reverse)
            case "marked": actual = nullable(railMarkedLetter(letter: text(c, "letter"), positions: UInt32(number(c, "positions")), reverse: reverse))
            default: actual = railLetterStep(letter: text(c, "letter"), offset: (c["offset"] as! NSNumber).int32Value, reverse: reverse)
            }
            precondition(equal(actual, c["expected"]!), "\(text(c, "owner")): \(text(c, "name"))")
        }
    }
    print("Swift binding: letter-rail-cases.json passes.")
}

func undoPillTime(_ value: Object) -> UndoPillTime {
    switch text(value, "type") {
    case "usual": return .usual
    case "at_least": return .atLeast(ms: number(value, "ms"))
    case "until_next_action": return .untilNextAction
    default: fatalError("Unknown pill time")
    }
}

// musicindex ADR 0174 R-NOTICE-2 and R-NOTICE-4.
func pillEvent(_ value: Object) -> PillEvent {
    switch text(value, "type") {
    case "removed":
        let removal = value["removal"] as! Object
        let items: [String: RemovedItem] = ["track": .track, "release": .release, "artist": .artist,
            "download": .download, "playlist": .playlist, "station": .station, "all_downloads": .allDownloads, "heard": .heard]
        return .removed(undo: number(value, "undo"),
            removal: Removal(item: items[text(removal, "item")]!, title: text(removal, "title"),
                             count: UInt32(number(removal, "count"))),
            time: undoPillTime(value["time"] as! Object), nowMs: number(value, "now_ms"))
    case "added":
        let addition = value["addition"] as! Object
        let target = addition["to"] as! Object
        let to: AddedTo
        switch text(target, "type") {
        case "library_tracks": to = .libraryTracks
        case "library_releases": to = .libraryReleases
        case "downloads": to = .downloads
        case "playlist": to = .playlist(title: text(target, "title"))
        case "up_next": to = .upNext(place: text(target, "place") == "next" ? .next : .end)
        case "up_next_album": to = .upNextAlbum(title: text(target, "title"))
        default: fatalError("Unknown addition destination")
        }
        return .added(undo: number(value, "undo"),
            addition: Addition(to: to, selected: UInt32(number(addition, "selected")),
                               added: UInt32(number(addition, "added"))),
            time: undoPillTime(value["time"] as! Object), nowMs: number(value, "now_ms"))
    case "clock": return .clock(nowMs: number(value, "now_ms"))
    case "action": return .action
    case "undo": return .undo(undo: number(value, "undo"), nowMs: number(value, "now_ms"))
    case "background": return .background
    default: fatalError("unknown pill event")
    }
}
func runPillCases(_ path: String) throws {
    let file = try JSONSerialization.jsonObject(with: Data(contentsOf: URL(fileURLWithPath: path))) as! Object
    let cases = file["cases"] as! [Object]
    precondition(!cases.isEmpty)
    for c in cases {
        for key in ["name", "owner", "source"] { precondition(!text(c, key).isEmpty) }
        let language = c["language"] as? String ?? "en"
        let model = PillModel()
        precondition(model.view(language: language).pill == nil && model.view(language: language).undo == nil)
        let steps = c["steps"] as! [Object]
        precondition(!steps.isEmpty)
        for (index, step) in steps.enumerated() {
            let result: [Object] = model.update(event: pillEvent(step["event"] as! Object)).map { effect in
                switch effect {
                case .putBack(let undo): return ["type": "put_back", "undo": undo]
                case .discard(let undo): return ["type": "discard", "undo": undo]
                case .keepAddition(let undo): return ["type": "keep_addition", "undo": undo]
                }
            }
            let view = model.view(language: language)
            let shown = view.pill.map { pill in [
                "number": pill.number, "text": pill.text, "undo": nullable(pill.undo),
                "undo_word": nullable(pill.undoWord), "ends_at_ms": nullable(pill.endsAtMs),
            ] as Object }
            let actual: Object = ["result": result, "view": ["pill": nullable(shown), "undo": nullable(view.undo)]]
            let expected: Object = ["result": step["result"]!, "view": step["view"]!]
            // JSON keeps the full UInt64 range for the saturation case.
            let actualData = try JSONSerialization.data(withJSONObject: actual, options: [.sortedKeys])
            let expectedData = try JSONSerialization.data(withJSONObject: expected, options: [.sortedKeys])
            precondition(actualData == expectedData, "\(text(c, "name")) step \(index): \(actual) differs from \(expected)")
        }
    }
    print("Swift binding: \(cases.count) pill cases pass.")
}

func runStartTimeCases(_ path: String) throws {
    let file = try JSONSerialization.jsonObject(with: Data(contentsOf: URL(fileURLWithPath: path))) as! Object
    let cases = file["cases"] as! [Object]
    precondition(!cases.isEmpty)
    for c in cases {
        let language = text(c, "language")
        let label = c["text"] as? String
        if label == "stream" || label == "live_now" {
            let actual = label == "live_now" ? stationLiveNowText(language: language) : stationStreamText(language: language)
            precondition(actual == text(c, "expected"), "\(text(c, "name")): \(actual)")
            continue
        }
        let input = c["start"] as! Object
        let start = StartTime(
            startUnix: (input["start_unix"] as! NSNumber).int64Value,
            nowUnix: (input["now_unix"] as! NSNumber).int64Value,
            startOffsetSeconds: (input["start_offset_seconds"] as! NSNumber).int32Value,
            nowOffsetSeconds: (input["now_offset_seconds"] as! NSNumber).int32Value,
            clock: text(input, "clock"), date: text(input, "date"))
        let actual = c["text"] as? String == "next"
            ? stationNextText(start: start, language: language)
            : startTimeText(start: start, language: language)
        precondition(actual == text(c, "expected"), "\(text(c, "name")): \(actual)")
    }
    print("Swift binding: \(cases.count) start time cases pass.")
}

func liveSegment(_ text: String) -> LiveSegment {
    switch text { case "my_stations": return .myStations; case "music": return .music; case "podcasts": return .podcasts; default: fatalError("segment") }
}
func liveSegmentText(_ value: LiveSegment) -> String {
    switch value { case .myStations: return "my_stations"; case .music: return "music"; case .podcasts: return "podcasts" }
}
func catalogView(_ view: LiveSegmentView) -> Object {
    let missing: [String]
    if case .partial(let tokens, _) = view.filter { missing = tokens } else { missing = [] }
    var result: Object = ["filter":filterState(view.filter), "missing":missing, "live_now":view.liveNow.map(liveRow), "starting_soon":view.startingSoon.map(liveRow), "state":state(view.state), "read_at_ms":nullable(view.readAtMs.map { Int64($0) })]
    // A view with no note leaves out the key.
    if let note = view.note { result["note"] = note }
    return result
}
func checkSubset(_ actual: Any, _ expected: Any, _ context: String = "case") {
    if let object = expected as? Object {
        guard let result = actual as? Object else { fatalError("\(context): expected object, got \(actual)") }
        for (key, value) in object { guard let item = result[key] else { fatalError("\(context): missing \(key)") }; checkSubset(item, value, context + "." + key) }
    } else if let array = expected as? [Any] {
        guard let result = actual as? [Any], result.count == array.count else { fatalError("\(context): array \(actual)") }
        for (i, value) in array.enumerated() { checkSubset(result[i], value, "\(context)[\(i)]") }
    } else { precondition(equal(actual, expected), "\(context): \(actual) != \(expected)") }
}
func stationState(_ state: StationState) -> Object {
    switch state {
    case .unread: return ["type":"unread"]
    case .loading: return ["type":"loading"]
    case .offAir: return ["type":"off_air"]
    case .failed(let text, let failure): return ["type":"failed","text":text,"failure":failure == .transport ? "transport" : "answer"]
    case .ready(let guid, let status): return ["type":"ready","live_item_guid":nullable(guid),"status":status]
    }
}
func stationValues(_ values: [LiveValueTag]) -> [Object] { values.map { ["uri":$0.uri,"protocol":$0.protocol] } }
func stationRowState(_ state: StationRowState?) -> Any {
    guard let state else { return NSNull() }
    switch state {
    case .liveNow: return ["type": "live_now"]
    case .next(let startUnix): return ["type": "next", "start_unix": startUnix]
    case .stream: return ["type": "stream"]
    case .offAir: return ["type": "off_air"]
    }
}
func stationView(_ view: StationListView) -> Object {
    let rows: [Object] = view.rows.map { row in
        let kind: Object
        switch row.kind {
        case .typed: kind = ["type":"typed"]
        case .feed(let group, let guid): kind = ["type":"feed","group":group == .music ? "music" : "podcast","feed_guid":guid]
        }
        return ["id":row.id,"kind":kind,"name":row.name,"image_url":nullable(row.imageUrl),"state":stationState(row.state),"row_state":stationRowState(row.rowState),"live_item_guid":nullable(row.liveItemGuid),"candidates":row.candidates.map(candidateJSON),"versions":row.versions.map(candidateJSON),"live_values":stationValues(row.liveValues),"stream":nullable(row.stream),"alternate_stream":nullable(row.alternateStream),"track_info":nullable(row.trackInfo),"can_play":row.canPlay,"shows_live_dot":row.showsLiveDot]
    }
    return ["rows":rows,"selected":nullable(view.selected),"feed_guids":view.feedGuids,"is_full":view.isFull]
}
func storedStation(_ station: Station) -> Object {
    var result: Object = ["id":station.id]
    switch station.source {
    case .feed(let guid, let group, let live, let title, let image):
        result["kind"]="feed"; result["feedGuid"]=guid; result["group"]=group == .music ? "music" : "podcast"; result["liveItemGuid"]=live; result["title"]=title
        if let image { result["imageUrl"]=image }
    case .typed(let name, let stream, let alternate, let selectedStream, let selectedBandwidth, let track):
        result["name"]=name; result["stream"]=stream
        if let alternate { result["alternateStream"]=alternate }; if let track { result["trackInfo"]=track }
        if let selectedBandwidth { result["selectedBandwidth"] = selectedBandwidth }
        if let selectedStream { result["selectedStream"] = selectedStream == .stream ? "stream" : "alternate" }
    }
    return result
}
func stationResult(_ result: StationResult) -> Object {
    let deletion: Any = result.deletion.map { ["station":storedStation($0.station),"index":Int64($0.index),"was_selected":$0.wasSelected] as Object } ?? NSNull()
    let play: Any = result.play.map { ["id":$0.id,"candidates":$0.candidates.map(candidateJSON),"live_values":stationValues($0.liveValues),"track_info":nullable($0.trackInfo),"selected_bandwidth":nullable($0.selectedBandwidth)] as Object } ?? NSNull()
    return ["changed":result.changed,"error":result.error.map { stationErrorText(error:$0, language: "en") } ?? (NSNull() as Any),"deletion":deletion,"play":play,"effects":result.effects.map(effect)]
}
func stationEvent(_ v: Object, _ deletion: StationDeletion?) -> StationEvent {
    let id = v["id"] as? String ?? "", now = (v["now_ms"] as? NSNumber)?.uint64Value ?? 0
    let unixSecs = (v["unix_secs"] as? NSNumber)?.int64Value ?? 0
    func t(_ key: String) -> String { v[key] as? String ?? "" }
    switch text(v,"type") {
    case "add_feed": return .addFeed(id:id,feedGuid:t("feed_guid"),group:t("group") == "podcast" ? .podcast : .music,liveItemGuid:t("live_item_guid"),title:t("title"),imageUrl:v["image_url"] as? String)
    case "add_typed": return .addTyped(id:id,name:t("name"),stream:t("stream"),alternateStream:t("alternate_stream"),trackInfo:t("track_info"))
    case "update_typed": return .updateTyped(id:id,name:t("name"),stream:t("stream"),alternateStream:t("alternate_stream"),trackInfo:t("track_info"))
    case "delete": return .delete(id:id)
    case "select": return .select(id:id)
    case "select_quality": return .selectQuality(id: id, bandwidth: (v["bandwidth"] as? NSNumber)?.int64Value)
    case "select_stream":
        return .selectStream(id: id, candidate: readCandidates(["candidates": [v["candidate"]!]], url: "")[0])
    case "restore": return .restore(deletion:deletion!)
    case "open": return .open(nowMs:now, unixSecs:unixSecs)
    case "play": return .play(id:id,nowMs:now, unixSecs:unixSecs)
    case "clock": return .clock(nowMs:now, unixSecs:unixSecs)
    case "close": return .close
    case "network_failed": return .networkFailed(request:number(v,"request"))
    case "response": return .response(request:number(v,"request"),status:UInt16(number(v,"status")),retryAfter:v["retry_after"] as? String,body:body(v),nowMs:now)
    default: fatalError("station event")
    }
}
func runStationCases(_ path: String) throws {
    let file = try JSONSerialization.jsonObject(with: Data(contentsOf: URL(fileURLWithPath:path))) as! Object
    let cases = file["cases"] as! [Object]
    for c in cases {
        let stored = try c["json"] as? String ?? String(data:JSONSerialization.data(withJSONObject:c["stored"] ?? []),encoding:.utf8)!
        var list: StationList
        do { list = try StationList.read(baseUrl:text(file,"base_url"),json:stored,selected:c["selected"] as? String, language: "en") }
        catch { precondition(flag(c,"read_error"), "\(text(c,"name")): \(error)"); continue }
        precondition(!flag(c,"read_error"),"expected read error")
        if let view = c["view"] { checkSubset(stationView(list.view(language: "en")),view,text(c,"name")) }
        var deletion: StationDeletion?, deletions: [String:StationDeletion] = [:]
        for (i, step) in (c["steps"] as! [Object]).enumerated() {
            if flag(step, "reload") {
                list = try StationList.read(baseUrl: text(file, "base_url"), json: list.toJson(),
                                            selected: list.view(language: "en").selected, language: "en")
            }
            let event = step["event"] as! Object
            let used = (event["deletion"] as? String).flatMap { deletions[$0] } ?? deletion
            if let guid = step["feed_station_check"] as? String {
                let feed = (event["body"] as! Object)["data"]!
                let state = try feedStationState(liveItemGuid: guid, body: JSONSerialization.data(withJSONObject: feed))
                let expected = ((step["expect"] as! Object)["result"] as! Object)["play"] as! Object
                precondition(equal(state.candidates.map(candidateJSON), expected["candidates"]!))
            }
            let result = list.update(event:stationEvent(event,used))
            if let value = result.deletion { deletion = value }
            if let key = step["save_deletion"] as? String { deletions[key] = result.deletion! }
            let stored = try JSONSerialization.jsonObject(with:Data(list.toJson().utf8))
            if let expected = (step["expect"] as! Object)["stored"] {
                precondition(equal(stored,expected), "\(text(c,"name")) step \(i): stored array")
            }
            checkSubset(["result":stationResult(result),"view":stationView(list.view(language: "en")),"stored":stored],step["expect"]!,"\(text(c,"name")) step \(i)")
        }
    }
    print("Swift binding: \(cases.count) station cases pass.")
}

// Shared playlist and private feed cases (api task 028).
func fixture028(_ name: String) throws -> Data { try Data(contentsOf: URL(fileURLWithPath: "api/cases/library/" + name)) }
func library028(_ name: String = "iphone-library-current.json") throws -> LibraryModel {
    let model = LibraryModel()
    _ = try model.update(event: .load(library: fixture028(name), follows: nil))
    return model
}
func runPlaylists028(_ path: String) throws {
    let file = try JSONSerialization.jsonObject(with: Data(contentsOf: URL(fileURLWithPath: path))) as! Object
    let track = try library028().view(language: "en").allTracks[0]
    for c in file["cases"] as! [Object] {
        let model = PlaylistsModel()
        switch text(c,"kind") {
        case "events":
            var snapshot = model.snapshot()
            for step in c["steps"] as! [Object] {
                let e = step["event"] as! Object, expected = step["expect"] as! Object
                func entries() -> [PersonalPlaylistEntry] { (e["entries"] as! [String]).map { PersonalPlaylistEntry(id:$0,track:track) } }
                let effects: [PlaylistsEffect]
                switch text(e,"type") {
                case "display_order":
                    let reversed = flag(e, "reversed")
                    let before = model.view()
                    let items = before.playlists[0].entries
                    let order = pageTrackOrder(kind: .personalPlaylist, trackCount: UInt32(items.count), reversed: reversed)
                    try check028(order.map { items[Int($0)].id } == expected["shown"] as! [String])
                    try check028(canMoveRows(kind: .personalPlaylist, reversed: reversed) == flag(expected, "can_move"))
                    try check028(model.view() == before)
                    continue
                case "snapshot": snapshot = model.snapshot(); effects = []
                case "restore": effects = model.restore(snapshot:snapshot)
                case "create": effects = try model.update(event:.create(id:text(e,"id"),name:text(e,"name"),entries:entries(),nowMs:number(e,"now_ms")))
                case "add": effects = try model.update(event:.add(playlistId:text(e,"playlist_id"),entries:entries()))
                case "move": effects = try model.update(event:.move(playlistId:text(e,"playlist_id"),from:(e["from"] as! [NSNumber]).map(\.uint32Value),to:UInt32(number(e,"to"))))
                case "remove": effects = try model.update(event:.remove(playlistId:text(e,"playlist_id"),entryIds:e["entry_ids"] as! [String]))
                default: effects = try model.update(event:.delete(playlistId:text(e,"playlist_id")))
                }
                let view = model.view()
                try check028(effects.count == Int(number(expected,"saves")),text(c,"name"))
                try check028(view.playlists.map(\.id) == expected["ids"] as! [String])
                if let ids = expected["entries"] as? [[String]] { try check028(view.playlists.map { $0.entries.map(\.id) } == ids) }
                if e["id"] as? String == "p" { try check028(view.playlists[0].name == "Example" && view.playlists[0].created == 1800000000) }
            }
        case "load":
            for data: Data? in [nil,Data("{".utf8),Data("null".utf8)] { try check028(try model.update(event:.load(json:data)).isEmpty);try check028(model.view().playlists.isEmpty) }
        case "fixture":
            let data = try fixture028(text(c,"fixture"))
            _ = try model.update(event:.load(json:data))
            _ = try model.update(event:.create(id:"temporary",name:"Temporary",entries:[],nowMs:0))
            let effects = try model.update(event:.delete(playlistId:"temporary"))
            guard case .savePlaylists(let written) = effects.first else { fatalError("missing save") }
            var expected = try JSONSerialization.jsonObject(with: data) as! Object
            var playlists = expected["playlists"] as! [Object]
            var entries = playlists[0]["entries"] as! [Object]
            var track = entries[0]["track"] as! Object
            track["candidates"] = c["stored_candidates"]
            entries[0]["track"] = track
            playlists[0]["entries"] = entries
            expected["playlists"] = playlists
            try check028((expected as NSDictionary).isEqual(try JSONSerialization.jsonObject(with: written)))
        case "explicit_entry":
            var marked = track
            marked.isExplicit = flag(c, "is_explicit")
            let effects = try model.update(event: .create(id: "explicit", name: "Explicit tracks",
                entries: [PersonalPlaylistEntry(id: "entry", track: marked)], nowMs: 0))
            guard case .savePlaylists(let written) = effects.first else { fatalError("missing save") }
            let restored = PlaylistsModel()
            _ = try restored.update(event: .load(json: written))
            try check028(restored.view().playlists[0].entries[0].track.isExplicit == marked.isExplicit)
        case "sections":
            var view = LibraryModel().view(language: "en")
            let state: FilterState
            switch text(c,"state") { case "off": state = .off; case "full": state = .full; case "partial": state = .partial(missing:[],note:"note"); case "no_row": state = .noRow; default: state = .tooManyExclusions(note:"note") }
            view.publicFilter = state
            let sections = playlistsSections(playlists:model.snapshot(),library:view,sort:.newest).sections.map { s in switch s { case .yours: "Yours"; case .curators: "Curators"; case .publicList: "PublicList" } }
            try check028(sections == c["expect"] as! [String])
            try check028(playlistsSectionTitle(section:.yours, language: "en") == "Your playlists")
        case "sort":
            for (id,name,ms): (String,String,UInt64) in [("a","Song 10",2000),("b","Song 2",1000),("c","Z",3000)] { _ = try model.update(event:.create(id:id,name:name,entries:[],nowMs:ms)) }
            let sort = phoneSorts[text(c, "sort")]!
            try check028(playlistsSections(playlists:model.snapshot(),library:LibraryModel().view(language: "en"),sort:sort).personal.map(\.id) == c["expect"] as! [String])
        default: fatalError("unknown playlist case")
        }
    }
    print("Swift binding: playlist cases pass.")
}
func source028(_ c: Object) -> PrivateFeedSource {
    let s = c["feed_source"] as! Object
    return PrivateFeedSource(url:text(s,"url"),etag:s["etag"] as? String,lastModified:s["lastModified"] as? String,lastFetch:(s["lastFetch"] as? NSNumber)?.doubleValue,lastResult:.added)
}
func runPrivate028(_ path: String) throws {
    let file = try JSONSerialization.jsonObject(with: Data(contentsOf: URL(fileURLWithPath:path))) as! Object
    for c in file["cases"] as! [Object] {
        switch text(c,"kind") {
        case "fetch":
            let step = flag(c,"adding") ? privateFeedAdd(url:text(c,"url"),nowMs:number(c,"now_ms")) : privateFeedRefresh(source:source028(c),nowMs:number(c,"now_ms"))
            let expected = c["expect"] as! Object
            let outcome: PrivateFeedOutcome
            switch step {
            case .done(let o): outcome = o
            case .request(let r):
                if text(expected,"step") == "request" { try check028(r.headers.map { [$0.name,$0.value] } == expected["headers"] as! [[String]]);continue }
                let response = c["response"] as! Object
                let value: PrivateFeedResponse = flag(response,"network") ? .networkFailed : .http(status:UInt16(number(response,"status")),etag:response["etag"] as? String,lastModified:response["last_modified"] as? String,body:(response["bytes"] as? [NSNumber]).map { Data($0.map(\.uint8Value)) } ?? Data(text(response,"body").utf8))
                outcome = privateFeedFinish(request:r,response:value)
            }
            let error: String? = outcome.error.map { switch $0 { case .unreadable: "Unreadable";case .noMedium: "NoMedium";case .noAudioEnclosure: "NoAudioEnclosure";case .network: "Network";case .status: "Status" } }
            if let words = expected["text"] as? String { try check028(outcome.error.map { privateFeedErrorText(error:$0, language: "en") } == words,text(c,"name")) }
            try check028(equal(nullable(error),expected["error"]!),text(c,"name"))
            try check028(outcome.skipped == flag(expected,"skipped"))
            let result = outcome.source.lastResult.map { switch $0 { case .added: "added";case .changed: "changed";case .notModified: "notModified";case .failed: "failed" } }
            try check028(result == expected["result"] as? String)
            if let has = expected["has_feed"] as? Bool { try check028((outcome.feed != nil) == has) }
            if let etag = expected["etag"] as? String { try check028(outcome.source.etag == etag) }
        case "fixture":
            let data = try fixture028(text(c,"fixture")), model = try library028(text(c,"fixture"))
            var dummy = try library028().view(language: "en").allTracks[0];dummy.trackGuid = "temporary"
            _ = try model.update(event:.addTrack(track:dummy))
            let effects = try model.update(event:.removeTrack(trackGuid:"temporary"))
            guard case .saveLibrary(let written) = effects.first else { fatalError("missing save") }
            var expected = try JSONSerialization.jsonObject(with: data) as! Object
            var releases = expected["releases"] as! [Object]
            var tracks = releases[0]["tracks"] as! [Object]
            tracks[0]["candidates"] = c["stored_candidates"]
            releases[0]["tracks"] = tracks
            expected["releases"] = releases
            try check028((expected as NSDictionary).isEqual(try JSONSerialization.jsonObject(with: written)))
        case "library": try libraryCase028(c)
        case "artist_rows":
            let feed = try parsePrivateFeed(text:text(c,"xml"),url:"https://example.org/private.xml")
            let source = PrivateFeedSource(url:feed.url,etag:nil,lastModified:nil,lastFetch:nil,lastResult:nil)
            let expected = c["tracks"] as! [Object]
            let model = LibraryModel()
            _ = try model.update(event:.addPrivateFeed(feed:feed,source:source,releaseId:"r",trackIds:expected.indices.map { String($0) }))
            let release = model.view(language: "en").releases[0]
            try check028(release.isExplicit == (c["release_explicit"] as? Bool ?? false), text(c,"name"))
            let tracks = release.tracks
            try check028(tracks.count == expected.count, text(c,"name"))
            for (track, row) in zip(tracks, expected) {
                try check028(track.isExplicit == (row["explicit"] as? Bool ?? false), text(c,"name"))
                let artist = text(row,"artist")
                try check028(track.artist == artist, text(c,"name"))
                try check028(track.releaseTitle == text(row, "release_title"), text(c, "name"))
                let lines = rowLines(list: .libraryTracks, item: RowItem(kind: .track, credit: track.artist), language: "en")
                let credit = RowPart.credit(text: artist.isEmpty ? "Unknown artist" : artist, fallback: artist.isEmpty)
                try check028(lines.flatMap(\.parts) == [credit], text(c,"name"))
            }
        case "private_key":
            try check028(isPrivateKey(key:text(c,"key")) == flag(c,"expect"))
        case "value_rows":
            let view = try library028("iphone-library-private.json").view(language: "en")
            var track = view.allTracks[0]
            let release = view.releases[0]
            let rows = c["rows"] as! Object
            for key in ["private", "public"] {
                let expected = rows[key] as! Object
                let items = try library028(text(expected, "fixture")).view(language: "en")
                let releaseItem = items.releases[0]
                let trackItem = releaseItem.tracks[0]
                let releaseRow = try privateReleaseRow(release: releaseItem, language: "en")
                let trackRow = try privateTrackRow(track: trackItem, language: "en")
                try check028(releaseRow.isPrivate == flag(expected, "is_private"), "\(key) release mark")
                try check028(trackRow.isPrivate == flag(expected, "is_private"), "\(key) track mark")
                try check028(releaseRow.title == text(expected, "release_title"), "\(key) release title")
                try check028(trackRow.title == text(expected, "track_title"), "\(key) track title")
                try check028(trackItem.releaseTitle == text(expected, "release_title"), "\(key) track release title")
            }
            let show = RowItem(kind: .show, credit: release.artist)
            try check028(rowLines(list: .libraryShows, item: show, language: "en").isEmpty)
            let episode = RowItem(kind: .episode, feedTitle: track.releaseTitle)
            try check028(rowLines(list: .libraryEpisodes, item: episode, language: "en").flatMap(\.parts) == [.feedName(text: "Example show")])
            let play = try privateValuePlay(track:track,playId:"play")!
            try check028(play.destinations.count == 1 && play.feedGuid == "" && play.itemGuid == "example-item")
            let payload = try privateValuePayload(track:track,playId:"play")!
            try check028(payload.feedGuid == nil && payload.itemGuid == "example-item")
            track.valueBlocks = #"[{"valueType":"other","recipients":[]}]"#
            try check028(try privateValuePayload(track:track,playId:"play") == nil)
            track.source = nil;try check028(try privateValuePlay(track:track,playId:"play") == nil)
        default: fatalError("unknown private case")
        }
    }
    try check028(storedTypeWordText(typeWord: "Album", language: "en") == "Album")
    try check028(storedTypeWordText(typeWord: "Custom", language: "en") == "Custom")
    try check028(privateFeedRowMark(language: "en") == "Private" && privateFeedAlertTitle(language: "en") == "Rainbrook cannot add this feed")
    print("Swift binding: private feed cases pass.")
}
func libraryCase028(_ c: Object) throws {
    let feed = try parsePrivateFeed(text:text(c,"xml"),url:"https://example.org/private.xml")
    let source = PrivateFeedSource(url:feed.url,etag:nil,lastModified:nil,lastFetch:800000000,lastResult:.added)
    let model = LibraryModel()
    try check028(try model.update(event:.addPrivateFeed(feed:feed,source:source,releaseId:"r",trackIds:[])).isEmpty)
    try check028(try model.update(event:.addPrivateFeed(feed:feed,source:source,releaseId:"r",trackIds:["one"])).count == 1)
    try check028(equal(model.view(language: "en").releases[0].tracks[0].candidates.map(candidateJSON), c["candidates"]!))
    var old = model.view(language: "en").releases[0], removed = old.tracks[0]
    removed.trackGuid = "removed";removed.match = "removed"
    var downloaded = removed;downloaded.trackGuid = "downloaded";downloaded.match = "downloaded"
    old.tracks += [removed,downloaded]
    _ = try model.update(event:.addRelease(release:old))
    // Load permits the duplicate single track used by the Swift refresh loop.
    let effects = try model.update(event:.addTrack(track:try library028().view(language: "en").allTracks[0]))
    guard case .saveLibrary(let bytes) = effects.first else { fatalError("missing save") }
    var stored = try JSONSerialization.jsonObject(with:bytes) as! Object
    let releases = stored["releases"] as! [Object]
    stored["singleTracks"] = releases[0]["tracks"]
    _ = try model.update(event:.load(library:JSONSerialization.data(withJSONObject:stored),follows:nil))
    let refreshedFeed = try parsePrivateFeed(text:text(c,"refresh_xml"),url:feed.url)
    let outcome = PrivateFeedOutcome(source:source,feed:refreshedFeed,error:nil,skipped:false)
    try check028(try model.update(event:.applyPrivateFeed(feedGuid:"private:r",outcome:outcome,downloadedTrackKeys:["downloaded"],trackIds:["unused","new"])).count == 1)
    let view = model.view(language: "en")
    try check028(view.releases[0].tracks.map(\.trackGuid) == ["private:one","private:new","downloaded"] && view.singleTracks.isEmpty && view.privateFeeds.count == 1)
    try check028(try model.update(event:.applyPrivateFeed(feedGuid:"private:r",outcome:outcome,downloadedTrackKeys:[],trackIds:[])).isEmpty)
    try check028(model.view(language: "en") == view)
    var skipped = outcome;skipped.skipped = true;skipped.source.etag = "ignored"
    try check028(try model.update(event:.applyPrivateFeed(feedGuid:"private:r",outcome:skipped,downloadedTrackKeys:[],trackIds:[])).isEmpty)
    var failed = outcome;failed.feed = nil;failed.error = .network;failed.source.lastResult = .failed
    try check028(try model.update(event:.applyPrivateFeed(feedGuid:"private:r",outcome:failed,downloadedTrackKeys:[],trackIds:[])).count == 1)
    try check028(model.view(language: "en").privateFeeds[0].source.lastResult == .failed)
    try check028(model.view(language: "en").releases[0].tracks.map(\.trackGuid) == view.releases[0].tracks.map(\.trackGuid))

    try check028(try model.update(event:.applyPrivateFeed(feedGuid:"missing",outcome:outcome,downloadedTrackKeys:[],trackIds:[])).isEmpty)
}

func check028(_ condition: @autoclosure () throws -> Bool, _ message: String = "") throws { let result = try condition(); precondition(result,message) }

func headerItem(_ i: Object) -> FeedPageItem {
    FeedPageItem(isExplicit: false, group: .music, feedGuid: text(i, "feed_guid"), trackGuid: text(i, "track_guid"), title: text(i, "title"),
        artist: i["artist"] as? String, imageUrl: i["image_url"] as? String, audioUrl: text(i, "audio_url"),
        candidates: readCandidates(i, url: text(i, "audio_url")), versions: [], durationSecs: (i["duration_secs"] as? NSNumber)?.int64Value)
}
func lineJSON(_ line: PageMetadataLine) -> Object {
    ["words":line.words, "date":line.date.map { d in
        ["updated":d.updated, "unix_secs":d.unixSecs, "part":d.part == .year ? "year" : "month_year"] as Object
    } ?? null]
}
func lineFrom(_ o: Object) -> PageMetadataLine {
    let date = (o["date"] as? Object).map { d in
        PageLineDate(updated: d["updated"] as! Bool, unixSecs: (d["unix_secs"] as! NSNumber).int64Value,
            part: text(d, "part") == "year" ? .year : .monthYear)
    }
    return PageMetadataLine(words: text(o, "words"), date: date)
}
func runPageHeader(_ path: String) throws {
    let file = try JSONSerialization.jsonObject(with: Data(contentsOf: URL(fileURLWithPath: path))) as! [String: [Object]]
    for (function, cases) in file {
        for c in cases {
            for key in ["owner", "source"] { precondition(!text(c, key).isEmpty) }
            func integer(_ key: String) -> Int64? { (c[key] as? NSNumber)?.int64Value }
            let actual: Any
            switch function {
            case "page_metadata_text": actual = pageMetadataText(line: lineFrom(c["line"] as! Object), dateText: c["date_text"] as? String, language: "en")
            case "release_metadata_line": actual = nullable(releaseMetadataLine(typeWord: c["type_word"] as? String, releaseDate: integer("release_date")).map(lineJSON))
            case "artist_metadata_line": actual = lineJSON(artistMetadataLine(releases: integer("releases"), language: "en"))
            case "playlist_metadata_line": actual = lineJSON(playlistMetadataLine(updated: integer("updated"), language: "en"))
            case "page_total_text":
                let durations = (c["durations"] as! [Any]).map { ($0 as? NSNumber)?.int64Value }
                // A case with no group uses the default of the binding.
                actual = nullable(c["group"] == nil ? pageTotalText(durations: durations, language: "en")
                    : pageTotalText(durations: durations, group: c["group"] as? String == "podcast" ? .podcast : .music, language: "en"))
            case "plain_description": actual = nullable(plainDescription(text: c["text"] as? String))
            case "shuffle_order":
                let keys = (c["keys"] as? [Object])?.map {
                    ShuffleKey(artist: $0["artist"] as? String, release: text($0, "release"))
                } ?? Array(repeating: ShuffleKey(release: "release"), count: Int(number(c, "count")))
                let seed = number(c, "seed")
                let order = shuffleOrder(keys: keys, seed: seed)
                precondition(order == shuffleOrder(keys: keys, seed: seed))
                precondition(order.sorted() == Array(0..<UInt32(keys.count)))
                actual = order.map(Int64.init)
            case "page_queue":
                let rows = (c["rows"] as! [Object]).map { row in
                    let item = (row["track_guid"] as? String).map { guid in
                        FeedPageItem(isExplicit: false, group: .music, feedGuid: "feed", trackGuid: guid, title: guid,
                            artist: nil, imageUrl: nil, audioUrl: "https://example.org/audio.mp3",
                            candidates: [], versions: [], durationSecs: nil)
                    }
                    let block: PlayBlock? = row["play_block"] as? String == "explicit_setting" ? .explicitSetting : nil
                    return FeedPageRow(playBlock: block, isExplicit: false, id: number(row, "id"),
                        feedGuid: item?.feedGuid, trackGuid: item?.trackGuid, title: "", titleIsFallback: false,
                        artist: nil, imageUrl: nil,
                        pending: false, item: item, queueIndex: (row["queue_index"] as? NSNumber)?.uint64Value)
                }
                actual = nullable(pageQueue(rows: rows, rowId: (c["row_id"] as? NSNumber)?.uint64Value).map { queue in
                    ["track_guids": queue.items.map { $0.trackGuid }, "start": Int64(queue.start)] as Object
                })
            case "artist_play_items":
                let releases = (c["releases"] as! [Object]).map { r in
                    ArtistRelease(releaseDate: (r["release_date"] as? NSNumber)?.int64Value, items: (r["items"] as! [Object]).map(headerItem))
                }
                actual = artistPlayItems(releases: releases).map { $0.trackGuid }
            default: fatalError("unknown page header function")
            }
            precondition(equal(actual, c["expected"]!), "page header: \(function) \(c)")
        }
    }
    print("Swift binding: page-header-cases.json passes.")
}

func runStoredGroups(_ url: URL) throws {
    let cases = try JSONSerialization.jsonObject(with: Data(contentsOf: url)) as! Object
    let queueCases = cases["queue"] as! [Object]
    let libraryCases = cases["library"] as! [Object]

    func expectedGroup(_ c: Object) -> MediumGroup {
        switch text(c, "group") {
        case "music": return .music
        case "podcast": return .podcast
        default: preconditionFailure(text(c, "name"))
        }
    }

    func checkWritten(_ data: Data, _ collection: String, _ c: Object) throws {
        let stored = try JSONSerialization.jsonObject(with: data) as! Object
        let records = stored[collection] as! [Object]
        let group = records[0]["group"]
        precondition(records[0]["isExplicit"] as? Bool == (c["stored"] as! Object)["isExplicit"] as? Bool)
        if flag(c, "writes_group") {
            precondition(group as? String == text(c, "group"), text(c, "name"))
        } else {
            precondition(group == nil, text(c, "name"))
        }
    }

    for c in queueCases {
        let stored: Object = [
            "context": [c["stored"]!], "contextID": 0, "upNext": [],
            "historyEntries": [], "resumeSeconds": 0.0
        ]
        let queue = PlaybackQueue.read(bytes: try JSONSerialization.data(withJSONObject: stored))
        precondition(queue.view().context[0].group == expectedGroup(c), text(c, "name"))
        let written = queue.toJson()
        let restored = PlaybackQueue.read(bytes: written)
        precondition(restored.view().context[0].isExplicit == flag(c["stored"] as! Object, "isExplicit"))
        precondition(restored.toJson() == written)
        if let legacy = c["legacy_bytes"] as? String {
            let bytes = Data(legacy.utf8)
            precondition(PlaybackQueue.read(bytes: bytes).toJson() == bytes)
        }
        try checkWritten(written, "context", c)
    }

    for c in libraryCases {
        let collection = text(c, "collection")
        var stored: Object = ["releases": [], "singleTracks": []]
        stored[collection] = [c["stored"]!]
        let model = LibraryModel()
        _ = try model.update(event: .load(library: JSONSerialization.data(withJSONObject: stored), follows: nil))
        let view = model.view(language: "en")
        let event: LibraryEvent
        if collection == "releases" {
            let release = view.releases[0]
            precondition(release.group == expectedGroup(c), text(c, "name"))
            precondition(release.isExplicit == flag(c["stored"] as! Object, "isExplicit"))
            if let word = c["type_word"] as? String { precondition(release.typeWord == word, text(c, "name")) }
            event = .addRelease(release: release)
        } else {
            let track = view.singleTracks[0]
            precondition(track.group == expectedGroup(c), text(c, "name"))
            precondition(track.isExplicit == flag(c["stored"] as! Object, "isExplicit"))
            if let word = c["type_word"] as? String { precondition(track.typeWord == word, text(c, "name")) }
            event = .addTrack(track: track)
        }
        let effects = try LibraryModel().update(event: event)
        guard case .saveLibrary(let written) = effects.first else {
            preconditionFailure(text(c, "name"))
        }
        try checkWritten(written, collection, c)
    }
    let savedCase = cases["saved_items"] as! Object
    let model = LibraryModel()
    _ = try model.update(event: .load(
        library: JSONSerialization.data(withJSONObject: savedCase["library"]!),
        follows: JSONSerialization.data(withJSONObject: savedCase["follows"]!)))
    let saved = model.savedItems()
    precondition(saved.feedGuids == savedCase["feed_guids"] as! [String])
    precondition(saved.tracks == savedCase["tracks"] as! [String: [String]])
    print("Swift binding: \(queueCases.count + libraryCases.count) cases of stored-group-cases.json pass.")
}

// Runs api/cases/play-feed-cases.json (api task 058).
func runPlayFeed(_ url: URL) throws {
    let cases = (try JSONSerialization.jsonObject(with: Data(contentsOf: url)) as! Object)["cases"] as! [Object]
    precondition(!cases.isEmpty, "The case list is empty")
    for c in cases {
        for (index, step) in (c["steps"] as! [Object]).enumerated() {
            let event = step["event"] as! Object
            let actual: Any
            switch text(event, "op") {
            case "url":
                actual = nullable(playFeedUrl(baseUrl: text(event, "base"), feedGuid: text(event, "feed_guid"),
                    group: (event["group"] as? String) == "podcast" ? .podcast : .music))
            case "read":
                if let feed = readPlayFeed(body: Data(text(event, "bytes").utf8)) {
                    actual = ["title": nullable(feed.title), "website_url": nullable(feed.websiteUrl),
                              "npub": nullable(feed.npub), "feed_url": nullable(feed.feedUrl)] as Object
                } else {
                    actual = null
                }
            default: preconditionFailure("Unknown op \(text(event, "op"))")
            }
            precondition(equal(actual, step["expected"]!), "play-feed \(text(c, "name")) step \(index): actual \(actual)")
        }
    }
    print("Swift binding: \(cases.count) cases of play-feed-cases.json pass.")
}

/// Runs the player line cases through the Swift binding.
func runPlayerLines(_ url: URL) throws {
    let cases = (try JSONSerialization.jsonObject(with: Data(contentsOf: url)) as! Object)["cases"] as! [Object]
    precondition(!cases.isEmpty, "The case list is empty.")
    func groupText(_ value: MediumGroup) -> String { value == .podcast ? "podcast" : "music" }
    func routeJSON(_ route: LibraryArtistRoute) -> Object {
        switch route {
        case .name(let key, let name): ["Name": ["key": key, "name": name]]
        case .publisher(let guid, let name): ["Publisher": ["feed_guid": guid, "name": name]]
        }
    }
    func targetJSON(_ target: SearchListRowTarget) -> Object {
        if case .artistName(let key, let name) = target {
            return ["type": "artist_name", "artist_key": key, "name": name]
        }
        var value = feedTarget(target)
        value["type"] = value.removeValue(forKey: "kind")
        return value
    }
    for c in cases {
        let name = text(c, "name")
        let queue = (c["queue"] as? Object).map {
            QueueItem(isExplicit: false, group: text($0, "group") == "podcast" ? .podcast : .music,
                      id: "id", feedGuid: text($0, "feed_guid"), trackGuid: text($0, "track_guid"),
                      title: text($0, "title"), artist: nil, imageUrl: nil, audioUrl: "",
                      candidates: [], versions: [], durationSeconds: nil)
        }
        var payload: RelayValuePayload? = nil
        if let body = c["payload"] as? Object {
            payload = try decodeLiveValue(body: JSONSerialization.data(withJSONObject: body))
            precondition(payload != nil, "No payload in \(name).")
        }
        let song = playerSongFeed(queue: queue, payload: payload)
        let actualSong = song.map { ["feed_guid": $0.feedGuid, "group": groupText($0.group)] }
        precondition(equal(nullable(actualSong), c["expected_song"]!), "Song feed differs in \(name).")

        let track = playerSongTrack(queue: queue, payload: payload)
        precondition(equal(nullable(track), c["expected_track"]!), "Track GUID differs in \(name).")

        var feed: PlayFeed? = nil
        if let body = c["feed_body"] as? Object {
            feed = readPlayFeed(body: try JSONSerialization.data(withJSONObject: body))
        }
        if let expectedFeed = c["expected_feed"] {
            let actualFeed = feed.map { feed -> Object in
                let artist = feed.artist.map { ["route": routeJSON($0.route), "names": $0.names] as Object }
                return ["title": nullable(feed.title), "website_url": nullable(feed.websiteUrl),
                        "npub": nullable(feed.npub), "feed_url": nullable(feed.feedUrl),
                        "feed_guid": nullable(feed.feedGuid), "artist": nullable(artist)]
            }
            precondition(equal(nullable(actualFeed), expectedFeed), "Feed answer differs in \(name).")
        }
        let lines = playerLines(input: PlayerLinesInput(
            song: song, title: text(c, "title"), artistText: text(c, "artist_text"),
            isLiveStream: flag(c, "is_live_stream"), feed: feed, trackGuid: track))
        let release = lines.release.map {
            ["feed_guid": $0.feedGuid, "title": $0.title, "group": groupText($0.group)]
        }
        let actual: Object = ["title": nullable(lines.title.map(targetJSON)), "title_accent": lines.titleAccent,
                              "artist": nullable(lines.artist.map(targetJSON)), "artist_accent": lines.artistAccent,
                              "release": nullable(release), "release_accent": lines.releaseAccent,
                              "show_title": nullable(lines.showTitle)]
        precondition(equal(actual, c["expected_lines"]!), "Player lines differ in \(name).")
    }
    print("Swift binding passes \(cases.count) player line cases.")
}

/// Runs api/cases/artwork-cases.json (api task 069).
func runArtworkCases(_ path: String) throws {
    let file = try JSONSerialization.jsonObject(with: Data(contentsOf: URL(fileURLWithPath: path))) as! Object
    let cases = file["cases"] as! [Object]
    precondition(!cases.isEmpty, "The case list is empty.")
    for c in cases {
        let covers = (c["covers"] as! [Any]).map { $0 as? String }
        let actual: Object
        switch entityArtwork(ownImage: c["own_image"] as? String, covers: covers) {
        case .image(let url): actual = ["type": "image", "url": url]
        case .mosaic(let cells): actual = ["type": "mosaic", "cells": cells]
        case .placeholder: actual = ["type": "placeholder"]
        }
        precondition(equal(actual, c["expected"]!), "Artwork case \(text(c, "name")) gives \(actual).")
    }
    print("Swift binding has \(cases.count) passing artwork cases.")
}

/// Runs api/cases/info-menu-cases.json (api tasks 059, 060, 062 and 063).
func runInfoMenu(_ url: URL) throws {
    let cases = (try JSONSerialization.jsonObject(with: Data(contentsOf: url)) as! Object)["cases"] as! [Object]
    precondition(!cases.isEmpty, "The case list is empty")
    func group(_ value: Any?) -> MediumGroup {
        switch value as? String {
        case "music": .music
        case "podcast": .podcast
        default: preconditionFailure("Unknown group \(String(describing: value))")
        }
    }
    func groupText(_ value: MediumGroup) -> String { value == .podcast ? "podcast" : "music" }
    func action(_ value: InfoMenuAction) -> Object {
        switch value {
        case .openUrl(let url): ["kind": "open_url", "url": url]
        case .copyText(let text): ["kind": "copy_text", "text": text]
        case .openRelease(let feedGuid, let title, let medium):
            ["kind": "open_release", "feed_guid": feedGuid, "title": title, "group": groupText(medium)]
        case .editStation: ["kind": "edit_station"]
        }
    }
    func relayPayload(_ value: Object) -> RelayValuePayload {
        RelayValuePayload(title: "", eventGuid: "", blockGuid: "", feedGuid: value["feed_guid"] as? String,
                          itemGuid: value["item_guid"] as? String, destinations: [], podcastName: nil, image: nil,
                          isDeadBlock: flag(value, "is_dead_block"), isPayable: true, group: value["group"] as? String)
    }
    for c in cases {
        for (index, step) in (c["steps"] as! [Object]).enumerated() {
            let event = step["event"] as! Object
            let actual: Any
            switch text(event, "op") {
            case "song":
                let queue = (event["queue"] as? Object).map {
                    QueueItem(isExplicit: false, group: group($0["group"]), id: "id", feedGuid: text($0, "feed_guid"),
                              trackGuid: text($0, "track_guid"), title: text($0, "title"), artist: nil, imageUrl: nil,
                              audioUrl: "", candidates: [], versions: [], durationSeconds: nil)
                }
                let payload = (event["payload"] as? Object).map(relayPayload)
                if let song = trackSongSelect(queue: queue, title: text(event, "title"), payload: payload) {
                    actual = ["feed_guid": song.feedGuid, "item_guid": song.itemGuid, "title": song.title,
                              "group": groupText(song.group)] as Object
                } else {
                    actual = null
                }
            case "payload_group":
                actual = groupText(relayPayloadGroup(payload: relayPayload(event["payload"] as! Object)))
            case "menu":
                let song = (event["song"] as? Object).map {
                    TrackSong(feedGuid: text($0, "feed_guid"), itemGuid: text($0, "item_guid"), title: text($0, "title"),
                              group: group($0["group"]))
                }
                let feed = (event["feed"] as? Object).map {
                    PlayFeed(title: $0["title"] as? String, websiteUrl: $0["website_url"] as? String,
                             npub: $0["npub"] as? String, feedUrl: $0["feed_url"] as? String)
                }
                let links = (event["support_links"] as! [Object]).map {
                    RelaySupportLink(url: text($0, "url"), label: $0["label"] as? String, shownText: "")
                }
                let station = (event["station"] as? Object).map {
                    InfoMenuStation(name: text($0, "name"), kind: text($0, "kind") == "typed" ? .typed
                                        : .feed(group: .music, feedGuid: "station-feed"),
                                    streamUrl: $0["stream_url"] as? String)
                }
                let state = infoMenuState(input: InfoMenuInput(
                    group: group(event["group"] ?? "music"), song: song, trackTitle: text(event, "track_title"), feedGuid: event["feed_guid"] as? String,
                    feed: feed, supportLinks: links, station: station), language: "en")
                actual = ["active": state.active, "groups": state.groups.map { group in
                    ["title": group.title, "entries": group.entries.map {
                        ["label": $0.label, "action": action($0.action)] as Object
                    }] as Object
                }] as Object
            case "links":
                let track = (event["track"] as? Object).map {
                    RelayTrackDisplay(artist: "", title: "", artwork: nil, value: nil, album: nil, songLine: nil,
                                      playId: nil, funding: ($0["funding"] as! [Object]).map {
                                          RelaySupportLink(url: text($0, "url"), label: $0["label"] as? String,
                                                           shownText: text($0, "shown_text"))
                                      }, pubDate: nil)
                }
                actual = infoMenuSupportLinks(queuePlay: flag(event, "queue_play"), track: track,
                                              valueEnded: flag(event, "value_ended")).map {
                    ["url": $0.url, "label": nullable($0.label), "shown_text": $0.shownText] as Object
                }
            default: preconditionFailure("Unknown op \(text(event, "op"))")
            }
            precondition(equal(actual, step["expected"]!), "info-menu \(text(c, "name")) step \(index): actual \(actual)")
        }
    }
    print("Swift binding: \(cases.count) cases of info-menu-cases.json pass.")
}

func runReportCases(_ path: URL) throws {
    let cases = try JSONSerialization.jsonObject(with: Data(contentsOf: path)) as! [Object]
    let kinds: [String: ReportKind] = [
        "release": .release, "podcast": .podcast, "artist": .artist, "playlist": .playlist,
        "track": .track, "episode": .episode, "live_item": .liveItem,
    ]
    for c in cases {
        for key in ["owner", "source"] { precondition(!text(c, key).isEmpty) }
        let language = text(c, "language")
        precondition(reportLabel(language: language) == text(c, "label"))
        precondition(liveStatement(language: language) == text(c, "live_statement"))
        precondition(contentConcernLabel(language: language) == text(c, "content_concern_label"))
        let subject = ReportSubject(kind: kinds[text(c, "kind")]!, title: text(c, "title"),
            feedGuid: c["feed_guid"] as? String, trackGuid: c["track_guid"] as? String)
        let message = reportMessage(subject: subject, appVersion: text(c, "app_version"), language: language)
        let actual = nullable(message.map { ["subject": $0.subject, "text": $0.text] })
        precondition(equal(actual, c["expected"]!), "report message: \(text(c, "name"))")
    }
    print("Swift binding: report-cases.json passes.")
}

func informationJSON(_ sheet: InformationSheet) -> Object {
    let links = sheet.links.map { links in
        ["title": links.title, "labels": links.rows.map(\.label),
         "urls": links.rows.map { row in
             precondition(row.url == row.copyText)
             return row.url
         }, "support": links.supportLinks.map(\.shownText)] as Object
    }
    let payments = sheet.payments.map { payments in
        let blocks: [[Any]] = payments.blocks.map { block in
            [block.label, block.routes.namesLine, block.routes.accessibilityName,
             block.routes.groups.flatMap(\.rows).map(\.percentageText), nullable(block.emptyText)]
        }
        let splits: [Object] = payments.timeSplits.map { split in
            let recipients: Object
            switch split.recipients {
            case .local(let routes):
                let rows: [Object] = routes.groups.flatMap(\.rows).map { row in
                    ["name": row.name, "address": row.fullAddress,
                     "percentage_text": row.percentageText, "shares_text": row.sharesText]
                }
                recipients = ["kind": "local", "rows": rows]
            case .remote(let title, let artist, let imageUrl, let percent,
                         let remoteStartTime, let remoteStartText, let statusText, let target):
                recipients = ["kind": "remote", "title": title, "artist": nullable(artist),
                              "image_url": nullable(imageUrl), "percentage_text": percent,
                              "remote_start_time": nullable(remoteStartTime),
                              "remote_start_text": nullable(remoteStartText),
                              "status_text": nullable(statusText), "target": nullable(target.map(feedTarget))]
            }
            return ["start_time": split.startTime, "range_text": split.rangeText,
                    "block_label": nullable(split.blockLabel), "recipients": recipients]
        }
        return ["title": payments.title, "note": nullable(payments.note),
                "from_release": nullable(payments.fromRelease), "blocks": blocks, "splits": splits] as Object
    }
    let credits: [[Any]]? = sheet.credits?.rows.map { row in
        let marker: String = switch row.marker {
        case .filled: "Filled"
        case .hollow: "Hollow"
        case .hollowWithClaim: "HollowWithClaim"
        case .none: "None"
        }
        return [row.name, nullable(row.roleText), marker,
                nullable(row.target.map(feedTarget)), nullable(row.npubUrl)]
    }
    return ["title": sheet.title, "subject": sheet.subjectTitle, "links": nullable(links),
            "payments": nullable(payments), "credits": nullable(credits), "credits_title": nullable(sheet.credits?.title)]
}

func trackInformationEvent(_ value: Object) -> TrackInformationEvent {
    if text(value, "type") == "open" {
        return .open(feedGuid: text(value, "feed_guid"), trackGuid: text(value, "track_guid"),
                     group: text(value, "group") == "podcast" ? .podcast : .music)
    }
    switch feedEvent(value) {
    case .nodeOptions(let options): return .nodeOptions(options: options)
    case .response(let request, let status, let retryAfter, let body, let nowMs, _):
        return .response(request: request, status: status, retryAfter: retryAfter, body: body, nowMs: nowMs)
    case .networkFailed(let request): return .networkFailed(request: request)
    case .clock(let nowMs, _): return .clock(nowMs: nowMs)
    case .appResumed(let nowMs, _): return .appResumed(nowMs: nowMs)
    case .appPaused: return .appPaused
    case .closed: return .closed
    default: fatalError("Unexpected track information event.")
    }
}

func checkInformation(_ expected: Any, _ actual: Any, _ name: String) {
    if let expected = expected as? Object {
        guard let actual = actual as? Object else { preconditionFailure(name) }
        for (key, value) in expected { checkInformation(value, actual[key] ?? null, name) }
    } else {
        precondition(equal(actual, expected), "\(name): \(actual) != \(expected)")
    }
}

func runInformation(_ path: String) throws {
    let file = try JSONSerialization.jsonObject(with: Data(contentsOf: URL(fileURLWithPath: path))) as! Object
    let cases = file["cases"] as! [Object]
    for c in cases {
        let name = text(c, "name")
        let language = text(c, "language")
        let page = FeedPage(baseUrl: "https://node.example")
        let track = TrackInformation(baseUrl: "https://node.example")
        for step in c["steps"] as! [Object] {
            let event = step["event"] as! Object
            let effects: [ListEffect]
            let actual: Object
            if text(c, "model") == "page" {
                effects = page.update(event: feedEvent(event))
                let view = page.view(language: language)
                let button = view.header?.actions.information ?? false
                let sheet = view.header?.information
                precondition(button == (sheet != nil), name)
                let rows: [Object] = view.rows.map { row in
                    ["feed_guid": nullable(row.feedGuid), "track_guid": nullable(row.trackGuid), "playable": row.item != nil]
                }
                actual = ["state": state(view.state), "button": button, "sheet": nullable(sheet.map(informationJSON)),
                          "rows": rows, "funding_urls": nullable(view.header?.fundingLinks.map(\.url))]
            } else {
                effects = track.update(event: trackInformationEvent(event))
                let view = track.view(language: language)
                actual = ["state": state(view.state), "sheet": nullable(view.sheet.map(informationJSON)),
                          "empty": nullable(view.emptyText), "retry": nullable(view.retryText)]
            }
            precondition(equal(effects.map(effect), step["effects"]!), name)
            var expected = step["view"] as! Object
            if expected["sheet"] == nil { expected["sheet"] = null }
            checkInformation(expected, actual, name)
        }
    }
    print("Swift binding: \(cases.count) information cases pass.")
}

func sectionControls(_ section: ReleaseSection) -> Object {
    ["order": section.rows.map(Int64.init), "layout": phoneLayouts.first { $0.value == section.layout }!.key,
     "menu": listMenuJSON(section.menu)]
}

func arrangementJSON(_ value: ListArrangement) -> Object {
    ["order": value.order.map(Int64.init), "layout": phoneLayouts.first { $0.value == value.layout }!.key,
     "menu": listMenuJSON(value.menu)]
}

func listSelections(_ value: Object) -> ListSelections {
    readListSelections(json: (value["saved_json"] as? String).map { Data($0.utf8) },
        browseLayout: phoneLayouts[value["browse_layout"] as? String ?? "Tiles"]!)
}

func runPhoneLists(_ path: String) throws {
    let file = try JSONSerialization.jsonObject(with: Data(contentsOf: URL(fileURLWithPath: path))) as! Object
    let rows = (file["rows"] as! [Object]).map { row in
        ListRowFacts(name: text(row, "name"), date: (row["date"] as? NSNumber)?.int64Value)
    }
    for c in file["cases"] as! [Object] {
        let browse = phoneLayouts[c["browse_layout"] as? String ?? "Tiles"]!
        var selections = listSelections(c)
        for (key, change) in c["changes"] as? [String: Object] ?? [:] {
            let list = phoneLists[key]!
            if let sort = change["sort"] as? String {
                selections = selections.selectSort(list: list, sort: phoneSorts[sort]!)
            }
            if let layout = change["layout"] as? String {
                selections = selections.selectLayout(list: list, layout: phoneLayouts[layout]!)
            }
        }
        let restored = readListSelections(json: selections.write(), browseLayout: browse)
        for list in phoneLists.values {
            precondition(restored.sort(list: list) == selections.sort(list: list))
            precondition(restored.layout(list: list) == selections.layout(list: list))
        }
        for (key, settings) in c["state"] as? [String: Object] ?? [:] {
            precondition(restored.sort(list: phoneLists[key]!) == phoneSorts[text(settings, "sort")]!)
            precondition(restored.layout(list: phoneLists[key]!) == phoneLayouts[text(settings, "layout")]!)
        }
        let result = listArrangement(list: phoneLists[text(c, "list")]!, rows: Array(rows.prefix(Int(number(c, "count")))),
            complete: c["complete"] as? Bool ?? true, pageOrder: flag(c, "page_order"),
            selections: restored, language: c["language"] as? String ?? "en")
        precondition(equal(arrangementJSON(result), c["expected"]!), text(c, "name"))
    }
    let libraryLists: [String: LibraryList] = ["Artists": .artists, "Releases": .releases,
        "Tracks": .tracks, "Playlists": .playlists]
    for c in file["library_cases"] as! [Object] {
        let state = LibraryMenuState(sort: phoneSorts[text(c, "sort")]!, show: listShows[text(c, "show")]!,
            layout: phoneLayouts[text(c, "layout")]!, rowCount: UInt32(number(c, "row_count")),
            selectableCount: UInt32(number(c, "selectable_count")), selecting: flag(c, "selecting"))
        let list = libraryLists[text(c, "list")]!
        let menu = libraryListMenu(list: list, state: state, language: c["language"] as? String ?? "en")
        precondition(equal(listMenuJSON(menu), c["expected"]!), text(c, "name"))
        if let sort = c["ignored_sort"] as? String {
            let model = LibraryModel()
            _ = try model.update(event: .sort(list: list, sort: state.sort))
            let before = model.view(language: "en").lists.sorts
            let effects = try model.update(event: .sort(list: list, sort: phoneSorts[sort]!))
            precondition(effects.isEmpty)
            precondition(model.view(language: "en").lists.sorts == before)
        }
    }
    let defaults = readListSelections(json: nil, browseLayout: .tiles).write()
    precondition(readListSelections(json: defaults, browseLayout: .rows).layout(list: .browseReleases) == .rows)
}

func runRowLines(_ url: URL) throws {
    let document = try JSONSerialization.jsonObject(with: Data(contentsOf: url)) as! Object
    let lists: [String: RowList] = [
        "library_artists": .libraryArtists,
        "library_releases": .libraryReleases,
        "library_tracks": .libraryTracks,
        "library_shows": .libraryShows,
        "library_episodes": .libraryEpisodes,
        "personal_playlists": .personalPlaylists,
        "library_curators": .libraryCurators,
        "library_public_playlists": .libraryPublicPlaylists,
        "entity_page_releases": .entityPageReleases,
        "curator_page_playlists": .curatorPagePlaylists,
        "release_page": .releasePage,
        "show_page": .showPage,
        "playlist_page": .playlistPage,
        "singles_page": .singlesPage,
        "search_library": .searchLibrary,
        "search_releases": .searchReleases,
        "search_tracks": .searchTracks,
        "search_artists": .searchArtists,
        "search_backstage": .searchBackstage,
        "search_podcasts": .searchPodcasts,
        "browse_singles_groups": .browseSinglesGroups,
        "browse_tracks": .browseTracks,
        "browse_artists": .browseArtists,
        "browse_backstage": .browseBackstage,
        "browse_podcasts": .browsePodcasts,
        "queue": .queue,
        "live_items": .liveItems,
        "live_page_row": .livePageRow,
    ]
    let kinds: [String: RowItemKind] = [
        "release": .release, "show": .show, "track": .track, "episode": .episode,
        "playlist": .playlist, "publisher": .publisher, "singles_group": .singlesGroup, "live": .live,
    ]
    let states: [String: LinkState] = [
        "confirmed": .confirmed, "role_from_release": .roleFromRelease, "claim": .claim, "name": .name,
    ]
    let colors: [String: RowDotColor] = [
        "feed": .feed, "track": .track, "playlist": .playlist, "artist": .artist,
        "label": .label, "curator": .curator,
    ]
    for entry in document["cases"] as! [Object] {
        let list: RowList
        if let name = entry["list"] as? String {
            list = lists[name]!
        } else {
            let facts = entry["list"] as! Object
            precondition(facts["kind"] as? String == "browse_releases")
            list = .browseReleases(singlesOnly: facts["singles_only"] as! Bool)
        }
        let facts = entry["item"] as! Object
        let dot = (facts["dot"] as? Object).map {
            RowLineDot(color: colors[$0["color"] as! String]!, hollow: $0["hollow"] as! Bool)
        }
        let live: RowLive? = (facts["live"] as? Object).map {
            switch $0["kind"] as! String {
            case "now": return .now
            case "starts": return .starts(unixSecs: ($0["unix_secs"] as! NSNumber).int64Value)
            default: preconditionFailure("Unknown live state.")
            }
        }
        let listening: RowListening? = (facts["listening"] as? Object).map {
            switch $0["kind"] as! String {
            case "not_started": return .notStarted
            case "started": return .started(positionSecs: ($0["position_secs"] as! NSNumber).int64Value)
            case "played": return .played
            default: preconditionFailure("Unknown listening state.")
            }
        }
        let item = RowItem(
            kind: kinds[facts["kind"] as! String]!, typeWord: facts["type_word"] as? String,
            dot: dot, linkState: (facts["link_state"] as? String).map { states[$0]! },
            credit: facts["credit"] as? String, creditUnread: facts["credit_unread"] as? Bool ?? false,
            feedTitle: facts["feed_title"] as? String, itemTitle: facts["item_title"] as? String,
            count: (facts["count"] as? NSNumber)?.uint64Value, date: (facts["date"] as? NSNumber)?.int64Value,
            oldestDate: (facts["oldest_date"] as? NSNumber)?.int64Value,
            durationSecs: (facts["duration_secs"] as? NSNumber)?.int64Value, live: live, listening: listening
        )
        let actual = rowLines(list: list, item: item, language: entry["language"] as! String).map(rowLineJSON)
        precondition(equal(actual, entry["lines"]!), "\(entry["name"]!): \(actual)")
        if let look = entry["look"] as? Object {
            let expected = RowListeningLook(
                progress: (look["progress"] as? NSNumber)?.doubleValue,
                played: look["played"] as! Bool
            )
            let actualLook = rowListeningLook(item: item)
            precondition(actualLook == expected, "\(entry["name"]!): \(actualLook)")
        }
    }
    precondition(rowLines(list: .queue, item: RowItem(kind: .episode), language: "en").isEmpty)
    print("Swift binding: row-lines-cases.json passes.")
}

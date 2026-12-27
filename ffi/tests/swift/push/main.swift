import Foundation

typealias Object = [String: Any]

func group(_ text: String) -> MediumGroup {
    switch text {
    case "music": return .music
    case "podcast": return .podcast
    default: preconditionFailure("Unknown medium group.")
    }
}

func groupText(_ value: MediumGroup) -> String {
    switch value {
    case .music: return "music"
    case .podcast: return "podcast"
    }
}

func event(_ value: Object, _ stations: [PushFeed]) -> PushEvent {
    switch value["type"] as! String {
    case "inputs":
        let stationFeeds = (value["station_feeds"] as? [Object])?.map {
            PushFeed(feedGuid: $0["feed_guid"] as! String, group: group($0["group"] as! String))
        } ?? stations
        let artistFeeds = (value["artist_feeds"] as! [Object]).map {
            LibraryPushFeed(feedGuid: $0["feed_guid"] as! String, explicit: $0["explicit"] as? Bool,
                            group: group($0["group"] as! String))
        }
        return .inputs(inputs: PushInputs(nodeHasPush: value["node_has_push"] as! Bool,
                                          isAllowed: value["is_allowed"] as! Bool,
                                          showExplicit: value["show_explicit"] as! Bool,
                                          stationFeeds: stationFeeds, artistFeeds: artistFeeds,
                                          artistFeedsKnown: value["artist_feeds_known"] as! Bool))
    case "set_stations": return .setStations(on: value["on"] as! Bool)
    case "set_artists": return .setArtists(on: value["on"] as! Bool)
    case "set_bell":
        return .setBell(feedGuid: value["feed_guid"] as! String, on: value["on"] as! Bool,
                        group: group(value["group"] as! String), title: value["title"] as! String)
    case "remove_bell": return .removeBell(feedGuid: value["feed_guid"] as! String)
    case "undo_bell": return .undoBell(feedGuid: value["feed_guid"] as! String)
    default: preconditionFailure("Unknown push event.")
    }
}

func check(_ model: PushChoices, _ expected: Object, _ name: String) {
    let view = model.view()
    let fields = expected["view"] as! Object
    let feeds = (fields["notified_feeds"] as! [Object]).map {
        PushFeed(feedGuid: $0["feed_guid"] as! String, group: group($0["group"] as! String))
    }
    let bells = (fields["bells"] as! [Object]).map {
        PushBell(feedGuid: $0["feed_guid"] as! String, group: group($0["group"] as! String),
                 title: $0["title"] as! String)
    }
    precondition(view == PushView(nodeHasPush: fields["node_has_push"] as! Bool,
                                  stationsOn: fields["stations_on"] as! Bool,
                                  artistsOn: fields["artists_on"] as! Bool,
                                  notifiedFeeds: feeds, feedsKnown: fields["feeds_known"] as! Bool,
                                  bells: bells), name)
    for (guid, state) in expected["bells"] as! Object {
        precondition(model.bell(feedGuid: guid) == state as? Bool, "\(name). Bell \(guid).")
    }
    for (guid, value) in expected["groups"] as! Object {
        precondition(model.group(feedGuid: guid).map(groupText) == value as? String, "\(name). Group \(guid).")
    }
    precondition(model.toJson() == expected["json"] as! String, name)
}

let file = try JSONSerialization.jsonObject(with: Data(contentsOf: URL(fileURLWithPath: CommandLine.arguments[1]))) as! Object
let cases = file["cases"] as! [Object]
let labels = file["labels"] as! [Object]
for label in labels {
    let text = pushBellLabel(title: label["title"] as! String, language: label["language"] as! String)
    precondition(text == label["expected"] as! String, text)
    let remove = pushBellRemoveLabel(title: label["title"] as! String, language: label["language"] as! String)
    precondition(remove == label["remove"] as! String, remove)
}
for item in cases {
    let name = item["name"] as! String
    let model: PushChoices
    do {
        model = try (item["stored"] as? String).map { try PushChoices.read(json: $0) } ?? PushChoices()
        precondition(item["read_error"] as? Bool != true, name)
    } catch PushReadError.Invalid {
        precondition(item["read_error"] as? Bool == true, name)
        continue
    }
    let stations: [PushFeed] = try (item["stations"] as? String).map {
        let list = try StationList.read(baseUrl: "https://node.example", json: $0, selected: nil, language: "en")
        return pushStationFeeds(rows: list.view(language: "en").rows)
    } ?? []
    check(model, item["initial"] as! Object, name)
    for (index, step) in (item["steps"] as! [Object]).enumerated() {
        let label = "\(name), step \(index)"
        precondition(model.update(event: event(step["event"] as! Object, stations)) == step["save"] as! Bool, label)
        check(model, step, label)
        if step["read_saved"] as? Bool == true {
            let saved = try PushChoices.read(json: model.toJson())
            check(saved, step, label)
        }
    }
}
print("Push cases passed (\(cases.count) cases and \(labels.count) labels).")

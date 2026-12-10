// Runs the shared Library cases through the Swift binding.
import Foundation

typealias Object = [String: Any]
func text(_ v: Object, _ k: String) -> String { v[k] as! String }
func opaque(_ v: Any?) -> String? {
    guard let v, !(v is NSNull) else { return nil }
    return String(data: try! JSONSerialization.data(withJSONObject: v, options: [.fragmentsAllowed, .sortedKeys]), encoding: .utf8)!
}
func parsed(_ v: String?) -> Any? { v.map { try! JSONSerialization.jsonObject(with: Data($0.utf8), options: .fragmentsAllowed) } }
func kind(_ value: String) -> FollowKind {
    switch value {
    case "artistName": return .artistName
    case "artistPublisher": return .artistPublisher
    case "playlist": return .playlist
    case "curator": return .curator
    default: fatalError("Unknown follow kind: \(value)")
    }
}
func kindText(_ value: FollowKind) -> String {
    switch value {
    case .artistName: return "artistName"
    case .artistPublisher: return "artistPublisher"
    case .playlist: return "playlist"
    case .curator: return "curator"
    }
}
func follow(_ v: Object) -> Follow { Follow(kind: kind(text(v, "kind")), key: text(v, "key"), name: text(v, "name")) }
func object(_ v: Follow) -> Object { ["kind": kindText(v.kind), "key": v.key, "name": v.name] }
func libraryPublisher(_ v: Object) -> LibraryPublisher {
    LibraryPublisher(
        publisherFeedGuid: v["publisher_feed_guid"] as? String,
        remoteFeedTitle: v["remote_feed_title"] as? String,
        direction: v["direction"] as? String,
        musicFeedGuid: v["music_feed_guid"] as? String,
        remoteReleaseArtist: v["remote_release_artist"] as? String,
        remoteReleaseArtistSource: v["remote_release_artist_source"] as? String,
        twoWayValidated: v["two_way_validated"] as? Bool,
        roleAgreement: v["role_agreement"] as? String,
        publisherRel: v["publisher_rel"] as? String,
        musicRel: v["music_rel"] as? String
    )
}
func object(_ v: LibraryPublisher) -> Object {
    var result: Object = [:]
    result["publisher_feed_guid"] = v.publisherFeedGuid
    result["remote_feed_title"] = v.remoteFeedTitle
    result["direction"] = v.direction
    result["music_feed_guid"] = v.musicFeedGuid
    result["remote_release_artist"] = v.remoteReleaseArtist
    result["remote_release_artist_source"] = v.remoteReleaseArtistSource
    result["two_way_validated"] = v.twoWayValidated
    result["role_agreement"] = v.roleAgreement
    result["publisher_rel"] = v.publisherRel
    result["music_rel"] = v.musicRel
    return result
}
func libraryArtistInputs(_ v: Object) -> LibraryArtistInputs {
    LibraryArtistInputs(
        releaseArtist: v["releaseArtist"] as? String,
        releaseArtistSource: v["releaseArtistSource"] as? String,
        publishers: (v["publishers"] as! [Object]).map(libraryPublisher)
    )
}
func object(_ v: LibraryArtistInputs) -> Object {
    var result: Object = [:]
    result["releaseArtist"] = v.releaseArtist
    result["releaseArtistSource"] = v.releaseArtistSource
    result["publishers"] = v.publishers.map(object)
    return result
}
func libraryTrack(_ v: Object) -> LibraryTrack {
    LibraryTrack(
        feedGuid: text(v, "feedGuid"),
        trackGuid: text(v, "trackGuid"),
        title: text(v, "title"),
        artist: text(v, "artist"),
        artistInputs: (v["artistInputs"] as? Object).map(libraryArtistInputs),
        releaseTitle: text(v, "releaseTitle"),
        typeWord: text(v, "typeWord"),
        releaseKind: v["releaseKind"] as? String,
        trackCount: (v["trackCount"] as? NSNumber)?.int64Value,
        source: opaque(v["source"]),
        medium: v["medium"] as? String,
        podcastGuid: v["podcastGuid"] as? String,
        valueBlocks: opaque(v["valueBlocks"]),
        releaseDate: (v["releaseDate"] as? NSNumber)?.int64Value,
        artworkUrl: v["artworkURL"] as? String,
        durationSeconds: (v["durationSeconds"] as? NSNumber)?.int64Value,
        audioUrl: text(v, "audioURL"),
        match: v["match"] as? String,
        itemGuid: v["itemGuid"] as? String,
        channelValueBlocks: opaque(v["channelValueBlocks"])
    )
}
func object(_ v: LibraryTrack) -> Object {
    var result: Object = [:]
    result["feedGuid"] = v.feedGuid
    result["trackGuid"] = v.trackGuid
    result["title"] = v.title
    result["artist"] = v.artist
    result["artistInputs"] = v.artistInputs .map(object)
    result["releaseTitle"] = v.releaseTitle
    result["typeWord"] = v.typeWord
    result["releaseKind"] = v.releaseKind
    result["trackCount"] = v.trackCount
    result["source"] = parsed(v.source)
    result["medium"] = v.medium
    result["podcastGuid"] = v.podcastGuid
    result["valueBlocks"] = parsed(v.valueBlocks)
    result["releaseDate"] = v.releaseDate
    result["artworkURL"] = v.artworkUrl
    result["durationSeconds"] = v.durationSeconds
    result["audioURL"] = v.audioUrl
    result["match"] = v.match
    result["itemGuid"] = v.itemGuid
    result["channelValueBlocks"] = parsed(v.channelValueBlocks)
    return result
}
func libraryRelease(_ v: Object) -> LibraryRelease {
    LibraryRelease(
        feedGuid: text(v, "feedGuid"),
        title: text(v, "title"),
        artist: text(v, "artist"),
        artistInputs: (v["artistInputs"] as? Object).map(libraryArtistInputs),
        typeWord: text(v, "typeWord"),
        releaseKind: v["releaseKind"] as? String,
        trackCount: (v["trackCount"] as? NSNumber)?.int64Value,
        source: opaque(v["source"]),
        medium: v["medium"] as? String,
        podcastGuid: v["podcastGuid"] as? String,
        valueBlocks: opaque(v["valueBlocks"]),
        releaseDate: (v["releaseDate"] as? NSNumber)?.int64Value,
        artworkUrl: v["artworkURL"] as? String,
        tracks: (v["tracks"] as! [Object]).map(libraryTrack)
    )
}
func object(_ v: LibraryRelease) -> Object {
    var result: Object = [:]
    result["feedGuid"] = v.feedGuid
    result["title"] = v.title
    result["artist"] = v.artist
    result["artistInputs"] = v.artistInputs .map(object)
    result["typeWord"] = v.typeWord
    result["releaseKind"] = v.releaseKind
    result["trackCount"] = v.trackCount
    result["source"] = parsed(v.source)
    result["medium"] = v.medium
    result["podcastGuid"] = v.podcastGuid
    result["valueBlocks"] = parsed(v.valueBlocks)
    result["releaseDate"] = v.releaseDate
    result["artworkURL"] = v.artworkUrl
    result["tracks"] = v.tracks.map(object)
    return result
}
func bytes(_ v: Object, _ key: String, _ root: URL) -> Data? {
    if let name = v[key + "_fixture"] as? String { return try! Data(contentsOf: root.appendingPathComponent("library/" + name)) }
    if v.keys.contains(key + "_text") { return (v[key + "_text"] as? String).map { Data($0.utf8) } }
    return v[key].map { try! JSONSerialization.data(withJSONObject: $0, options: .fragmentsAllowed) }
}
func event(_ v: Object, _ root: URL) -> LibraryEvent {
    switch text(v, "type") {
    case "load": return .load(library: bytes(v, "library", root), follows: bytes(v, "follows", root))
    case "add_release": return .addRelease(release: libraryRelease(v["release"] as! Object))
    case "add_track": return .addTrack(track: libraryTrack(v["track"] as! Object))
    case "remove_release": return .removeRelease(feedGuid: text(v, "feed_guid"))
    case "remove_track": return .removeTrack(trackGuid: text(v, "track_guid"))
    case "set_artist_inputs": return .setArtistInputs(feedGuid: text(v, "feed_guid"), inputs: libraryArtistInputs(v["inputs"] as! Object))
    case "follow": return .follow(follow: follow(v["follow"] as! Object))
    case "unfollow": return .unfollow(kind: kind(text(v, "kind")), key: text(v, "key"))
    case "sort": return .sort(list: list(text(v, "list")), sort: sort(text(v, "sort")))
    case "saved_filter": return .savedFilter(text: text(v, "text"))
    case "search": return .search(text: text(v, "text"))
    case "search_message": return .searchMessage(shown: v["shown"] as! Bool)
    case "closed": return .closed
    case "app_paused": return .appPaused
    case "app_resumed": return .appResumed
    default: fatalError("Unknown Library event: \(v)")
    }
}
func object(_ e: LibraryEffect) -> Object {
    switch e {
    case .saveLibrary(let json): return ["type": "save_library", "json": try! JSONSerialization.jsonObject(with: json)]
    case .saveFollows(let json): return ["type": "save_follows", "json": try! JSONSerialization.jsonObject(with: json)]
    }
}
func list(_ s: String) -> LibraryList {
    switch s { case "Artists": return .artists; case "Releases": return .releases; case "Tracks": return .tracks; default: fatalError(s) }
}
func sort(_ s: String) -> ListSort {
    switch s { case "Newest": return .newest; case "Oldest": return .oldest; case "AToZ": return .aToZ; case "ZToA": return .zToA; default: fatalError(s) }
}
func sortText(_ s: ListSort) -> String {
    switch s { case .newest: return "Newest"; case .oldest: return "Oldest"; case .aToZ: return "AToZ"; case .zToA: return "ZToA" }
}
func object(_ r: LibraryArtistRow) -> Object {
    let kind: String
    switch r.kind { case .stated: kind = "Stated"; case .inferred: kind = "Inferred"; case .names: kind = "Names"; case .other: kind = "Other"; case .noArtist: kind = "NoArtist" }
    var route: Any = NSNull()
    if let v = r.route {
        switch v {
        case .name(let key, let name): route = ["Name": ["key": key, "name": name]]
        case .publisher(let guid, let name): route = ["Publisher": ["feed_guid": guid, "name": name]]
        }
    }
    return ["id": r.id, "title": r.title, "kind": kind, "route": route, "sort_date": r.sortDate.map { $0 as Any } ?? NSNull(), "feed_guids": r.feedGuids, "release_ids": r.releaseIds, "single_track_ids": r.singleTrackIds]
}
func object(_ r: LibrarySearchRow) -> Object {
    switch r {
    case .release(let id, let release, let matched): return ["kind": "release", "id": id, "release": object(release), "matched_track": matched.map { $0 as Any } ?? NSNull()]
    case .track(let id, let track): return ["kind": "track", "id": id, "track": object(track)]
    }
}
func object(_ v: LibraryListsView) -> Object {
    ["sorts": v.sorts.map(sortText), "releases": v.releases.map(object), "tracks": v.tracks.map(object),
     "artists": v.artists.map(object), "sections": v.sections.map { $0.map { ["letter": $0.letter, "ids": $0.ids] as Object } },
     "missing": v.missing, "search": v.search.map(object), "search_missing": v.searchMissing,
     "needs_facts": v.needsFacts, "missing_feed_guids": v.missingFeedGuids]
}
precondition(libraryListSorts(list: .artists).map(sortText) == ["AToZ", "ZToA", "Newest", "Oldest"])
precondition(libraryListSorts(list: .releases).map(sortText) == ["Newest", "Oldest", "AToZ", "ZToA"])
precondition(libraryListSorts(list: .tracks).map(sortText) == ["Newest", "Oldest", "AToZ", "ZToA"])
let path = URL(fileURLWithPath: CommandLine.arguments[1])
let storedCases = (try! JSONSerialization.jsonObject(with: Data(contentsOf: path)) as! Object)["cases"] as! [Object]
let listPath = path.deletingLastPathComponent().appendingPathComponent("library-list-cases.json")
let listCases = (try! JSONSerialization.jsonObject(with: Data(contentsOf: listPath)) as! Object)["cases"] as! [Object]
let cases = storedCases + listCases
for c in cases {
    let model = LibraryModel()
    for (index, step) in (c["steps"] as! [Object]).enumerated() {
        let effects = try model.update(event: event(step["event"] as! Object, path.deletingLastPathComponent())).map(object)
        let v = model.view()
        var actual: Object = ["releases": v.releases.map(object), "singleTracks": v.singleTracks.map(object),
                              "follows": v.follows.map(object), "allTracks": v.allTracks.map(object)]
        if (step["view"] as! Object)["lists"] != nil { actual["lists"] = object(v.lists) }
        guard NSArray(array: effects).isEqual(to: step["effects"] as! [Any]),
              NSDictionary(dictionary: actual).isEqual(to: step["view"] as! Object) else {
            fatalError("Library case \(c["name"]!) step \(index): \(actual), effects \(effects)")
        }
        for r in v.releases { precondition(model.containsFeed(feedGuid: r.feedGuid)) }
        for t in v.allTracks { precondition(model.containsTrack(trackGuid: t.trackGuid)) }
        for f in v.follows { precondition(model.isFollowed(kind: f.kind, key: f.key)) }
        precondition(!model.containsFeed(feedGuid: "absent-guid"))
        precondition(!model.containsTrack(trackGuid: "absent-guid"))
        precondition(!model.isFollowed(kind: .curator, key: "absent-guid"))
    }
}
print("Library: \(cases.count) cases passed")

// Runs the shared Library cases through the Swift binding.
import Foundation

typealias Object = [String: Any]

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

func text(_ v: Object, _ k: String) -> String { v[k] as! String }
func equalJson(_ actual: Any, _ expected: Any) -> Bool {
    let left = try! JSONSerialization.data(withJSONObject: actual, options: [.sortedKeys, .fragmentsAllowed])
    let right = try! JSONSerialization.data(withJSONObject: expected, options: [.sortedKeys, .fragmentsAllowed])
    return left == right
}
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
    case "release": return .release
    default: fatalError("Unknown follow kind: \(value)")
    }
}
func kindText(_ value: FollowKind) -> String {
    switch value {
    case .artistName: return "artistName"
    case .artistPublisher: return "artistPublisher"
    case .playlist: return "playlist"
    case .curator: return "curator"
    case .release: return "release"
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
        isExplicit: v["isExplicit"] as? Bool ?? false,
        group: (v["group"] as? String) == "podcast" ? .podcast : .music,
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
        pubDate: (v["pubDate"] as? NSNumber)?.int64Value,
        artworkUrl: v["artworkURL"] as? String,
        durationSeconds: (v["durationSeconds"] as? NSNumber)?.int64Value,
        audioUrl: text(v, "audioURL"),
        candidates: readCandidates(v, url: text(v, "audioURL")), versions: [],
        match: v["match"] as? String,
        itemGuid: v["itemGuid"] as? String,
        channelValueBlocks: opaque(v["channelValueBlocks"])
    )
}
func object(_ v: LibraryTrack) -> Object {
    var result: Object = [:]
    if v.group == .podcast { result["group"] = "podcast" }
    if v.isExplicit { result["isExplicit"] = true }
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
    result["pubDate"] = v.pubDate
    result["artworkURL"] = v.artworkUrl
    result["durationSeconds"] = v.durationSeconds
    result["audioURL"] = v.audioUrl
    result["candidates"] = v.candidates.map(candidateJSON)
    result["match"] = v.match
    result["itemGuid"] = v.itemGuid
    result["channelValueBlocks"] = parsed(v.channelValueBlocks)
    return result
}
func libraryRelease(_ v: Object) -> LibraryRelease {
    LibraryRelease(
        isExplicit: v["isExplicit"] as? Bool ?? false,
        group: (v["group"] as? String) == "podcast" ? .podcast : .music,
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
        tracks: (v["tracks"] as! [Object]).map(libraryTrack),
        removedEpisodes: v["removedEpisodes"] as? [String] ?? []
    )
}
func object(_ v: LibraryRelease) -> Object {
    var result: Object = [:]
    if v.group == .podcast { result["group"] = "podcast" }
    if v.isExplicit { result["isExplicit"] = true }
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
    if !v.removedEpisodes.isEmpty { result["removedEpisodes"] = v.removedEpisodes }
    return result
}
func bytes(_ v: Object, _ key: String, _ root: URL) -> Data? {
    if let name = v[key + "_fixture"] as? String { return try! Data(contentsOf: root.appendingPathComponent("library/" + name)) }
    if v.keys.contains(key + "_text") { return (v[key + "_text"] as? String).map { Data($0.utf8) } }
    return v[key].map { try! JSONSerialization.data(withJSONObject: $0, options: .fragmentsAllowed) }
}
func event(_ v: Object, _ root: URL) -> LibraryEvent {
    switch text(v, "type") {
    case "node_options": return .nodeOptions(options: nodeOptions(status: 200, body: try! JSONSerialization.data(withJSONObject: v["body"]!)))
    case "read_artist_facts": return .readArtistFacts(nowMs: (v["now_ms"] as! NSNumber).uint64Value, unixSecs: (v["unix_secs"] as! NSNumber).int64Value, refresh: v["refresh"] as! Bool)
    case "read_public_data": return .readPublicData(nowMs: (v["now_ms"] as! NSNumber).uint64Value, unixSecs: (v["unix_secs"] as! NSNumber).int64Value)
    case "filter":
        let filter = (v["filter"] as? Object).map { value in
            let fields = value["fields"] as! Object
            return ListFilter(showExplicit: value["show_explicit"] as? Bool ?? false, text: text(value, "text"), fields: FilterFields(
                search: fields["search"] as! [String: [String]],
                lists: fields["lists"] as! [String: [String: [String]]]))
        }
        return .filter(filter: filter)
    case "public_playlists_filter": return .publicPlaylistsFilter(on: v["on"] as! Bool)
    case "push_artists": return .pushArtists(on: v["on"] as! Bool, nowMs: (v["now_ms"] as! NSNumber).uint64Value, unixSecs: (v["unix_secs"] as! NSNumber).int64Value)
    case "auto_download_podcasts": return .autoDownloadPodcasts(on: v["on"] as! Bool, nowMs: (v["now_ms"] as! NSNumber).uint64Value, unixSecs: (v["unix_secs"] as! NSNumber).int64Value)
    case "read_followed_feeds": return .readFollowedFeeds(nowMs: (v["now_ms"] as! NSNumber).uint64Value, unixSecs: (v["unix_secs"] as! NSNumber).int64Value, refresh: v["refresh"] as! Bool)
    case "response": return .response(request: (v["request"] as! NSNumber).uint64Value, status: (v["status"] as! NSNumber).uint16Value, retryAfter: v["retry_after"] as? String, body: try! JSONSerialization.data(withJSONObject: v["body"]!), nowMs: (v["now_ms"] as! NSNumber).uint64Value)
    case "network_failed": return .networkFailed(request: (v["request"] as! NSNumber).uint64Value)
    case "clock": return .clock(nowMs: (v["now_ms"] as! NSNumber).uint64Value, unixSecs: (v["unix_secs"] as! NSNumber).int64Value, dayStartSecs: (v["day_start_secs"] as? NSNumber)?.int64Value ?? 0)
    case "played": return .played(trackGuid: text(v, "track_guid"), playedMs: (v["played_ms"] as! NSNumber).uint64Value, durationMs: (v["duration_ms"] as? NSNumber)?.uint64Value)
    case "mark_heard": return .markHeard(rowId: text(v, "row_id"))
    case "undo_mark_heard": return .undoMarkHeard(rowId: text(v, "row_id"))
    case "add": return .add(items: addItems(v["items"] as! Object))
    case "add_batch": return .addBatch(undo: (v["undo"] as! NSNumber).uint64Value,
        items: (v["items"] as! [Object]).map(addItems))
    case "undo_add_batch": return .undoAddBatch(undo: (v["undo"] as! NSNumber).uint64Value,
        laterDownloads: v["later_downloads"] as! [String])
    case "load": return .load(library: bytes(v, "library", root), follows: bytes(v, "follows", root))
    case "add_release": return .addRelease(release: libraryRelease(v["release"] as! Object))
    case "add_track": return .addTrack(track: libraryTrack(v["track"] as! Object))
    case "remove_release": return .removeRelease(feedGuid: text(v, "feed_guid"))
    case "remove_track": return .removeTrack(trackGuid: text(v, "track_guid"))
    case "restore_episodes": return .restoreEpisodes(release: libraryRelease(v["release"] as! Object),
        trackGuids: v["track_guids"] as! [String])
    case "private_fetch": return privateFetch(v)
    case "set_artist_inputs": return .setArtistInputs(feedGuid: text(v, "feed_guid"), inputs: libraryArtistInputs(v["inputs"] as! Object))
    case "follow": return .follow(follow: follow(v["follow"] as! Object))
    case "unfollow": return .unfollow(kind: kind(text(v, "kind")), key: text(v, "key"))
    case "sort": return .sort(list: list(text(v, "list")), sort: sort(text(v, "sort")))
    case "podcast_view": return .podcastView(view: text(v, "view") == "episodes" ? .episodes : .shows)
    case "search": return .search(text: text(v, "text"))
    case "search_message": return .searchMessage(shown: v["shown"] as! Bool)
    case "closed": return .closed
    case "app_paused": return .appPaused
    case "app_resumed": return .appResumed
    default: fatalError("Unknown Library event: \(v)")
    }
}

func privateFetch(_ v: Object) -> LibraryEvent {
    let url = "https://example.org/private.xml"
    let now = (v["now_ms"] as! NSNumber).uint64Value
    let releaseID = v["release_id"] as? String
    let step = releaseID != nil ? privateFeedAdd(url: url, nowMs: now) : privateFeedRefresh(source:
        PrivateFeedSource(url: url, etag: nil, lastModified: nil, lastFetch: v["previous_fetch"] as? Double,
                          lastResult: nil), nowMs: now)
    let outcome: PrivateFeedOutcome
    switch step {
    case .done(let value): outcome = value
    case .request(let request):
        let response = PrivateFeedResponse.http(status: (v["status"] as? NSNumber)?.uint16Value ?? 200,
            etag: nil, lastModified: nil, body: Data((v["body"] as? String ?? "").utf8))
        outcome = privateFeedFinish(request: request, response: response)
    }
    let ids = v["track_ids"] as! [String]
    if let releaseID {
        return .addPrivateFeed(feed: outcome.feed!, source: outcome.source, releaseId: releaseID, trackIds: ids)
    }
    return .applyPrivateFeed(feedGuid: "private:show", outcome: outcome,
                             downloadedTrackKeys: v["downloaded"] as? [String] ?? [], trackIds: ids)
}

func showState(_ payload: Object) -> Object {
    let releases = (payload["releases"] as! [Object]).map { release -> Object in
        ["feed": text(release, "feedGuid"),
         "tracks": (release["tracks"] as! [Object]).map { text($0, "trackGuid") },
         "removed": release["removedEpisodes"] as? [String] ?? []]
    }
    let singles = (payload["singleTracks"] as! [Object]).map { text($0, "trackGuid") }
    return ["releases": releases, "singles": singles]
}
func followsWithoutPush(_ stored: Object) -> Object {
    var result = stored
    result["follows"] = (stored["follows"] as! [Object]).map { follow in
        follow.filter { $0.key != "pushFeeds" }
    }
    return result
}

func object(_ e: LibraryEffect) -> Object {
    switch e {
    case .send(let request, let url): return ["type": "send", "request": request, "url": url]
    case .wakeAt(let at): return ["type": "wake_at", "at_ms": at]
    case .saveLibrary(let json): return ["type": "save_library", "json": try! JSONSerialization.jsonObject(with: json)]
    case .saveFollows(let json): return ["type": "save_follows", "json": try! JSONSerialization.jsonObject(with: json)]
    case .download(let tracks): return ["type": "download", "tracks": tracks.map(\.trackGuid)]
    }
}
func list(_ s: String) -> LibraryList {
    switch s { case "Artists": return .artists; case "Releases": return .releases; case "Tracks": return .tracks; case "Playlists": return .playlists; default: fatalError(s) }
}
func sort(_ s: String) -> ListSort {
    switch s { case "Newest": return .newest; case "Oldest": return .oldest; case "AToZ": return .aToZ; case "ZToA": return .zToA; case "PageOrder": return .pageOrder; case "PageOrderReversed": return .pageOrderReversed; case "Relevance": return .relevance; default: fatalError(s) }
}
func sortText(_ s: ListSort) -> String {
    switch s { case .newest: return "Newest"; case .oldest: return "Oldest"; case .aToZ: return "AToZ"; case .zToA: return "ZToA"; case .pageOrder: return "PageOrder"; case .pageOrderReversed: return "PageOrderReversed"; case .relevance: return "Relevance" }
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
    return ["id": r.id, "is_explicit": r.isExplicit, "title": r.title, "artwork_url": r.artworkUrl.map { $0 as Any } ?? NSNull(), "cover_image_urls": r.coverImageUrls, "kind": kind, "route": route, "sort_date": r.sortDate.map { $0 as Any } ?? NSNull(), "feed_guids": r.feedGuids, "release_ids": r.releaseIds, "single_track_ids": r.singleTrackIds, "link_state": r.linkState.map { linkStateText($0) as Any } ?? NSNull()]
}
func linkStateText(_ state: LinkState) -> String {
    switch state { case .confirmed: return "confirmed"; case .roleFromRelease: return "role_from_release"; case .claim: return "claim"; case .name: return "name" }
}
func object(_ r: LibrarySearchRow) -> Object {
    switch r {
    case .release(let id, let release, let matched): return ["kind": "release", "id": id, "release": object(release), "matched_track": matched.map { $0 as Any } ?? NSNull()]
    case .track(let id, let track): return ["kind": "track", "id": id, "track": object(track)]
    }
}
func object(_ v: LibraryListsView, expected: Object) -> Object {
    func withLines(_ rows: [Object], _ key: String, _ lines: [[RowLine]]) -> [Object] {
        let expectedRows = expected[key] as! [Object]
        return zip(rows, lines).enumerated().map { index, pair in
            var row = pair.0
            if index < expectedRows.count && expectedRows[index]["lines"] != nil {
                row["lines"] = pair.1.map(rowLineJSON)
            }
            return row
        }
    }
    return ["sorts": v.sorts.map(sortText), "releases": v.releases.map(object), "tracks": v.tracks.map(object),
     "artists": withLines(v.artists.map(object), "artists", v.artists.map(\.lines)),
     "public_rows": withLines(v.publicRows.map(object), "public_rows", v.publicRows.map(\.lines)), "sections": v.sections.map { $0.map { ["letter": $0.letter, "ids": $0.ids] as Object } },
     "search": v.search.map(object),
     "needs_facts": v.needsFacts, "missing_feed_guids": v.missingFeedGuids]
}
func segmentText(_ s: LibrarySegment) -> String {
    switch s { case .new: return "new"; case .artists: return "artists"; case .releases: return "releases"; case .tracks: return "tracks"; case .playlists: return "playlists"; case .podcasts: return "podcasts" }
}
func viewText(_ v: PodcastView) -> String { v == .shows ? "shows" : "episodes" }
/// Gives the compact form of the ADR 0151 lists that `library-podcast-cases.json` compares.
func podcasts(_ model: LibraryModel, _ v: LibraryView) -> Object {
    let p = v.lists.podcasts
    var pages: Object = [:]
    for row in p.shows { pages[row.feedGuid] = model.showEpisodes(feedGuid: row.feedGuid).map(\.trackGuid) }
    return ["segments": v.lists.segments.map(segmentText),
            "music": ["releases": v.lists.releases.map(\.feedGuid), "tracks": v.lists.tracks.map(\.trackGuid), "artists": v.lists.artists.map(\.title)] as Object,
            "views": p.views.map(viewText), "view": viewText(p.view),
            "shows": p.shows.map { ["feed_guid": $0.feedGuid, "title": $0.title, "artist": $0.artist, "artwork_url": $0.artworkUrl.map { $0 as Any } ?? NSNull(), "is_saved_show": $0.isSavedShow, "is_explicit": $0.isExplicit, "episode_count": $0.episodeCount] as Object },
            "episodes": p.episodes.map(\.trackGuid), "shows_empty": p.showsEmpty, "episodes_empty": p.episodesEmpty, "show_pages": pages]
}
func runNameCases(_ path: URL) throws {
    let file = try JSONSerialization.jsonObject(with: Data(contentsOf: path)) as! Object
    for c in file["cases"] as! [Object] {
        for key in ["owner", "source"] { precondition(!text(c, key).isEmpty) }
        let model = LibraryModel()
        let library = try JSONSerialization.data(withJSONObject: c["library"]!)
        _ = try model.update(event: .load(library: library, follows: nil))
        for query in c["queries"] as! [Object] {
            let field: LibraryNameField
            switch text(query, "field") {
            case "artist": field = .artist
            case "release": field = .release
            default: fatalError("Unknown Library name field")
            }
            let prefix = text(query, "prefix")
            let actual = model.fieldNames(field: field, prefix: prefix).map { ["id": $0.id, "name": $0.name, "is_explicit": $0.isExplicit] }
            precondition(equalJson(actual, query["expected"]!), "\(text(c, "name")): \(field) \(prefix)")
        }
    }
}

func queueToolReasonKey(_ reason: QueueToolReason) -> String {
    switch reason {
    case .libraryNotRead: return "library_not_read"
    case .noAlbumInLibrary: return "no_album_in_library"
    case .allAlbumsInQueue: return "all_albums_in_queue"
    case .noCurrentItem: return "no_current_item"
    case .episode: return "episode"
    case .artistReleasesInQueue: return "artist_releases_in_queue"
    case .albumInQueue: return "album_in_queue"
    case .nothingToAdd: return "nothing_to_add"
    case .historyEmpty: return "history_empty"
    }
}

func runQueueMoreCases(_ fixture: Object) throws {
    let releases = fixture["releases"] as! [Object]
    func load(_ saved: [String]) throws -> LibraryModel {
        let library = try JSONSerialization.data(withJSONObject: [
            "releases": releases.filter { saved.contains(text($0, "feedGuid")) },
            "singleTracks": [],
        ])
        let model = LibraryModel()
        _ = try model.update(event: .load(library: library, follows: nil))
        return model
    }
    func item(_ value: Object) -> QueueItem {
        QueueItem(isExplicit: value["isExplicit"] as? Bool ?? false, group: group(value), id: text(value, "id"),
                  feedGuid: text(value, "feedGuid"), trackGuid: text(value, "trackGuid"),
                  title: text(value, "title"), artist: value["artist"] as? String, imageUrl: nil,
                  audioUrl: text(value, "audioURL"), candidates: [], versions: [], durationSeconds: nil)
    }
    for c in fixture["cases"] as! [Object] {
        let name = text(c, "name")
        let model = c["load"] as? Bool == false ? LibraryModel() : try load(c["saved"] as! [String])
        let show = c["show_explicit"] as? Bool ?? false
        _ = try model.update(event: .filter(filter: ListFilter(showExplicit: show, text: "", fields: FilterFields(search: [:], lists: [:]))))
        let queue = PlaybackQueue()
        _ = queue.update(event: .explicitItems(show: show, playing: false))
        _ = queue.update(event: .startContext(items: (c["context"] as! [Object]).map(item),
                                             index: (c["context_index"] as? UInt32) ?? 0,
                                             title: nil, clearUpNext: false, page: nil))
        _ = queue.update(event: .addToQueue(items: (c["up_next"] as! [Object]).map(item), startIfIdle: nil))
        if c["play_up_next"] as? Bool == true {
            _ = queue.update(event: .playRow(section: .upNext, index: 0))
        }
        let expected = c["expected"] as! Object
        let actualAlbum: QueueMoreAlbum?
        let artist: LibraryRelease?
        switch model.queueMore(queue: queue, albumTitle: c["album_title"] as? String) {
        case let .album(album, artistRelease):
            (actualAlbum, artist) = (album, artistRelease)
        case let .artist(release):
            (actualAlbum, artist) = (nil, release)
        case let .notAvailable(reason):
            precondition(queueToolReasonKey(reason) == text(c, "reason"), name)
            (actualAlbum, artist) = (nil, nil)
        }
        precondition((actualAlbum == nil && artist == nil) == (c["reason"] is String), name)
        let album = expected["album"] as? Object
        precondition((actualAlbum == nil) == (album == nil), name)
        if let actual = actualAlbum, let album {
            precondition(actual.feedGuid == text(album, "feed_guid"), name)
            precondition(actual.title == album["title"] as? String, name)
            precondition((actual.release != nil) == (album["in_library"] as! Bool), name)
            var release = actual.release
            if let tracks = expected["album_tracks"] as? [String] {
                precondition(release?.tracks.map(\.trackGuid) == tracks, name)
            }
            if c["read_album"] as? Bool == true {
                release = try load([actual.feedGuid]).view(language: "en").releases.first!
            }
            let tracks = try release.map { try queueMoreTracks(tracks: $0.tracks, queue: queue) } ?? []
            precondition(tracks.map(\.trackGuid) == expected["other_tracks"] as! [String], name)
        }
        precondition(artist?.feedGuid == expected["artist_release"] as? String, name)
        if let tracks = expected["artist_tracks"] as? [String] {
            precondition(artist?.tracks.map(\.trackGuid) == tracks, name)
        }
    }
}

func runRandomAlbumCases(_ fixture: Object) throws {
    let releases = fixture["releases"] as! [Object]
    for c in fixture["cases"] as! [Object] {
        let name = text(c, "name")
        let saved = c["saved"] as! [String]
        let library = try JSONSerialization.data(withJSONObject: [
            "releases": releases.filter { saved.contains(text($0, "feedGuid")) },
            "singleTracks": [],
        ])
        let model = LibraryModel()
        if c["load"] as? Bool != false {
            _ = try model.update(event: .load(library: library, follows: nil))
        }
        let show = c["show_explicit"] as? Bool ?? false
        _ = try model.update(event: .filter(filter: ListFilter(showExplicit: show, text: "", fields: FilterFields(search: [:], lists: [:]))))
        let eligible = Set(c["eligible"] as! [String])
        let queued = c["queued"] as! [String]
        var found = Set<String>()
        for seed in 0..<200 {
            switch model.randomAlbum(queueFeedGuids: queued, seed: UInt64(seed)) {
            case let .available(release):
                precondition(!eligible.isEmpty, name)
                if seed == 0 {
                    precondition(release.feedGuid == text(c, "expected"), name)
                    let stored = releases.first { text($0, "feedGuid") == release.feedGuid }!
                    let tracks = c["expected_tracks"] as? [String] ?? (stored["tracks"] as! [Object])
                        .filter { !text($0, "audioURL").isEmpty || ($0["candidates"] as? [Object])?.isEmpty == false }
                        .map { text($0, "trackGuid") }
                    precondition(release.tracks.map(\.trackGuid) == tracks, name)
                }
                found.insert(release.feedGuid)
            case let .notAvailable(reason):
                precondition(eligible.isEmpty && c["expected"] is NSNull, name)
                precondition(queueToolReasonKey(reason) == text(c, "reason"), name)
            }
        }
        precondition(found == eligible, name)
    }
}

func liveTabRow(_ row: Object, _ fields: Object, group: MediumGroup) -> LiveTabRow {
    let section: LiveTabSection
    switch text(row, "section") {
    case "live_now": section = .liveNow
    case "starting_soon": section = .startingSoon
    case "recently_live": section = .recentlyLive
    default: preconditionFailure("Unknown Live tab section.")
    }
    let id = text(row, "id")
    let url = text(fields, "stream_url")
    return LiveTabRow(isExplicit: true, group: group, status: section == .liveNow ? "live" : "pending",
                      added: true, id: id, section: section, feedGuid: text(row, "feed_guid"), title: "Title of \(id)",
                      feedTitle: text(fields, "feed_title"), imageUrl: text(fields, "image_url"),
                      scheduledStart: (fields["scheduled_start"] as! NSNumber).int64Value,
                      scheduledEnd: (fields["scheduled_end"] as! NSNumber).int64Value, streamUrl: url,
                      candidates: readCandidates(fields["media"] as! Object, url: url),
                      versions: readCandidates(fields["alternate_media"] as! Object, url: url),
                      liveValues: [LiveValueTag(uri: text(fields, "live_value_uri"),
                                                protocol: text(fields, "live_value_protocol"))],
                      showsLiveDot: section == .liveNow, canPlay: section != .startingSoon)
}

func runLiveRowCases(_ root: URL) throws {
    let file = root.appendingPathComponent("library/live-row-cases.json")
    let fixture = try JSONSerialization.jsonObject(with: Data(contentsOf: file)) as! Object
    let fields = fixture["row_fields"] as! Object
    func rows(_ key: String, group: MediumGroup = .podcast) -> [LiveTabRow] {
        (fixture[key] as! [Object]).map { liveTabRow($0, fields, group: group) }
    }

    let baseUrl = "https://node.example"
    let model = LibraryModel.withBaseUrl(baseUrl: baseUrl)
    var tab = LiveTabList(baseUrl: baseUrl).view(language: "en")
    tab.liveNow = rows("live_now")
    tab.startingSoon = rows("starting_soon")
    tab.recentlyLive = rows("recently_live")
    tab.music.liveNow = rows("music", group: .music)
    tab.podcasts.liveNow = rows("podcasts")
    let candidates = tab.liveNow + tab.startingSoon
    for c in fixture["cases"] as! [Object] {
        for input in c["events"] as? [Object] ?? [] {
            _ = try model.update(event: event(input, root))
        }
        let result = model.liveRows(follow: follow(c["follow"] as! Object), liveTab: tab)
        let expected = (c["expected"] as! [String]).map { id in candidates.first { $0.id == id }! }
        precondition(result == expected, text(c, "name"))
    }
}

do {
    let model = LibraryModel()
    let revision = model.viewRevision()
    _ = try model.update(event: .sort(list: .releases, sort: .newest))
    precondition(model.viewRevision() == revision)
    _ = try model.update(event: .sort(list: .releases, sort: .oldest))
    precondition(model.viewRevision() != revision)
}
precondition(libraryListSorts(list: .artists).map(sortText) == ["AToZ", "ZToA", "Newest", "Oldest"])
precondition(libraryListSorts(list: .releases).map(sortText) == ["Newest", "Oldest", "AToZ", "ZToA"])
precondition(libraryListSorts(list: .tracks).map(sortText) == ["Newest", "Oldest", "AToZ", "ZToA"])
let path = URL(fileURLWithPath: CommandLine.arguments[1])
let storedCases = (try! JSONSerialization.jsonObject(with: Data(contentsOf: path)) as! Object)["cases"] as! [Object]
let listPath = path.deletingLastPathComponent().appendingPathComponent("library-list-cases.json")
let listFixture = try JSONSerialization.jsonObject(with: Data(contentsOf: listPath)) as! Object
let listCases = listFixture["cases"] as! [Object]
try runRandomAlbumCases(listFixture["random_album"] as! Object)
try runQueueMoreCases(listFixture["queue_more"] as! Object)
let extraPath = path.deletingLastPathComponent().appendingPathComponent("library-read-add-cases.json")
let extra = try! JSONSerialization.jsonObject(with: Data(contentsOf: extraPath)) as! Object
let publicPath = path.deletingLastPathComponent().appendingPathComponent("library-public-cases.json")
let publicCases = (try! JSONSerialization.jsonObject(with: Data(contentsOf: publicPath)) as! Object)["cases"] as! [Object]
let podcastPath = path.deletingLastPathComponent().appendingPathComponent("library-podcast-cases.json")
let podcastCases = (try! JSONSerialization.jsonObject(with: Data(contentsOf: podcastPath)) as! Object)["cases"] as! [Object]
try runNameCases(path.deletingLastPathComponent().appendingPathComponent("library-name-cases.json"))
try runLiveRowCases(path.deletingLastPathComponent())
let batchPath = path.deletingLastPathComponent().appendingPathComponent("library-batch-cases.json")
let batchCases = (try JSONSerialization.jsonObject(with: Data(contentsOf: batchPath)) as! Object)["cases"] as! [Object]
for c in batchCases {
    let model = LibraryModel()
    for step in c["steps"] as! [Object] {
        let effects = try model.update(event: event(step["event"] as! Object, path.deletingLastPathComponent()))
        let view = model.view(language: "en")
        let actual: Object = [
            "releases": view.releases.map(\.feedGuid),
            "release_titles": view.releases.map(\.title),
            "single_tracks": view.singleTracks.map(\.trackGuid),
            "single_track_titles": view.singleTracks.map(\.title),
            "single_track_audio_urls": view.singleTracks.map(\.audioUrl),
            "all_tracks": view.allTracks.map(\.trackGuid),
            "saves": effects.filter { if case .saveLibrary = $0 { true } else { false } }.count,
        ]
        for (key, value) in actual {
            if let expected = step[key] { precondition(equalJson(value, expected), text(c, "name")) }
        }
        if let batch = step["batch"] as? Object {
            let undo = (batch["undo"] as! NSNumber).uint64Value
            precondition(model.batchCount(undo: undo) == (batch["count"] as! NSNumber).uint32Value, text(c, "name"))
            precondition(model.batchKept(undo: undo, laterDownloads: batch["later_downloads"] as! [String])
                == batch["kept"] as! [String], text(c, "name"))
        }
    }
}
print("Swift binding: \(batchCases.count) Library batch cases pass.")
func removeDownload(_ guid: String) {
    let downloads = DownloadModel()
    _ = downloads.update(event: .launch(queue: nil, pendingDeletions: nil, downloaded: [guid], podcastGuids: [guid]))
    precondition(downloads.hasDownload(trackGuid: guid))
    let effects = downloads.update(event: .cancelAndDelete(trackGuids: [guid], nowMs: 0))
    precondition(effects.contains {
        if case .deleteFiles(let guids) = $0 { return guids == [guid] }
        return false
    })
    precondition(!downloads.hasDownload(trackGuid: guid))
}

let savedShowPath = path.deletingLastPathComponent().appendingPathComponent("saved-show-cases.json")
let savedShowCases = (try JSONSerialization.jsonObject(with: Data(contentsOf: savedShowPath)) as! Object)["cases"] as! [Object]
let cases = storedCases + listCases + (extra["cases"] as! [Object]) + publicCases + podcastCases + savedShowCases
for c in cases {
    let model = LibraryModel.withBaseUrl(baseUrl: "https://node.example")
    var previous: LibraryView?
    for (index, step) in (c["steps"] as! [Object]).enumerated() {
        if let guid = step["remove_download"] as? String { removeDownload(guid) }
        let expectedView = step["view"] as? Object ?? [:]
        let effects = try model.update(event: event(step["event"] as! Object, path.deletingLastPathComponent())).map { effect in
            var result = object(effect)
            if step["show_state"] as? Bool == true, result["type"] as? String == "save_library" {
                result["json"] = showState(result["json"] as! Object)
            }
            if expectedView["artist_push_feeds"] == nil, result["type"] as? String == "save_follows" {
                result["json"] = followsWithoutPush(result["json"] as! Object)
            }
            return result
        }
        precondition(equalJson(effects, step["effects"]!), "\(text(c, "name")) step \(index) effects: \(effects)")
        let v = model.view(language: "en")
        if let count = step["new_count"] as? NSNumber {
            precondition(v.lists.new.count == count.uint32Value, text(c, "name"))
        }
        if step["view"] == nil { continue }
        if let marks = step["public_marks"] as? [Any] {
            precondition(!v.explicitUnknown)
            precondition(equalJson(v.lists.publicRows.map { [$0.id, $0.isExplicit] as [Any] }, marks))
        }
        if step["keep_saved"] as? Bool == true {
            let before = previous!
            precondition(equalJson(before.releases.map(object), v.releases.map(object)))
            precondition(equalJson(before.singleTracks.map(object), v.singleTracks.map(object)))
            precondition(equalJson(before.follows.map(object), v.follows.map(object)))
            precondition(before.followedFeeds == v.followedFeeds)
            precondition(equalJson(newView(before.lists.new), newView(v.lists.new)))
            precondition(equalJson(before.lists.publicRows.filter(\.isFollowed).map(object),
                                   v.lists.publicRows.filter(\.isFollowed).map(object)))
        }
        previous = v
        var actual: Object = ["releases": v.releases.map(object), "singleTracks": v.singleTracks.map(object),
                              "follows": v.follows.map(object), "allTracks": v.allTracks.map(object)]
        if (step["view"] as! Object)["followed_feeds_by_follow"] != nil {
            actual["followed_feeds_by_follow"] = v.followedFeedsByFollow.map { ["kind": kindText($0.kind), "key": $0.key, "feed_guids": $0.feedGuids] as Object }
        }
        if expectedView["artist_push_feeds"] != nil {
            actual["artist_push_feeds"] = v.artistPushFeeds.map {
                ["feed_guid": $0.feedGuid, "explicit": $0.explicit.map { $0 as Any } ?? NSNull(),
                 "group": $0.group == .podcast ? "podcast" : "music"] as Object
            }
        }
        if expectedView["artist_push_feeds_known"] != nil {
            actual["artist_push_feeds_known"] = v.artistPushFeedsKnown
        }
        if (step["view"] as! Object)["followed_feeds"] != nil {
            actual["followed_feeds"] = v.followedFeeds
            actual["followed_feeds_state"] = state(v.followedFeedsState)
            actual["followed_feeds_read_at"] = v.followedFeedsReadAt.map { $0 as Any } ?? NSNull()
            actual["followed_feeds_is_due"] = v.followedFeedsIsDue
        }
        if (step["view"] as! Object)["has_artist_facts"] != nil {
            actual["has_artist_facts"] = v.hasArtistFacts
            actual["artist_facts_read_at"] = v.artistFactsReadAt.map { $0 as Any } ?? NSNull()
            actual["artist_facts_state"] = state(v.artistFactsState)
            actual["has_public_data"] = v.hasPublicData
            actual["public_filter"] = filterState(v.publicFilter)
        }
        if let expectedLists = (step["view"] as! Object)["lists"] as? Object {
            actual["lists"] = object(v.lists, expected: expectedLists)
        }
        if let expectedPodcasts = (step["view"] as! Object)["podcasts"] as? Object {
            var actualPodcasts = podcasts(model, v)
            if let shows = expectedPodcasts["oldest_episode_order"] as? Object {
                let selections = readListSelections(json: Data(#"{"Episodes":{"sort":"Oldest"}}"#.utf8), browseLayout: .rows)
                var orders: Object = [:]
                for guid in shows.keys {
                    let tracks = model.showEpisodes(feedGuid: guid)
                    orders[guid] = libraryEpisodesList(tracks: tracks, selections: selections, language: "en").order
                }
                actualPodcasts["oldest_episode_order"] = orders
            }
            actual["podcasts"] = actualPodcasts
        }
        var expected = step["view"] as! Object
        if var lists = expected["lists"] as? Object {
            lists["artists"] = (lists["artists"] as! [Object]).map { row in
                var row = row
                row["cover_image_urls"] = row["cover_image_urls"] ?? [String]()
                return row
            }
            expected["lists"] = lists
        }
        guard equalJson(actual, expected) else {
            fatalError("Library case \(c["name"]!) step \(index): \(actual), effects \(effects), expected \(step)")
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

func state(_ state: ListState) -> Object {
    switch state {
    case .idle: return ["type": "idle"]
    case .loading: return ["type": "loading"]
    case .paused(let until): return ["type": "paused", "until_ms": until]
    case .failed(let text, let failure): return ["type": "failed", "text": text, "failure": failure == .transport ? "transport" : "answer"]
    }
}
func addItems(_ v: Object) -> LibraryAddItems {
    if text(v, "type") == "release" { return .release(release: libraryRelease(v["release"] as! Object)) }
    return .tracks(tracks: (v["tracks"] as! [Object]).map(libraryTrack))
}
func object(_ v: LibraryAddItems) -> Object {
    switch v {
    case .release(let release): return ["type": "release", "release": object(release)]
    case .tracks(let tracks): return ["type": "tracks", "tracks": tracks.map(object)]
    }
}
func group(_ v: Object) -> MediumGroup { (v["group"] as? String) == "podcast" ? .podcast : .music }
func pageOpen(_ script: Object) -> FeedPageEvent {
    .open(kind: .release, feedGuid: text(script, "feed_guid"), trackGuid: script["track_guid"] as? String, group: group(script))
}
func openKey(_ event: FeedPageEvent) -> String {
    guard case .open(let kind, let feedGuid, let trackGuid, let group) = event, kind == .release else { fatalError("Expected a release open") }
    return "\(feedGuid)|\(trackGuid ?? "")|\(group == .podcast ? "podcast" : "music")"
}
func page(_ script: Object) -> FeedPageView {
    let page = FeedPage(baseUrl: "https://node.example")
    var effects = page.update(event: pageOpen(script))
    for response in script["responses"] as! [Object] {
        precondition(effects.count == 1)
        guard case .send(let request, let url, let body) = effects[0] else { fatalError("Expected a request") }
        precondition(body == nil)
        if let expected = response["url"] as? String { precondition(url == expected) }
        effects = page.update(event: .response(request: request, status: (response["status"] as? NSNumber)?.uint16Value ?? 200, retryAfter: nil, body: try! JSONSerialization.data(withJSONObject: response["body"] ?? response), nowMs: 0, unixSecs: 0))
    }
    var view = page.view(language: "en")
    if let expected = script["end_state"] as? String {
        let actual: String
        switch view.state {
        case .loading: actual = "loading"
        case .paused: actual = "paused"
        case .idle, .failed: actual = "ended"
        }
        precondition(actual == expected, "Add page state: \(actual)")
    } else { precondition(effects.isEmpty) }
    if script["replace_state_with_idle"] as? Bool == true { view.state = .idle }
    return view
}
func queueItem(_ v: Object) -> FeedPageItem {
    FeedPageItem(isExplicit: v["is_explicit"] as? Bool ?? false, group: group(v), feedGuid: text(v, "feed_guid"), trackGuid: text(v, "track_guid"), title: text(v, "title"), artist: v["artist"] as? String, imageUrl: v["image_url"] as? String, audioUrl: text(v, "audio_url"), candidates: readCandidates(v, url: text(v, "audio_url")), versions: [], durationSecs: (v["duration_secs"] as? NSNumber)?.int64Value, pubDate: (v["pub_date"] as? NSNumber)?.int64Value)
}
for c in extra["add_cases"] as! [Object] {
    let scripts = c["pages"] as! [Object]
    let pages = scripts.filter { $0["omit_page"] as? Bool != true }.map(page)
    let opens = scripts.map { openKey(pageOpen($0)) }
    let fromTarget = c["pages_from_target"] as? Bool == true
    let v = c["target"] as! Object
    do {
        if text(v, "type") == "batch" {
            let items = (c["queue"] as! [Object]).map {
                LibraryBatchItem(item: queueItem($0), kept: ($0["kept"] as? Object).map(libraryTrack))
            }
            if fromTarget {
                let actualOpens = try libraryBatchPageOpens(items: items).map(openKey)
                precondition(actualOpens == opens, "The page opens differ for \(c["name"]!).")
            }
            let result = try libraryBatchTracks(items: items, pages: pages)
            let actual: Object = ["type": "batch", "tracks": result.tracks.map(object), "unused": result.unused.map(\.trackGuid)]
            precondition(equalJson(actual, c["expected"]!), "The batch result differs for \(c["name"]!).")
            continue
        }
        let result: LibraryAddItems
        if text(v, "type") == "queue" {
            let items = (c["queue"] as! [Object]).map(queueItem)
            if fromTarget { precondition(libraryAddTrackPageOpens(items: items).map(openKey) == opens, "Add opens: \(c)") }
            result = .tracks(tracks: try libraryAddTracks(items: items, pages: pages))
        } else {
            let target: LibraryAddTarget
            switch text(v, "type") {
            case "release": target = .release(release: libraryRelease(v["release"] as! Object))
            case "tracks": target = .tracks(tracks: (v["tracks"] as! [Object]).map(libraryTrack))
            case "release_feed": target = .releaseFeed(feedGuid: text(v, "feed_guid"), group: group(v))
            case "track": target = .track(feedGuid: text(v, "feed_guid"), trackGuid: text(v, "track_guid"), group: group(v))
            default: fatalError("Unknown add target")
            }
            if fromTarget {
                let open = try libraryAddPageOpen(target: target)
                precondition(open.map { [openKey($0)] } ?? [] == opens, "Add open: \(c)")
            }
            result = try libraryAddItems(target: target, page: pages.first)
        }
        precondition(c["error"] == nil)
        precondition(equalJson(object(result), c["expected"]!), "Add case: \(c)")
    } catch let error as LibraryAddError {
        let name: String
        switch error {
        case .HiddenTracks: name = "hidden_tracks"
        case .UnplayableRelease: name = "unplayable_release"
        case .UnresolvedTrack: name = "unresolved_track"
        default: fatalError("Unexpected binding error: \(error)")
        }
        precondition(name == c["error"] as? String, "Add error: \(c)")
    }
}
print("Library add: \((extra["add_cases"] as! [Object]).count) cases passed")

func object(_ v: LibraryCuratorData) -> Object {
    ["roles": v.roles, "feed_guid": v.feedGuid, "title": v.title,
     "role": v.role.map { $0 as Any } ?? NSNull()]
}
func object(_ v: LibraryFollowRow) -> Object {
    ["id": v.id, "follow": object(v.follow), "title": v.title, "sort_name": v.sortName,
     "sort_date": v.sortDate.map { $0 as Any } ?? NSNull(), "curator": v.curator.map(object) ?? NSNull(),
     "note": v.note.map { $0 as Any } ?? NSNull(), "artwork_url": v.artworkUrl.map { $0 as Any } ?? NSNull(),
     "is_followed": v.isFollowed, "route": ["kind": kindText(v.route.kind), "key": v.route.key, "name": v.route.name]]
}
func filterState(_ v: FilterState) -> Object {
    switch v {
    case .off: return ["type": "off"]
    case .full: return ["type": "full"]
    case .partial(let missing, let note): return ["type": "partial", "missing": missing, "note": note]
    case .noRow: return ["type": "no_row"]
    case .tooManyExclusions(let note): return ["type": "too_many_exclusions", "note": note]
    }
}

func snakeCase<T>(_ value: T) -> String {
    String(describing: value)
        .replacingOccurrences(of: "([a-z])([A-Z])", with: "$1_$2", options: .regularExpression)
        .lowercased()
}

func newRow(_ row: NewRow) -> Object {
    guard case .open(let kind, let feed, let track, let group) = row.pageOpen else {
        preconditionFailure("Expected a page open event.")
    }
    return [
        "id": row.id, "kind": snakeCase(row.kind), "title": row.title,
        "lines": row.lines.map(rowLineJSON),
        "is_explicit": row.isExplicit,
        "image_url": row.imageUrl as Any? ?? NSNull(), "new_count": row.newCount, "found_at": row.foundAt,
        "accessibility_label": row.accessibilityLabel, "menu": row.menu.map { snakeCase($0.action) },
        "page_open": ["kind": snakeCase(kind), "feed_guid": feed, "track_guid": track as Any? ?? NSNull(),
                      "group": snakeCase(group)] as Object
    ]
}

func newView(_ v: NewView) -> Object {
    [
        "count": v.count, "badge_label": v.badgeLabel as Any? ?? NSNull(),
        "new_track_guids": v.newTrackGuids,
        "sections": v.sections.map {
            ["heading": snakeCase($0.heading), "heading_text": $0.headingText, "rows": $0.rows.map(newRow)] as Object
        }
    ]
}

func checkNew(_ model: LibraryModel, _ expected: Object, _ name: String) {
    let v = model.view(language: "en").lists.new
    let actual = newView(v)
    precondition(equalJson(actual, expected), "\(name): \(actual)")
    for guid in v.newTrackGuids { precondition(model.isNewTrack(guid: guid), name) }
    precondition(!model.isNewTrack(guid: "absent-guid"), name)
}

func runNewCases(_ path: URL) throws {
    let document = try JSONSerialization.jsonObject(with: Data(contentsOf: path)) as! Object
    let cases = document["cases"] as! [Object]
    for c in cases {
        let name = text(c, "name")
        let model = LibraryModel.withBaseUrl(baseUrl: "https://node.example")
        let initial = c["follows"] as? Object
        var stored = initial ?? ["follows": []]
        var storedWithoutPush = followsWithoutPush(stored)
        let library = opaque(c["library"]).map { Data($0.utf8) }
        if library != nil || initial != nil {
            let loaded = try model.update(event: .load(library: library,
                                                       follows: initial.map { Data(opaque($0)!.utf8) }))
            precondition(loaded.isEmpty, name)
        }
        var requests: [String: UInt64] = [:]
        var removed: [String: LibraryRelease] = [:]
        var saves = 0
        var librarySaves = 0
        for (index, step) in (c["steps"] as! [Object]).enumerated() {
            let e: LibraryEvent
            switch text(step, "type") {
            case "check_first_segment":
                let actual = model.firstSegment().map(segmentText)
                precondition(actual == step["segment"] as? String, "\(name) step \(index)")
                continue
            case "explicit_setting":
                e = .filter(filter: ListFilter(showExplicit: step["show_explicit"] as! Bool, text: "",
                    fields: FilterFields(search: [:], lists: ["feeds/by-name": ["feed": ["not_explicit"]]])))
            case "read":
                e = .readFollowedFeeds(nowMs: (step["now_ms"] as! NSNumber).uint64Value,
                                       unixSecs: (step["unix_secs"] as! NSNumber).int64Value,
                                       refresh: step["refresh"] as? Bool ?? false)
            case "response":
                let url = text(step, "url")
                guard let id = requests.removeValue(forKey: url) else {
                    preconditionFailure("\(name) step \(index) has no request for \(url).")
                }
                e = .response(request: id, status: (step["status"] as! NSNumber).uint16Value,
                              retryAfter: step["retry_after"] as? String, body: Data(opaque(step["body"])!.utf8),
                              nowMs: (step["now_ms"] as! NSNumber).uint64Value)
            case "check":
                checkNew(model, step["new"] as! Object, name)
                continue
            case "check_saves":
                precondition(saves == step["saves"] as! Int, "\(name) step \(index)")
                continue
            case "remove_release":
                let guid = text(step, "feed_guid")
                removed[guid] = model.view(language: "en").releases.first { $0.feedGuid == guid }!
                e = .removeRelease(feedGuid: guid)
            case "add_release":
                e = .addRelease(release: removed.removeValue(forKey: text(step, "feed_guid"))!)
            default:
                e = event(step, path.deletingLastPathComponent())
            }
            for effect in try model.update(event: e) {
                switch effect {
                case .send(let request, let url):
                    let previous = requests.updateValue(request, forKey: url)
                    precondition(previous == nil, name)
                case .saveLibrary:
                    librarySaves += 1
                case .saveFollows(let data):
                    let next = try JSONSerialization.jsonObject(with: data) as! Object
                    let nextWithoutPush = followsWithoutPush(next)
                    if equalJson(stored, next) || !equalJson(storedWithoutPush, nextWithoutPush) {
                        saves += 1
                    }
                    stored = next
                    storedWithoutPush = nextWithoutPush
                case .wakeAt:
                    break
                case .download:
                    preconditionFailure("Unexpected download")
                }
            }
        }
        precondition(requests.isEmpty, "\(name): \(requests)")
        precondition(saves == c["saves"] as! Int && librarySaves == (c["library_saves"] as? Int ?? 0), name)
        if let expected = c["expect"] {
            precondition(equalJson(storedWithoutPush, expected), "\(name): \(stored)")
        }
        let v = model.view(language: "en")
        precondition(v.lists.segments.first == .new, name)
        precondition(v.releases.map(\.feedGuid) == (c["library_releases"] as? [String] ?? []), name)
        precondition(v.allTracks.map(\.trackGuid) == (c["library_tracks"] as? [String] ?? []), name)
        if let expected = c["new"] as? Object { checkNew(model, expected, name) }
        if let feeds = c["followed_feeds"] as? [String] { precondition(v.followedFeeds == feeds, name) }
    }
    print("Library New: \(cases.count) cases passed")
}

try runNewCases(path.deletingLastPathComponent().appendingPathComponent("new-items-cases.json"))

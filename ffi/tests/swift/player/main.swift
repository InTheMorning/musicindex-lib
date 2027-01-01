// Runs each player case through the Swift binding (musicindex ADR 0117 R-CORE-5).
import Foundation
import CoreFoundation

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

let null = NSNull()
func nullable<T>(_ value: T?) -> Any { value.map { $0 as Any } ?? null }
func text(_ value: Object, _ key: String) -> String { value[key] as! String }
func double(_ value: Object, _ key: String) -> Double { (value[key] as! NSNumber).doubleValue }
func uint(_ value: Object, _ key: String) -> UInt32 { (value[key] as! NSNumber).uint32Value }
func equal(_ actual: Any, _ expected: Any, tolerance: Double = 0) -> Bool {
    if actual is NSNull { return expected is NSNull }
    if let left = actual as? Object, let right = expected as? Object {
        return Set(left.keys) == Set(right.keys) && left.allSatisfy { equal($0.value, right[$0.key]!, tolerance:tolerance) }
    }
    if let left = actual as? [Any], let right = expected as? [Any] {
        return left.count == right.count && zip(left, right).allSatisfy { equal($0.0, $0.1, tolerance:tolerance) }
    }
    if let left = actual as? NSNumber, let right = expected as? NSNumber {
        let leftIsBool = CFGetTypeID(left) == CFBooleanGetTypeID()
        let rightIsBool = CFGetTypeID(right) == CFBooleanGetTypeID()
        return leftIsBool == rightIsBool && (left == right || (!leftIsBool && tolerance > 0 && abs(left.doubleValue - right.doubleValue) <= tolerance))
    }
    if let left = actual as? String, let right = expected as? String { return left == right }
    return false
}
func check(_ actual: Any, _ expected: Any, _ label: String, tolerance: Double = 0) {
    if !equal(actual, expected, tolerance:tolerance) { fatalError("\(label): actual \(actual), expected \(expected)") }
}
func item(_ value: Object) -> QueueItem {
    QueueItem(isExplicit: value["isExplicit"] as? Bool ?? false, group: (value["group"] as? String) == "podcast" ? .podcast : .music, id: text(value,"id"), feedGuid: text(value,"feedGuid"), trackGuid: text(value,"trackGuid"),
              title: text(value,"title"), artist: value["artist"] as? String, imageUrl: value["imageURL"] as? String,
              audioUrl: text(value,"audioURL"), candidates: readCandidates(value, url: text(value,"audioURL")), versions: [], durationSeconds: value["durationSeconds"] as? Double)
}
func itemJSON(_ item: QueueItem) -> Object {
    var value: Object = ["id":item.id,"feedGuid":item.feedGuid,"trackGuid":item.trackGuid,"title":item.title,"audioURL":item.audioUrl,"candidates":item.candidates.map(candidateJSON)]
    if let v=item.artist { value["artist"]=v }
    if let v=item.imageUrl { value["imageURL"]=v }
    if let v=item.durationSeconds { value["durationSeconds"]=v }
    if item.isExplicit { value["isExplicit"] = true }
    if item.group == .podcast { value["group"]="podcast" }
    return value
}
func indexed(_ value: Object) -> IndexedQueueItem { IndexedQueueItem(index:uint(value,"index"),item:item(value["item"] as! Object)) }
func indexedJSON(_ value: IndexedQueueItem) -> Object { ["index":value.index,"item":itemJSON(value.item)] }
func action(_ value: String) -> QueueEndAction {
    switch value { case "stop":return .stop; case "playStation":return .playStation; case "repeatContext":return .repeatContext; default:fatalError(value) }
}
func origin(_ value: QueueOrigin) -> String { switch value { case .context:return "context"; case .upNext:return "upNext"; case .history:return "history" } }
func queueSection(_ value: String) -> QueueSection {
    switch value { case "up_next":return .upNext; case "context":return .context; case "history":return .history; default:fatalError(value) }
}
func queueSectionName(_ section: QueueSection) -> String {
    switch section { case .upNext:return "up_next"; case .context:return "context"; case .history:return "history" }
}
let queueBatchActions: [String: QueueBatchAction] = [
    "remove": .remove, "play_next": .playNext, "add_to_queue": .addToQueue,
    "add_to_playlist": .addToPlaylist, "add_to_library": .addToLibrary, "download": .download,
]
func queueBatchActionName(_ action: QueueBatchAction) -> String {
    queueBatchActions.first { $0.value == action }!.key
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

func queueSelectedRow(_ value: Object) -> QueueSelectedRow {
    let input = value["state"] as! Object
    let state: LibraryItemState
    switch text(input, "type") {
    case "not_in_library": state = .notInLibrary
    case "in_library": state = .inLibrary
    case "queued": state = .queued
    case "downloading": state = .downloading(fraction: double(input, "fraction"))
    case "partly": state = .partly(downloaded: uint(input, "downloaded"), of: uint(input, "of"))
    case "downloaded": state = .downloaded
    case "failed": state = .failed
    default: fatalError("Unknown Library item state.")
    }
    return QueueSelectedRow(id: text(value, "id"), state: state)
}
func queueRowJSON(_ row: QueueRow) -> Object {
    var result: Object = ["id": row.id, "section": queueSectionName(row.section), "index": row.index, "item_id": row.item.id]
    result["play_block"] = row.playBlock.map(playBlockKey)
    return result
}
func queueBatchItemJSON(_ item: QueueBatchItem) -> Object {
    ["action": queueBatchActionName(item.action), "label": item.label, "active": item.active]
}
func queueSelectionJSON(_ value: QueueSelection) -> Object {
    ["rows": value.rows, "count_text": value.countText, "remove": queueBatchItemJSON(value.remove),
     "actions": value.actions.map(queueBatchItemJSON), "actions_active": value.actionsActive]
}
func readTarget(_ value: Object) -> SearchListRowTarget {
    switch text(value, "type") {
    case "release": return .release(feedGuid: text(value, "feed_guid"), title: text(value, "title"))
    case "track": return .track(feedGuid: text(value, "feed_guid"), trackGuid: text(value, "track_guid"), title: text(value, "title"))
    case "playlist": return .playlist(feedGuid: text(value, "feed_guid"), title: text(value, "title"))
    case "curator": return .curator(feedGuid: text(value, "feed_guid"), name: text(value, "name"))
    case "artist_publisher": return .artistPublisher(feedGuid: text(value, "feed_guid"), name: text(value, "name"))
    case "show": return .show(feedGuid: text(value, "feed_guid"), title: text(value, "title"))
    case "episode": return .episode(feedGuid: text(value, "feed_guid"), trackGuid: text(value, "track_guid"), title: text(value, "title"))
    case "artist_name": return .artistName(artistKey: text(value, "artist_key"), name: text(value, "name"))
    case "search": return .search(query: text(value, "query"))
    default: fatalError("Unknown row target.")
    }
}
func targetJSON(_ target: SearchListRowTarget) -> Object {
    switch target {
    case .release(let feedGuid, let title): return ["type": "release", "feed_guid": feedGuid, "title": title]
    case .track(let feedGuid, let trackGuid, let title): return ["type": "track", "feed_guid": feedGuid, "track_guid": trackGuid, "title": title]
    case .playlist(let feedGuid, let title): return ["type": "playlist", "feed_guid": feedGuid, "title": title]
    case .curator(let feedGuid, let name): return ["type": "curator", "feed_guid": feedGuid, "name": name]
    case .artistPublisher(let feedGuid, let name): return ["type": "artist_publisher", "feed_guid": feedGuid, "name": name]
    case .show(let feedGuid, let title): return ["type": "show", "feed_guid": feedGuid, "title": title]
    case .episode(let feedGuid, let trackGuid, let title): return ["type": "episode", "feed_guid": feedGuid, "track_guid": trackGuid, "title": title]
    case .artistName(let artistKey, let name): return ["type": "artist_name", "artist_key": artistKey, "name": name]
    case .search(let query): return ["type": "search", "query": query]
    }
}
func readPage(_ value: Object) -> QueuePage {
    switch text(value, "type") {
    case "target": return .target(target: readTarget(value["target"] as! Object))
    case "app": return .app(value: text(value, "value"))
    default: fatalError("Unknown queue page.")
    }
}
func pageJSON(_ page: QueuePage) -> Object {
    switch page {
    case .target(let target): return ["type": "target", "target": targetJSON(target)]
    case .app(let value): return ["type": "app", "value": value]
    }
}
func mediumGroup(_ value: String) -> MediumGroup {
    switch value {
    case "music": return .music
    case "podcast": return .podcast
    default: fatalError("Unknown medium group.")
    }
}
func readStation(_ value: Object) -> StationKind {
    switch text(value, "type") {
    case "feed": return .feed(group: mediumGroup(text(value, "group")), feedGuid: text(value, "feed_guid"))
    case "typed": return .typed
    default: fatalError("Unknown station type.")
    }
}
func playBlockKey(_ reason: PlayBlock) -> String {
    switch reason { case .explicitSetting: return "explicit_setting" }
}
func queueEvent(_ value: Object) -> QueueEvent {
    switch text(value,"type") {
    case "explicit_items":return .explicitItems(show: value["show"] as! Bool, playing: value["playing"] as! Bool)
    case "start_context":
        let items = (value["items"] as! [Object]).map(item)
        let index = uint(value, "index")
        let title = value["title"] as? String
        let clear = value["clear_up_next"] as? Bool ?? false
        if let page = value["page"] as? Object {
            return .startContext(items: items, index: index, title: title, clearUpNext: clear, page: readPage(page))
        }
        return .startContext(items: items, index: index, title: title, clearUpNext: clear)
    case "play_next":
        let items = (value["items"] as! [Object]).map(item)
        if let state = value["start_if_idle"] as? Object {
            return .playNext(items: items, startIfIdle: playbackState(state))
        }
        return .playNext(items: items)
    case "add_to_queue":
        let items = (value["items"] as! [Object]).map(item)
        if let state = value["start_if_idle"] as? Object {
            return .addToQueue(items: items, startIfIdle: playbackState(state))
        }
        return .addToQueue(items: items)
    case "shuffle_up_next":return .shuffleUpNext(seed: (value["seed"] as! NSNumber).uint64Value)
    case "move_up_next":return .moveUpNext(from:(value["from"] as! [NSNumber]).map { $0.uint32Value },to:uint(value,"to"))
    case "remove_added":return .removeAdded(ids:value["ids"] as! [String])
    case "remove_up_next":return .removeUpNext(at:(value["at"] as! [NSNumber]).map { $0.uint32Value })
    case "clear_up_next":return .clearUpNext
    case "restore_up_next":return .restoreUpNext(items:(value["items"] as! [Object]).map(indexed))
    case "previous":return .previous(positionSeconds:double(value,"position_seconds"))
    case "next":return .next(endAction:action(text(value,"end_action")),hasStation:value["has_station"] as! Bool)
    case "set_resume_seconds":return .setResumeSeconds(seconds:double(value,"seconds"))
    case "play_row":return .playRow(section:queueSection(text(value,"section")),index:uint(value,"index"))
    case "batch":return .batch(action: queueBatchActions[text(value, "action")]!,
                               rows: (value["rows"] as! [Object]).map(queueSelectedRow),
                               copyId: text(value, "copy_id"))
    default:fatalError("Unknown queue event")
    }
}
func queueResult(_ value: QueueResult) -> Object {
    switch value {
    case .none:return ["type":"none"]
    case .notPlayable(let reason):return ["type":"not_playable","reason":playBlockKey(reason)]
    case .removed(let items):return ["type":"removed","items":items.map(indexedJSON)]
    case .play(let item):return ["type":"play","item":itemJSON(item)]
    case .restart:return ["type":"restart"]
    case .playStation:return ["type":"play_station"]
    case .cue(let item):return ["type":"cue","item":itemJSON(item)]
    case .endOfQueue:return ["type":"end_of_queue"]
    case .copied(let place, let tracks, let ids):return ["type": "copied", "place": place == .next ? "next" : "end", "tracks": tracks, "ids": ids]
    case .runBatch(let action, let items):return ["type": "run_batch", "action": queueBatchActionName(action), "items": items.map(itemJSON)]
    }
}
func queueView(_ value: QueueView) -> Object {
    var result: Object = ["context":value.context.map(itemJSON),"context_title":nullable(value.contextTitle),"context_position":nullable(value.contextPosition),
     "up_next":value.upNext.map(itemJSON),"history":value.history.map(itemJSON),"current":value.current.map(itemJSON) ?? null,
     "current_origin":value.currentOrigin.map(origin) ?? null,"resume_seconds":value.resumeSeconds]
    result["context_page"] = value.contextPage.map(pageJSON)
    result["current_block"] = value.currentBlock.map(playBlockKey)
    return result
}
func onDemandEvent(_ value: Object) -> OnDemandEvent {
    switch text(value,"type") {
    case "start":return .start(itemId:text(value,"item_id"),playId:text(value,"play_id"),durationSeconds:value["duration_seconds"] as? Double,position:double(value,"position"))
    case "songs":
        let ranges = (value["ranges"] as! [Object]).map {
            EpisodeSongRange(split: ($0["split"] as! NSNumber).uint32Value, start: double($0,"start"), end: $0["end"] as? Double)
        }
        return .songs(itemId: text(value,"item_id"), ranges: ranges)
    case "played":return .played(position:double(value,"position"))
    case "pause":return .pause
    case "seek":return .seek(position:double(value,"position"))
    case "leave":return .leave(ended:value["ended"] as! Bool)
    case "take_boost_moment":return .takeBoostMoment(minimumPlaySeconds:(value["minimum_play_seconds"] as! NSNumber).int64Value)
    default:fatalError("Unknown audio event")
    }
}
func playMomentJSON(_ moment: PlayMoment) -> Object {
    ["play_id":moment.playId,"item_id":moment.itemId,"played_seconds":moment.playedSeconds,"duration_seconds":nullable(moment.durationSeconds)]
}
func onDemandResult(_ value: OnDemandResult) -> Object {
    switch value {
    case .boostMoment:return ["type":"boost_moment"]
    case .left(let moment):return ["type":"left","moment":playMomentJSON(moment)]
    case .songLeft(let split, let moment):return ["type":"song_left","split":split,"moment":playMomentJSON(moment)]
    }
}
func onDemandView(_ value: OnDemandView) -> Object {
    guard let p=value.current else { return ["current":null] }
    var view: Object = ["current":["play_id":p.playId,"item_id":p.itemId,"played_seconds":p.playedSeconds,"duration_seconds":nullable(p.durationSeconds),"boosted":p.boosted]]
    if let song = value.currentSong {
        view["current_song"] = ["split":song.split,"play_id":song.playId,"played_seconds":song.playedSeconds,"duration_seconds":nullable(song.durationSeconds)] as Object
    }
    return view
}
func logEntry(_ value: Object) -> LogEntry { LogEntry(date:double(value,"date"),text:text(value,"text")) }
func logView(_ value: [LogEntry]) -> [Object] { value.map { ["date":$0.date,"text":$0.text] } }
func bytes(_ event: Object, _ root: String) -> Data {
    if let file=event["file"] as? String { return try! Data(contentsOf:URL(fileURLWithPath:root+"/"+file)) }
    if let value=event["body_text"] as? String { return Data(value.utf8) }
    return try! JSONSerialization.data(withJSONObject:event["body"]!)
}
func lastSource(_ value: Object) -> LastSource {
    switch text(value,"type") {
    case "station":return .station(id:text(value,"id"))
    case "live_item":return .liveItem(id:text(value,"id"))
    default:return .queue
    }
}
func lastSourceValue(_ value: LastSource) -> Object {
    switch value {
    case .queue:return ["type":"queue"]
    case .station(let id):return ["type":"station","id":id]
    case .liveItem(let id):return ["type":"live_item","id":id]
    }
}
func launchShownValue(_ value: LaunchShown) -> Object {
    switch value {
    case .station(let id):return ["type":"station","id":id]
    case .liveItem(let id):return ["type":"live_item","id":id]
    case .queueItem:return ["type":"queue_item"]
    case .nothing:return ["type":"nothing"]
    case .waitForLive:return ["type":"wait_for_live"]
    }
}
let root=CommandLine.arguments[1]
var count=0
for subject in ["queue","queue-select","end-action","on-demand","log","launch-source"] {
    let document=try! JSONSerialization.jsonObject(with:Data(contentsOf:URL(fileURLWithPath:root+"/"+subject+"-cases.json"))) as! Object
    for c in document["cases"] as! [Object] {
        count += 1
        let label=subject+" "+text(c,"name")
        if subject == "launch-source" {
            switch text(c,"kind") {
            case "read":
                let read=lastSourceRead(bytes:(c["stored_text"] as? String).map { Data($0.utf8) })
                check(lastSourceValue(read),c["last_source"]!,label)
                check(lastSourceValue(lastSourceRead(bytes:lastSourceJson(source:read))),c["last_source"]!,label+" round trip")
            case "write":
                check(String(decoding:lastSourceJson(source:lastSource(c["last_source"] as! Object)),as:UTF8.self),c["json_text"]!,label)
            default:
                let shown=launchShown(stored:lastSource(c["stored"] as! Object),stationIds:c["station_ids"] as! [String],liveNowIds:c["live_now_ids"] as? [String],queueHasCurrent:c["queue_has_current"] as! Bool)
                check(launchShownValue(shown),c["shown"]!,label)
            }
            continue
        }
        if subject == "end-action" {
            let s=queueEndActionSetting(stored:c["stored"] as? String,thenPlayStation:c["then_play_station"] as! Bool)
            check(["action":queueEndActionText(action:s.action),"write":nullable(s.write),"remove_then_play_station":s.removeThenPlayStation],c["result"]!,label)
            check(queueEndActionText(action:s.action),c["text"]!,label)
            check(queueEndActionLabel(action:s.action, language: "en"),c["label"]!,label)
            continue
        }
        var queue=PlaybackQueue(); let plays=OnDemandPlays(); var log=PlaybackLog()
        for (i, step) in (c["steps"] as! [Object]).enumerated() {
            let ev=step["event"] as! Object; let type=text(ev,"type"); let at=label+" step \(i)"
            var result: Any=["type":"none"]
            if subject == "queue" || subject == "queue-select" {
                switch type {
                case "read":queue=PlaybackQueue.read(bytes:bytes(ev,root))
                case "bad_read":
                    let data=bytes(ev,root)
                    result=["error":queueReadError(bytes:data) != nil]
                    check(queueView(PlaybackQueue.read(bytes:data).view()),queueView(PlaybackQueue().view()),at+" fallback")
                case "roundtrip":
                    let stored = queue.toJson()
                    queue = PlaybackQueue.read(bytes: stored)
                    check(queue.toJson() == stored, true, at+" roundtrip bytes")
                default:result=queueResult(queue.update(event:queueEvent(ev)))
                }
                if let view = step["view"] { check(queueView(queue.view()), view, at+" view") }
                if let expected = step["list_menu"] {
                    let menu = queue.listMenu(selecting: step["selecting"] as? Bool ?? false,
                        language: step["language"] as? String ?? "en")
                    check(listMenuJSON(menu), expected, at+" menu")
                }
                if let expected = step["feed_guids"] {
                    check(queue.feedGuids(), expected, at+" feed GUIDs")
                }
                if let rows = step["rows"] { check(queue.rows().map(queueRowJSON), rows, at+" rows") }
                if let expected = step["history_tool"] as? Object {
                    switch queue.history() {
                    case let .available(rows):
                        check(rows.map(\.id), expected["rows"]!, at+" history identities")
                        precondition(rows == queue.rows().filter { $0.section == .history }, at+" history rows")
                    case let .notAvailable(reason):
                        check(queueToolReasonKey(reason), expected["reason"]!, at+" history reason")
                    }
                }
                if let selection = step["selection"] as? Object {
                    let input = (selection["input"] as! [Object]).map(queueSelectedRow)
                    let actual = queue.selection(rows: input, language: text(selection, "language"))
                    check(queueSelectionJSON(actual), selection["expected"]!, at+" selection")
                }
                if let stored = step["stored"] {
                    check(try! JSONSerialization.jsonObject(with: queue.toJson()), stored, at+" stored")
                }
            } else if subject == "on-demand" {
                if type == "threshold" { result=boostThresholdSeconds(durationSeconds:ev["duration_seconds"] as? Double,minimumPlaySeconds:(ev["minimum_play_seconds"] as! NSNumber).int64Value) }
                else { result=plays.update(event:onDemandEvent(ev)).map(onDemandResult) }
                check(onDemandView(plays.view()),step["view"]!,at+" view")
            } else {
                switch type {
                case "read":log=try! PlaybackLog.read(bytes:JSONSerialization.data(withJSONObject:ev["entries"]!))
                case "roundtrip":log=try! PlaybackLog.read(bytes:log.toJson())
                case "clear":log.update(event:.clear)
                case "add":log.update(event:.add(entry:logEntry(ev["entry"] as! Object)))
                default:fatalError(type)
                }
                result=null
                check(logView(log.view()),step["view"]!,at+" view")
                check(log.text(),step["text"]!,at+" text")
            }
            check(result,step["result"]!,at+" result")
        }
    }
}
let expectedCandidates: [Object] = [
    ["kind":"enclosure","mimeType":NSNull(),"sources":["https://example.com/audio.mp3"]],
    ["kind":"alternate","mimeType":"audio/ogg","sources":["https://example.com/audio.ogg"]]
]
let page=FeedPageItem(isExplicit: false, group:.music,feedGuid:"f",trackGuid:"t",title:"Title",artist:"Artist",imageUrl:"https://example.com/art.jpg",audioUrl:"https://example.com/audio.mp3",candidates:readCandidates(["candidates":expectedCandidates],url:""), versions: [],durationSecs:123)
let converted=queueItem(item:page,id:"copy")
check(itemJSON(converted),["id":"copy","feedGuid":"f","trackGuid":"t","title":"Title","artist":"Artist","imageURL":"https://example.com/art.jpg","audioURL":"https://example.com/audio.mp3","candidates":expectedCandidates,"durationSeconds":123],"queue_item")
print("Swift player: \(count) cases passed")

func screenNumber(_ value: Any) -> Double {
    if let s=value as? String { switch s { case "NaN":return .nan;case "Infinity":return .infinity;case "-Infinity":return -.infinity;default:fatalError(s) } }
    return (value as! NSNumber).doubleValue
}
func playbackState(_ v: Object) -> PlaybackState {
    switch text(v,"type") { case "stopped":return .stopped;case "connecting":return .connecting;case "playing":return .playing;case "paused":return .paused;case "released":return .released;case "interrupted":return .interrupted;case "failed":return .failed(message:text(v,"message"));case "failed_at_drop_limit":return .failedAtDropLimit;case "failed_at_stall_budget":return .failedAtStallBudget;default:fatalError("Unknown playback state") }
}
func transportSource(_ s: String) -> TransportSource { switch s { case "icecast_station":return .icecastStation;case "hls_station":return .hlsStation;case "track":return .track;case "episode_with_songs":return .episodeWithSongs;case "episode":return .episode;default:fatalError(s) } }
func mainControlName(_ c: MainControl) -> String { switch c { case .play:return "play";case .pause:return "pause";case .stop:return "stop" } }
func lockCommandName(_ c: LockCommand) -> String {
    switch c { case .play:return "play";case .pause:return "pause";case .stop:return "stop";case .togglePlayPause:return "toggle_play_pause";case .skipBackward:return "skip_backward";case .skipForward:return "skip_forward";case .nextTrack:return "next_track";case .previousTrack:return "previous_track";case .changePlaybackPosition:return "change_playback_position" }
}
func previousNextName(_ c: PreviousNext) -> String { switch c { case .none:return "none";case .backOnly:return "back_only";case .queueTracks:return "queue_tracks";case .episodeSongs:return "episode_songs";case .skipBackForward:return "skip_back_forward" } }
func seekRangeName(_ c: SeekRange) -> String { switch c { case .none:return "none";case .item:return "item";case .serverWindow:return "server_window" } }
func seekRowJSON(_ r: SeekRow) -> Object { ["elapsed":r.elapsed,"remaining":r.remaining,"spoken_value":r.spokenValue,"fraction":r.fraction] }
func screenJSON(_ v: PlayerScreenView) -> Object {
    ["status":nullable(v.status),"control":mainControlName(v.control),"is_control_enabled":v.isControlEnabled,"is_connecting":v.isConnecting,
     "seek_row":v.seekRow.map(seekRowJSON) ?? null,"window_row":v.windowRow.map { r in
        ["start":r.start,"latest_position":r.latestPosition,"position":r.position,"bar_position":r.barPosition,"behind_live":nullable(r.behindLive),"spoken_behind_live":nullable(r.spokenBehindLive),"shows_go_live":r.showsGoLive] as Object
     } ?? null]
}
do {
    let file=URL(fileURLWithPath:root).appendingPathComponent("transport-cases.json")
    let cases=(try! JSONSerialization.jsonObject(with:Data(contentsOf:file)) as! Object)["on_demand_cases"] as! [Object]
    for c in cases {
        let source=transportOnDemandSource(feedGuid:text(c,"feed_guid"),group:text(c,"group") == "podcast" ? .podcast : .music,privateMedium:c["private_medium"] as? String,hasSongs:c["has_songs"] as? Bool)
        check(["matches":source == transportSource(text(c,"expected"))] as Object,["matches":true] as Object,text(c,"name"))
    }
    print("Swift player: \(cases.count) on-demand transport cases passed")
}
for subject in ["transport","stream-start-error","play-time","screen"] {
    let file=URL(fileURLWithPath:root).appendingPathComponent("\(subject)-cases.json")
    let cases=(try! JSONSerialization.jsonObject(with:Data(contentsOf:file)) as! Object)["cases"] as! [Object]
    for c in cases {
        var actual: Any
        if subject == "stream-start-error" {
            let input = c["error"] as! Object
            let error: StreamStartError
            switch text(input, "type") {
            case "could_not_play": error = .couldNotPlay
            case "no_response": error = .noResponse(seconds: uint(input, "seconds"))
            case "ended": error = .ended
            default: fatalError("Unknown stream start error")
            }
            actual = streamStartErrorMessage(error: error, language: text(c, "language"))
        } else if subject == "play-time" {
            let n=screenNumber(c["seconds"]!)
            actual=["text":playTimeText(seconds:n),"behind_live":playTimeBehindLive(seconds:n, language: "en"),"spoken":playTimeSpoken(seconds:n, language: "en")]
        } else if subject == "transport" {
            let source=transportSource(text(c,"source")), state=playbackState(c["state"] as! Object)
            actual=["lock_commands":transportLockCommands(source:source).map(lockCommandName),"previous_next":previousNextName(transportPreviousNext(source:source)),"seek_range":seekRangeName(transportSeekRange(source:source)),"has_window":transportHasWindow(source:source),"main_control":mainControlName(transportMainControl(source:source,state:state)),"status_text":nullable(playbackStatusText(state:state, language: "en")),"can_stop":playbackCanStop(state:state),"error_message":nullable(playbackErrorMessage(state:state, language: "en")),"skip_backward_seconds":skipBackwardSeconds(),"skip_forward_seconds":skipForwardSeconds(),"restart_threshold_seconds":restartThresholdSeconds()] as Object
        } else if text(c,"type") == "seek_row" {
            actual=seekRowJSON(playerSeekRow(position:screenNumber(c["position"]!),durationSeconds:screenNumber(c["duration_seconds"]!), language: "en"))
        } else if text(c,"type") == "source_name" {
            let live = (c["live_item"] as? Object).map { l in
                LiveTabRow(isExplicit: false, group: mediumGroup(l["group"] as? String ?? "music"),
                           status: "live", added: false, id: "live", section: .liveNow,
                           feedGuid: l["feed_guid"] as? String ?? "feed", title: text(l, "title"),
                           feedTitle: l["feed_title"] as? String, imageUrl: nil, scheduledStart: nil,
                           scheduledEnd: nil, streamUrl: nil, candidates: [], versions: [],
                           liveValues: [], showsLiveDot: true, canPlay: true)
            }
            let contextTitle = c["queue_context_title"] as? String
            let stationName = c["station_name"] as? String
            let appName = text(c, "app_name")
            let page = (c["queue_context_page"] as? Object).map(readPage)
            let station = (c["station"] as? Object).map(readStation)
            let name = if page == nil && station == nil {
                sourceName(liveItem: live, queueContextTitle: contextTitle, stationName: stationName, appName: appName)
            } else {
                sourceName(liveItem: live, queueContextTitle: contextTitle, stationName: stationName, appName: appName,
                           queueContextPage: page, station: station)
            }
            var result: Object = ["title": name.title, "subtitle": nullable(name.subtitle)]
            result["page"] = name.page.map(pageJSON)
            if name.pageAccent { result["page_accent"] = true }
            actual = result
        } else {
            let i=c["input"] as! Object
            let window=(i["window"] as? Object).map { w in try! HlsWindow(start:double(w,"start"),liveEdge:double(w,"live_edge"),targetDuration:double(w,"target_duration"),bufferSetting:double(w,"buffer_setting")) }
            func optionalNumber(_ key: String) -> Double? { i[key] is NSNull ? nil : screenNumber(i[key]!) }
            actual=screenJSON(playerScreen(input:PlayerScreenInput(state:playbackState(i["state"] as! Object),hasSavedStream:i["has_saved_stream"] as! Bool,waitingForNetwork:i["waiting_for_network"] as! Bool,source:transportSource(text(i,"source")),window:window,position:optionalNumber("position"),durationSeconds:optionalNumber("duration_seconds")), language: "en"))
        }
        check(actual,c["expected"]!,text(c,"name"),tolerance:1e-12)
    }
    print("Swift player: \(cases.count) cases of \(subject) passed")
}
check(waitingForNetworkStatus(language: "en"),"Waiting for the network","waiting status")
check(noStationStatus(language: "en"),"Add a station in Settings","no station status")

func limitsEvent(_ v: Object) -> LimitsEvent {
    let at=double(v,"at")
    switch text(v,"type") {
    case "pause":return .pause(at:at)
    case "play":return .play(at:at)
    case "stop":return .stop(at:at)
    case "seek":return .seek(at:at)
    case "source_change":return .sourceChange(at:at)
    case "drop_start":return .dropStart(at:at)
    case "drop_end":return .dropEnd(at:at)
    case "second":return .second(at:at,pathSatisfied:v["path_satisfied"] as! Bool)
    case "time":return .time(at:at)
    default:fatalError("Unknown limits event")
    }
}
func limitsActionJSON(_ a: LimitsAction) -> Object {
    switch a {
    case .startChime:return ["type":"start_chime"]
    case .stopChime:return ["type":"stop_chime"]
    case .releaseAtPauseLimit:return ["type":"release_at_pause_limit"]
    case .stopAtDropLimit:return ["type":"stop_at_drop_limit"]
    case .failAtStallBudget:return ["type":"fail_at_stall_budget"]
    }
}
func limitsPhaseName(_ p: LimitsPhase) -> String {
    switch p { case .none:return "none";case .paused:return "paused";case .released:return "released";case .drop:return "drop";case .failed:return "failed" }
}
func limitsViewJSON(_ v: LimitsView) -> Object {
    ["phase":limitsPhaseName(v.phase),"next_deadline":nullable(v.nextDeadline),"deadline_action":v.deadlineAction.map(limitsActionJSON) ?? null,
     "counted_seconds":v.countedSeconds,"chime_allowed":v.chimeAllowed]
}
let limitsFile=URL(fileURLWithPath:root).appendingPathComponent("limits-cases.json")
let limitsCases=(try! JSONSerialization.jsonObject(with:Data(contentsOf:limitsFile)) as! Object)["cases"] as! [Object]
for c in limitsCases {
    let limits=PlaybackLimits()
    for (i, step) in (c["steps"] as! [Object]).enumerated() {
        let at="limits "+text(c,"name")+" step \(i)"
        check(limits.update(event:limitsEvent(step["event"] as! Object)).map(limitsActionJSON),step["result"]!,at+" result")
        check(limitsViewJSON(limits.view()),step["view"]!,at+" view")
    }
}
print("Swift player: \(limitsCases.count) cases of limits passed")

func selectionItem(_ value: String) -> SelectionItem {
    switch value {
    case "track": return .track
    case "liveItem": return .liveItem
    case "typedStation": return .typedStation
    case "feedStation": return .feedStation
    default: fatalError(value)
    }
}

func sourceSelectionCases(_ root: String) throws {
    let file = URL(fileURLWithPath: root).appendingPathComponent("source-selection-cases.json")
    let document = try JSONSerialization.jsonObject(with: Data(contentsOf: file)) as! Object
    for c in document["cases"] as! [Object] {
        let label = text(c, "name")
        let item = selectionItem(text(c, "item"))
        let quality: QualityMenu?
        if let playlist = c["playlist"] as? String,
           let state = newQuality(item: item, storedBandwidth: (c["stored_bandwidth"] as? NSNumber)?.int64Value, usualMaximum: nil) {
            let variants = try hlsMasterVariants(text: playlist, baseUrl: text(c, "current_url"))
            if let index = c["selected"] as? Int {
                state.select(variant: variants[index])
            }
            quality = QualityMenu(state: state, variants: variants)
        } else {
            quality = nil
        }
        let selection = sourceSelection(
            item: item,
            candidates: readCandidates(c, url: ""),
            versions: readCandidates(["candidates": c["versions"]!], url: ""),
            playableTypes: c["playable_types"] as? [String],
            currentUrl: c["current_url"] as? String,
            language: c["language"] as? String ?? "en",
            quality: quality
        )
        let expected = c["entries"] as! [Object]
        let entries: [Object] = selection.entries.map { entry in
            precondition(candidateMediaKind(candidate: entry.candidate) == entry.kind)
            return ["group": entry.group == .format ? "format" : "version",
                    "kind": entry.kind == .audio ? "audio" : "video",
                    "label": entry.label, "is_current": entry.isCurrent]
        }
        check(entries, expected, label)
        let qualityEntries: [Object] = selection.qualityEntries.map {
            ["label": $0.label, "is_current": $0.isCurrent, "variant": nullable($0.variant?.url)]
        }
        check(qualityEntries, c["quality_entries"] ?? [], label)
        check(selection.qualityTitle, c["quality_title"] ?? "Quality", label)
        let showsControl = expected.count >= 2 || !qualityEntries.isEmpty
        check(selection.showsControl, showsControl, label)
        let currentLabel = expected.first { showsControl && $0["is_current"] as? Bool == true }?["label"]
        check(nullable(selection.currentLabel), currentLabel ?? null, label)
        check(selection.formatsTitle, document["formats_title"]!, label)
        check(selection.versionsTitle, document["versions_title"]!, label)
    }
    for c in document["starts"] as! [Object] {
        var keptPosition: Double? = nil
        for step in c["steps"] as! [Object] {
            let group: SourceGroup = text(step, "group") == "format" ? .format : .version
            let result = selectionStart(item: selectionItem(text(c, "item")), group: group,
                                        position: double(step, "position"), keptPosition: keptPosition)
            check(nullable(result.start), step["expected_start"]!, text(c, "name"))
            check(nullable(result.keptPosition), step["expected_kept"]!, text(c, "name"))
            keptPosition = result.keptPosition
        }
    }

    let media = document["media"] as! Object
    var response = media["response"] as! Object
    let bytes = try JSONSerialization.data(withJSONObject: response)
    let read = readTrackMedia(bytes: bytes)!
    precondition(read.candidates == readCandidates(media, url: ""))
    precondition(read.versions == readCandidates(["candidates": media["versions"]!], url: ""))
    let selection = sourceSelection(item: .track, candidates: read.candidates, versions: read.versions,
                                    playableTypes: nil, currentUrl: text(media, "current_url"), language: "en")
    check(nullable(selection.currentLabel), media["current_label"]!, "Track play selection")
    let data = response["data"] as! Object
    var badMedia = data
    badMedia["source_enclosures"] = "invalid"
    response["data"] = badMedia
    let valueOnly = try JSONSerialization.data(withJSONObject: response)
    precondition(readTrackMedia(bytes: valueOnly) == nil)
    let value = boostReadTrackValue(bytes: bytes, playId: "play")!
    precondition(value == boostReadTrackValue(bytes: valueOnly, playId: "play"))
    var badValue = data
    badValue["payment_routes"] = "invalid"
    response["data"] = badValue
    let mediaOnly = try JSONSerialization.data(withJSONObject: response)
    precondition(boostReadTrackValue(bytes: mediaOnly, playId: "play") == nil)
    precondition(readTrackMedia(bytes: mediaOnly) == read)

    let stored = document["stored"] as! Object
    let queue = PlaybackQueue.read(bytes: try JSONSerialization.data(withJSONObject: stored["queue"]!))
    precondition(queue.view().context.first?.versions.isEmpty == true)
    let queueJSON = try JSONSerialization.jsonObject(with: queue.toJson()) as! Object
    check(queueJSON["context"]!, (stored["queue"] as! Object)["context"]!, "Stored queue item")
    let library = LibraryModel()
    let libraryJSON = stored["library"] as! Object
    _ = try library.update(event: .load(library: JSONSerialization.data(withJSONObject: libraryJSON), follows: nil))
    precondition(library.view(language: "en").lists.tracks.count == 2)
    precondition(library.view(language: "en").lists.tracks.allSatisfy { $0.versions.isEmpty })
    for effect in try library.update(event: .removeTrack(trackGuid: text(stored, "remove_track"))) {
        if case .saveLibrary(let data) = effect {
            let saved = try JSONSerialization.jsonObject(with: data) as! Object
            check(saved["singleTracks"]!, Array((libraryJSON["singleTracks"] as! [Object]).prefix(1)), "Stored Library track")
            return
        }
    }
    fatalError("The Library did not give a save effect.")
}

try sourceSelectionCases(root)

func qualityCases(_ root: String) throws {
    let file = URL(fileURLWithPath: root).appendingPathComponent("quality-cases.json")
    let document = try JSONSerialization.jsonObject(with: Data(contentsOf: file)) as! Object
    let playlists = document["playlists"] as! [String: String]
    let sources = document["sources"] as! [String]
    for c in document["cases"] as! [Object] {
        let item = selectionItem(text(c, "item"))
        let quality = newQuality(item: item, storedBandwidth: (c["stored_bandwidth"] as? NSNumber)?.int64Value,
                                 usualMaximum: (c["usual_maximum"] as? NSNumber)?.int64Value)
        precondition((quality == nil) == (item == .track))
        guard let quality else { continue }
        let trial = SourceTrial(candidates: sources.flatMap { readCandidates([:], url: $0) })
        for step in c["steps"] as! [Object] {
            let master = step["master"] as? String ?? sources[0]
            let variants = try (step["playlist"] as? String).map { try hlsMasterVariants(text: playlists[$0]!, baseUrl: master) } ?? []
            let actual: Any
            switch text(step, "op") {
            case "playback":
                actual = quality.playback(masterUrl: master, variants: variants).map {
                    ["url": $0.url, "variant": $0.variant.url, "maximum_bitrate": nullable($0.maximumBitrate)] as Object
                } ?? (null as Any)
            case "select":
                quality.select(variant: (step["variant"] as? Int).map { variants[$0] })
                continue
            case "failed": actual = quality.failed()
            case "source_changed":
                quality.sourceChanged()
                continue
            case "trial":
                let input: SourceInput
                switch text(step, "input") {
                case "start": input = .start
                case "try_same_source": input = .trySameSource
                case "audio_started": input = .audioStarted
                case "failed": input = .failed(failure: .noAudio)
                default: preconditionFailure("Unknown trial input.")
                }
                switch trial.step(input: input) {
                case .try(_, _, let url, _, _, _): actual = url
                case .keep: actual = null
                case .loadError: preconditionFailure("Unexpected trial load error.")
                }
            default: preconditionFailure("Unknown quality input.")
            }
            check(actual, step["expected"]!, text(c, "name"))
        }
    }
}

try qualityCases(root)

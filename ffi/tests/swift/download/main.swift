// Runs the shared download cases (musicindex ADR 0117 R-CORE-5).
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
func txt(_ v: Object, _ k: String) -> String { v[k] as! String }
func flag(_ v: Object, _ k: String) -> Bool { v[k] as! Bool }
func uint(_ v: Object, _ k: String) -> UInt64 { (v[k] as? NSNumber)?.uint64Value ?? 0 }
func list(_ v: Object, _ k: String) -> [String] { v[k] as! [String] }
func opt(_ v: Any?) -> Any { v ?? null }
func data(_ v: Any) -> Data { try! JSONSerialization.data(withJSONObject:v, options:.fragmentsAllowed) }
func json(_ v: Data) -> Any { try! JSONSerialization.jsonObject(with:v, options:.fragmentsAllowed) }
func equal(_ a: Any, _ b: Any) -> Bool {
    if a is NSNull { return b is NSNull }
    if let a=a as? Object,let b=b as? Object { return Set(a.keys)==Set(b.keys) && a.allSatisfy { equal($0.value,b[$0.key]!) } }
    if let a=a as? [Any],let b=b as? [Any] { return a.count==b.count && zip(a,b).allSatisfy { equal($0.0,$0.1) } }
    if let a=a as? NSNumber,let b=b as? NSNumber { return a==b || (CFGetTypeID(a) != CFBooleanGetTypeID() && CFGetTypeID(b) != CFBooleanGetTypeID() && abs(a.doubleValue-b.doubleValue)<1e-12) }
    return (a as? String).map { $0 == b as? String } ?? false
}
func check(_ actual: Any, _ expected: Any) { precondition(equal(actual,expected),"Actual: \(actual)\nExpected: \(expected)") }
func group(_ v: Object) -> MediumGroup? {
    switch v["group"] as? String {
    case "music": .music
    case "podcast": .podcast
    default: nil
    }
}
func job(_ v: Object) -> DownloadJob {
    let url = txt(v, "audioURL")
    return DownloadJob(isExplicit: v["isExplicit"] as? Bool ?? false,
                       feedGuid: txt(v, "feedGuid"), trackGuid: txt(v, "trackGuid"),
                       audioUrl: url, candidates: readCandidates(v, url: url),
                       source: (v["source"] as? NSNumber)?.uint32Value ?? 0, group: group(v))
}
func jobJSON(_ v: DownloadJob) -> Object {
    var result: Object = ["feedGuid":v.feedGuid,"trackGuid":v.trackGuid,"audioURL":v.audioUrl,"candidates":v.candidates.map(candidateJSON),"source":v.source]
    if let group = v.group { result["group"] = group == .podcast ? "podcast" : "music" }
    if v.isExplicit { result["isExplicit"] = true }
    return result
}
func jobState(_ v: Any?) -> DownloadJobState? { switch v as? String { case "queued": .queued;case "running": .running;case "failed": .failed;default:nil } }
func jobStateJSON(_ v: DownloadJobState?) -> Any { switch v { case .queued:"queued";case .running:"running";case .failed:"failed";case nil:null } }
func fraction(_ v: Any?) -> Double? { switch v as? String { case "nan": .nan;case "infinity": .infinity;case "-infinity": -.infinity;default:(v as? NSNumber)?.doubleValue } }
func state(_ v: Object) -> LibraryItemState {
    switch txt(v,"type") {
    case "not_in_library": .notInLibrary;case "in_library": .inLibrary;case "queued": .queued;case "downloaded": .downloaded;case "failed": .failed
    case "downloading": .downloading(fraction:fraction(v["fraction"])!)
    case "partly": .partly(downloaded:UInt32(uint(v,"downloaded")),of:UInt32(uint(v,"of")))
    default: fatalError("Unknown state")
    }
}
func stateJSON(_ v: LibraryItemState) -> Object {
    switch v { case .notInLibrary:["type":"not_in_library"];case .inLibrary:["type":"in_library"];case .queued:["type":"queued"];case .downloaded:["type":"downloaded"];case .failed:["type":"failed"];case .downloading(let f):["type":"downloading","fraction":f];case .partly(let d,let n):["type":"partly","downloaded":d,"of":n] }
}
func trackActionName(_ action: TrackRowAction) -> String {
    switch action {
    case .playNext: "play_next"
    case .addToQueue: "add_to_queue"
    case .addToPlaylist: "add_to_playlist"
    case .copyRssUrl: "copy_rss_url"
    case .addToLibrary: "add_to_library"
    case .removeFromLibrary: "remove_from_library"
    case .download: "download"
    case .removeDownload: "remove_download"
    case .removeFromPlaylist: "remove_from_playlist"
    case .removeFromUpNext: "remove_from_up_next"
    case .markHeard: "mark_heard"
    case .information: "information"
    case .report: "report"
    }
}
func trackItemJSON(_ item: TrackRowItem) -> Object {
    ["action": trackActionName(item.action), "label": item.label, "destructive": item.destructive]
}
func checkTrackActions(_ c: Object) {
    let input = c["input"] as! Object
    let place: TrackRowPlace = switch txt(input, "place") {
    case "list": .list
    case "new": .new
    case "up_next": .upNext
    case "playlist": .playlist
    case "player": .player
    case "context": .context
    case "history": .history
    default: fatalError("Unknown track row place.")
    }
    let actions = trackRowActions(input: TrackRowInput(
        playBlock: input["play_block"] as? String == "explicit_setting" ? .explicitSetting : nil,
        place: place,
        state: state(input["state"] as! Object),
        selecting: flag(input, "selecting"),
        playable: flag(input, "playable"),
        privateFeed: flag(input, "private_feed"),
        hasGuids: input["has_guids"] as? Bool ?? false
    ), language: "en")
    check([
        "menu": actions.menu.map(trackItemJSON),
        "leading": actions.leading.map(trackItemJSON),
        "leading_full": opt(actions.leadingFull.map(trackActionName)),
        "trailing": actions.trailing.map(trackItemJSON),
        "trailing_full": opt(actions.trailingFull.map(trackActionName))
    ], c["expected"]!)
    for (slide, full) in [(actions.leading, actions.leadingFull), (actions.trailing, actions.trailingFull)] {
        precondition(slide.allSatisfy { actions.menu.contains($0) })
        if let full { precondition(slide.first?.action == full) }
    }
}
func tapName(_ tap: DownloadTap) -> String {
    switch tap {
    case .addToLibrary: "add_to_library"
    case .more: "more"
    case .stopDownload: "stop_download"
    case .retryDownload: "retry_download"
    }
}
func settings(_ value: Object) -> DownloadSettings {
    func typeSettings(_ key: String) -> DownloadTypeSettings {
        let group = value[key] as! Object
        return DownloadTypeSettings(autoDownload: flag(group, "auto_download"), wifiOnly: flag(group, "wifi_only"))
    }
    return DownloadSettings(music: typeSettings("music"), podcasts: typeSettings("podcasts"))
}
func event(_ e: Object) -> DownloadEvent {
    let now=uint(e,"now_ms")
    switch txt(e,"type") {
    case "explicit_items": return .explicitItems(show:flag(e,"show"),nowMs:now)
    case "settings": return .settings(settings: settings(e["settings"] as! Object), nowMs: now)
    case "network":
        let network: DownloadNetwork
        switch txt(e, "network") {
        case "none": network = .none
        case "metered": network = .metered
        case "not_metered": network = .notMetered
        default: fatalError("Unknown network kind.")
        }
        return .network(network: network, nowMs: now)
    case "app_paused": return .appPaused(nowMs: now)
    case "app_resumed": return .appResumed(nowMs: now)
    case "launch":
        return .launch(queue: (e["queue"] is NSNull) ? nil : data(e["queue"]!),
                       pendingDeletions: (e["pending_deletions"] is NSNull) ? nil : data(e["pending_deletions"]!),
                       downloaded: list(e, "downloaded"), podcastGuids: e["podcast_guids"] as? [String] ?? [])
    case "recovered":return .recovered(tasks:(e["tasks"] as! [Object]).map { ExistingTask(trackGuid:$0["track_guid"] as? String,taskId:txt($0,"task_id"),live:flag($0,"live")) },nowMs:now)
    case "task_started":return .taskStarted(trackGuid:txt(e,"track_guid"),taskId:txt(e,"task_id"))
    case "progress":return .progress(trackGuid:txt(e,"track_guid"),taskId:txt(e,"task_id"),fraction:fraction(e["fraction"]))
    case "completed":let o=e["outcome"] as! Object;let outcome:DownloadOutcome=txt(o,"type")=="stored" ? .stored:.failed(status:(o["status"] as? NSNumber).map { $0.uint16Value },retryAfter:o["retry_after"] as? String);return .completed(trackGuid:txt(e,"track_guid"),taskId:txt(e,"task_id"),outcome:outcome,nowMs:now)
    case "enqueue":
        let jobs = (e["tracks"] as? [Object])?.map { try! downloadJob(track: libraryTrack($0)) }
            ?? (e["jobs"] as! [Object]).map(job)
        return .enqueue(jobs: jobs, nowMs: now)
    case "enqueue_batch":return .enqueueBatch(undo:uint(e,"undo"),jobs:(e["jobs"] as! [Object]).map(job),nowMs:now)
    case "undo_enqueue_batch":return .undoEnqueueBatch(undo:uint(e,"undo"),keep:list(e,"keep"),nowMs:now)
    case "stop":return .stop(trackGuids:list(e,"track_guids"),nowMs:now)
    case "mark_for_deletion":return .markForDeletion(trackGuids:list(e,"track_guids"),nowMs:(e["now_ms"] as! NSNumber).uint64Value)
    case "keep":return .keep(trackGuids:list(e,"track_guids"),nowMs:(e["now_ms"] as! NSNumber).uint64Value)
    case "commit":return .commit(trackGuids:list(e,"track_guids"),nowMs:now)
    case "cancel_and_delete":return .cancelAndDelete(trackGuids:list(e,"track_guids"),nowMs:now)
    case "wake":return .wake(nowMs:now)
    default:fatalError("Unknown event")
    }
}
func effectJSON(_ e: DownloadEffect) -> Object {
    switch e {
    case .startDownload(let job, let unmetered):["type":"start_download","job":jobJSON(job),"needs_unmetered":unmetered]
    case .resumeTask(let id):["type":"resume_task","task_id":id]
    case .cancelTask(let id):["type":"cancel_task","task_id":id]
    case .deleteFiles(let guids):["type":"delete_files","track_guids":guids]
    case .saveQueue(let bytes):["type":"save_queue","json":json(bytes)]
    case .savePendingDeletions(let bytes):["type":"save_pending_deletions","json":json(bytes)]
    case .wakeAt(let at):["type":"wake_at","at_ms":at]
    }
}
func libraryTrack(_ v: Object) -> LibraryTrack {
    LibraryTrack(isExplicit: v["isExplicit"] as? Bool ?? false, group:group(v) ?? .music,feedGuid:txt(v,"feedGuid"),trackGuid:txt(v,"trackGuid"),title:txt(v,"title"),artist:txt(v,"artist"),artistInputs:nil,releaseTitle:txt(v,"releaseTitle"),typeWord:txt(v,"typeWord"),releaseKind:nil,trackCount:nil,source:v["source"].map { String(decoding: data($0), as: UTF8.self) },medium:v["medium"] as? String,podcastGuid:nil,valueBlocks:nil,releaseDate:nil,artworkUrl:nil,durationSeconds:nil,audioUrl:txt(v,"audioURL"),candidates:readCandidates(v,url:txt(v,"audioURL")), versions: [],match:nil,itemGuid:nil,channelValueBlocks:nil)
}
func libraryRelease(_ v: Object) -> LibraryRelease {
    LibraryRelease(isExplicit: v["isExplicit"] as? Bool ?? false, group: group(v) ?? .music,
                   feedGuid: txt(v, "feedGuid"), title: txt(v, "title"), artist: txt(v, "artist"),
                   artistInputs: nil, typeWord: txt(v, "typeWord"), releaseKind: nil, trackCount: nil,
                   source: v["source"].map { String(decoding: data($0), as: UTF8.self) },
                   medium: v["medium"] as? String, podcastGuid: nil, valueBlocks: nil, releaseDate: nil,
                   artworkUrl: nil, tracks: (v["tracks"] as! [Object]).map(libraryTrack))
}
func groupViewJSON(_ view: DownloadSettingsGroupView) -> Object {
    ["heading": view.heading, "auto_download_label": view.autoDownloadLabel,
     "auto_download_help": view.autoDownloadHelp, "auto_download": view.autoDownload,
     "wifi_only_label": view.wifiOnlyLabel, "wifi_only": view.wifiOnly]
}
func checkSettings(_ c: Object) {
    switch txt(c, "op") {
    case "view":
        let values = (c["settings"] as? Object).map(settings) ?? defaultDownloadSettings()
        let view = downloadSettingsView(settings: values, language: txt(c, "language"))
        check(["library_value": view.libraryValue, "music": groupViewJSON(view.music),
               "podcasts": groupViewJSON(view.podcasts)], c["expected"]!)
    case "auto":
        let model = DownloadModel()
        for e in c["events"] as! [Object] { check(model.update(event: event(e)).map(effectJSON), []) }
        for query in c["queries"] as! [Object] {
            let items = query["items"] as! Object
            let add: LibraryAddItems = txt(items, "type") == "release"
                ? .release(release: libraryRelease(items["release"] as! Object))
                : .tracks(tracks: (items["tracks"] as! [Object]).map(libraryTrack))
            check(try! model.autoDownloadJobs(items: add).map(jobJSON), query["expected"]!)
        }
    case "podcast_guids":
        let library = LibraryModel()
        _ = try! library.update(event: .load(library: data(c["library"]!), follows: nil))
        check(library.podcastTrackGuids(), c["expected"]!)
    default: fatalError("Unknown operation.")
    }
}
func checkReasons(_ model: DownloadModel, _ step: Object) {
    for query in step["reasons"] as? [Object] ?? [] {
        let language = txt(query, "language")
        let reason: String?
        if let guid = query["track_guid"] as? String {
            reason = model.waitReason(trackGuid: guid, language: language)
        } else {
            reason = model.releaseWaitReason(trackGuids: list(query, "track_guids"), language: language)
        }
        check(opt(reason), query["expected"]!)
        if let word = query["word"] as? String {
            check(libraryItemWordWithReason(state: state(query["state"] as! Object), reason: reason, language: language), word)
        }
    }
}
let root=URL(fileURLWithPath:CommandLine.arguments[1],isDirectory:true)
for subject in ["queue","stored","file-name","item-state","model","network","settings","playback","track-actions"] {
    let cases=json(try! Data(contentsOf:root.appendingPathComponent(subject+"-cases.json"))) as! [Object]
    for c in cases {
        print(subject+": "+txt(c,"name"))
        precondition(c["owner"] is String && c["source"] is String)
        switch subject {
        case "track-actions":
            checkTrackActions(c)
        case "queue":
            var queue=DownloadQueue()
            for s in c["steps"] as! [Object] {
                let now=uint(s,"now_ms")
                switch txt(s,"op") {
                case "enqueue":queue.enqueue(jobs:(s["jobs"] as! [Object]).map(job))
                case "start":check(queue.start(nowMs:now).map(jobJSON),s["started"]!)
                case "finished":queue.finished(trackGuid:txt(s,"track_guid"))
                case "failed":queue.failed(trackGuid:txt(s,"track_guid"),rateLimitSecs:(s["rate_limit_secs"] as? NSNumber)?.uint64Value,nowMs:now)
                case "cancel":queue.cancel(trackGuids:list(s,"track_guids"))
                case "requeue":queue.requeueRunning(except:list(s,"except_"))
                case "roundtrip":let written=queue.write();queue=DownloadQueue.read(bytes:written);check(json(queue.write()),json(written))
                default:fatalError("Unknown operation")
                }
                for (guid,expected) in s["states"] as? Object ?? [:] { check(jobStateJSON(queue.state(trackGuid:guid)),expected) }
                check(opt(queue.nextStart(nowMs:now)),s["next_start"]!)
            }
        case "stored":
            let input=(c["file"] as? String).map { try! Data(contentsOf:root.appendingPathComponent($0)) } ?? txt(c,"bytes").data(using:.utf8)!
            if txt(c,"op").hasPrefix("queue") {
                let written = DownloadQueue.read(bytes:input).write()
                if c["exact_bytes"] as? Bool == true { check(written == input, true) }
                check(json(written),c["expected"] ?? json(input))
            }
            else {
                let got=readPendingDeletions(bytes:input)
                let expected=c["expected"] as? [String] ?? (json(input) as! [String])
                check(got.sorted(),Array(Set(expected)).sorted());check(json(writePendingDeletions(trackGuids:got)),got.sorted())
            }
        case "file-name":
            if txt(c,"op")=="name" { check(downloadFileStem(trackGuid:txt(c,"track_guid")),c["stem"]!);check(downloadFileName(trackGuid:txt(c,"track_guid"),audioUrl:txt(c,"audio_url")),c["file_name"]!) }
            check(opt(downloadTrackGuid(fileName:txt(c,"file_name"))),c["expected"]!)
        case "item-state":
            switch txt(c,"op") {
            case "track":check(stateJSON(trackItemState(inLibrary:flag(c,"in_library"),hasFile:flag(c,"has_file"),job:jobState(c["job"]),fraction:fraction(c["fraction"]))),c["expected"]!)
            case "release":check(stateJSON(releaseItemState(inLibrary:flag(c,"in_library"),tracks:(c["tracks"] as! [Object]).map(state))),c["expected"]!)
            case "words":
                let s=state(c["state"] as! Object);check(libraryItemWord(state:s, language: "en"),c["word"]!);check(libraryItemPageWord(state:s, language: "en"),c["page_word"]!)
                let color:String=switch libraryItemColorRole(state:s) {case .secondary:"secondary";case .accent:"accent";case .warning:"warning"}
                check(tapName(libraryItemTap(state: s)), c["tap"]!)
                check(tapName(playerItemTap(state: s)), c["player_tap"]!)
                check(color, c["color_role"]!)
            default:fatalError("Unknown operation")
            }
        case "settings": checkSettings(c)
        case "model", "network":
            let model=DownloadModel()
            for s in c["steps"] as! [Object] {
                check(model.update(event:event(s["event"] as! Object)).map(effectJSON),s["effects"]!)
                checkReasons(model, s)
                if let expected = s["release_state"] {
                    let tracks = (c["release_tracks"] as! [[Any]]).map {
                        DownloadTrack(trackGuid: $0[0] as! String, inLibrary: $0[1] as! Bool)
                    }
                    check(stateJSON(model.releaseState(inLibrary: false, tracks: tracks)), expected)
                }
                if let batch = s["batch"] as? Object {
                    let undo = uint(batch,"undo")
                    check(model.batchCount(undo:undo),batch["count"]!)
                    check(model.laterDownloads(undo:undo),batch["later_downloads"]!)
                }
                for q in s["queries"] as? [Object] ?? [] {
                    let g=txt(q,"track_guid"),member=flag(q,"in_library")
                    check(stateJSON(model.trackState(trackGuid:g,inLibrary:member)),q["state"]!)
                    check(stateJSON(model.releaseState(inLibrary:member,tracks:[DownloadTrack(trackGuid:g,inLibrary:member)])),q["state"]!)
                    check(model.canDownload(trackGuid:g),q["can_download"]!);check(model.hasDownload(trackGuid:g),q["has_download"]!);check(model.playsFromFile(trackGuid:g),q["plays_from_file"]!)
                }
                for q in s["may_store"] as? [Object] ?? [] { check(model.mayStore(trackGuid:txt(q,"track_guid"),taskId:txt(q,"task_id")),q["expected"]!) }
            }
        case "playback":
            switch txt(c,"op") {
            case "job":check(jobJSON(try! downloadJob(track:libraryTrack(c["track"] as! Object))),c["expected"]!)
            case "setting":check(downloadWhatYouAddKey(),c["key"]!);check(downloadWhatYouAddDefault(),c["default"]!)
            case "source":
                let v=c["item"] as! Object
                let item=QueueItem(isExplicit: v["isExplicit"] as? Bool ?? false, group:.music,id:txt(v,"id"),feedGuid:txt(v,"feedGuid"),trackGuid:txt(v,"trackGuid"),title:txt(v,"title"),artist:nil,imageUrl:nil,audioUrl:txt(v,"audioURL"),candidates:readCandidates(v,url:txt(v,"audioURL")), versions: [],durationSeconds:nil)
                let result:Object=switch playbackSource(item:item,downloaded:list(c,"downloaded"),showExplicit:c["show_explicit"] as? Bool ?? false) {case .notPlayable(.explicitSetting):["type":"not_playable","reason":"explicit_setting"];case .file(let g):["type":"file","track_guid":g];case .stream(let candidates):["type":"stream","candidates":candidates.map(candidateJSON)]}
                check(result,c["expected"]!)
            default:fatalError("Unknown operation")
            }
        default:fatalError("Unknown subject")
        }
    }
    print("\(subject): \(cases.count) cases")
}

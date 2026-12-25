// Runs the shared stream cases through the Swift binding (musicindex ADR 0117 R-CORE-5).
import Foundation
import CoreFoundation

typealias Object = [String: Any]
let null = NSNull()
func nullable<T>(_ value: T?) -> Any { value.map { $0 as Any } ?? null }
func text(_ value: Object, _ key: String) -> String { value[key] as! String }
func optionalText(_ value: Object, _ key: String) -> String? { value[key] as? String }
func flag(_ value: Object, _ key: String) -> Bool { value[key] as! Bool }
func number(_ value: Any?) -> Double {
    if let word = value as? String, word == "NaN" { return .nan }
    return (value as! NSNumber).doubleValue
}
func equal(_ actual: Any, _ expected: Any) -> Bool {
    if actual is NSNull { return expected is NSNull }
    if let left = actual as? Object, let right = expected as? Object {
        return Set(left.keys) == Set(right.keys) && left.allSatisfy { equal($0.value, right[$0.key]!) }
    }
    if let left = actual as? [Any], let right = expected as? [Any] {
        return left.count == right.count && zip(left, right).allSatisfy { equal($0.0, $0.1) }
    }
    if let left = actual as? NSNumber, let right = expected as? NSNumber {
        let leftIsBool = CFGetTypeID(left) == CFBooleanGetTypeID()
        let rightIsBool = CFGetTypeID(right) == CFBooleanGetTypeID()
        return leftIsBool == rightIsBool && left == right
    }
    if let left = actual as? String, let right = expected as? String { return left == right }
    return false
}
func track(_ value: Any?) throws -> RelayTrackDisplay? {
    try decodeTrackDisplay(body: JSONSerialization.data(withJSONObject: ["track": value ?? null]))
}
func readIcyTrack(_ value: Any?) -> IcyTrack? {
    guard let v = value as? Object else { return nil }
    return IcyTrack(artist: optionalText(v, "artist"), title: text(v, "title"))
}
func icyTrack(_ value: IcyTrack?) -> Any {
    guard let t = value else { return null }
    return ["artist": nullable(t.artist), "title": t.title] as Object
}
func artwork(_ value: RelayArtwork?) -> Any {
    switch value {
    case nil: return null
    case .url(let url): return ["url": url] as Object
    case .relay(let sha256, let mime): return ["relay": ["sha256": sha256, "mime": mime]] as Object
    }
}
func readArtwork(_ value: Any?) -> RelayArtwork? {
    guard let v = value as? Object else { return nil }
    if let url = v["url"] as? String { return .url(url: url) }
    let relay = v["relay"] as! Object
    return .relay(sha256: text(relay, "sha256"), mime: text(relay, "mime"))
}
func lines(_ l: TrackLines) -> Object {
    ["title": l.title, "artist": nullable(l.artist), "artwork": artwork(l.artwork), "album": nullable(l.album),
     "date": l.date.map { ["year": $0.year, "month": $0.month, "day": $0.day] as Object } ?? null]
}
func readLines(_ value: Any?) -> TrackLines {
    let v = value as! Object
    let date = (v["date"] as? Object).map {
        RelayPublicationDay(year: UInt32(number($0["year"])), month: UInt32(number($0["month"])), day: UInt32(number($0["day"])))
    }
    return TrackLines(title: text(v, "title"), artist: optionalText(v, "artist"), artwork: readArtwork(v["artwork"]),
                      album: optionalText(v, "album"), date: date)
}
func readStation(_ value: Any?) -> StationIdentity? {
    guard let v = value as? Object else { return nil }
    return StationIdentity(title: optionalText(v, "title"), image: optionalText(v, "image"))
}
func readFrame(_ value: Any?) -> SegmentFrame? {
    guard let v = value as? Object else { return nil }
    return SegmentFrame(playId: optionalText(v, "play_id"))
}
func icyText(_ value: IcyText?) -> Any {
    guard let t = value else { return null }
    return ["text": t.text, "title_alone": nullable(t.titleAlone),
            "segment_frame": t.segmentFrame.map { ["play_id": nullable($0.playId)] as Object } ?? null] as Object
}
func syncSteps(_ c: Object) throws -> [Any] {
    let tracks = c["tracks"] as! Object
    var decoded: [(String, RelayTrackDisplay)] = []
    for name in tracks.keys.sorted() { decoded.append((name, try track(tracks[name])!)) }
    func named(_ value: Any?) throws -> RelayTrackDisplay? {
        guard let name = value as? String else { return nil }
        return try track(tracks[name])
    }
    // The result of a step names the case track. Thus each track of a case decodes to a different track.
    func name(_ selected: RelayTrackDisplay) -> String {
        let names = decoded.filter { $0.1 == selected }.map(\.0)
        precondition(names.count <= 1, "Two case tracks decode to one track")
        return names.first ?? "unknown"
    }
    let sync = IcySync()
    var held: [HeldValueEnd] = []
    var results: [Any] = []
    for step in c["steps"] as! [Object] {
        switch text(step, "type") {
        case "receive":
            if let h = sync.receive(track: try named(step["track"]), holdValueEnd: flag(step, "hold_value_end")) {
                held.append(h)
                results.append(["held": h.key] as Object)
            } else { results.append(null) }
        case "release": results.append(sync.releaseValueEnd(held: held[Int(number(step["hold"]))]))
        case "icy":
            sync.receiveIcyText(icy: IcyText(text: text(step, "text"), titleAlone: optionalText(step, "title_alone"),
                                             segmentFrame: readFrame(step["segment_frame"])))
            results.append(null)
        case "clear": sync.clearStates(); results.append(null)
        case "reset": sync.resetIcy(); results.append(null)
        case "relay_track": results.append(sync.relayTrack().map { name($0) as Any } ?? null)
        case "icy_track": results.append(icyTrack(sync.icyTrack()))
        case "has_icy": results.append(sync.hasIcy())
        case "lines": results.append(sync.lines(fallbackTitle: text(step, "fallback_title")).map(lines) ?? null)
        case "value_ended":
            let t = text(step, "track") == "relay_track" ? sync.relayTrack() : try named(step["track"])
            results.append(sync.valueEnded(track: t))
        case "station_lines":
            let fallbackTitle = text(step, "fallback_title")
            results.append(lines(trackLinesWithStation(lines: sync.lines(fallbackTitle: fallbackTitle),
                                                       station: readStation(step["station"]),
                                                       valueEnded: flag(step, "value_ended"), fallbackTitle: fallbackTitle)))
        default: fatalError("Unknown step")
        }
    }
    return results
}
func windowCheck(_ window: HlsWindow, _ check: Object) -> Any {
    let position = { number(check["position"]) }
    switch text(check, "type") {
    case "length": return window.length()
    case "effective_offset": return window.effectiveOffset()
    case "latest_position": return window.latestPosition()
    case "go_live_position": return window.goLivePosition()
    case "back_position": return window.backPosition(position: position())
    case "clamp": return window.clamp(position: position())
    case "distance_behind": return window.distanceBehind(position: position())
    case "shows_go_live": return window.showsGoLive(position: position())
    case "contains": return window.contains(position: position())
    default: fatalError("Unknown check")
    }
}
func variant(_ v: HlsVariant) -> Object {
    ["bandwidth": v.bandwidth, "url": v.url, "average_bandwidth": nullable(v.averageBandwidth),
     "height": nullable(v.height), "codecs": nullable(v.codecs), "separate_audio": v.separateAudio]
}
func apply(_ file: String, _ section: String, _ c: Object) throws -> Any {
    switch section {
    case "parse": return icyTrack(icyTitleParse(text: text(c, "text")))
    case "text": return nullable(icyTitleText(streamTitle: optionalText(c, "stream_title"), artist: optionalText(c, "artist"), title: optionalText(c, "title")))
    case "icy_text": return icyText(icyTitleIcyText(streamTitle: optionalText(c, "stream_title"), artist: optionalText(c, "artist"), title: optionalText(c, "title")))
    case "segment_frames":
        return segmentFrameParse(value: text(c, "value")).map { ["play_id": nullable($0.playId)] as Object } ?? null
    case "select" where file == "track-lines-cases.json":
        return trackLinesSelect(relay: try track(c["relay"]), icy: readIcyTrack(c["icy"]),
                                fallbackTitle: text(c, "fallback_title")).map(lines) ?? null
    case "now_playing_artist": return trackLinesNowPlayingArtist(lines: readLines(c["lines"]), language: "en")
    case "with_station":
        return lines(trackLinesWithStation(lines: (c["lines"] as? Object).map(readLines),
                                           station: readStation(c["station"]), valueEnded: flag(c, "value_ended"),
                                           fallbackTitle: text(c, "fallback_title")))
    case "defaults": return ["now_playing_artist": trackLinesDefaultNowPlayingArtist(language: "en")] as Object
    case "identities":
        let payload = try decodeLiveValue(body: Data(text(c, "body").utf8))!
        guard let s = stationIdentity(payload: payload) else { return null }
        return ["title": nullable(s.title), "image": nullable(s.image), "artwork": artwork(stationIdentityArtwork(station: s))] as Object
    case "syncs": return try syncSteps(c)
    case "keys":
        let t = try track(c["track"])!
        return ["key": icyStateKey(track: t), "identity": icyStateIdentity(track: t)] as Object
    case "normalize": return icyNormalize(text: text(c, "text"))
    case "capacity": return icySyncCapacity()
    case "variants": return try hlsMasterVariants(text: text(c, "text"), baseUrl: text(c, "base_url")).map(variant)
    case "select":
        let variants = (c["variants"] as! [Object]).map { HlsVariant(bandwidth: Int64(number($0["bandwidth"])), url: text($0, "url"), averageBandwidth: nil, height: nil, codecs: nil, separateAudio: false) }
        let maximum = (c["maximum_bandwidth"] as? NSNumber).map { $0.int64Value }
        guard let selected = hlsSelectVariant(maximumBandwidth: maximum, variants: variants) else { return null }
        let playback = hlsPlayback(masterUrl: "https://media.example/master.m3u8", variant: selected)
        precondition(playback.url == selected.url && playback.variant == selected && playback.maximumBitrate == nil)
        return selected.bandwidth
    case "target_durations": return nullable(hlsTargetDuration(text: text(c, "text")))
    case "windows":
        do {
            let window = try HlsWindow(start: number(c["start"]), liveEdge: number(c["live_edge"]),
                                       targetDuration: number(c["target_duration"]), bufferSetting: number(c["buffer_setting"]))
            return (c["checks"] as! [Object]).map { windowCheck(window, $0) }
        } catch StreamError.InvalidWindow { return null }
    default: fatalError("Unknown section: \(section)")
    }
}

let files = ["icy-title-cases.json": ["parse", "text", "icy_text", "segment_frames"],
             "track-lines-cases.json": ["select", "now_playing_artist", "with_station", "defaults"],
             "station-identity-cases.json": ["identities"],
             "icy-sync-cases.json": ["syncs", "keys", "normalize", "capacity"],
             "hls-cases.json": ["variants", "select", "target_durations", "windows"]]
precondition(CommandLine.arguments.count == 2, "Supply the stream case directory")
var differences: [String] = []
for file in files.keys.sorted() {
    let data = try Data(contentsOf: URL(fileURLWithPath: CommandLine.arguments[1]).appendingPathComponent(file))
    let sections = try JSONSerialization.jsonObject(with: data) as! Object
    precondition(Set(sections.keys) == Set(files[file]!), "The sections differ")
    var count = 0
    for section in sections.keys.sorted() {
        let cases = sections[section] as! [Object]
        precondition(!cases.isEmpty, "The section is empty: \(section)")
        for c in cases {
            count += 1
            for key in ["name", "owner", "source"] { precondition(!text(c, key).isEmpty) }
            let label = "\(file): \(text(c, "owner")): \(text(c, "name"))"
            let actual = try apply(file, section, c)
            if !equal(actual, c["expected"]!) { differences.append("\(label): \(actual) differs from \(c["expected"]!)") }
        }
    }
    print("Swift binding: \(count) cases of \(file) \(differences.isEmpty ? "pass" : "checked").")
}
if !differences.isEmpty {
    differences.forEach { print($0) }
    exit(1)
}

let sessionFile=URL(fileURLWithPath:CommandLine.arguments[1]).appendingPathComponent("display-session-cases.json")
let sessionCases=(try JSONSerialization.jsonObject(with:Data(contentsOf:sessionFile)) as! Object)["sessions"] as! [Object]
for c in sessionCases {
    let session=DisplaySession(event:try (c["event_url"] as? String).map { try parseRelayEvent(uri:$0) })
    let tracks=c["tracks"] as! Object
    var closed=false
    for (index,step) in (c["steps"] as! [Object]).enumerated() {
        let e=step["event"] as! Object, kind=text(e,"type")
        if kind == "close" { closed=true }
        var result=DisplayResult(waits:[],changed:false)
        if !closed {
            let event: DisplayEvent
            if kind == "fire" { event = .fire(id:UInt64(number(e["id"]))) }
            else if kind == "alternate_stream" { event = .alternateStream }
            else if kind == "event_changed" { event = .eventChanged(event:try (e["event_url"] as? String).map { try parseRelayEvent(uri:$0) }) }
            else if kind == "icy" { event = .icyText(value:IcyText(text:text(e,"text"),titleAlone:optionalText(e,"title_alone"),segmentFrame:optionalText(e,"play_id").map { SegmentFrame(playId:$0) })) }
            else {
                let body: Data
                if let bodyText=optionalText(e,"body_text") { body=Data(bodyText.utf8) }
                else { body=try JSONSerialization.data(withJSONObject:["track":optionalText(e,"track").map { tracks[$0]! } ?? null]) }
                let streamed=RelayServerSentEvent(event:"display",id:nil,data:String(data:body,encoding:.utf8)!)
                let update: RelayUpdate
                switch kind {
                case "snapshot":update = .snapshot(value:body)
                case "event":update = .event(value:streamed)
                case "replay":update = .replay(value:streamed)
                case "status":
                    let status: RelayStatus
                    switch text(e,"status") { case "waiting":status = .waiting(seconds:3);case "not_found":status = .stopped(value:.notFound);case "not_reserved":status = .stopped(value:.notReserved);case "requested":status = .stopped(value:.requested);case "connecting":status = .connecting;case "live":status = .live;default:fatalError("Unknown status") }
                    update = .status(value:status)
                default:fatalError(kind)
                }
                let buffered: Double
                if let word=e["buffered_ahead_seconds"] as? String, word == "Infinity" { buffered = .infinity }
                else { buffered=e["buffered_ahead_seconds"].map(number) ?? 2.5 }
                event = .relay(update:update,bufferedAheadSeconds:buffered)
            }
            result=session.update(event:event)
        }
        let v=session.view(fallbackTitle:text(c,"fallback_title"))
        let relayName: Any
        if let selected=v.relayTrack {
            let matches=try tracks.keys.filter { try track(tracks[$0]) == selected }
            precondition(matches.count == 1,"The selected track must match one complete case track")
            relayName=matches[0]
        } else { relayName=null }
        let view: Object=["shown":v.shown.map { ["artist":nullable($0.artist),"title":$0.title,"artwork_url":nullable($0.artworkUrl)] as Object } ?? null,"has_icy":v.hasIcy,"relay_track":relayName,"lines":v.lines.map(lines) ?? null,"value_ended":v.valueEnded]
        let actual: Object=["waits":result.waits.map { ["id":$0.id,"milliseconds":$0.milliseconds] },"changed":result.changed]
        let label="\(text(c,"name")) step \(index)"
        precondition(equal(view,step["view"]!),"\(label) view: \(view), expected \(step["view"]!)")
        precondition(equal(actual,step["result"]!),"\(label) result: \(actual), expected \(step["result"]!)")
    }
}
print("Swift stream: \(sessionCases.count) display session cases passed")

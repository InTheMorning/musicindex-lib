// Runs the shared relay cases through the Swift binding (musicindex ADR 0117 R-CORE-5).
import Foundation
import CoreFoundation

typealias Object = [String: Any]
let null = NSNull()
func nullable<T>(_ value: T?) -> Any { value.map { $0 as Any } ?? null }
func text(_ value: Object, _ key: String) -> String { value[key] as! String }
func number(_ value: Object, _ key: String) -> UInt64 { (value[key] as! NSNumber).uint64Value }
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
func liveSource(_ value: LiveSource) -> String { value == .relay ? "relay" : "socket_io" }
func liveEvent(_ value: LiveItemEvent?) -> Any {
    guard let value else { return null }
    let e = value.event
    return ["source": nullable(value.source.map(liveSource)), "event": [
        "origin": e.origin, "event_id": e.eventId,
        "form": formName(e.form),
        "display_url": e.displayUrl, "display_events_url": e.displayEventsUrl,
        "metadata_url": e.metadataUrl, "value_events_url": e.valueEventsUrl,
        "socket_io_polling_url": e.socketIoPollingUrl]]
}
func readLiveEvent(_ value: Any?) -> LiveItemEvent? {
    guard let value = value as? Object else { return nil }
    let e = value["event"] as! Object
    return LiveItemEvent(event: RelayEvent(
        origin: text(e, "origin"), eventId: text(e, "event_id"),
        form: text(e, "form") == "server" ? .server : (text(e, "form") == "live_items" ? .liveItems : .eventQuery),
        displayUrl: text(e, "display_url"), displayEventsUrl: text(e, "display_events_url"),
        metadataUrl: text(e, "metadata_url"), valueEventsUrl: text(e, "value_events_url"),
        socketIoPollingUrl: text(e, "socket_io_polling_url")),
        source: (value["source"] as? String).map { $0 == "relay" ? .relay : .socketIo })
}
func liveDocumentFromCase(_ d: Object) -> LiveItemDocument {
    LiveItemDocument(eventId: text(d, "event_id"), metadataUrl: text(d, "metadata_url"),
        remoteValueUrl: text(d, "remote_value_url"), eventsUrl: text(d, "events_url"),
        socketIoUrl: text(d, "socket_io_url"), displayUrl: d["display_url"] as? String,
        displayEventsUrl: d["display_events_url"] as? String)
}
func liveBody(_ c: Object) -> Data? {
    if let body = c["body"] as? String { return Data(body.utf8) }
    return (c["body_bytes"] as? [NSNumber]).map { Data($0.map { $0.uint8Value }) }
}
func split(_ value: Any?) -> Double? {
    guard let number = value as? NSNumber, CFGetTypeID(number) != CFBooleanGetTypeID() else { return nil }
    return number.doubleValue
}
func status(_ value: RelayStatus) -> Any {
    switch value {
    case .connecting: return "connecting"
    case .live: return "live"
    case .waiting(let seconds): return ["waiting": seconds]
    case .stopped(let reason):
        let word: String
        switch reason {
        case .requested: word = "requested"
        case .notFound: word = "not_found"
        case .notReserved: word = "not_reserved"
        }
        return ["stopped": word]
    }
}
func readStatus(_ value: Any) -> RelayStatus {
    if let word = value as? String {
        switch word {
        case "live": return .live
        case "connecting": return .connecting
        default: fatalError("Unknown status: \(word)")
        }
    }
    let object = value as! Object
    if let seconds = object["waiting"] as? NSNumber { return .waiting(seconds: seconds.uint32Value) }
    switch text(object, "stopped") {
    case "requested": return .stopped(value: .requested)
    case "not_found": return .stopped(value: .notFound)
    case "not_reserved": return .stopped(value: .notReserved)
    default: fatalError("Unknown stop reason")
    }
}
func event(_ value: RelayServerSentEvent) -> Object {
    ["event": value.event, "id": nullable(value.id), "data": value.data]
}
func update(_ value: RelayUpdate) -> Object {
    switch value {
    case .snapshot(let body): return ["snapshot": String(decoding: body, as: UTF8.self)]
    case .event(let value): return ["event": event(value)]
    case .replay(let value): return ["replay": event(value)]
    case .status(let value): return ["status": status(value)]
    }
}
func destination(_ value: RelayValueDestination) -> Object {
    let kind: Object
    switch value.kind {
    case .node(let pubkey): kind = ["node": pubkey]
    case .lightningAddress(let name, let host): kind = ["lnaddress": ["name": name, "host": host]]
    }
    return ["kind": kind, "name": nullable(value.name), "split": value.split, "fee": value.fee,
            "custom_key": nullable(value.customKey), "custom_value": nullable(value.customValue)]
}
func payload(_ value: RelayValuePayload?) -> Any {
    guard let p = value else { return null }
    var result: Object = ["title": p.title, "event_guid": p.eventGuid, "block_guid": p.blockGuid,
                          "feed_guid": nullable(p.feedGuid), "item_guid": nullable(p.itemGuid),
                          "podcast_name": nullable(p.podcastName), "image": nullable(p.image),
                          "is_dead_block": p.isDeadBlock, "is_payable": p.isPayable,
                          "destinations": p.destinations.map(destination)]
    if let group = p.group { result["group"] = group }
    return result
}
func streamInput(_ v: Object) -> RelayEventStreamInput {
    let token = (v["token"] as? NSNumber)?.uint64Value ?? 0
    switch text(v, "type") {
    case "start": return .start
    case "stop": return .stop
    case "network_changed": return .networkChanged
    case "snapshot_response": return .snapshotResponse(token: token, status: UInt16(number(v, "status")), body: Data(text(v, "body").utf8))
    case "snapshot_failed": return .snapshotFailed(token: token)
    case "stream_response": return .streamResponse(token: token, status: UInt16(number(v, "status")))
    case "stream_failed": return .streamFailed(token: token)
    case "stream_ended": return .streamEnded(token: token)
    case "timer_fired": return .timerFired(token: token)
    case "line": return .line(token: token, line: text(v, "line"))
    default: fatalError("Unknown stream input")
    }
}
func socketInput(_ v: Object) -> RelaySocketIoInput {
    let token = (v["token"] as? NSNumber)?.uint64Value ?? 0
    switch text(v, "type") {
    case "start": return .start
    case "stop": return .stop
    case "network_changed": return .networkChanged
    case "http_response": return .httpResponse(token: token, status: UInt16(number(v, "status")), body: Data(text(v, "body").utf8))
    case "http_failed": return .httpFailed(token: token)
    case "timer_fired": return .timerFired(token: token)
    default: fatalError("Unknown socket input")
    }
}
func command(_ value: RelayEventStreamCommand) -> Object {
    switch value {
    case .fetchSnapshot(let token, let url): return ["fetch_snapshot": ["token": token, "url": url]]
    case .openStream(let token, let url, let id): return ["open_stream": ["token": token, "url": url, "last_event_id": nullable(id)]]
    case .startTimer(let token, let seconds): return ["start_timer": ["token": token, "seconds": seconds]]
    case .cancel(let token): return ["cancel": token]
    case .update(let value): return ["update": update(value)]
    }
}
func command(_ value: RelaySocketIoCommand) -> Object {
    switch value {
    case .get(let token, let url, let timeout): return ["get": ["token": token, "url": url, "timeout_seconds": timeout]]
    case .post(let token, let url, let body, let timeout):
        return ["post": ["token": token, "url": url, "body": String(decoding: body, as: UTF8.self), "timeout_seconds": timeout]]
    case .startTimer(let token, let seconds): return ["start_timer": ["token": token, "seconds": seconds]]
    case .cancel(let token): return ["cancel": token]
    case .update(let value): return ["update": update(value)]
    }
}
func display(_ value: RelayTrackDisplay?) -> Any {
    guard let t = value else { return null }
    let artwork: Any
    switch t.artwork {
    case .relay(let sha256, let mime): artwork = ["relay": ["sha256": sha256, "mime": mime]]
    case .url(let url): artwork = ["url": url]
    case nil: artwork = null
    }
    return ["artist": t.artist, "title": t.title, "artwork": artwork,
        "value": t.value.map { ["event_guid": $0.eventGuid, "block_guid": $0.blockGuid] as Any } ?? null,
        "album": nullable(t.album), "song_line": nullable(t.songLine), "play_id": nullable(t.playId),
        "funding": t.funding.map { ["url": $0.url, "label": nullable($0.label), "shown_text": $0.shownText] as Object },
        "pub_date": t.pubDate.map { ["year": $0.year, "month": $0.month, "day": $0.day] as Any } ?? null] as Object
}
func blockName(_ value: RelayBlockType?) -> Any {
    switch value { case .music: return "music"; case .chapter: return "chapter"
    case .podcast: return "podcast"; case .other: return "other"; case nil: return null }
}
func apply(_ section: String, _ c: Object) throws -> Any {
    switch section {
    case "support_links":
        guard let f = relaySupportLink(url: text(c, "url"), label: c["label"] as? String) else { return null }
        return ["url": f.url, "label": nullable(f.label), "shown_text": f.shownText] as Object
    case "kinds":
        switch try decodeTrackDisplay(body: Data(text(c, "body").utf8))!.kind {
        case .talk: return "talk"
        case .liveSet: return "live_set"
        case nil: return null
        }
    case "tracks":
        do { return display(try decodeTrackDisplay(body: Data(text(c, "body").utf8))) }
        catch RelayError.InvalidPayload { return "invalid" }
    case "remote_tracks": return display(remoteValueTrack(payload: Data(text(c, "body").utf8)))
    case "block_types": return blockName(relayBlockType(payload: Data(text(c, "body").utf8)))
    case "selected_keys":
        let track = try decodeTrackDisplay(body: JSONSerialization.data(withJSONObject: c["track"]!))!
        let type = relayBlockType(payload: try JSONSerialization.data(withJSONObject: ["type": text(c, "block_type")]))!
        let selection = c["selection"] as! Object
        return relaySongKey(track: track, blockType: type, selection: RelayBlockSelection(
            music: selection["music"] as! Bool, chapter: selection["chapter"] as! Bool,
            podcast: selection["podcast"] as! Bool, other: selection["other"] as! Bool))
    case "default_selection":
        let d = RelayBlockSelection()
        return ["music": d.music, "chapter": d.chapter, "podcast": d.podcast, "other": d.other]
    case "delays":
        let value = (c["buffered_ahead"] as? NSNumber)?.doubleValue ?? (c["buffered_ahead"] as? String == "NaN" ? .nan : .infinity)
        return displayDelayMilliseconds(bufferedAhead: value)
    default: break
    }

    switch section {
    case "addresses":
        do {
            let e = try parseRelayEvent(uri: text(c, "uri"))
            return ["origin": e.origin, "event_id": e.eventId,
                    "form": formName(e.form),
                    "display_url": e.displayUrl, "display_events_url": e.displayEventsUrl,
                    "metadata_url": e.metadataUrl, "value_events_url": e.valueEventsUrl,
                    "socket_io_polling_url": e.socketIoPollingUrl,
                    "artwork_url": nullable(relayArtworkUrl(event: e, sha256: text(c, "sha256")))]
        } catch let error as RelayParseError {
            switch error {
            case .Scheme: return ["error": "Scheme"]
            case .Path: return ["error": "Path"]
            case .EventId: return ["error": "EventId"]
            }
        }
    case "artwork":
        var e = try parseRelayEvent(uri: text(c, "uri"))
        e.origin = text(c, "origin")
        return nullable(relayArtworkUrl(event: e, sha256: text(c, "sha256")))
    case "changes":
        let current = try (c["current"] as? String).map { try parseRelayEvent(uri: $0) }
        let new = try (c["new"] as? String).map { try parseRelayEvent(uri: $0) }
        let change = relayEventChange(current: current, new: new, playbackActive: c["playback_active"] as! Bool, clientExists: c["client_exists"] as! Bool)
        return ["clears_relay": change.clearsRelay, "starts_client": change.startsClient]
    case "live", "metadata":
        do {
            let body = Data(text(c, "body").utf8)
            return payload(try section == "live" ? decodeLiveValue(body: body) : decodeMetadataSnapshot(body: body))
        } catch RelayError.InvalidPayload { return ["error": "invalid"] }
    case "on_demand":
        let routes = (c["routes"] as! [Object]).compactMap { r in
            payableDestination(route: RelayRoute(kind: text(r, "type"), address: text(r, "address"), name: r["name"] as? String,
                split: split(r["split"]), fee: r["fee"] as? Bool ?? false,
                customKey: r["custom_key"] as? String, customValue: r["custom_value"] as? String))
        }
        return payload(onDemandPayload(play: RelayTrackPlay(title: text(c, "title"), feedGuid: text(c, "feed_guid"),
            itemGuid: text(c, "item_guid"), feedTitle: c["feed_title"] as? String, playId: text(c, "play_id"), destinations: routes)))
    case "keys":
        let keys = SocketIoSongKeys()
        let steps = c["steps"] as! [Object]
        precondition(!steps.isEmpty, "The steps are empty")
        return steps.map { step -> Any in
            switch text(step, "type") {
            case "status": keys.status(status: readStatus(step["status"]!)); return null
            case "repeated_state": keys.repeatedState(); return null
            case "new_session": keys.newSession(); return null
            case "reset": keys.reset(); return null
            case "key":
                switch keys.key(key: text(step, "key")) {
                case .none: return "none"
                case .give(let key): return ["give": key]
                case .restart(let key): return ["restart": key]
                }
            default: fatalError("Unknown song key input")
            }
        }
    case "value_plans":
        let values = (c["values"] as! [Object]).map { LiveValueTag(uri: text($0, "uri"), protocol: text($0, "protocol")) }
        return planLiveValues(values: values).map { plan -> Object in
            switch plan {
            case .document(let url): return ["url": url]
            case .event(let event): return ["event": liveEvent(event)]
            }
        }
    case "rotations":
        let count = UInt32(number(c, "value_count"))
        let rotation = LiveValueRotation(valueCount: count)
        precondition(rotation.current() == (count > 0 ? 0 : nil))
        return (c["steps"] as! [Object]).map { step -> Object in
            let input: LiveValueInput
            switch text(step, "input") {
            case "connected": input = .connected
            case "connection_failed": input = .connectionFailed
            case "ended": input = .ended
            default: fatalError("Unknown rotation input")
            }
            let change = rotation.step(input: input)
            precondition(rotation.current() == change.current)
            return ["current": nullable(change.current), "changed": change.changed, "waitSeconds": change.waitSeconds]
        }
    case "plans":
        let values = (c["values"] as! [Object]).map { LiveValueTag(uri: text($0, "uri"), protocol: text($0, "protocol")) }
        switch planLiveItem(values: values) {
        case .none: return null
        case .event(let value): return ["event": liveEvent(value)]
        case .document(let url, let fallback): return ["url": url, "fallback": liveEvent(fallback)]
        }
    case "events":
        return liveEvent(liveItemEvent(document: liveDocumentFromCase(c["document"] as! Object)))
    case "resolves":
        return liveEvent(resolveLiveItemDocument(status: UInt16(number(c, "status")), body: liveBody(c)!,
            documentUrl: text(c, "document_url"), fallback: readLiveEvent(c["fallback"])))
    case "reads":
        switch readLiveDocument(status: UInt16(number(c, "status")), body: liveBody(c)!, documentUrl: text(c, "document_url")) {
        case .event(let event): return ["event": liveEvent(event)]
        case .noEvent: return "noEvent"
        case .failed: return "failed"
        }
    case "backoffs":
        return backoffSeconds(attempt: UInt32(number(c, "attempt")))
    case "stops":
        let reason: RelayStopReason
        switch text(c, "reason") {
        case "notFound": reason = .notFound
        case "notReserved": reason = .notReserved
        case "requested": reason = .requested
        default: fatalError("Unknown stop reason")
        }
        switch liveValueInputForStop(reason: reason) {
        case .ended: return "ended"
        case nil: return null
        default: fatalError("Unexpected stop input")
        }
    case "decisions":
        return liveSource(decideLiveSource(status: (c["status"] as? NSNumber).map { $0.uint16Value }, body: liveBody(c)))
    case "selections":
        let values = (c["values"] as! [Object]).map { LiveValueTag(uri: text($0, "uri"), protocol: text($0, "protocol")) }
        guard let found = selectLiveValue(values: values) else { return null }
        return ["uri": found.uri, "protocol": found.protocol == .musicIndex ? "musicindex" : "socket.io"]
    case "documents":
        do {
            let d = try parseLiveItemDocument(body: text(c, "body"), documentUrl: text(c, "document_url"))
            return ["event_id": d.eventId, "metadata_url": d.metadataUrl, "remote_value_url": d.remoteValueUrl,
                    "events_url": d.eventsUrl, "socket_io_url": d.socketIoUrl,
                    "display_url": nullable(d.displayUrl), "display_events_url": nullable(d.displayEventsUrl)]
        } catch let error as LiveItemDocumentError {
            switch error {
            case .DocumentUrl: return ["error": "document_url", "field": null]
            case .Json: return ["error": "json", "field": null]
            case .OtherProtocol: return ["error": "protocol", "field": null]
            case .OtherVersion: return ["error": "version", "field": null]
            case .Field(let name): return ["error": "field", "field": name]
            }
        }
    default: fatalError("Unknown section: \(section)")
    }
}

let files = ["track-display-cases.json": ["tracks", "support_links", "kinds"], "remote-value-display-cases.json": ["remote_tracks", "block_types", "selected_keys", "default_selection"], "display-timing-cases.json": ["delays"], "relay-event-cases.json": ["addresses", "artwork"], "relay-event-change-cases.json": ["changes"],
             "live-value-cases.json": ["live", "metadata", "on_demand"], "song-key-cases.json": ["keys"],
             "event-stream-client-cases.json": ["clients"], "socket-io-client-cases.json": ["clients"],
             "live-item-cases.json": ["documents", "selections", "plans", "resolves", "events", "decisions", "value_plans", "rotations", "reads", "backoffs", "stops"]]
precondition(CommandLine.arguments.count == 2, "Supply the relay case directory")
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
            if section == "clients" {
                let config = c["configuration"] as! Object
                let handle: (Object) -> [Object]
                if file == "event-stream-client-cases.json" {
                    let client = RelayEventStreamClient(config: RelayEventStreamConfig(snapshotUrl: text(config, "snapshot_url"),
                        streamUrl: text(config, "stream_url"), eventName: text(config, "event_name"), replayCount: number(config, "replay_count"),
                        continueCodes: config["continue_codes"] as! [String], watchdogSeconds: UInt32(number(config, "watchdog_seconds"))))
                    handle = { client.handle(input: streamInput($0)).map(command) }
                } else {
                    let client = try RelaySocketIoEventClient(config: RelaySocketIoConfig(pollingUrl: text(config, "polling_url"),
                        namespace: text(config, "namespace"), eventName: text(config, "event_name")))
                    handle = { client.handle(input: socketInput($0)).map(command) }
                }
                let steps = c["steps"] as! [Object]
                precondition(!steps.isEmpty, "The steps are empty")
                var stepDifferences: [Object] = []
                for (index, step) in steps.enumerated() {
                    let actual = handle(step["input"] as! Object)
                    if !equal(actual, step["commands"]!) {
                        differences.append("\(label), step \(index): \(actual) differs from \(step["commands"]!)")
                        stepDifferences.append(["input": step["input"]!, "expected": step["commands"]!, "actual": actual])
                    }
                }
                if !equal(stepDifferences, c["expected"]!) { differences.append("\(label): The expected differences differ") }
            } else {
                let actual = try apply(section, c)
                if !equal(actual, c["expected"]!) { differences.append("\(label): \(actual) differs from \(c["expected"]!)") }
            }
        }
    }
    print("Swift binding: \(count) cases of \(file) \(differences.isEmpty ? "pass" : "checked").")
}
if !differences.isEmpty {
    differences.forEach { print($0) }
    exit(1)
}

func formName(_ form: RelayEventForm) -> String {
    switch form {
    case .liveItems: return "live_items"
    case .eventQuery: return "event_query"
    case .server: return "server"
    }
}

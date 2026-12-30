// Runs feed/cases/private-feed-cases.json through the Swift binding of musicindex-ffi
// (musicindex ADR 0117 R-CORE-5 item 2 and ADR 0124 R-PRIVATE-1 item 4).
// ffi/tests/swift/run.sh compiles and runs this file. A difference is a defect.
// Correct the crate, or change the case with the record that the case names in "owner".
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

let null = NSNull()
func nullable<T>(_ value: T?) -> Any { value.map { $0 as Any } ?? null }
func text(_ value: Object, _ key: String) -> String { value[key] as! String }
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

func blocks(_ blocks: [PrivateFeedValueBlock]) -> [Any] {
    blocks.map { block in
        ["value_type": block.valueType, "method": nullable(block.method),
         "recipients": block.recipients.map { r in
            ["name": nullable(r.name), "route_type": r.routeType, "address": r.address,
             "custom_key": nullable(r.customKey), "custom_value": nullable(r.customValue),
             "split": nullable(r.split), "fee": r.fee] as Object
         }] as Object
    }
}
func item(_ item: PrivateFeedItem) -> Object {
    var result: Object = ["guid": nullable(item.guid), "title": nullable(item.title), "author": nullable(item.author),
     "description": nullable(item.description), "pub_date": nullable(item.pubDate),
     "duration_secs": nullable(item.durationSecs), "track_number": nullable(item.trackNumber),
     "season": nullable(item.season), "has_songs": item.hasSongs,
     "enclosure": ["url": item.enclosure.url, "mime_type": nullable(item.enclosure.mimeType), "candidates": item.enclosure.candidates.map(candidateJSON),
                   "bytes": nullable(item.enclosure.bytes)] as Object,
     "image_url": nullable(item.imageUrl), "value_blocks": blocks(item.valueBlocks)]
    if item.isExplicit { result["is_explicit"] = true }
    return result
}
func word(_ error: PrivateFeedError) -> String {
    switch error {
    case .Unreadable: return "unreadable"
    case .NoMedium: return "no_medium"
    case .NoAudioEnclosure: return "no_audio_enclosure"
    }
}
func run(_ c: Object) -> Any {
    do {
        let feed = try parsePrivateFeed(text: text(c, "feed"), url: text(c, "url"))
        var result: Object = ["url": feed.url, "feed_guid": nullable(feed.feedGuid), "title": nullable(feed.title),
                         "medium": feed.medium, "author": nullable(feed.author),
                         "description": nullable(feed.description), "image_url": nullable(feed.imageUrl),
                         "value_blocks": blocks(feed.valueBlocks), "items": feed.items.map(item)]
        if feed.isExplicit { result["is_explicit"] = true }
        return ["feed": result]
    } catch let error as PrivateFeedError {
        if case .Unreadable(let detail) = error, detail.isEmpty {
            return ["error": "unreadable with no detail"]
        }
        return ["error": word(error)]
    } catch {
        return ["error": "\(error)"]
    }
}

func readMedia(_ value: Object) -> ItemMedia {
    let enclosure = (value["enclosure"] as? Object).map {
        MediaEnclosureInput(url: text($0, "url"), mimeType: $0["mime_type"] as? String)
    }
    let alternates = (value["alternates"] as! [Object]).map {
        MediaAlternateInput(mimeType: $0["mime_type"] as? String, sources: $0["sources"] as! [String],
                            title: $0["title"] as? String, bitrate: ($0["bitrate"] as? NSNumber)?.int64Value,
                            height: ($0["height"] as? NSNumber)?.int64Value, lang: $0["lang"] as? String,
                            codecs: $0["codecs"] as? String, rel: $0["rel"] as? String, default: $0["default"] as! Bool)
    }
    return ItemMedia(enclosure: enclosure, alternates: alternates)
}

func readCandidate(_ value: Object) -> MediaCandidate {
    let kind: MediaCandidateKind
    switch text(value, "kind") {
    case "default_alternate": kind = .defaultAlternate
    case "enclosure": kind = .enclosure
    case "alternate": kind = .alternate
    default: preconditionFailure("Unknown media candidate type.")
    }
    return MediaCandidate(kind: kind, mimeType: value["mime_type"] as? String,
                          sources: value["sources"] as! [String], title: value["title"] as? String,
                          bitrate: (value["bitrate"] as? NSNumber)?.int64Value,
                          height: (value["height"] as? NSNumber)?.int64Value, lang: value["lang"] as? String,
                          codecs: value["codecs"] as? String, rel: value["rel"] as? String)
}

func writeCandidate(_ candidate: MediaCandidate) -> Object {
    let kind: String
    switch candidate.kind {
    case .defaultAlternate: kind = "default_alternate"
    case .enclosure: kind = "enclosure"
    case .alternate: kind = "alternate"
    }
    var value: Object = ["kind": kind, "mime_type": nullable(candidate.mimeType), "sources": candidate.sources]
    value["title"] = candidate.title
    value["bitrate"] = candidate.bitrate
    value["height"] = candidate.height
    value["lang"] = candidate.lang
    value["codecs"] = candidate.codecs
    value["rel"] = candidate.rel
    return value
}

func readFailure(_ value: Object) -> SourceFailure {
    switch text(value, "kind") {
    case "http": return .http(status: UInt16(value["status"] as! Int))
    case "transport": return .transport
    case "refused": return .refused
    case "undecodable": return .undecodable
    case "no_audio": return .noAudio
    default: preconditionFailure("Unknown `SourceFailure` type.")
    }
}

func readInput(_ value: Object) -> SourceInput {
    switch text(value, "kind") {
    case "start": return .start
    case "failed": return .failed(failure: readFailure(value["failure"] as! Object))
    case "audio_started": return .audioStarted
    case "try_same_source": return .trySameSource
    case "recovery_ended": return .recoveryEnded
    default: preconditionFailure("Unknown `SourceInput` type.")
    }
}

func writeFailure(_ failure: SourceFailure) -> Object {
    switch failure {
    case .http(let status): return ["kind": "http", "status": status]
    case .transport: return ["kind": "transport"]
    case .refused: return ["kind": "refused"]
    case .undecodable: return ["kind": "undecodable"]
    case .noAudio: return ["kind": "no_audio"]
    }
}

func writeAction(_ action: SourceAction) -> Object {
    switch action {
    case .try(let candidate, let source, let url, let mimeType, let seconds, let mediaKind):
        precondition(seconds == noAudioSeconds())
        return ["kind": "try", "candidate": candidate, "source": source, "url": url,
                "mime_type": nullable(mimeType), "no_audio_seconds": seconds, "media_kind": mediaKind == .video ? "video" : "audio"]
    case .loadError(let last): return ["kind": "load_error", "last": nullable(last.map(writeFailure))]
    case .keep: return ["kind": "keep"]
    }
}

func readFile(_ path: String) throws -> Object {
    let data = try Data(contentsOf: URL(fileURLWithPath: path))
    return try JSONSerialization.jsonObject(with: data) as! Object
}

func label(_ value: Object) -> String {
    for key in ["name", "owner", "source"] { precondition(!text(value, key).isEmpty) }
    return "\(text(value, "owner")): \(text(value, "name"))"
}

func check(_ actual: Any, _ expected: Any, _ label: String, differences: inout [String]) {
    if !equal(actual, expected) {
        differences.append("\(label) Actual \(actual). Expected \(expected).")
    }
}

precondition(CommandLine.arguments.count == 4,
             "Supply `private-feed-cases.json`, `media-source-cases.json` and `cover-address-cases.json`.")
var differences: [String] = []
let privateFile = try readFile(CommandLine.arguments[1])
let cases = privateFile["cases"] as! [Object]
precondition(!cases.isEmpty, "The case list is empty")
for c in cases {
    check(run(c), c["expected"]!, label(c), differences: &differences)
}

let mediaFile = try readFile(CommandLine.arguments[2])
let candidateCases = mediaFile["candidates"] as! [Object]
let trialCases = mediaFile["trials"] as! [Object]
precondition(!candidateCases.isEmpty && !trialCases.isEmpty)
for c in candidateCases {
    let candidates = mediaCandidates(item: readMedia(c["item"] as! Object),
                                     playableTypes: c["playable_types"] as? [String])
    check(candidates.map(writeCandidate), c["expected"]!, label(c), differences: &differences)
}
for c in mediaFile["versions"] as! [Object] {
    let item = readMedia(c["item"] as! Object)
    let playableTypes = c["playable_types"] as! [String]
    let candidates = mediaCandidates(item: item, playableTypes: playableTypes)
    let versions = mediaVersions(item: item, playableTypes: playableTypes)
    check(candidates.map(writeCandidate), c["candidates"]!, label(c), differences: &differences)
    check(versions.map(writeCandidate), c["expected"]!, label(c), differences: &differences)
}
let filterCases = mediaFile["filters"] as! [Object]
precondition(!filterCases.isEmpty)
for c in filterCases {
    let candidates = filterCandidates(candidates: (c["candidates"] as! [Object]).map(readCandidate),
                                      playableTypes: c["playable_types"] as! [String])
    check(candidates.map(writeCandidate), c["expected"]!, label(c), differences: &differences)
}
for c in trialCases {
    let name = label(c)
    let candidates = (c["candidates"] as! [Object]).map(readCandidate)
    let trial = SourceTrial(candidates: (c["selected"] as? Object).map {
        selectedCandidates(candidates: candidates, selected: readCandidate($0))
    } ?? candidates)
    for (index, step) in (c["steps"] as! [Object]).enumerated() {
        let action = trial.step(input: readInput(step["input"] as! Object))
        check(writeAction(action), step["expected"]!, "\(name) Step \(index + 1).", differences: &differences)
    }
}

let coverFile = try readFile(CommandLine.arguments[3])
let coverCases = coverFile["cases"] as! [Object]
precondition(!coverCases.isEmpty)
check(defaultCoverBase(), "https://musicindex.org/art", "Default cover base", differences: &differences)
for c in coverCases {
    let name = text(c, "name")
    let coverUrl = text(c, "cover_url")
    let side: CoverSide
    switch c["side"] as! Int {
    case 192: side = .px192
    case 512: side = .px512
    default: preconditionFailure("Invalid case side.")
    }
    let actual: Object
    do {
        actual = ["address": try coverAddress(base: text(c, "base"), coverUrl: coverUrl, side: side)]
    } catch CoverAddressError.Base {
        actual = ["error": "base"]
    }
    if let address = c["address"] as? String {
        let parts = address.components(separatedBy: "/")
        check(actual, ["address": address], name, differences: &differences)
        check(coverKey(coverUrl: coverUrl), parts[parts.count - 2], name, differences: &differences)
    } else {
        check(actual, ["error": text(c, "error")], name, differences: &differences)
    }
}

if differences.isEmpty {
    print("Swift binding: \(cases.count) cases of private-feed-cases.json pass.")
    print("Swift binding: \(candidateCases.count + filterCases.count + trialCases.count) cases of media-source-cases.json pass.")
    print("Swift binding has \(coverCases.count) passing cover address cases.")
} else {
    differences.forEach { print($0) }
    exit(1)
}

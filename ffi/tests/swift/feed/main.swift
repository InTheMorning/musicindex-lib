// Runs feed/cases/private-feed-cases.json through the Swift binding of musicindex-ffi
// (musicindex ADR 0117 R-CORE-5 item 2 and ADR 0124 R-PRIVATE-1 item 4).
// ffi/tests/swift/run.sh compiles and runs this file. A difference is a defect.
// Correct the crate, or change the case with the record that the case names in "owner".
import Foundation
import CoreFoundation

typealias Object = [String: Any]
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
    if let left = actual as? Bool, let right = expected as? NSNumber {
        return CFGetTypeID(right) == CFBooleanGetTypeID() && left == right.boolValue
    }
    if let left = actual as? Int64, let right = expected as? NSNumber {
        return CFGetTypeID(right) != CFBooleanGetTypeID() && left == right.int64Value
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
    ["guid": nullable(item.guid), "title": nullable(item.title), "author": nullable(item.author),
     "description": nullable(item.description), "pub_date": nullable(item.pubDate),
     "duration_secs": nullable(item.durationSecs), "track_number": nullable(item.trackNumber),
     "season": nullable(item.season),
     "enclosure": ["url": item.enclosure.url, "mime_type": item.enclosure.mimeType,
                   "bytes": nullable(item.enclosure.bytes)] as Object,
     "image_url": nullable(item.imageUrl), "value_blocks": blocks(item.valueBlocks)]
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
        return ["feed": ["url": feed.url, "feed_guid": nullable(feed.feedGuid), "title": nullable(feed.title),
                         "medium": feed.medium, "author": nullable(feed.author),
                         "description": nullable(feed.description), "image_url": nullable(feed.imageUrl),
                         "value_blocks": blocks(feed.valueBlocks), "items": feed.items.map(item)] as Object]
    } catch let error as PrivateFeedError {
        if case .Unreadable(let detail) = error, detail.isEmpty {
            return ["error": "unreadable with no detail"]
        }
        return ["error": word(error)]
    } catch {
        return ["error": "\(error)"]
    }
}

precondition(CommandLine.arguments.count == 2, "Supply feed/cases/private-feed-cases.json")
var differences: [String] = []
let data = try Data(contentsOf: URL(fileURLWithPath: CommandLine.arguments[1]))
let file = try JSONSerialization.jsonObject(with: data) as! Object
let cases = file["cases"] as! [Object]
precondition(!cases.isEmpty, "The case list is empty")
for c in cases {
    for key in ["name", "owner", "source"] { precondition(!text(c, key).isEmpty) }
    let label = "\(text(c, "owner")): \(text(c, "name"))"
    let actual = run(c)
    if !equal(actual, c["expected"]!) {
        differences.append("\(label): \(actual) differs from \(c["expected"]!)")
    }
}

if differences.isEmpty {
    print("Swift binding: \(cases.count) cases of private-feed-cases.json pass.")
} else {
    differences.forEach { print($0) }
    exit(1)
}

import Foundation

typealias Object = [String: Any]

let null = NSNull()

func text(_ value: Object, _ field: String) -> String {
    value[field] as! String
}

func jsonData(_ value: Any) -> Data {
    try! JSONSerialization.data(withJSONObject: value, options: [.fragmentsAllowed, .sortedKeys])
}

func readJSON(_ text: String) -> Any {
    try! JSONSerialization.jsonObject(with: Data(text.utf8), options: [.fragmentsAllowed])
}

func address(_ value: Object) -> DeviceAddress {
    switch text(value, "type") {
    case "apns":
        return .apns(token: text(value, "token"), sandbox: text(value, "environment") == "sandbox")
    case "webpush":
        return .webPush(endpoint: text(value, "endpoint"), p256dh: text(value, "p256dh"), auth: text(value, "auth"))
    default: preconditionFailure("Invalid case address.")
    }
}

func target(_ value: Object) -> PushTarget {
    PushTarget(
        base: value["base"] as? String,
        address: (value["address"] as? Object).map(address),
        feedGuids: value["feed_guids"] as! [String],
        feedsKnown: value["feeds_known"] as! Bool
    )
}

func event(_ value: Object) -> PushRegistrationEvent {
    let now = (value["now_ms"] as! NSNumber).uint64Value
    let unix = (value["unix_secs"] as! NSNumber).int64Value
    switch text(value, "type") {
    case "start":
        return .start(target: (value["target"] as? Object).map(target), nowMs: now, unixSecs: unix)
    case "clock": return .clock(nowMs: now, unixSecs: unix)
    case "target":
        return .target(target: target(value["target"] as! Object), nowMs: now, unixSecs: unix)
    case "code":
        return .code(id: text(value, "id"), code: text(value, "code"), nowMs: now, unixSecs: unix)
    case "response":
        let body: Data
        switch value["body"] {
        case let raw as String: body = Data(raw.utf8)
        case let object as Object: body = jsonData(object)
        default: body = Data()
        }
        return .response(request: (value["request"] as! NSNumber).uint64Value,
                         status: (value["status"] as! NSNumber).uint16Value,
                         retryAfter: value["retry_after"] as? String, body: body, nowMs: now, unixSecs: unix)
    case "network_failed":
        return .networkFailed(request: (value["request"] as! NSNumber).uint64Value, nowMs: now, unixSecs: unix)
    default: preconditionFailure("Invalid case event.")
    }
}

func methodText(_ value: PushMethod) -> String {
    switch value {
    case .get: return "GET"
    case .post: return "POST"
    case .put: return "PUT"
    case .delete: return "DELETE"
    }
}

func effect(_ value: PushRegistrationEffect) -> Object {
    switch value {
    case let .send(request, method, url, body, bearer):
        return ["type": "send", "request": request, "method": methodText(method), "url": url,
                "body": body.map(readJSON) ?? null, "bearer": (bearer as Any?) ?? null]
    case let .wakeAt(atMs):
        return ["type": "wake_at", "at_ms": atMs]
    case let .save(json):
        return ["type": "save", "json": json.map(readJSON) ?? null]
    }
}

func stateText(_ value: PushRegistrationState) -> String {
    switch value {
    case .off: return "off"
    case .needsAddress: return "needs_address"
    case .waiting: return "waiting"
    case .on: return "on"
    case .failed: return "failed"
    }
}

func view(_ value: PushRegistrationView) -> Object {
    ["state": stateText(value.state), "node_has_push": value.nodeHasPush, "left_out": value.leftOut,
     "vapid_key": (value.vapidKey as Any?) ?? null, "max_feeds": (value.maxFeeds as Any?) ?? null]
}

func message(_ value: PushMessage?) -> Any {
    switch value {
    case nil: return null
    case let .code(id, code): return ["type": "code", "id": id, "code": code]
    case let .live(feedGuid, liveItemGuid, feedTitle, liveItemTitle):
        return ["type": "live", "feed_guid": feedGuid, "live_item_guid": (liveItemGuid as Any?) ?? null,
                "feed_title": feedTitle, "live_item_title": liveItemTitle] as Object
    }
}

let file = try JSONSerialization.jsonObject(with: Data(contentsOf: URL(fileURLWithPath: CommandLine.arguments[1]))) as! Object
let cases = file["cases"] as! [Object]
for item in cases {
    let name = text(item, "name")
    let choice = item["platform"] as! Object
    let platform: PushPlatform = text(choice, "type") == "apple"
        ? .apple(bundleId: text(choice, "bundle_id")) : .android
    let model: PushRegistration
    do {
        if let stored = item["stored"] {
            let json = stored as? String ?? String(decoding: jsonData(stored), as: UTF8.self)
            model = try PushRegistration.read(platform: platform, json: json)
        } else {
            model = PushRegistration(platform: platform)
        }
        precondition(item["read_error"] as? Bool != true, name)
    } catch PushReadError.Invalid {
        precondition(item["read_error"] as? Bool == true, name)
        continue
    }
    for (index, step) in (item["steps"] as! [Object]).enumerated() {
        let label = "\(name), step \(index)"
        let effects = model.update(event: event(step["event"] as! Object)).map(effect)
        precondition(jsonData(effects) == jsonData(step["effects"]!), label)
        if let expected = step["view"] {
            precondition(jsonData(view(model.view())) == jsonData(expected), label)
        }
    }
}
let messages = file["messages"] as! [Object]
for item in messages {
    let result = message(pushMessage(bytes: Data(text(item, "text").utf8)))
    precondition(jsonData(result) == jsonData(item["message"]!), text(item, "name"))
}
print("Push registration cases passed (\(cases.count) cases and \(messages.count) messages).")

// Runs nwc/cases/nwc-cases.json through the Swift binding of musicindex-ffi
// (musicindex ADR 0117 R-CORE-5 item 2 and ADR 0123 R-NWC-2). ffi/tests/swift/run.sh
// compiles and runs this file. A difference is a defect. Correct the crate, or
// change the case with the record that the case names in "owner".
//
// The runner cannot decrypt a request event, so it does not compare the "content"
// of a request. The Rust test compares it.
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

func word(_ error: NwcError) -> String {
    switch error {
    case .Scheme: return "scheme"
    case .PublicKey: return "public_key"
    case .Relay: return "relay"
    case .Secret: return "secret"
    case .InvalidEvent: return "invalid_event"
    case .UnsupportedEncryption: return "unsupported_encryption"
    case .Unsupported: return "unsupported"
    case .Encrypt: return "encrypt"
    }
}
func word(_ cipher: NwcCipher) -> String {
    switch cipher {
    case .nip44V2: return "nip44_v2"
    case .nip04: return "nip04"
    }
}
func info(_ value: Object) -> NwcWalletInfo {
    NwcWalletInfo(methods: value["methods"] as! [String], cipher: text(value, "cipher") == "nip44_v2" ? .nip44V2 : .nip04)
}
func request(_ value: Object) -> NwcRequest {
    switch text(value, "method") {
    case "get_info": return .getInfo
    case "pay_invoice": return .payInvoice(invoice: text(value, "invoice"))
    default:
        let records = (value["tlv_records"] as! [Object]).map { NwcTlvRecord(tlvType: number($0, "type"), value: text($0, "value")) }
        return .payKeysend(amountMsat: number(value, "amount_msat"), pubkey: text(value, "pubkey"), tlvRecords: records)
    }
}
func isEventId(_ value: String) -> Bool {
    value.count == 64 && value.allSatisfy { "0123456789abcdef".contains($0) }
}

@MainActor func uriCase(_ c: Object, _ label: String) -> Any {
    do {
        let connection = try parseNwcUri(uri: text(c, "uri"))
        if try parseNwcUri(uri: connection.uri) != connection {
            differences.append("\(label): the canonical URI does not give an equal value")
        }
        return ["wallet_public_key": connection.walletPublicKey, "relays": connection.relays,
                "lud16": nullable(connection.lud16), "uri": connection.uri]
    } catch let error as NwcError {
        return ["error": word(error)]
    } catch {
        return ["error": "\(error)"]
    }
}
func walletInfoCase(_ c: Object) -> Any {
    do {
        let found = try nwcWalletInfo(uri: text(c, "uri"), eventJson: text(c, "event"))
        return ["methods": found.methods, "cipher": word(found.cipher)]
    } catch let error as NwcError {
        return ["error": word(error)]
    } catch {
        return ["error": "\(error)"]
    }
}
@MainActor func requestCase(_ c: Object, _ label: String) -> Any {
    do {
        let made = try nwcRequestEvent(uri: text(c, "uri"), info: info(c["info"] as! Object),
                                       request: request(c["request"] as! Object), createdAt: number(c, "created_at"))
        let event = try JSONSerialization.jsonObject(with: Data(made.eventJson.utf8)) as! Object
        if text(event, "id") != made.eventId || !isEventId(made.eventId) {
            differences.append("\(label): the event id \(made.eventId) is not the id of the event")
        }
        return ["kind": event["kind"]!, "pubkey": event["pubkey"]!, "tags": event["tags"]!, "created_at": event["created_at"]!]
    } catch let error as NwcError {
        return ["error": word(error)]
    } catch {
        return ["error": "\(error)"]
    }
}
func responseCase(_ c: Object) -> Any {
    do {
        let found = try nwcResponse(uri: text(c, "uri"), info: info(c["info"] as! Object),
                                    requestEventId: text(c, "request_event_id"), eventJson: text(c, "event"))
        switch found {
        case .notForRequest: return ["outcome": "not_for_request"]
        case .success(let alias, let methods): return ["outcome": "success", "alias": nullable(alias), "methods": methods]
        case .walletError(let code, let message): return ["outcome": "wallet_error", "code": code, "message": message]
        case .invalidResponse: return ["outcome": "invalid_response"]
        }
    } catch let error as NwcError {
        return ["error": word(error)]
    } catch {
        return ["error": "\(error)"]
    }
}

func summaryCase(_ c: Object) -> Any {
    do {
        let summary = try nwcWalletSummary(uri: text(c, "uri"))
        return ["relay_host": summary.relayHost, "wallet_key_prefix": summary.walletKeyPrefix, "lud16": nullable(summary.lud16)]
    } catch let error as NwcError {
        return ["error": word(error)]
    } catch {
        return ["error": "\(error)"]
    }
}
func error(_ word: String) -> NwcError {
    switch word {
    case "scheme": return .Scheme
    case "public_key": return .PublicKey
    case "relay": return .Relay
    case "secret": return .Secret
    case "invalid_event": return .InvalidEvent
    case "unsupported_encryption": return .UnsupportedEncryption
    case "unsupported": return .Unsupported
    case "encrypt": return .Encrypt
    default: preconditionFailure("Unknown error \(word)")
    }
}
func testFailure(_ c: Object) -> NwcTestFailure {
    switch text(c, "failure") {
    case "no_info_event": return .noInfoEvent
    case "unsupported_encryption": return .unsupportedEncryption
    case "relay_rejected": return .relayRejected
    case "wallet_error": return .walletError(code: text(c, "code"))
    case "invalid_response": return .invalidResponse
    case "timeout": return .timeout
    case "relay_connection": return .relayConnection
    default: preconditionFailure("Unknown failure \(text(c, "failure"))")
    }
}
func walletTextCase(_ c: Object) -> Any {
    switch text(c, "text") {
    case "connected":
        return nwcConnectedText(alias: c["alias"] as? String, methodCount: UInt32(number(c, "method_count")), language: "en")
    case "keysend_warning": return nullable(nwcKeysendWarning(methods: c["methods"] as! [String], language: "en"))
    case "storage_failure": return nwcStorageFailureText(language: "en")
    case "not_a_wallet_connection": return nwcNotAWalletConnectionText(language: "en")
    case "test_failure": return nwcTestFailureText(failure: testFailure(c), language: "en")
    default: preconditionFailure("Unknown text \(text(c, "text"))")
    }
}

func sessionInput(_ v: Object) -> NwcSessionInput {
    let now = number(v, "now_ms")
    switch text(v, "type") {
    case "start": return .start(nowMs: now)
    case "opened": return .opened(nowMs: now)
    case "received": return .received(text: text(v, "text"), nowMs: now)
    case "connection_failed": return .connectionFailed(nowMs: now)
    case "wake": return .wake(nowMs: now)
    case "request_made":
        let r = v["result"] as! Object
        let result: NwcRequestResult
        if let word = r["error"] as? String { result = .failure(error: error(word)) }
        else {
            let event = r["event"] as! Object
            result = .success(event: NwcRequestEvent(eventId: text(event, "event_id"), eventJson: text(event, "event_json")))
        }
        return .requestMade(number: number(v, "number"), result: result, nowMs: now)
    default: preconditionFailure("Unknown input")
    }
}
func failureJSON(_ f: NwcTestFailure) -> Object {
    switch f {
    case .noInfoEvent: return ["failure": "no_info_event"]
    case .unsupportedEncryption: return ["failure": "unsupported_encryption"]
    case .relayRejected: return ["failure": "relay_rejected"]
    case .walletError(let code): return ["failure": "wallet_error", "code": code]
    case .invalidResponse: return ["failure": "invalid_response"]
    case .timeout: return ["failure": "timeout"]
    case .relayConnection: return ["failure": "relay_connection"]
    }
}
func paymentJSON(_ o: NwcPaymentOutcome) -> Object {
    switch o {
    case .paid: return ["type": "paid"]
    case .unsupported: return ["type": "unsupported"]
    case .walletError(let code, let message): return ["type": "wallet_error", "code": code, "message": message]
    case .timeout: return ["type": "timeout"]
    case .invalidResponse: return ["type": "invalid_response"]
    case .notSent: return ["type": "not_sent"]
    }
}
func requestJSON(_ r: NwcRequest) -> Object {
    switch r {
    case .getInfo: return ["method": "get_info"]
    case .payInvoice(let invoice): return ["method": "pay_invoice", "invoice": invoice]
    case .payKeysend(let amount, let pubkey, let records):
        return ["method": "pay_keysend", "amount_msat": amount, "pubkey": pubkey,
                "tlv_records": records.map { ["type": $0.tlvType, "value": $0.value] as Object }]
    }
}
func effectJSON(_ effect: NwcSessionEffect) -> Object {
    switch effect {
    case .open(let relay): return ["type": "open", "relay": relay]
    case .send(let text): return ["type": "send", "text": text]
    case .makeRequest(let number, let request, let info):
        return ["type": "make_request", "number": number, "request": requestJSON(request),
                "info": ["methods": info.methods, "cipher": word(info.cipher)]]
    case .wakeAt(let at): return ["type": "wake_at", "at_ms": at]
    case .close: return ["type": "close"]
    case .testFinished(let result):
        let value: Object
        switch result {
        case .success(let alias, let methods, let cipher):
            value = ["type": "success", "alias": nullable(alias), "methods": methods, "cipher": word(cipher)]
        case .failure(let failure): value = ["type": "failure", "failure": failureJSON(failure)]
        }
        return ["type": "test_finished", "result": value]
    case .paymentsFinished(let result):
        let value: Object
        switch result {
        case .success(let outcomes): value = ["type": "success", "outcomes": outcomes.map(paymentJSON)]
        case .failure(let failure): value = ["type": "failure", "failure": failureJSON(failure)]
        }
        return ["type": "payments_finished", "result": value]
    }
}
@MainActor func sessionCase(_ c: Object, _ label: String) throws {
    let session = try text(c, "kind") == "test" ? NwcSession.test(uri: text(c, "uri")) :
        NwcSession.pay(uri: text(c, "uri"), payments: (c["payments"] as! [Object]).map(request))
    for (index, step) in (c["steps"] as! [Object]).enumerated() {
        let actual = session.step(input: sessionInput(step["input"] as! Object)).map(effectJSON)
        if !equal(actual, step["effects"]!) {
            differences.append("\(label) step \(index): \(actual) differs from \(step["effects"]!)")
        }
    }
}

precondition(CommandLine.arguments.count == 2, "Supply nwc/cases/nwc-cases.json")
var differences: [String] = []
let data = try Data(contentsOf: URL(fileURLWithPath: CommandLine.arguments[1]))
let sections = try JSONSerialization.jsonObject(with: data) as! Object
precondition(Set(sections.keys) == ["uris", "wallet_infos", "requests", "responses", "wallet_summaries", "error_texts", "wallet_texts", "relay_messages", "sessions"], "The sections differ")
var count = 0
print("Swift binding: \((sections["sessions"] as! [Object]).count) session cases.")
for section in sections.keys.sorted() where section != "relay_messages" {
    let cases = sections[section] as! [Object]
    precondition(!cases.isEmpty, "The section is empty: \(section)")
    for c in cases {
        count += 1
        for key in ["name", "owner", "source"] { precondition(!text(c, key).isEmpty) }
        let label = "\(text(c, "owner")): \(text(c, "name"))"
        if section == "sessions" {
            try sessionCase(c, label)
            continue
        }
        var expected = c["expected"]!
        let actual: Any
        switch section {
        case "uris": actual = uriCase(c, label)
        case "wallet_infos": actual = walletInfoCase(c)
        case "requests":
            actual = requestCase(c, label)
            var object = expected as! Object
            object["content"] = nil
            expected = object
        case "responses": actual = responseCase(c)
        case "wallet_summaries": actual = summaryCase(c)
        case "error_texts": actual = nwcErrorText(error: error(text(c, "error")), language: "en")
        case "wallet_texts": actual = walletTextCase(c)
        default: preconditionFailure("Unknown section \(section)")
        }
        if !equal(actual, expected) {
            differences.append("\(label): \(actual) differs from \(expected)")
        }
    }
}

if differences.isEmpty {
    print("Swift binding: \(count) cases of nwc-cases.json pass.")
} else {
    differences.forEach { print($0) }
    exit(1)
}

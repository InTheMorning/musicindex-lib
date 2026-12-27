// Runs the node cases through the Swift binding.
import Foundation

typealias Object = [String: Any]

func addressError(_ code: String) -> NodeAddressError {
    switch code {
    case "scheme": return .Scheme
    case "form": return .Form
    case "not_private": return .NotPrivate
    default: preconditionFailure("Unknown address error \(code).")
    }
}

func service(_ item: Object) -> Service {
    switch item["service"] as! String {
    case "index": return .index
    case "image_cache": return .imageCache
    case "lyrics": return .lyrics
    case "relay": return .relay
    case "push": return .push
    default: preconditionFailure("Unknown service.")
    }
}

func listError(_ item: Object, _ code: String) -> ServiceListError {
    switch code {
    case "json": return .Json
    case "version": return .Version
    case "missing_index": return .MissingIndex
    case "base":
        return .Base(service: service(item), error: addressError(item["address_error"] as! String))
    default: preconditionFailure("Unknown list error \(code).")
    }
}

func servicesError(_ item: Object, _ code: String) -> ServicesError {
    switch code {
    case "node":
        return .Node(error: addressError(item["address_error"] as! String))
    case "override":
        return .Override(service: service(item), error: addressError(item["address_error"] as! String))
    case "list":
        return .List(error: listError(item, item["list_error"] as! String))
    case "request": return .Request
    default: preconditionFailure("Unknown services error \(code).")
    }
}

func check<T: Equatable, E: Error & Equatable>(
    _ item: Object, _ expected: Result<T, E>, _ run: () throws -> T
) throws {
    do {
        let actual = try run()
        precondition(.success(actual) == expected, "Unexpected result for \(item).")
    } catch let error as E {
        precondition(.failure(error) == expected, "Unexpected error \(error) for \(item).")
    }
}

let data = try Data(contentsOf: URL(fileURLWithPath: CommandLine.arguments[1]))
let file = try JSONSerialization.jsonObject(with: data) as! Object
let addresses = file["address_cases"] as! [Object]
let lists = file["list_cases"] as! [Object]
let serviceCases = file["services_cases"] as! [Object]

for item in addresses {
    let text = item["text"] as! String
    let expected: Result<String, NodeAddressError>
    if let code = item["error"] as? String {
        expected = .failure(addressError(code))
    } else {
        expected = .success(item["base"] as! String)
    }
    try check(item, expected) { try checkNodeAddress(text: text) }
    try check(item, expected.map { "\($0)/.well-known/musicindex.json" }) {
        try serviceListUrl(node: text)
    }
}

for item in lists {
    let expected: Result<ServiceList, ServiceListError>
    if let code = item["error"] as? String {
        expected = .failure(listError(item, code))
    } else {
        let list = item["list"] as! Object
        expected = .success(ServiceList(index: list["index"] as! String,
                                        imageCache: list["image_cache"] as? String,
                                        lyrics: list["lyrics"] as? String,
                                        relay: list["relay"] as? String,
                                        push: list["push"] as? String))
    }
    try check(item, expected) { try parseServiceList(bytes: Data((item["body"] as! String).utf8)) }
}

for item in serviceCases {
    let response: ListResponse
    switch item["response"] {
    case let body as Object: response = .body(bytes: Data((body["body"] as! String).utf8))
    case let code as String where code == "not_found": response = .notFound
    case let code as String where code == "failed": response = .failed
    default: preconditionFailure("Unknown list response.")
    }
    let input = item["overrides"] as! Object
    let overrides = Overrides(index: input["index"] as? String,
                              imageCache: input["image_cache"] as? String,
                              lyrics: input["lyrics"] as? String,
                              relay: input["relay"] as? String)
    let expected: Result<Services, ServicesError>
    if let code = item["error"] as? String {
        expected = .failure(servicesError(item, code))
    } else {
        let result = item["services"] as! Object
        expected = .success(Services(index: result["index"] as! String,
                                     imageCache: result["image_cache"] as? String,
                                     lyrics: result["lyrics"] as? String,
                                     relay: result["relay"] as! String,
                                     push: result["push"] as? String))
    }
    try check(item, expected) {
        try nodeServices(node: item["node"] as! String, response: response, overrides: overrides)
    }
}

precondition(defaultNode() == "https://musicindex.org")
precondition(isPrivateAddress(text: "fd12::5"))
precondition(!isPrivateAddress(text: "::ffff:192.168.1.20"))
precondition(!isPrivateAddress(text: "localhost"))
print("Node: \(addresses.count + lists.count + serviceCases.count) cases passed")

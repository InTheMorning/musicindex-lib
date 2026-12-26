// Runs the credit role cases through the Swift binding.
import Foundation

struct RoleCase: Decodable {
    let owner: String
    let role: String
    let group: String?
    let names: [String: String]
}

struct GroupCase: Decodable {
    let owner: String
    let group: String
    let names: [String: String]
}

struct Cases: Decodable {
    let roleCases: [RoleCase]
    let groupCases: [GroupCase]
}

let data = try Data(contentsOf: URL(fileURLWithPath: CommandLine.arguments[1]))
let decoder = JSONDecoder()
decoder.keyDecodingStrategy = .convertFromSnakeCase
let cases = try decoder.decode(Cases.self, from: data)
let owner = "musicindex ADR 0162 R-LANG-10"
precondition(!cases.roleCases.isEmpty, "\(owner). Add a credit role case.")
precondition(!cases.groupCases.isEmpty, "\(owner). Add a credit group case.")

for item in cases.roleCases {
    for tag in ["en", "fr", "fr-CA"] {
        let actual = creditRoleName(role: item.role, group: item.group, language: tag)
        precondition(actual == item.names[tag], "\(item.owner). Correct the \(tag) name for \(item.role).")
    }
}

for item in cases.groupCases {
    for tag in ["en", "fr", "fr-CA"] {
        let actual = creditGroupName(group: item.group, language: tag)
        precondition(actual == item.names[tag], "\(item.owner). Correct the \(tag) name for \(item.group).")
    }
}

print("Credit roles: \(cases.roleCases.count + cases.groupCases.count) cases passed")

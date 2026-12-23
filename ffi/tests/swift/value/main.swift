// Runs value/cases/amounts.json, value/cases/percentages-cases.json and
// value/tests/short_address.json through the Swift binding of musicindex-ffi
// (musicindex ADR 0117 R-CORE-5 item 2).
// ffi/tests/swift/run.sh compiles and runs this file. A difference is a defect.
// Correct the crate, or change the case with the ADR that owns the rule
// (musicindex ADR 0075, ADR 0076 and ADR 0114).

import Foundation

struct CaseFile: Decodable {
    let cases: [Case]
}

struct Case: Decodable {
    let name: String
    let amount_msat: UInt64
    let app_percents: [Double]
    let episode: [CaseEntry]
    let songs: [CaseSong]
    let parts_msat: CaseParts?
    let error: String?
}

struct CaseEntry: Decodable {
    let share: String
    let fee: Bool
    let address: String?
}

struct AddressVector: Decodable {
    let input: String
    let expected: String
}

struct PercentagesCaseFile: Decodable {
    let percentages_cases: [PercentagesCase]
}

struct PercentagesCase: Decodable {
    let name: String
    let shares: [String]
    let percentages: [Double?]
}

struct CaseSong: Decodable {
    let remote_percentage: Double?
    let entries: [CaseEntry]
}

struct CaseParts: Decodable {
    let app: [UInt64]
    let episode: [UInt64]
    let songs: [[UInt64]]
}

func entries(_ list: [CaseEntry]) -> [ValueEntry] {
    list.map { ValueEntry(share: $0.share, fee: $0.fee) }
}

func errorWord(_ error: ValueAmountError) -> String {
    switch error {
    case .AppPercent: return "app_percent"
    case .RemotePercentage: return "remote_percentage"
    }
}

let path = CommandLine.arguments[1]
let data = try Data(contentsOf: URL(fileURLWithPath: path))
let file = try JSONDecoder().decode(CaseFile.self, from: data)
var differences: [String] = []

for item in file.cases {
    let payment = ValuePayment(
        amountMsat: item.amount_msat,
        appPercents: item.app_percents,
        episode: entries(item.episode),
        songs: item.songs.map { ValueSongBlock(remotePercentage: $0.remote_percentage, entries: entries($0.entries)) }
    )
    var actual: String
    var matches: Bool
    do {
        let parts = try splitAmount(payment: payment)
        actual = "\(parts)"
        if let expected = item.parts_msat, item.error == nil {
            matches = parts == ValueParts(app: expected.app, episode: expected.episode, songs: expected.songs)
        } else {
            matches = false
        }
    } catch let error as ValueAmountError {
        actual = errorWord(error)
        matches = item.error == errorWord(error)
    }
    if !matches {
        differences.append("\(item.name)\n  binding: \(actual)")
    }
}

// The percentage cases include numbers and JSON null values.
let percentageCases = try JSONDecoder().decode(
    PercentagesCaseFile.self,
    from: Data(contentsOf: URL(fileURLWithPath: CommandLine.arguments[3]))
).percentages_cases
for item in percentageCases {
    let actual = percentages(shares: item.shares)
    var matches = actual.count == item.percentages.count
    if matches {
        for (got, expected) in zip(actual, item.percentages) {
            switch (got, expected) {
            case let (.some(got), .some(expected)):
                matches = abs(got - expected) < 1e-9
            case (.none, .none):
                matches = true
            default:
                matches = false
            }
            if !matches { break }
        }
    }
    if !matches {
        differences.append("\(item.name)\n  musicindex ADR 0075 R-VALUE-5\n  binding: \(actual)")
    }
}

// The wholeSats function: direct checks, because amounts.json has no whole-sat
// values. The values are the values of value/tests/amounts.rs.
for (msat, sats) in [(UInt64(0), UInt64(0)), (999, 0), (1_000, 1), (42_750, 42), (812_250, 812)] {
    if wholeSats(msat: msat) != sats {
        differences.append("wholeSats(\(msat))\n  binding: \(wholeSats(msat: msat))")
    }
}

// The shortAddress function: the vectors of musicindex ADR 0076 R-ADDRESS-2 item 5.
let vectors = try JSONDecoder().decode(
    [AddressVector].self, from: Data(contentsOf: URL(fileURLWithPath: CommandLine.arguments[2])))
for vector in vectors {
    let short = shortAddress(text: vector.input)
    if short != vector.expected {
        differences.append("shortAddress(\(vector.input))\n  binding: \(short)")
    }
}

let total = file.cases.count + percentageCases.count + vectors.count
if file.cases.isEmpty || percentageCases.isEmpty || vectors.isEmpty || !differences.isEmpty {
    print("musicindex ADR 0117 R-CORE-5: \(differences.count) of \(total) cases differ in Swift.")
    print(differences.joined(separator: "\n"))
    exit(1)
}
print("Swift binding: amounts \(file.cases.count), percentages \(percentageCases.count), addresses \(vectors.count) pass.")

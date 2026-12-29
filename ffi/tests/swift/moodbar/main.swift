// Runs the moodbar tests through Swift (musicindex ADR 0117 R-CORE-5).
import Foundation

typealias Case = [String: Any]

func drain(_ bar: Moodbar, _ audio: Data, _ short: Int = Int.max) throws {
    for _ in 0...audio.count {
        guard let read = bar.nextRead() else { return }
        precondition(read == bar.nextRead())
        let start = Int(read.start)
        let length = Int(read.end - read.start)
        precondition((1...65_536).contains(length))
        do {
            try bar.give(offset: read.start, bytes: audio.subdata(in: start..<(start + min(length, short))))
        } catch is MoodbarError {
            precondition(bar.nextRead() == nil)
            return
        }
        precondition(bar.nextRead() != read)
    }
    fatalError("Read limit.")
}

func loadNeeded(_ bar: Moodbar, _ audio: Data) throws {
    for _ in 0...audio.count {
        guard let range = bar.neededRanges().first else {
            precondition(bar.isComplete() || bar.error() != nil)
            return
        }
        precondition(range.start < range.end && range.end <= UInt64(audio.count))
        bar.addLoaded(start: range.start, end: range.end)
        try drain(bar, audio)
    }
    fatalError("Needed range limit.")
}

func word(_ record: Data, _ index: Int, _ width: Int = 4) -> UInt64 {
    record[index..<(index + width)].reduce(0) { ($0 << 8) | UInt64($1) }
}

func levels(_ record: Data) -> [UInt32: Data] {
    let restart = record[5] == 2
    var offset = restart ? 54 : 18
    let groups = restart && word(record, 50) != 0 ? 2 : 1
    var result: [UInt32: Data] = [:]
    for _ in 0..<groups {
        let count = word(record, offset)
        offset += 4
        for _ in 0..<count {
            let first = UInt32(word(record, offset))
            let length = UInt32(word(record, offset + 4))
            offset += 8
            for step in first..<(first + length) {
                precondition(result.updateValue(record.subdata(in: offset..<(offset + 3)), forKey: step) == nil)
                offset += 3
            }
        }
    }
    precondition(offset + 4 == record.count)
    return result
}

func errorName(_ error: MoodbarError) -> String {
    switch error {
    case .UnknownFormat: return "UnknownFormat"
    case .Unsupported: return "Unsupported"
    case .Damaged: return "Damaged"
    }
}

func run(_ test: Case, audio: inout Data) throws -> Moodbar {
    var bar = Moodbar(fileLength: UInt64(audio.count), record: nil)
    var saved: [MoodbarPart] = []
    var restart: UInt64?
    for op in test["operations"] as! [[Any]] {
        switch op[0] as! String {
        case "add":
            let start = op[1] as? UInt64 ?? restart!
            bar.addLoaded(start: start, end: op[2] as! UInt64)
        case "remove":
            bar.removeLoaded(start: op[1] as! UInt64, end: op[2] as! UInt64)
        case "read":
            try drain(bar, audio, op.count == 2 ? op[1] as! Int : Int.max)
        case "cut":
            audio = audio.prefix(op[1] as! Int)
            bar = Moodbar(fileLength: UInt64(audio.count), record: nil)
        case "save":
            saved = bar.parts()
        case "has_colors":
            precondition(!bar.parts().isEmpty)
        case "check_saved":
            precondition(bar.parts() == saved)
        case "restore":
            let record = bar.record()
            restart = record[5] == 2 ? word(record, 18, 8) : nil
            if let restart { precondition(restart > 0) }
            bar = Moodbar(fileLength: UInt64(audio.count), record: record)
        case "no_read":
            precondition(bar.nextRead() == nil)
        case "needed":
            let expected = op.dropFirst().map { value in
                let range = value as! [UInt64]
                return MoodbarRange(start: range[0], end: range[1])
            }
            precondition(bar.neededRanges() == expected)
        case "load_needed":
            try loadNeeded(bar, audio)
        case "incomplete":
            precondition(!bar.isComplete())
        case "replace":
            let start = op[1] as! Int
            let bytes = op[2] as! [UInt8]
            audio.replaceSubrange(start..<(start + bytes.count), with: bytes)
        default:
            fatalError("Unknown operation \(op[0]).")
        }
    }
    return bar
}

let path = URL(fileURLWithPath: CommandLine.arguments[1])
let cases = try JSONSerialization.jsonObject(with: Data(contentsOf: path)) as! [Case]
let audioDir = path.deletingLastPathComponent().appendingPathComponent("audio")
var results: [String: ([MoodbarPart], Data)] = [:]
precondition(moodbarStepsPerSecond() == 20)
for test in cases {
    let name = test["name"] as! String
    precondition((test["owner"] as! String).hasPrefix("musicindex ADR 0176 "))
    var audio = try Data(contentsOf: audioDir.appendingPathComponent(test["audio"] as! String))
    let bar = try run(test, audio: &audio)
    let expected = test["expected"] as! Case
    if let error = expected["error"] as? String {
        precondition(bar.error().map(errorName) == error, name)
        precondition(bar.parts().isEmpty && bar.nextRead() == nil && bar.neededRanges().isEmpty, name)
        continue
    }
    precondition(bar.error() == nil && bar.isComplete() == (expected["complete"] as! Bool), name)
    if bar.isComplete() { precondition(bar.neededRanges().isEmpty, name) }
    let parts = bar.parts()
    let record = bar.record()
    if let bands = expected["bands"] as? [[Int]] {
        precondition(parts.count == 1 && parts[0].firstStep == 0, name)
        for band in bands {
            for step in band[0]..<band[1] {
                for color in 0..<3 {
                    let value = parts[0].rgb[step * 3 + color]
                    precondition(color == band[2] ? value >= 200 : value <= 40, name)
                }
            }
        }
    }
    if let original = expected["equal"] as? String {
        let (originalParts, originalRecord) = results[original]!
        precondition(parts == originalParts && record == originalRecord, name)
    }
    if let original = expected["subset"] as? String {
        let full = levels(results[original]!.1)
        let partial = levels(record)
        let gap = expected["gap_steps"] as! [UInt32]
        precondition(!partial.keys.contains { gap[0] <= $0 && $0 < gap[1] }, name)
        precondition(partial.keys.contains { $0 < gap[0] }, name)
        precondition(partial.keys.contains { $0 >= gap[1] } == (expected["after_gap"] as! Bool), name)
        precondition(partial.allSatisfy { full[$0.key] == $0.value }, name)
    }
    results[name] = (parts, record)
}
print("Swift moodbar cases: \(cases.count) passed.")

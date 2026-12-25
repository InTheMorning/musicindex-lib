// Runs search/cases/query-text-cases.json, search/cases/order-key-vectors.json and
// search/cases/library-match-cases.json through the Swift binding of musicindex-ffi (musicindex ADR 0117 R-CORE-5 item 2).
// ffi/tests/swift/run.sh compiles and runs this file. A difference is a defect.
// Correct the crate or the binding, or change the case with the ADR that owns the
// rule (musicindex ADR 0049, ADR 0118 and Stophammer ADR 0090).
//
// The test runs each section of the case file that a function of the binding
// gives: the plans of "cases", "cursor_cases", "note_cases", "scope_note_cases" and
// "example_cases".
// The binding does not expose the terms, the scope, the field table, the sequence
// parameters, the labels, the quotes or the hosts. The Rust test of the crate runs
// those sections.

import Foundation

struct Options: Decodable {
    let send_exclusions_only: Bool?
    let search_medium: Bool?
    let search_role_filter: Bool?
}

struct RequestJSON: Decodable, Equatable {
    let q: String?
    let params: [[String]]
}

struct PlanJSON: Decodable, Equatable {
    let feed: RequestJSON?
    let track: RequestJSON?
    let publisher: RequestJSON?
    let skip: String?
    let tokens: [String]?
}

struct PlanCase: Decodable {
    let text: String
    let options: Options?
    let plan: PlanJSON
}

struct EditJSON: Decodable, Equatable {
    let before: String
    let text: String
}

struct RowJSON: Decodable, Equatable {
    let field: String
    let value: String?
}

struct NamesJSON: Decodable, Equatable {
    let field: String
    let prefix: String
}

struct CursorCase: Decodable {
    let text: String
    let before: String
    let library: String
    let options: Options?
    let edit: EditJSON?
    let rows: [RowJSON]
    let names: NamesJSON?
    let error: String?
}

struct NoteJSON: Decodable, Equatable {
    let title: String
    let text: String
}

struct NoteCase: Decodable {
    let text: String
    let library: String
    let options: Options?
    let note: NoteJSON?
}

struct ScopeNoteCase: Decodable {
    let text: String
    let entity: String
    let options: Options?
    let note: NoteJSON?
}

struct ExampleCase: Decodable {
    let options: Options
    let examples: [String]
}

struct ChoiceJSON: Decodable {
    let field: String?
    let value: String?
    let name: String?
}

struct ApplyCase: Decodable {
    let text: String
    let before: String
    let choice: ChoiceJSON
    let edit: EditJSON?
}

struct CaseFile: Decodable {
    let cases: [PlanCase]
    let cursor_cases: [CursorCase]
    let apply_cases: [ApplyCase]
    let note_cases: [NoteCase]
    let scope_note_cases: [ScopeNoteCase]
    let example_cases: [ExampleCase]
}

struct Vector: Decodable {
    let note: String
    let input: String
    let sort_key: String
    let order_key: String
}

struct VectorFile: Decodable {
    let vectors: [Vector]
}

struct LibraryItemJSON: Decodable {
    let id: String
    let title: String
    let artist: String
    let release_title: String
}

struct LibraryMatchCase: Decodable {
    let text: String
    let ids: [String]
}

struct LibraryMatchFile: Decodable {
    let items: [LibraryItemJSON]
    let cases: [LibraryMatchCase]
}

func options(_ given: Options?) -> SearchPlanOptions {
    SearchPlanOptions(
        sendExclusionsOnly: given?.send_exclusions_only ?? false, searchMedium: given?.search_medium ?? false,
        searchRoleFilter: given?.search_role_filter ?? false)
}

func library(_ word: String) -> SearchLibrary {
    switch word {
    case "present": return .present
    case "absent": return .absent
    default: fatalError("a case has no library: \(word)")
    }
}

func entity(_ word: String) -> SearchEntity {
    switch word {
    case "feed": return .feed
    case "track": return .track
    case "publisher": return .publisher
    default: fatalError("a case has no entity: \(word)")
    }
}

func requestJSON(_ request: SearchRequest?) -> RequestJSON? {
    request.map { RequestJSON(q: $0.q, params: $0.params.map { [$0.name, $0.value] }) }
}

func planJSON(_ plan: SearchPlan) -> PlanJSON {
    switch plan {
    case let .send(feed, track, publisher):
        return PlanJSON(feed: requestJSON(feed), track: requestJSON(track), publisher: requestJSON(publisher),
                        skip: nil, tokens: nil)
    case let .skip(skip):
        let word: String
        var tokens: [String]? = nil
        switch skip {
        case .noIndexPart: word = "no_index_part"
        case .exclusionsOnly: word = "exclusions_only"
        case .libraryOnly: word = "library_only"
        case .conflict: word = "conflict"
        case let .unsupported(list):
            word = "unsupported"
            tokens = list
        case .roleUnavailable: word = "role_unavailable"
        case .tooManyExclusions: word = "too_many_exclusions"
        }
        return PlanJSON(feed: nil, track: nil, publisher: nil, skip: word, tokens: tokens)
    }
}

func noteJSON(_ note: SearchNote?) -> NoteJSON? {
    note.map { NoteJSON(title: $0.title, text: $0.text) }
}

// The text of the UTF-16 code units from `start` to `end`. A range that is not in
// the text gives a marker, so that the case shows as a difference.
func units(_ text: String, _ start: UInt32, _ end: UInt32) -> String {
    let codes = Array(text.utf16)
    guard start <= end, Int(end) <= codes.count else { return "<range \(start)..<\(end) is not in the text>" }
    return String(decoding: codes[Int(start)..<Int(end)], as: UTF16.self)
}

let file = try JSONDecoder().decode(
    CaseFile.self, from: Data(contentsOf: URL(fileURLWithPath: CommandLine.arguments[1])))
let vectorFile = try JSONDecoder().decode(
    VectorFile.self, from: Data(contentsOf: URL(fileURLWithPath: CommandLine.arguments[2])))
let matchFile = try JSONDecoder().decode(
    LibraryMatchFile.self, from: Data(contentsOf: URL(fileURLWithPath: CommandLine.arguments[3])))
var differences: [String] = []

for item in file.cases {
    let actual = planJSON(searchPlan(text: item.text, options: options(item.options)))
    if actual != item.plan {
        differences.append("plan of \(item.text)\n  binding: \(actual)")
    }
}

// The cursor is the UTF-16 length of the text before it. Thus a case with a
// character outside the Basic Multilingual Plane checks the change of each position.
for item in file.cursor_cases {
    let result = fieldListRows(
        text: item.text, cursor: UInt32(item.before.utf16.count), library: library(item.library),
        options: options(item.options), language: "en")
    let edit = result.edit.map {
        EditJSON(before: units(item.text, 0, $0.start), text: units(item.text, $0.start, $0.end))
    }
    let rows = result.rows.map { row -> RowJSON in
        switch row {
        case let .field(field): return RowJSON(field: field.token, value: nil)
        case let .value(token, value): return RowJSON(field: token, value: value.word)
        }
    }
    let names = result.names.map { NamesJSON(field: $0.token, prefix: $0.prefix) }
    if edit != item.edit || rows != item.rows || names != item.names || result.error != item.error {
        differences.append("field list of \(item.text) at \(item.before)\n  binding: \(result)")
    }
}

// A field row or a value row comes from the field list of the same text, as in
// an app. The read back of each name is in the Rust runner, where the parser is.
for item in file.apply_cases {
    let cursor = UInt32(item.before.utf16.count)
    let choice: SearchFieldChoice
    if let name = item.choice.name {
        choice = .name(name: name)
    } else {
        let rows = fieldListRows(
            text: item.text, cursor: cursor, library: .present, options: options(nil), language: "en"
        ).rows
        guard let row = rows.first(where: { row in
            switch row {
            case let .field(field): return item.choice.value == nil && field.token == item.choice.field
            case let .value(token, value): return token == item.choice.field && value.word == item.choice.value
            }
        }) else {
            differences.append("apply of \(item.text): the field list has no row \(item.choice)")
            continue
        }
        choice = .row(row: row)
    }
    let result = applyFieldRow(text: item.text, cursor: cursor, choice: choice)
    let edit = result.map { EditJSON(before: units($0.text, 0, $0.cursor), text: $0.text) }
    if edit != item.edit {
        differences.append("apply of \(item.text) at \(item.before)\n  binding: \(String(describing: result))")
    }
}

for item in file.note_cases {
    let note = noteJSON(searchNote(text: item.text, options: options(item.options), library: library(item.library), language: "en"))
    if note != item.note {
        differences.append("note of \(item.text)\n  binding: \(String(describing: note))")
    }
}

for item in file.scope_note_cases {
    let note = noteJSON(scopeNote(text: item.text, options: options(item.options), entity: entity(item.entity), language: "en"))
    if note != item.note {
        differences.append("scope note of \(item.text) for \(item.entity)\n  binding: \(String(describing: note))")
    }
}

for item in file.example_cases {
    let examples = exampleQueries(options: options(item.options))
    if examples != item.examples {
        differences.append("examples of \(item.options)\n  binding: \(examples)")
    }
}

for vector in vectorFile.vectors {
    let sort = sortKey(text: vector.input)
    let order = orderKey(text: vector.input)
    if sort != vector.sort_key || order != vector.order_key {
        differences.append("keys of \(vector.note)\n  binding: \(sort) and \(order)")
    }
}

let matchItems = matchFile.items.map {
    SearchLibraryItem(id: $0.id, title: $0.title, artist: $0.artist, releaseTitle: $0.release_title)
}
for item in matchFile.cases {
    let ids = libraryMatch(text: item.text, items: matchItems)
    if ids != item.ids {
        differences.append("library match of \(item.text)\n  binding: \(ids)")
    }
}

struct SavedCheckCase: Decodable {
    let text: String
    let errors: [String]
    let warnings: [String]
}
struct SavedFile: Decodable {
    let check_cases: [SavedCheckCase]
}
let savedFile = try JSONDecoder().decode(SavedFile.self,
    from: Data(contentsOf: URL(fileURLWithPath: CommandLine.arguments[4])))
for item in savedFile.check_cases {
    let result = savedFilterCheck(text: item.text, language: "en")
    if result.errors != item.errors || result.warnings != item.warnings {
        differences.append("saved filter check of \(item.text): \(result)")
    }
}
precondition(!savedFile.check_cases.isEmpty)

struct WindowEntryJSON: Decodable {
    let group_key: String?
    let kind: String?
    let date: Int64?
    let order_date: Int64?

    var entry: WindowGroupEntry {
        let releaseKind: ReleaseKind?
        switch kind {
        case "album": releaseKind = .album
        case "ep": releaseKind = .ep
        case "single": releaseKind = .single
        case nil: releaseKind = nil
        default: preconditionFailure("Unknown release kind \(kind ?? "").")
        }
        return WindowGroupEntry(groupKey: group_key, kind: releaseKind, date: date, orderDate: order_date)
    }
}

struct WindowOptionsJSON: Decodable {
    let days: UInt32?
    let newest_first: Bool
    let list_end: Bool
}

struct SinglesWindowJSON: Decodable {
    let members: [UInt32]
    let anchor_date: Int64
    let oldest_date: Int64
    let window_start: Int64
    let open: Bool
}

struct WindowItemJSON: Decodable {
    let position: UInt32?
    let group: SinglesWindowJSON?

    var item: WindowGroupItem {
        if let group {
            return .group(group: SinglesWindowGroup(
                members: group.members, anchorDate: group.anchor_date, oldestDate: group.oldest_date,
                windowStart: group.window_start, open: group.open))
        }
        guard let position else { preconditionFailure("A plain row needs a position.") }
        return .plain(position: position)
    }
}

struct WindowListJSON: Decodable {
    let items: [WindowItemJSON]
    let any_open: Bool
}

struct WindowCase: Decodable {
    let name: String
    let entries: [WindowEntryJSON]
    let options: WindowOptionsJSON
    let expected: WindowListJSON?
}

struct WindowFile: Decodable {
    let extra_page_cap: UInt32
    let cases: [WindowCase]
}

let windowFile = try JSONDecoder().decode(WindowFile.self,
    from: Data(contentsOf: URL(fileURLWithPath: CommandLine.arguments[5])))
precondition(windowExtraPageCap() == windowFile.extra_page_cap)
for item in windowFile.cases {
    let options = WindowGroupOptions(
        days: item.options.days, newestFirst: item.options.newest_first, listEnd: item.options.list_end)
    let result = windowGroups(entries: item.entries.map(\.entry), options: options)
    let expected = item.expected.map { WindowGroupList(items: $0.items.map(\.item), anyOpen: $0.any_open) }
    if result != expected {
        differences.append("Window case \(item.name) gives \(String(describing: result)).")
    }
}

let total = file.cases.count + file.cursor_cases.count + file.apply_cases.count + file.note_cases.count + file.scope_note_cases.count
    + file.example_cases.count + vectorFile.vectors.count + matchFile.cases.count + savedFile.check_cases.count
    + windowFile.cases.count
let sections = [file.cases.count, file.cursor_cases.count, file.apply_cases.count, file.note_cases.count, file.scope_note_cases.count,
                file.example_cases.count, vectorFile.vectors.count, matchFile.cases.count, windowFile.cases.count]
if sections.contains(0) || !differences.isEmpty {
    print("musicindex ADR 0117 R-CORE-5: \(differences.count) of \(total) search cases differ in Swift.")
    print(differences.joined(separator: "\n"))
    exit(1)
}
print("\(total) search cases pass in the Swift binding.")

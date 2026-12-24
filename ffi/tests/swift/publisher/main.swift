// Runs publisher/cases/publisher-cases.json through the Swift binding of
// musicindex-ffi (musicindex ADR 0117 R-CORE-5 item 2). ffi/tests/swift/run.sh
// compiles and runs this file. A difference is a defect. Correct the crate, or
// change the case with the record that the case names in "owner".

import Foundation

struct CaseFile: Decodable {
    let names: [NameCase]
    let kinds: [KindCase]
    let curators: [CuratorCase]
    let role_labels: [LabelCase]
    let release_artists: [ReleaseCase]
    let track_credit_lines: [TrackCreditCase]
    let release_credit_lines: [ReleaseCreditCase]
    let search_row_type_words: [TypeWordCase]
    let release_type_words: [ReleaseTypeWordCase]
    let item_type_words: [ItemTypeWordCase]
    let link_states: [LinkStateCase]
    let entity_page_works: [EntityWorksCase]
}

struct TapExpected: Decodable, Equatable {
    let entity_page: String?
    let search: String?
}

struct LinkStateExpected: Decodable, Equatable {
    let state: String?
    let label: String?
    let help_text: String?
    let marker: String?
    let row_text: String?
    let on_entity_page: Bool?
    let tap: TapExpected
}

struct LinkStateCase: Decodable {
    let name: String
    let owner: String
    let link: ReleaseRow?
    let link_name: String
    let role_word: String
    let expected: LinkStateExpected
}

struct WorksExpected: Decodable, Equatable {
    let listed: [String]
    let claims: [String]
}

struct EntityWorksCase: Decodable {
    let name: String
    let owner: String
    let rows: [ReleaseRow]
    let expected: WorksExpected
}

func link(_ row: ReleaseRow) -> ReleasePublisherLink {
    ReleasePublisherLink(
        feedGuid: row.feed_guid, remoteFeedTitle: row.remote_feed_title,
        remoteReleaseArtist: row.remote_release_artist,
        remoteReleaseArtistSource: row.remote_release_artist_source,
        twoWayValidated: row.two_way_validated, roleAgreement: row.role_agreement,
        publisherRel: row.publisher_rel, musicRel: row.music_rel
    )
}

struct ItemTypeWordCase: Decodable {
    let name: String
    let owner: String
    let medium: String?
    let expected: String
}

struct ReleaseTypeWordCase: Decodable {
    let name: String
    let owner: String
    let medium: String?
    let release_kind: String?
    let track_count: Int64?
    let expected: String?
}

struct CreditExpected: Decodable, Equatable {
    let text: String
    let fallback: Bool
}

struct TrackCreditCase: Decodable {
    let name: String
    let owner: String
    let medium: String?
    let track_artist: String?
    let expected: CreditExpected?
}

struct ReleaseCreditCase: Decodable {
    let name: String
    let owner: String
    let medium: String?
    let release_artist: String?
    let release_artist_source: String?
    let expected: CreditExpected?
}

struct TypeWordExpected: Decodable, Equatable {
    let word: String?
    let dot: String
    let hollow: Bool
    let state: String?
}

struct TypeWordCase: Decodable {
    let name: String
    let owner: String
    let entity: String
    let medium: String?
    let release_kind: String?
    let episode_count: Int64?
    let playlist_links: Bool
    let row: Row
    let expected: TypeWordExpected
}

struct NameCase: Decodable {
    let name: String
    let owner: String
    let title: String
    let credit: String
    let release_artist: String?
    let release_artist_source: String?
    let expected: String?
}

struct Row: Decodable {
    let title: String?
    let release_artist: String?
    let release_artist_source: String?
    let two_way_link_count: Int64?
    let two_way_playlist_link_count: Int64?
    let one_way_link_count: Int64?
    let agreed_roles: [String]?
    let confirmed_release_artists: [String]?
    let first_named_count: Int64?
}

struct KindExpected: Decodable {
    let kind: String?
    let roles: [String]
    let other_roles: [String]?
    let inferred: Bool
    let group: String?
}

struct KindCase: Decodable {
    let name: String
    let owner: String
    let playlist_links: Bool
    let row_kind: String
    let row: Row
    let expected: KindExpected
}

struct RouteRow: Decodable {
    let feed_guid: String
    let title: String
    let agreed_roles: [String]?
    let two_way_playlist_link_count: Int64?
    let newest_playlist_at: Int64?
}

struct Link: Decodable {
    let feed_guid: String
    let role: String?
    let role_agreement: String?
}

struct CuratorExpected: Decodable, Equatable {
    let feed_guid: String
    let label: String
    let role: String?
    let dot: String
    let count_text: String?
    let roles: [String]
}

struct CuratorCase: Decodable {
    let name: String
    let owner: String
    let order: String
    let reversed: Bool
    let route: [RouteRow]
    let links: [Link]
    let expected: [CuratorExpected]
}

struct ReleaseRow: Decodable {
    let feed_guid: String
    let remote_feed_title: String?
    let remote_release_artist: String?
    let remote_release_artist_source: String?
    let two_way_validated: Bool
    let role_agreement: String?
    let publisher_rel: String?
    let music_rel: String?
}

struct ReleaseName: Decodable, Equatable {
    let key: String
    let text: String
}

struct ReleaseExpected: Decodable, Equatable {
    let publishers: [String]?
    let name: ReleaseName?
    let no_artist: Bool?
}

struct ReleaseCase: Decodable {
    let name: String
    let owner: String
    let release_artist: String?
    let release_artist_source: String?
    let rows: [ReleaseRow]
    let expected: ReleaseExpected
}

struct LabelCase: Decodable {
    let name: String
    let owner: String
    let roles: [String]
    let text: String
    let role: String?
    let dot: String
}

func word(_ role: PublisherRole) -> String {
    switch role {
    case .artist: return "artist"
    case .label: return "label"
    case .hosting: return "hosting"
    case .curator: return "curator"
    case .producer: return "producer"
    case .host: return "host"
    case .author: return "author"
    case .network: return "network"
    case .sponsor: return "sponsor"
    }
}

func word(_ kind: PublisherKindWord) -> String {
    switch kind {
    case .artist: return "artist"
    case .label: return "label"
    case .feed: return "feed"
    case .unverified: return "unverified"
    }
}

func word(_ group: ArtistListGroup) -> String {
    switch group {
    case .stated: return "stated"
    case .inferred: return "inferred"
    case .names: return "names"
    }
}

func word(_ found: PublisherCreditMatch) -> String {
    switch found {
    case .same: return "same"
    case .with: return "with"
    }
}

func word(_ dot: RowDotColor) -> String {
    switch dot {
    case .neutral: return "neutral"
    case .feed: return "feed"
    case .playlist: return "playlist"
    case .track: return "track"
    case .artist: return "artist"
    case .label: return "label"
    case .hosting: return "hosting"
    case .curator: return "curator"
    case .producer: return "producer"
    case .host: return "host"
    case .author: return "author"
    case .network: return "network"
    case .sponsor: return "sponsor"
    }
}

func entity(_ text: String) -> SearchRowEntity {
    switch text {
    case "track": return .track
    case "publisher": return .publisher
    default: return .feed
    }
}

func facts(_ row: Row) -> PublisherFacts {
    PublisherFacts(
        title: row.title ?? "",
        releaseArtist: row.release_artist,
        releaseArtistSource: row.release_artist_source,
        twoWayLinkCount: row.two_way_link_count,
        twoWayPlaylistLinkCount: row.two_way_playlist_link_count,
        oneWayLinkCount: row.one_way_link_count,
        agreedRoles: row.agreed_roles,
        confirmedReleaseArtists: row.confirmed_release_artists,
        firstNamedCount: row.first_named_count
    )
}

let path = CommandLine.arguments[1]
let data = try Data(contentsOf: URL(fileURLWithPath: path))
let file = try JSONDecoder().decode(CaseFile.self, from: data)
var differences: [String] = []
var count = 0

for item in file.names {
    count += 1
    let actual = publisherCreditMatch(
        credit: item.credit, title: item.title,
        releaseArtist: item.release_artist, releaseArtistSource: item.release_artist_source
    ).map(word)
    if actual != item.expected {
        differences.append("\(item.owner): \(item.name): \(actual ?? "nil") is not \(item.expected ?? "nil")")
    }
}

for item in file.kinds {
    count += 1
    let rowKind: ArtistNameKind = item.row_kind == "name" ? .name : item.row_kind == "publisher" ? .publisher : .other
    let group = artistGroup(rowKind: rowKind, facts: facts(item.row), playlistLinks: item.playlist_links).map(word)
    if group != item.expected.group {
        differences.append("\(item.owner): \(item.name): group \(group ?? "nil") is not \(item.expected.group ?? "nil")")
    }
    guard rowKind == .publisher else { continue }
    let kind = publisherKind(facts: facts(item.row), playlistLinks: item.playlist_links)
    let actual = KindExpected(
        kind: kind.map { word($0.kind) },
        roles: kind?.roles.map(word) ?? [],
        other_roles: kind?.otherRoles ?? [],
        inferred: kind?.inferred ?? false,
        group: group
    )
    if actual.kind != item.expected.kind || actual.roles != item.expected.roles
        || actual.other_roles != (item.expected.other_roles ?? []) || actual.inferred != item.expected.inferred {
        differences.append("\(item.owner): \(item.name): \(actual) is not \(item.expected)")
    }
}

for item in file.curators {
    count += 1
    let rows = curatorRows(
        route: item.route.map {
            CuratorRouteItem(
                feedGuid: $0.feed_guid, title: $0.title, agreedRoles: $0.agreed_roles,
                twoWayPlaylistLinkCount: $0.two_way_playlist_link_count, newestPlaylistAt: $0.newest_playlist_at
            )
        },
        links: item.links.map { CuratorPlaylistLink(feedGuid: $0.feed_guid, role: $0.role, roleAgreement: $0.role_agreement) },
        order: item.order == "title" ? .title : .newest,
        reversed: item.reversed,
        language: "en"
    )
    let actual = rows.map {
        CuratorExpected(
            feed_guid: $0.feedGuid, label: $0.label.text, role: $0.label.role.map(word),
            dot: word($0.label.dot), count_text: $0.countText, roles: $0.roles.map(word)
        )
    }
    if actual != item.expected {
        differences.append("\(item.owner): \(item.name): \(actual) is not \(item.expected)")
    }
}

for item in file.role_labels {
    count += 1
    let label = publisherRoleLabel(roles: item.roles, language: "en")
    if label.text != item.text || label.role.map(word) != item.role || word(label.dot) != item.dot {
        differences.append("\(item.owner): \(item.name): \(label) is not \(item.text)")
    }
}

for item in file.release_artists {
    count += 1
    let row = releaseArtistRow(
        releaseArtist: item.release_artist,
        releaseArtistSource: item.release_artist_source,
        links: item.rows.map {
            ReleasePublisherLink(
                feedGuid: $0.feed_guid, remoteFeedTitle: $0.remote_feed_title,
                remoteReleaseArtist: $0.remote_release_artist,
                remoteReleaseArtistSource: $0.remote_release_artist_source,
                twoWayValidated: $0.two_way_validated, roleAgreement: $0.role_agreement,
                publisherRel: $0.publisher_rel, musicRel: $0.music_rel
            )
        }
    )
    let actual: ReleaseExpected
    switch row {
    case .publishers(let feedGuids): actual = ReleaseExpected(publishers: feedGuids, name: nil, no_artist: nil)
    case .name(let key, let text): actual = ReleaseExpected(publishers: nil, name: ReleaseName(key: key, text: text), no_artist: nil)
    case .noArtist: actual = ReleaseExpected(publishers: nil, name: nil, no_artist: true)
    }
    if actual != item.expected {
        differences.append("\(item.owner): \(item.name): \(actual) is not \(item.expected)")
    }
}

for item in file.track_credit_lines {
    count += 1
    let line = trackCreditLine(medium: item.medium, trackArtist: item.track_artist, language: "en")
    let actual = line.map { CreditExpected(text: $0.text, fallback: $0.fallback) }
    if actual != item.expected {
        differences.append("\(item.owner): \(item.name): \(String(describing: actual)) is not \(String(describing: item.expected))")
    }
}

for item in file.release_credit_lines {
    count += 1
    let line = releaseCreditLine(
        medium: item.medium, releaseArtist: item.release_artist, releaseArtistSource: item.release_artist_source,
        language: "en"
    )
    let actual = line.map { CreditExpected(text: $0.text, fallback: $0.fallback) }
    if actual != item.expected {
        differences.append("\(item.owner): \(item.name): \(String(describing: actual)) is not \(String(describing: item.expected))")
    }
}

for item in file.search_row_type_words {
    count += 1
    let found = searchRowTypeWord(
        row: SearchRowFacts(
            entity: entity(item.entity), medium: item.medium, releaseKind: item.release_kind,
            episodeCount: item.episode_count, publisher: facts(item.row)
        ),
        playlistLinks: item.playlist_links,
        language: "en"
    )
    let actual = TypeWordExpected(
        word: found.word, dot: word(found.dot), hollow: found.hollow,
        state: found.state.map { state -> String in
            switch state {
            case .confirmed: return "confirmed"
            case .roleFromRelease: return "role_from_release"
            case .claim: return "claim"
            case .name: return "name"
            }
        }
    )
    if actual != item.expected {
        differences.append("\(item.owner): \(item.name): \(actual) is not \(item.expected)")
    }
}

for item in file.release_type_words {
    count += 1
    let actual = releaseTypeWord(medium: item.medium, releaseKind: item.release_kind, trackCount: item.track_count, language: "en")
    if actual != item.expected {
        differences.append("\(item.owner): \(item.name): \(actual ?? "nil") is not \(item.expected ?? "nil")")
    }
}

for item in file.item_type_words {
    count += 1
    let actual = itemTypeWord(medium: item.medium, language: "en")
    if actual != item.expected {
        differences.append("\(item.owner): \(item.name): \(actual) is not \(item.expected)")
    }
}

for item in file.link_states {
    count += 1
    let found = linkState(link: item.link.map(link))
    let tap: TapExpected
    switch linkTap(link: item.link.map(link), name: item.link_name) {
    case .entityPage(let feedGuid): tap = TapExpected(entity_page: feedGuid, search: nil)
    case .search(let name): tap = TapExpected(entity_page: nil, search: name)
    }
    var actual = LinkStateExpected(state: nil, label: nil, help_text: nil, marker: nil, row_text: nil, on_entity_page: nil, tap: tap)
    if let state = found {
        let view = linkStateView(state: state, language: "en")
        let stateWord: String
        switch state {
        case .confirmed: stateWord = "confirmed"
        case .roleFromRelease: stateWord = "role_from_release"
        case .claim: stateWord = "claim"
        case .name: stateWord = "name"
        }
        let marker: String
        switch view.marker {
        case .filled: marker = "filled"
        case .hollow: marker = "hollow"
        case .hollowWithClaim: marker = "hollow_with_claim"
        case .none: marker = "none"
        }
        actual = LinkStateExpected(
            state: stateWord, label: view.label, help_text: view.helpText, marker: marker,
            row_text: linkRowText(state: state, roleWord: item.role_word, language: "en"), on_entity_page: view.onEntityPage, tap: tap
        )
    }
    if actual != item.expected {
        differences.append("\(item.owner): \(item.name): \(actual) is not \(item.expected)")
    }
}

for item in file.entity_page_works {
    count += 1
    let works = entityPageWorks(links: item.rows.map(link))
    let actual = WorksExpected(listed: works.listed, claims: works.claims)
    if actual != item.expected {
        differences.append("\(item.owner): \(item.name): \(actual) is not \(item.expected)")
    }
}

if differences.isEmpty {
    print("Swift binding: \(count) cases of publisher-cases.json pass.")
} else {
    differences.forEach { print($0) }
    exit(1)
}

import Foundation
#if !DOWNLOAD_FIXTURES
import RainbrookCore
import MusicIndexFFI
#endif

#if DOWNLOAD_FIXTURES

if CommandLine.arguments.contains("--downloads-only") {
    var queue = DownloadQueue()
    func job(_ id: String) -> DownloadJob {
        DownloadJob(feedGuid: "feed-" + id, trackGuid: id,
            audioURL: URL(string: "https://example.org/" + id + ".aac?token=example")!)
    }
    queue.enqueue([job("failed")])
    for _ in 0..<3 {
        _ = queue.start(now: 0)
        queue.failed(trackGuid: "failed", rateLimitSeconds: nil, now: 0)
    }
    queue.enqueue([job("running")])
    _ = queue.start(now: 0)
    queue.enqueue([job("queued")])
    let destination = URL(fileURLWithPath: CommandLine.arguments[1], isDirectory: true)
    try FileManager.default.createDirectory(at: destination, withIntermediateDirectories: true)
    try JSONEncoder().encode(queue).write(to: destination.appendingPathComponent("iphone-download-queue.json"))
    try JSONEncoder().encode(Set(["deleted-1", "deleted-2"])).write(to: destination.appendingPathComponent("iphone-pending-deletions.json"))
    exit(0)
}

#else
let output = URL(fileURLWithPath: CommandLine.arguments[1], isDirectory: true)
func write<T: Encodable>(_ value: T, _ name: String) throws {
    if !name.contains("playlists-current") && !name.contains("library-private") && FileManager.default.fileExists(atPath: output.appendingPathComponent(name).path) { return }
    try JSONEncoder().encode(value).write(to: output.appendingPathComponent(name))
}
func track(_ guid: String, word: String = "Album", kind: String? = nil, count: Int? = nil,
           feed: String = "fixture-release") -> LibraryTrack {
    LibraryTrack(feedGuid: feed, trackGuid: guid, title: "Track \(guid)", artist: "Example Artist",
                 releaseTitle: "Example Album", typeWord: word,
                 releaseDate: Date(timeIntervalSinceReferenceDate: 800000000.125), durationSeconds: 123,
                 artworkURL: URL(string: "https://example.org/art.jpg"),
                 audioURL: URL(string: "https://example.org/\(guid).mp3")!, releaseKind: kind, trackCount: count)
}
let feed = try JSONDecoder().decode(FeedResponse.self, from: Data(#"{"feed_guid":"fixture-release","title":"Example Album","release_artist":"Example Artist","release_artist_source":"itunes_author","publisher":[{"publisher_feed_guid":"fixture-publisher","direction":"music_to_publisher","remote_feed_title":"Example Artist","two_way_validated":true,"role_agreement":"both","publisher_rel":"artist","music_rel":"artist"}]}"#.utf8))
let inputs = LibraryArtistInputs(releaseArtist: "Example Artist", releaseArtistSource: "itunes_author", publishers: [])
var first = track("fixture-1", kind: "album", count: 2)
first.artistInputs = inputs
let second = track("fixture-2", kind: "album", count: 2)
let block = StoredPrivateFeedValueBlock(PrivateFeedValueBlock(valueType: "lightning", method: "keysend", recipients: [
    PrivateFeedRecipient(name: "Example", routeType: "node", address: "example-node", customKey: "key", customValue: "value", split: "1", fee: false)
]))
// A stored track with a private feed source has a "private:" feed key (Rainbrook ADR 0045).
// The older Library fixture keeps the feed key "fixture-release", because the tool does not write it again.
func makePrivateTrack(feed: String) -> LibraryTrack {
    var privateTrack = track("private-1", word: "Episode", kind: "album", count: 1, feed: feed)
    privateTrack.librarySource = .privateFeed(PrivateFeedSource(url: "https://example.org/private.xml", etag: "example-etag",
        lastFetch: Date(timeIntervalSinceReferenceDate: 800000001.5), lastResult: .added))
    privateTrack.medium = "podcast"
    privateTrack.podcastGuid = "example-podcast"
    privateTrack.itemGuid = "example-item"
    privateTrack.match = "item"
    privateTrack.storedValueBlocks = [block]
    privateTrack.storedChannelValueBlocks = [block]
    return privateTrack
}
let privateTrack = makePrivateTrack(feed: "fixture-release")
let current = LibraryContents(releases: [LibraryRelease(
    feedGuid: "fixture-release", title: "Example Album", artist: "Example Artist", typeWord: "Album",
    releaseDate: Date(timeIntervalSinceReferenceDate: 800000000.125),
    artworkURL: URL(string: "https://example.org/art.jpg"), tracks: [first, second],
    releaseKind: "album", trackCount: 2
)], singleTracks: [track("fixture-single", word: "Single", kind: "single", count: 1), privateTrack])
try write(current, "iphone-library-current.json")
let old = LibraryContents(releases: [LibraryRelease(feedGuid: "fixture-release", title: "Example Album",
    artist: "Example Artist", typeWord: "Release", releaseDate: Date(timeIntervalSinceReferenceDate: -978307100.25),
    tracks: [track("old-1", word: "Release")]), LibraryRelease(feedGuid: "old-album", title: "Stated Album",
    artist: "Example Artist", typeWord: "Album", tracks: [])],
    singleTracks: [track("old-single", word: "Release"), track("old-stated", word: "Single")])
try write(old, "iphone-library-before-2026-12-07.json")
struct StoredFollow: Encodable {
    let kind: String
    let key: String
    let name: String
}
struct StoredFollows: Encodable { let follows: [StoredFollow] }
try write(StoredFollows(follows: ["artistName", "artistPublisher", "playlist", "curator"].map {
    StoredFollow(kind: $0, key: $0, name: $0)
}), "iphone-follows.json")


var personal = PersonalPlaylists()
personal.playlists = [PersonalPlaylist(id: UUID(uuidString: "00000000-0000-0000-0000-000000000001")!, name: "Example playlist", created: Date(timeIntervalSinceReferenceDate: 800000002.5), entries: [PersonalPlaylistEntry(id: UUID(uuidString: "00000000-0000-0000-0000-000000000002")!, track: makePrivateTrack(feed: "private:00000000-0000-0000-0000-000000000004"))])]
try write(personal, "iphone-playlists-current.json")
let privateFeed = try parsePrivateFeed(text: #"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><title>Example show</title><podcast:medium>podcast</podcast:medium><podcast:value type="lightning" method="keysend"><podcast:valueRecipient type="node" address="02aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa" split="1" /></podcast:value><item><guid>example-item</guid><title>Example episode</title><enclosure url="https://example.org/episode.mp3" type="audio/mpeg" /></item></channel></rss>"#, url: "https://example.org/private.xml")
let privateRelease = LibraryRelease(privateFeed: privateFeed, source: PrivateFeedSource(url: privateFeed.url, etag: "example-etag", lastFetch: Date(timeIntervalSinceReferenceDate: 800000003.5), lastResult: .added), makeKey: { UUID(uuidString: "00000000-0000-0000-0000-000000000003")! })
try write(LibraryContents(releases: [privateRelease], singleTracks: []), "iphone-library-private.json")

// The app now stores Library files through its binding.
// This fixture uses the Swift encoder with the earlier stored keys.
struct LibraryContents: Encodable {
    let releases: [StoredRelease]
    let singleTracks: [LibraryTrack]
    init(releases: [LibraryRelease], singleTracks: [LibraryTrack]) {
        self.releases = releases.map(StoredRelease.init)
        self.singleTracks = singleTracks
    }
}
struct StoredRelease: Encodable {
    let feedGuid: String
    let title: String
    let artist: String
    let typeWord: String
    let releaseKind: String?
    let trackCount: Int64?
    let source: LibrarySource?
    let medium: String?
    let podcastGuid: String?
    let valueBlocks: [StoredPrivateFeedValueBlock]?
    let releaseDate: Date?
    let artworkURL: URL?
    let tracks: [LibraryTrack]
    init(_ release: LibraryRelease) {
        feedGuid = release.feedGuid
        title = release.title
        artist = release.artist
        typeWord = release.typeWord
        releaseKind = release.releaseKind
        trackCount = release.trackCount
        source = release.librarySource
        medium = release.medium
        podcastGuid = release.podcastGuid
        valueBlocks = release.storedValueBlocks
        releaseDate = release.releaseDate.map { Date(timeIntervalSince1970: Double($0)) }
        artworkURL = release.artworkURL
        tracks = release.tracks
    }
}

#endif

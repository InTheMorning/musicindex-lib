import Foundation
import RainbrookCore
import MusicIndexFFI

let output = URL(fileURLWithPath: CommandLine.arguments[1], isDirectory: true)
func write<T: Encodable>(_ value: T, _ name: String) throws {
    try JSONEncoder().encode(value).write(to: output.appendingPathComponent(name))
}
func track(_ guid: String, word: String = "Album", kind: String? = nil, count: Int? = nil) -> LibraryTrack {
    LibraryTrack(feedGuid: "fixture-release", trackGuid: guid, title: "Track \(guid)", artist: "Example Artist",
                 releaseTitle: "Example Album", typeWord: word,
                 releaseDate: Date(timeIntervalSinceReferenceDate: 800000000.125), durationSeconds: 123,
                 artworkURL: URL(string: "https://example.org/art.jpg"),
                 audioURL: URL(string: "https://example.org/\(guid).mp3")!, releaseKind: kind, trackCount: count)
}
let feed = try JSONDecoder().decode(FeedResponse.self, from: Data(#"{"feed_guid":"fixture-release","title":"Example Album","release_artist":"Example Artist","release_artist_source":"itunes_author","publisher":[{"publisher_feed_guid":"fixture-publisher","direction":"music_to_publisher","remote_feed_title":"Example Artist","two_way_validated":true,"role_agreement":"both","publisher_rel":"artist","music_rel":"artist"}]}"#.utf8))
let inputs = LibraryArtistInputs(feed: feed)
var first = track("fixture-1", kind: "album", count: 2)
first.artistInputs = inputs
let second = track("fixture-2", kind: "album", count: 2)
let block = StoredPrivateFeedValueBlock(PrivateFeedValueBlock(valueType: "lightning", method: "keysend", recipients: [
    PrivateFeedRecipient(name: "Example", routeType: "node", address: "example-node", customKey: "key", customValue: "value", split: "1", fee: false)
]))
var privateTrack = track("private-1", word: "Episode", kind: "album", count: 1)
privateTrack.source = .privateFeed(PrivateFeedSource(url: "https://example.org/private.xml", etag: "example-etag",
    lastFetch: Date(timeIntervalSinceReferenceDate: 800000001.5), lastResult: .added))
privateTrack.medium = "podcast"
privateTrack.podcastGuid = "example-podcast"
privateTrack.itemGuid = "example-item"
privateTrack.match = "item"
privateTrack.valueBlocks = [block]
privateTrack.channelValueBlocks = [block]
let current = LibraryContents(releases: [LibraryRelease(
    feedGuid: "fixture-release", title: "Example Album", artist: "Example Artist", typeWord: "Album",
    releaseDate: Date(timeIntervalSinceReferenceDate: 800000000.125),
    artworkURL: URL(string: "https://example.org/art.jpg"), tracks: [first, second], artistInputs: inputs,
    releaseKind: "album", trackCount: 2
)], singleTracks: [track("fixture-single", word: "Single", kind: "single", count: 1), privateTrack])
try write(current, "iphone-library-current.json")
let old = LibraryContents(releases: [LibraryRelease(feedGuid: "fixture-release", title: "Example Album",
    artist: "Example Artist", typeWord: "Release", releaseDate: Date(timeIntervalSinceReferenceDate: -978307100.25),
    tracks: [track("old-1", word: "Release")]), LibraryRelease(feedGuid: "old-album", title: "Stated Album",
    artist: "Example Artist", typeWord: "Album", tracks: [])],
    singleTracks: [track("old-single", word: "Release"), track("old-stated", word: "Single")])
try write(old, "iphone-library-before-2026-12-07.json")
try write(FollowList(follows: [.artistName, .artistPublisher, .playlist, .curator].map {
    Follow(kind: $0, key: $0.rawValue, name: $0.rawValue)
}), "iphone-follows.json")

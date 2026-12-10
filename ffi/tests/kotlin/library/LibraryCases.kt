// Runs the shared Library cases through the Kotlin binding.
package musicindex.ffi.kotlin.library

import java.io.File
import org.json.JSONArray
import org.json.JSONObject
import uniffi.musicindex_ffi.*

private fun JSONObject.optional(key: String): Any? = if (isNull(key)) null else get(key)
private fun JSONArray.objects() = (0 until length()).map { getJSONObject(it) }
private fun kind(value: String): FollowKind = when (value) {
    "artistName" -> FollowKind.ARTIST_NAME
    "artistPublisher" -> FollowKind.ARTIST_PUBLISHER
    "playlist" -> FollowKind.PLAYLIST
    "curator" -> FollowKind.CURATOR
    else -> error("Unknown follow kind: $value")
}
private fun kindText(value: FollowKind): String = when (value) {
    FollowKind.ARTIST_NAME -> "artistName"
    FollowKind.ARTIST_PUBLISHER -> "artistPublisher"
    FollowKind.PLAYLIST -> "playlist"
    FollowKind.CURATOR -> "curator"
}
private fun follow(v: JSONObject) = Follow(kind(v.getString("kind")), v.getString("key"), v.getString("name"))
private fun obj(v: Follow): JSONObject = JSONObject().put("kind", kindText(v.kind)).put("key", v.key).put("name", v.name)
private fun opaque(v: Any?): String? = when (v) {
    null -> null
    is String -> JSONObject.quote(v)
    else -> v.toString()
}
private fun parsed(v: String?): Any? = v?.let { org.json.JSONTokener(it).nextValue() }
private fun libraryPublisher(v: JSONObject) = LibraryPublisher(
    publisherFeedGuid = v.optional("publisher_feed_guid") as? String,
    remoteFeedTitle = v.optional("remote_feed_title") as? String,
    direction = v.optional("direction") as? String,
    musicFeedGuid = v.optional("music_feed_guid") as? String,
    remoteReleaseArtist = v.optional("remote_release_artist") as? String,
    remoteReleaseArtistSource = v.optional("remote_release_artist_source") as? String,
    twoWayValidated = v.optional("two_way_validated") as? Boolean,
    roleAgreement = v.optional("role_agreement") as? String,
    publisherRel = v.optional("publisher_rel") as? String,
    musicRel = v.optional("music_rel") as? String,
)
private fun obj(v: LibraryPublisher): JSONObject = JSONObject().apply {
    put("publisher_feed_guid", v.publisherFeedGuid)
    put("remote_feed_title", v.remoteFeedTitle)
    put("direction", v.direction)
    put("music_feed_guid", v.musicFeedGuid)
    put("remote_release_artist", v.remoteReleaseArtist)
    put("remote_release_artist_source", v.remoteReleaseArtistSource)
    put("two_way_validated", v.twoWayValidated)
    put("role_agreement", v.roleAgreement)
    put("publisher_rel", v.publisherRel)
    put("music_rel", v.musicRel)
}
private fun libraryArtistInputs(v: JSONObject) = LibraryArtistInputs(
    releaseArtist = v.optional("releaseArtist") as? String,
    releaseArtistSource = v.optional("releaseArtistSource") as? String,
    publishers = v.getJSONArray("publishers").objects().map(::libraryPublisher),
)
private fun obj(v: LibraryArtistInputs): JSONObject = JSONObject().apply {
    put("releaseArtist", v.releaseArtist)
    put("releaseArtistSource", v.releaseArtistSource)
    put("publishers", JSONArray(v.publishers.map(::obj)))
}
private fun libraryTrack(v: JSONObject) = LibraryTrack(
    feedGuid = v.getString("feedGuid"),
    trackGuid = v.getString("trackGuid"),
    title = v.getString("title"),
    artist = v.getString("artist"),
    artistInputs = (v.optional("artistInputs") as? JSONObject)?.let(::libraryArtistInputs),
    releaseTitle = v.getString("releaseTitle"),
    typeWord = v.getString("typeWord"),
    releaseKind = v.optional("releaseKind") as? String,
    trackCount = (v.optional("trackCount") as? Number)?.toLong(),
    source = opaque(v.optional("source")),
    medium = v.optional("medium") as? String,
    podcastGuid = v.optional("podcastGuid") as? String,
    valueBlocks = opaque(v.optional("valueBlocks")),
    releaseDate = (v.optional("releaseDate") as? Number)?.toLong(),
    artworkUrl = v.optional("artworkURL") as? String,
    durationSeconds = (v.optional("durationSeconds") as? Number)?.toLong(),
    audioUrl = v.getString("audioURL"),
    match = v.optional("match") as? String,
    itemGuid = v.optional("itemGuid") as? String,
    channelValueBlocks = opaque(v.optional("channelValueBlocks")),
)
private fun obj(v: LibraryTrack): JSONObject = JSONObject().apply {
    put("feedGuid", v.feedGuid)
    put("trackGuid", v.trackGuid)
    put("title", v.title)
    put("artist", v.artist)
    put("artistInputs", v.artistInputs?.let(::obj))
    put("releaseTitle", v.releaseTitle)
    put("typeWord", v.typeWord)
    put("releaseKind", v.releaseKind)
    put("trackCount", v.trackCount)
    put("source", parsed(v.source))
    put("medium", v.medium)
    put("podcastGuid", v.podcastGuid)
    put("valueBlocks", parsed(v.valueBlocks))
    put("releaseDate", v.releaseDate)
    put("artworkURL", v.artworkUrl)
    put("durationSeconds", v.durationSeconds)
    put("audioURL", v.audioUrl)
    put("match", v.match)
    put("itemGuid", v.itemGuid)
    put("channelValueBlocks", parsed(v.channelValueBlocks))
}
private fun libraryRelease(v: JSONObject) = LibraryRelease(
    feedGuid = v.getString("feedGuid"),
    title = v.getString("title"),
    artist = v.getString("artist"),
    artistInputs = (v.optional("artistInputs") as? JSONObject)?.let(::libraryArtistInputs),
    typeWord = v.getString("typeWord"),
    releaseKind = v.optional("releaseKind") as? String,
    trackCount = (v.optional("trackCount") as? Number)?.toLong(),
    source = opaque(v.optional("source")),
    medium = v.optional("medium") as? String,
    podcastGuid = v.optional("podcastGuid") as? String,
    valueBlocks = opaque(v.optional("valueBlocks")),
    releaseDate = (v.optional("releaseDate") as? Number)?.toLong(),
    artworkUrl = v.optional("artworkURL") as? String,
    tracks = v.getJSONArray("tracks").objects().map(::libraryTrack),
)
private fun obj(v: LibraryRelease): JSONObject = JSONObject().apply {
    put("feedGuid", v.feedGuid)
    put("title", v.title)
    put("artist", v.artist)
    put("artistInputs", v.artistInputs?.let(::obj))
    put("typeWord", v.typeWord)
    put("releaseKind", v.releaseKind)
    put("trackCount", v.trackCount)
    put("source", parsed(v.source))
    put("medium", v.medium)
    put("podcastGuid", v.podcastGuid)
    put("valueBlocks", parsed(v.valueBlocks))
    put("releaseDate", v.releaseDate)
    put("artworkURL", v.artworkUrl)
    put("tracks", JSONArray(v.tracks.map(::obj)))
}
private fun bytes(v: JSONObject, key: String, root: File): ByteArray? = when {
    v.has(key + "_fixture") -> File(root, "library/" + v.getString(key + "_fixture")).readBytes()
    v.has(key + "_text") -> (v.optional(key + "_text") as? String)?.toByteArray()
    v.has(key) -> v.get(key).toString().toByteArray()
    else -> null
}
private fun event(v: JSONObject, root: File): LibraryEvent = when (v.getString("type")) {
    "load" -> LibraryEvent.Load(bytes(v, "library", root), bytes(v, "follows", root))
    "add_release" -> LibraryEvent.AddRelease(libraryRelease(v.getJSONObject("release")))
    "add_track" -> LibraryEvent.AddTrack(libraryTrack(v.getJSONObject("track")))
    "remove_release" -> LibraryEvent.RemoveRelease(v.getString("feed_guid"))
    "remove_track" -> LibraryEvent.RemoveTrack(v.getString("track_guid"))
    "set_artist_inputs" -> LibraryEvent.SetArtistInputs(v.getString("feed_guid"), libraryArtistInputs(v.getJSONObject("inputs")))
    "follow" -> LibraryEvent.Follow(follow(v.getJSONObject("follow")))
    "unfollow" -> LibraryEvent.Unfollow(kind(v.getString("kind")), v.getString("key"))
    "closed" -> LibraryEvent.Closed
    "app_paused" -> LibraryEvent.AppPaused
    "app_resumed" -> LibraryEvent.AppResumed
    else -> error("Unknown Library event: $v")
}
private fun obj(e: LibraryEffect): JSONObject = when (e) {
    is LibraryEffect.SaveLibrary -> JSONObject().put("type", "save_library").put("json", JSONObject(String(e.json)))
    is LibraryEffect.SaveFollows -> JSONObject().put("type", "save_follows").put("json", JSONObject(String(e.json)))
}
private fun normalized(v: Any?): Any? = when (v) {
    is JSONObject -> v.keySet().associateWith { normalized(v.get(it)) }
    is JSONArray -> (0 until v.length()).map { normalized(v.get(it)) }
    is Number -> java.math.BigDecimal(v.toString()).stripTrailingZeros()
    JSONObject.NULL -> null
    else -> v
}
fun main(args: Array<String>) {
    val file = File(args[0])
    val cases = JSONObject(file.readText()).getJSONArray("cases").objects()
    for (c in cases) {
        LibraryModel().use { model ->
            for ((index, step) in c.getJSONArray("steps").objects().withIndex()) {
                val effects = JSONArray(model.update(event(step.getJSONObject("event"), file.parentFile)).map(::obj))
                val v = model.view()
                val actual = JSONObject().put("releases", JSONArray(v.releases.map(::obj)))
                    .put("singleTracks", JSONArray(v.singleTracks.map(::obj))).put("follows", JSONArray(v.follows.map(::obj)))
                    .put("allTracks", JSONArray(v.allTracks.map(::obj)))
                check(normalized(effects) == normalized(step.getJSONArray("effects"))) { "${c.getString("name")} step $index effects: $effects" }
                check(normalized(actual) == normalized(step.getJSONObject("view"))) { "${c.getString("name")} step $index view: $actual" }
                v.releases.forEach { check(model.containsFeed(it.feedGuid)) }
                v.allTracks.forEach { check(model.containsTrack(it.trackGuid)) }
                v.follows.forEach { check(model.isFollowed(it.kind, it.key)) }
                check(!model.containsFeed("absent-guid"))
                check(!model.containsTrack("absent-guid"))
                check(!model.isFollowed(FollowKind.CURATOR, "absent-guid"))
            }
        }
    }
    println("Library: ${cases.size} cases passed")
}

// Runs the shared Library cases through the Kotlin binding.
package musicindex.ffi.kotlin.library

import java.io.File
import musicindex.ffi.kotlin.api.rowLineJSON
import org.json.JSONArray
import org.json.JSONObject
import uniffi.musicindex_ffi.*


private fun candidateJson(candidate: MediaCandidate): JSONObject = JSONObject()
    .put("kind", when (candidate.kind) {
        MediaCandidateKind.DEFAULT_ALTERNATE -> "defaultAlternate"
        MediaCandidateKind.ENCLOSURE -> "enclosure"
        MediaCandidateKind.ALTERNATE -> "alternate"
    })
    .put("mimeType", candidate.mimeType ?: JSONObject.NULL)
    .put("sources", JSONArray(candidate.sources))

private fun candidatesJson(candidates: List<MediaCandidate>) = JSONArray(candidates.map(::candidateJson))

private fun readCandidates(value: JSONObject, url: String): List<MediaCandidate> {
    val candidates = value.optJSONArray("candidates")
    if (candidates == null || candidates.length() == 0) {
        return mediaCandidates(ItemMedia(MediaEnclosureInput(url, null), emptyList()), null)
    }
    return (0 until candidates.length()).map { index ->
        val candidate = candidates.getJSONObject(index)
        val kind = when (candidate.getString("kind")) {
            "defaultAlternate" -> MediaCandidateKind.DEFAULT_ALTERNATE
            "enclosure" -> MediaCandidateKind.ENCLOSURE
            "alternate" -> MediaCandidateKind.ALTERNATE
            else -> error("Unknown media candidate kind.")
        }
        val sources = candidate.getJSONArray("sources")
        MediaCandidate(kind, if (candidate.isNull("mimeType")) null else candidate.getString("mimeType"),
            (0 until sources.length()).map { sources.getString(it) },
            candidate.optString("title").takeUnless { candidate.isNull("title") },
            if (candidate.isNull("bitrate")) null else candidate.getLong("bitrate"),
            if (candidate.isNull("height")) null else candidate.getLong("height"),
            candidate.optString("lang").takeUnless { candidate.isNull("lang") },
            candidate.optString("codecs").takeUnless { candidate.isNull("codecs") },
            candidate.optString("rel").takeUnless { candidate.isNull("rel") })
    }
}

private fun JSONObject.optional(key: String): Any? = if (isNull(key)) null else get(key)
private fun JSONArray.objects() = (0 until length()).map { getJSONObject(it) }
private fun kind(value: String): FollowKind = when (value) {
    "artistName" -> FollowKind.ARTIST_NAME
    "artistPublisher" -> FollowKind.ARTIST_PUBLISHER
    "playlist" -> FollowKind.PLAYLIST
    "curator" -> FollowKind.CURATOR
    "release" -> FollowKind.RELEASE
    else -> error("Unknown follow kind: $value")
}
private fun kindText(value: FollowKind): String = when (value) {
    FollowKind.ARTIST_NAME -> "artistName"
    FollowKind.ARTIST_PUBLISHER -> "artistPublisher"
    FollowKind.PLAYLIST -> "playlist"
    FollowKind.CURATOR -> "curator"
    FollowKind.RELEASE -> "release"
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
    isExplicit = v.optBoolean("isExplicit"),
    group = if (v.optString("group") == "podcast") MediumGroup.PODCAST else MediumGroup.MUSIC,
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
    pubDate = (v.optional("pubDate") as? Number)?.toLong(),
    artworkUrl = v.optional("artworkURL") as? String,
    durationSeconds = (v.optional("durationSeconds") as? Number)?.toLong(),
    audioUrl = v.getString("audioURL"),
    candidates = readCandidates(v, v.getString("audioURL")), versions = emptyList(),
    match = v.optional("match") as? String,
    itemGuid = v.optional("itemGuid") as? String,
    channelValueBlocks = opaque(v.optional("channelValueBlocks")),
)
private fun obj(v: LibraryTrack): JSONObject = JSONObject().apply {
    if (v.group == MediumGroup.PODCAST) put("group", "podcast")
    if (v.isExplicit) put("isExplicit", true)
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
    put("pubDate", v.pubDate)
    put("artworkURL", v.artworkUrl)
    put("durationSeconds", v.durationSeconds)
    put("audioURL", v.audioUrl)
    put("candidates", candidatesJson(v.candidates))
    put("match", v.match)
    put("itemGuid", v.itemGuid)
    put("channelValueBlocks", parsed(v.channelValueBlocks))
}
private fun libraryRelease(v: JSONObject) = LibraryRelease(
    isExplicit = v.optBoolean("isExplicit"),
    group = if (v.optString("group") == "podcast") MediumGroup.PODCAST else MediumGroup.MUSIC,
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
    removedEpisodes = if (v.has("removedEpisodes")) v.strings("removedEpisodes") else emptyList(),
)
private fun obj(v: LibraryRelease): JSONObject = JSONObject().apply {
    if (v.group == MediumGroup.PODCAST) put("group", "podcast")
    if (v.isExplicit) put("isExplicit", true)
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
    if (v.removedEpisodes.isNotEmpty()) put("removedEpisodes", JSONArray(v.removedEpisodes))
}
private fun bytes(v: JSONObject, key: String, root: File): ByteArray? = when {
    v.has(key + "_fixture") -> File(root, "library/" + v.getString(key + "_fixture")).readBytes()
    v.has(key + "_text") -> (v.optional(key + "_text") as? String)?.toByteArray()
    v.has(key) -> v.get(key).toString().toByteArray()
    else -> null
}
private fun event(v: JSONObject, root: File): LibraryEvent = when (v.getString("type")) {
    "node_options" -> LibraryEvent.NodeOptions(nodeOptions(200u, v.getJSONObject("body").toString().toByteArray()))
    "read_artist_facts" -> LibraryEvent.ReadArtistFacts(v.getLong("now_ms").toULong(), v.getLong("unix_secs"), v.getBoolean("refresh"))
    "read_public_data" -> LibraryEvent.ReadPublicData(v.getLong("now_ms").toULong(), v.getLong("unix_secs"))
    "filter" -> LibraryEvent.Filter(v.optJSONObject("filter")?.let { value ->
        val fields = value.getJSONObject("fields")
        val search = fields.getJSONObject("search")
        val lists = fields.getJSONObject("lists")
        ListFilter(value.optBoolean("show_explicit"), value.getString("text"), FilterFields(
            search.keys().asSequence().associateWith { key ->
                search.getJSONArray(key).let { a -> (0 until a.length()).map { a.getString(it) } }
            },
            lists.keys().asSequence().associateWith { route ->
                val types = lists.getJSONObject(route)
                types.keys().asSequence().associateWith { key ->
                    types.getJSONArray(key).let { a -> (0 until a.length()).map { a.getString(it) } }
                }
            }))
    })
    "public_playlists_filter" -> LibraryEvent.PublicPlaylistsFilter(v.getBoolean("on"))
    "push_artists" -> LibraryEvent.PushArtists(v.getBoolean("on"), v.getLong("now_ms").toULong(), v.getLong("unix_secs"))
    "auto_download_podcasts" -> LibraryEvent.AutoDownloadPodcasts(v.getBoolean("on"), v.getLong("now_ms").toULong(), v.getLong("unix_secs"))
    "read_followed_feeds" -> LibraryEvent.ReadFollowedFeeds(v.getLong("now_ms").toULong(), v.getLong("unix_secs"), v.getBoolean("refresh"))
    "response" -> LibraryEvent.Response(v.getLong("request").toULong(), v.getInt("status").toUShort(), v.optional("retry_after") as? String, v.getJSONObject("body").toString().toByteArray(), v.getLong("now_ms").toULong())
    "network_failed" -> LibraryEvent.NetworkFailed(v.getLong("request").toULong())
    "clock" -> LibraryEvent.Clock(v.getLong("now_ms").toULong(), v.getLong("unix_secs"), v.optLong("day_start_secs"))
    "played" -> LibraryEvent.Played(v.getString("track_guid"), v.getLong("played_ms").toULong(), (v.optional("duration_ms") as? Number)?.toLong()?.toULong())
    "mark_heard" -> LibraryEvent.MarkHeard(v.getString("row_id"))
    "undo_mark_heard" -> LibraryEvent.UndoMarkHeard(v.getString("row_id"))
    "add" -> LibraryEvent.Add(addItems(v.getJSONObject("items")))
    "add_batch" -> LibraryEvent.AddBatch(v.getLong("undo").toULong(), v.getJSONArray("items").objects().map(::addItems))
    "undo_add_batch" -> LibraryEvent.UndoAddBatch(v.getLong("undo").toULong(), v.strings("later_downloads"))
    "load" -> LibraryEvent.Load(bytes(v, "library", root), bytes(v, "follows", root))
    "add_release" -> LibraryEvent.AddRelease(libraryRelease(v.getJSONObject("release")))
    "add_track" -> LibraryEvent.AddTrack(libraryTrack(v.getJSONObject("track")))
    "remove_release" -> LibraryEvent.RemoveRelease(v.getString("feed_guid"))
    "remove_track" -> LibraryEvent.RemoveTrack(v.getString("track_guid"))
    "restore_episodes" -> LibraryEvent.RestoreEpisodes(libraryRelease(v.getJSONObject("release")), v.strings("track_guids"))
    "private_fetch" -> privateFetch(v)
    "set_artist_inputs" -> LibraryEvent.SetArtistInputs(v.getString("feed_guid"), libraryArtistInputs(v.getJSONObject("inputs")))
    "follow" -> LibraryEvent.Follow(follow(v.getJSONObject("follow")))
    "unfollow" -> LibraryEvent.Unfollow(kind(v.getString("kind")), v.getString("key"))
    "sort" -> LibraryEvent.Sort(libraryList(v.getString("list")), sort(v.getString("sort")))
    "podcast_view" -> LibraryEvent.PodcastView(if (v.getString("view") == "episodes") PodcastView.EPISODES else PodcastView.SHOWS)
    "search" -> LibraryEvent.Search(v.getString("text"))
    "search_message" -> LibraryEvent.SearchMessage(v.getBoolean("shown"))
    "closed" -> LibraryEvent.Closed
    "app_paused" -> LibraryEvent.AppPaused
    "app_resumed" -> LibraryEvent.AppResumed
    else -> error("Unknown Library event: $v")
}
private fun privateFetch(v: JSONObject): LibraryEvent {
    val url = "https://example.org/private.xml"
    val now = v.getLong("now_ms").toULong()
    val releaseId = v.optional("release_id") as? String
    val step = if (releaseId != null) privateFeedAdd(url, now) else privateFeedRefresh(
        PrivateFeedSource(url, null, null, (v.optional("previous_fetch") as? Number)?.toDouble(), null), now)
    val outcome = when (step) {
        is PrivateFeedStep.Done -> step.outcome
        is PrivateFeedStep.Request -> privateFeedFinish(step.request, PrivateFeedResponse.Http(
            v.optInt("status", 200).toUShort(), null, null, v.optString("body").toByteArray()))
    }
    val ids = v.strings("track_ids")
    return if (releaseId != null) LibraryEvent.AddPrivateFeed(checkNotNull(outcome.feed), outcome.source, releaseId, ids)
        else LibraryEvent.ApplyPrivateFeed("private:show", outcome, v.strings("downloaded"), ids)
}

private fun showState(payload: JSONObject): JSONObject {
    val releases = payload.getJSONArray("releases").objects().map { release ->
        JSONObject().put("feed", release.getString("feedGuid"))
            .put("tracks", JSONArray(release.getJSONArray("tracks").objects().map { it.getString("trackGuid") }))
            .put("removed", release.optJSONArray("removedEpisodes") ?: JSONArray())
    }
    val singles = payload.getJSONArray("singleTracks").objects().map { it.getString("trackGuid") }
    return JSONObject().put("releases", JSONArray(releases)).put("singles", JSONArray(singles))
}
private fun removePushFeeds(stored: JSONObject) {
    stored.getJSONArray("follows").objects().forEach { it.remove("pushFeeds") }
}

private fun obj(e: LibraryEffect): JSONObject = when (e) {
    is LibraryEffect.Send -> JSONObject().put("type", "send").put("request", e.request.toLong()).put("url", e.url)
    is LibraryEffect.WakeAt -> JSONObject().put("type", "wake_at").put("at_ms", e.atMs.toLong())
    is LibraryEffect.SaveLibrary -> JSONObject().put("type", "save_library").put("json", JSONObject(String(e.json)))
    is LibraryEffect.SaveFollows -> JSONObject().put("type", "save_follows").put("json", JSONObject(String(e.json)))
    is LibraryEffect.Download -> JSONObject().put("type", "download").put("tracks", JSONArray(e.tracks.map { it.trackGuid }))
}
private fun normalized(v: Any?): Any? = when (v) {
    is JSONObject -> v.keySet().associateWith { normalized(v.get(it)) }
    is JSONArray -> (0 until v.length()).map { normalized(v.get(it)) }
    is Number -> java.math.BigDecimal(v.toString()).stripTrailingZeros()
    JSONObject.NULL -> null
    else -> v
}
private fun libraryList(s: String): LibraryList = when(s) {
    "Artists" -> LibraryList.ARTISTS; "Releases" -> LibraryList.RELEASES; "Tracks" -> LibraryList.TRACKS; "Playlists" -> LibraryList.PLAYLISTS; else -> error(s)
}
private fun sort(s: String): ListSort = when(s) {
    "Relevance" -> ListSort.RELEVANCE
    "Newest" -> ListSort.NEWEST; "Oldest" -> ListSort.OLDEST; "AToZ" -> ListSort.A_TO_Z; "ZToA" -> ListSort.Z_TO_A; "PageOrder" -> ListSort.PAGE_ORDER; "PageOrderReversed" -> ListSort.PAGE_ORDER_REVERSED; else -> error(s)
}
private fun sortText(s: ListSort): String = when(s) {
    ListSort.NEWEST -> "Newest"; ListSort.OLDEST -> "Oldest"; ListSort.A_TO_Z -> "AToZ"; ListSort.Z_TO_A -> "ZToA"
    ListSort.RELEVANCE -> "Relevance"
    ListSort.PAGE_ORDER -> "PageOrder"; ListSort.PAGE_ORDER_REVERSED -> "PageOrderReversed"
}
private fun obj(r: LibraryArtistRow): JSONObject = JSONObject().apply {
    put("is_explicit", r.isExplicit)
    put("id", r.id); put("title", r.title); put("artwork_url", r.artworkUrl ?: JSONObject.NULL)
    put("cover_image_urls", JSONArray(r.coverImageUrls))
    put("kind", when(r.kind) { LibraryArtistKind.STATED -> "Stated"; LibraryArtistKind.INFERRED -> "Inferred"; LibraryArtistKind.NAMES -> "Names"; LibraryArtistKind.OTHER -> "Other"; LibraryArtistKind.NO_ARTIST -> "NoArtist" })
    put("route", when(val route = r.route) {
        null -> JSONObject.NULL
        is LibraryArtistRoute.Name -> JSONObject().put("Name", JSONObject().put("key", route.key).put("name", route.name))
        is LibraryArtistRoute.Publisher -> JSONObject().put("Publisher", JSONObject().put("feed_guid", route.feedGuid).put("name", route.name))
    })
    put("sort_date", r.sortDate ?: JSONObject.NULL)
    put("feed_guids", JSONArray(r.feedGuids)); put("release_ids", JSONArray(r.releaseIds)); put("single_track_ids", JSONArray(r.singleTrackIds))
    put("link_state", r.linkState?.name?.lowercase() ?: JSONObject.NULL)
}
private fun obj(r: LibrarySearchRow): JSONObject = when(r) {
    is LibrarySearchRow.Release -> JSONObject().put("kind", "release").put("id", r.id).put("release", obj(r.release)).put("matched_track", r.matchedTrack ?: JSONObject.NULL)
    is LibrarySearchRow.Track -> JSONObject().put("kind", "track").put("id", r.id).put("track", obj(r.track))
}
private fun obj(v: LibraryListsView, expected: JSONObject): JSONObject = JSONObject().apply {
    fun addLines(key: String, lines: List<List<RowLine>>) {
        val actualRows = getJSONArray(key)
        val expectedRows = expected.getJSONArray(key)
        for ((index, rowLines) in lines.withIndex()) {
            if (expectedRows.optJSONObject(index)?.has("lines") == true) {
                actualRows.getJSONObject(index).put("lines", JSONArray(rowLines.map(::rowLineJSON)))
            }
        }
    }
    put("sorts", JSONArray(v.sorts.map(::sortText))); put("releases", JSONArray(v.releases.map(::obj)))
    put("public_rows", JSONArray(v.publicRows.map(::obj)))
    put("tracks", JSONArray(v.tracks.map(::obj))); put("artists", JSONArray(v.artists.map(::obj)))
    put("sections", JSONArray(v.sections.map { rows -> JSONArray(rows.map { JSONObject().put("letter", it.letter).put("ids", JSONArray(it.ids)) }) }))
    addLines("artists", v.artists.map { it.lines })
    addLines("public_rows", v.publicRows.map { it.lines })
    put("search", JSONArray(v.search.map(::obj)))
    put("needs_facts", v.needsFacts); put("missing_feed_guids", JSONArray(v.missingFeedGuids))
}
/** Gives the compact form of the ADR 0151 lists that `library-podcast-cases.json` compares. */
private fun podcasts(model: LibraryModel, v: LibraryView): JSONObject {
    val p = v.lists.podcasts
    val pages = JSONObject()
    p.shows.forEach { pages.put(it.feedGuid, JSONArray(model.showEpisodes(it.feedGuid).map { t -> t.trackGuid })) }
    return JSONObject().put("segments", JSONArray(v.lists.segments.map { it.name.lowercase() }))
        .put("music", JSONObject().put("releases", JSONArray(v.lists.releases.map { it.feedGuid }))
            .put("tracks", JSONArray(v.lists.tracks.map { it.trackGuid })).put("artists", JSONArray(v.lists.artists.map { it.title })))
        .put("views", JSONArray(p.views.map { it.name.lowercase() })).put("view", p.view.name.lowercase())
        .put("shows", JSONArray(p.shows.map {
            JSONObject().put("feed_guid", it.feedGuid).put("title", it.title).put("artist", it.artist)
                .put("artwork_url", it.artworkUrl ?: JSONObject.NULL).put("is_saved_show", it.isSavedShow).put("is_explicit", it.isExplicit).put("episode_count", it.episodeCount.toLong())
        }))
        .put("episodes", JSONArray(p.episodes.map { it.trackGuid })).put("shows_empty", p.showsEmpty)
        .put("episodes_empty", p.episodesEmpty).put("show_pages", pages)
}
private fun runNameCases(file: File) {
    for (c in JSONObject(file.readText()).getJSONArray("cases").objects()) {
        for (key in listOf("owner", "source")) check(c.getString(key).isNotEmpty())
        LibraryModel().use { model ->
            val library = c.getJSONObject("library").toString().toByteArray()
            model.update(LibraryEvent.Load(library, null))
            for (query in c.getJSONArray("queries").objects()) {
                val field = when (query.getString("field")) {
                    "artist" -> LibraryNameField.ARTIST
                    "release" -> LibraryNameField.RELEASE
                    else -> error("Unknown Library name field")
                }
                val prefix = query.getString("prefix")
                val actual = JSONArray(model.fieldNames(field, prefix).map {
                    JSONObject().put("id", it.id).put("name", it.name).put("is_explicit", it.isExplicit)
                })
                check(normalized(actual) == normalized(query.getJSONArray("expected"))) {
                    "${c.getString("name")}: $field $prefix, got $actual"
                }
            }
        }
    }
}

private fun runBatchCases(file: File) {
    val cases = JSONObject(file.readText()).getJSONArray("cases").objects()
    for (c in cases) {
        LibraryModel().use { model ->
            for (step in c.getJSONArray("steps").objects()) {
                val effects = model.update(event(step.getJSONObject("event"), file.parentFile))
                val view = model.view(language = "en")
                val actual = JSONObject()
                    .put("releases", JSONArray(view.releases.map { it.feedGuid }))
                    .put("release_titles", JSONArray(view.releases.map { it.title }))
                    .put("single_tracks", JSONArray(view.singleTracks.map { it.trackGuid }))
                    .put("single_track_titles", JSONArray(view.singleTracks.map { it.title }))
                    .put("single_track_audio_urls", JSONArray(view.singleTracks.map { it.audioUrl }))
                    .put("all_tracks", JSONArray(view.allTracks.map { it.trackGuid }))
                    .put("saves", effects.count { it is LibraryEffect.SaveLibrary })
                for (key in actual.keySet()) {
                    if (step.has(key)) check(normalized(actual.get(key)) == normalized(step.get(key))) { c.getString("name") }
                }
                step.optJSONObject("batch")?.let { batch ->
                    val undo = batch.getLong("undo").toULong()
                    check(model.batchCount(undo) == batch.getInt("count").toUInt()) { c.getString("name") }
                    check(model.batchKept(undo, batch.strings("later_downloads")) == batch.strings("kept")) { c.getString("name") }
                }
            }
        }
    }
    println("Kotlin binding: ${cases.size} Library batch cases pass.")
}

internal fun queueToolReasonKey(reason: QueueToolReason): String = when (reason) {
    QueueToolReason.LIBRARY_NOT_READ -> "library_not_read"
    QueueToolReason.NO_ALBUM_IN_LIBRARY -> "no_album_in_library"
    QueueToolReason.ALL_ALBUMS_IN_QUEUE -> "all_albums_in_queue"
    QueueToolReason.NO_CURRENT_ITEM -> "no_current_item"
    QueueToolReason.EPISODE -> "episode"
    QueueToolReason.ARTIST_RELEASES_IN_QUEUE -> "artist_releases_in_queue"
    QueueToolReason.ALBUM_IN_QUEUE -> "album_in_queue"
    QueueToolReason.NOTHING_TO_ADD -> "nothing_to_add"
    QueueToolReason.HISTORY_EMPTY -> "history_empty"
}

private fun runQueueMoreCases(fixture: JSONObject) {
    val releases = fixture.getJSONArray("releases").objects()
    fun library(saved: List<String>) = JSONObject()
        .put("releases", JSONArray(releases.filter { it.getString("feedGuid") in saved }))
        .put("singleTracks", JSONArray())
        .toString().encodeToByteArray()
    fun item(value: JSONObject) = QueueItem(
        value.optBoolean("isExplicit"), group(value), value.getString("id"), value.getString("feedGuid"), value.getString("trackGuid"),
        value.getString("title"), value.opt("artist") as? String, null, value.getString("audioURL"),
        emptyList(), emptyList(), null,
    )
    for (c in fixture.getJSONArray("cases").objects()) {
        val name = c.getString("name")
        LibraryModel().use { model ->
            if (c.optBoolean("load", true)) {
                model.update(LibraryEvent.Load(library(c.strings("saved")), null))
            }
            val show = c.optBoolean("show_explicit")
            model.update(LibraryEvent.Filter(ListFilter(show, "", FilterFields(emptyMap(), emptyMap()))))
            PlaybackQueue().use { queue ->
                queue.update(QueueEvent.ExplicitItems(show, false))
                queue.update(QueueEvent.StartContext(
                    c.getJSONArray("context").objects().map(::item), c.optInt("context_index").toUInt(), null, false, null,
                ))
                queue.update(QueueEvent.AddToQueue(c.getJSONArray("up_next").objects().map(::item), null))
                if (c.optBoolean("play_up_next")) {
                    queue.update(QueueEvent.PlayRow(QueueSection.UP_NEXT, 0u))
                }
                val expected = c.getJSONObject("expected")
                val (actual, artist) = when (val more = model.queueMore(queue, c.opt("album_title") as? String)) {
                    is QueueMore.Album -> more.album to more.artistRelease
                    is QueueMore.Artist -> null to more.release
                    is QueueMore.NotAvailable -> {
                        check(queueToolReasonKey(more.reason) == c.getString("reason")) { name }
                        null to null
                    }
                }
                check((actual == null && artist == null) == c.has("reason")) { name }
                val album = expected.optJSONObject("album")
                check((actual == null) == (album == null)) { name }
                if (actual != null && album != null) {
                    check(actual.feedGuid == album.getString("feed_guid")) { name }
                    check(actual.title == (album.opt("title") as? String)) { name }
                    check((actual.release != null) == album.getBoolean("in_library")) { name }
                    if (expected.has("album_tracks")) {
                        check(actual.release?.tracks?.map { it.trackGuid } == expected.strings("album_tracks")) { name }
                    }
                    val release = if (c.optBoolean("read_album")) {
                        LibraryModel().use { reader ->
                            reader.update(LibraryEvent.Load(library(listOf(actual.feedGuid)), null))
                            reader.view("en").releases.first()
                        }
                    } else {
                        actual.release
                    }
                    val tracks = release?.let { queueMoreTracks(it.tracks, queue) }.orEmpty()
                    check(tracks.map { it.trackGuid } == expected.strings("other_tracks")) { name }
                }
                check(artist?.feedGuid == (expected.opt("artist_release") as? String)) { name }
                if (expected.has("artist_tracks")) {
                    check(artist?.tracks?.map { it.trackGuid } == expected.strings("artist_tracks")) { name }
                }
            }
        }
    }
}

private fun runRandomAlbumCases(fixture: JSONObject) {
    val releases = fixture.getJSONArray("releases").objects()
    for (c in fixture.getJSONArray("cases").objects()) {
        val name = c.getString("name")
        val saved = c.strings("saved")
        val library = JSONObject()
            .put("releases", JSONArray(releases.filter { it.getString("feedGuid") in saved }))
            .put("singleTracks", JSONArray())
        LibraryModel().use { model ->
            if (c.optBoolean("load", true)) {
                model.update(LibraryEvent.Load(library.toString().encodeToByteArray(), null))
            }
            val show = c.optBoolean("show_explicit")
            model.update(LibraryEvent.Filter(ListFilter(show, "", FilterFields(emptyMap(), emptyMap()))))
            val eligible = c.strings("eligible").toSet()
            val queued = c.strings("queued")
            val found = (0 until 200).mapNotNull { seed ->
                when (val album = model.randomAlbum(queued, seed.toULong())) {
                    is RandomAlbum.Available -> {
                        val release = album.release
                        check(eligible.isNotEmpty()) { name }
                        if (seed == 0) {
                            check(release.feedGuid == c.getString("expected")) { name }
                            val stored = releases.first { it.getString("feedGuid") == release.feedGuid }
                            val tracks = if (c.has("expected_tracks")) c.strings("expected_tracks") else
                                stored.getJSONArray("tracks").objects()
                                    .filter { it.getString("audioURL").isNotEmpty() || (it.optJSONArray("candidates")?.length() ?: 0) > 0 }
                                    .map { it.getString("trackGuid") }
                            check(release.tracks.map { it.trackGuid } == tracks) { name }
                        }
                        release.feedGuid
                    }
                    is RandomAlbum.NotAvailable -> {
                        check(eligible.isEmpty() && c.isNull("expected")) { name }
                        check(queueToolReasonKey(album.reason) == c.getString("reason")) { name }
                        null
                    }
                }
            }.toSet()
            check(found == eligible) { name }
        }
    }
}

private fun liveTabRow(row: JSONObject, fields: JSONObject, group: MediumGroup): LiveTabRow {
    val section = when (row.getString("section")) {
        "live_now" -> LiveTabSection.LIVE_NOW
        "starting_soon" -> LiveTabSection.STARTING_SOON
        "recently_live" -> LiveTabSection.RECENTLY_LIVE
        else -> error("Unknown Live tab section.")
    }
    val id = row.getString("id")
    val url = fields.getString("stream_url")
    return LiveTabRow(
        isExplicit = true, group = group, status = if (section == LiveTabSection.LIVE_NOW) "live" else "pending",
        added = true, id = id, section = section, feedGuid = row.getString("feed_guid"), title = "Title of $id",
        feedTitle = fields.getString("feed_title"), imageUrl = fields.getString("image_url"),
        scheduledStart = fields.getLong("scheduled_start"), scheduledEnd = fields.getLong("scheduled_end"),
        streamUrl = url, candidates = readCandidates(fields.getJSONObject("media"), url),
        versions = readCandidates(fields.getJSONObject("alternate_media"), url),
        liveValues = listOf(LiveValueTag(fields.getString("live_value_uri"), fields.getString("live_value_protocol"))),
        showsLiveDot = section == LiveTabSection.LIVE_NOW, canPlay = section != LiveTabSection.STARTING_SOON,
    )
}

private fun runLiveRowCases(root: File) {
    val fixture = JSONObject(File(root, "library/live-row-cases.json").readText())
    val fields = fixture.getJSONObject("row_fields")
    fun rows(key: String, group: MediumGroup = MediumGroup.PODCAST) =
        fixture.getJSONArray(key).objects().map { liveTabRow(it, fields, group) }

    val baseUrl = "https://node.example"
    val emptyTab = LiveTabList(baseUrl).use { it.view("en") }
    val tab = emptyTab.copy(
        liveNow = rows("live_now"), startingSoon = rows("starting_soon"), recentlyLive = rows("recently_live"),
        music = emptyTab.music.copy(liveNow = rows("music", MediumGroup.MUSIC)),
        podcasts = emptyTab.podcasts.copy(liveNow = rows("podcasts")),
    )
    val candidates = tab.liveNow + tab.startingSoon
    LibraryModel.withBaseUrl(baseUrl).use { model ->
        for (c in fixture.getJSONArray("cases").objects()) {
            for (input in c.optJSONArray("events")?.objects().orEmpty()) {
                model.update(event(input, root))
            }
            val result = model.liveRows(follow(c.getJSONObject("follow")), tab)
            val expected = c.strings("expected").map { id -> candidates.first { it.id == id } }
            check(result == expected) { c.getString("name") }
        }
    }
}

private fun removeDownload(guid: String) {
    DownloadModel().use { downloads ->
        downloads.update(DownloadEvent.Launch(null, null, listOf(guid), listOf(guid)))
        check(downloads.hasDownload(guid))
        val effects = downloads.update(DownloadEvent.CancelAndDelete(listOf(guid), 0uL))
        check(DownloadEffect.DeleteFiles(listOf(guid)) in effects)
        check(!downloads.hasDownload(guid))
    }
}

fun main(args: Array<String>) {
    LibraryModel().use { model ->
        val revision = model.viewRevision()
        model.update(LibraryEvent.Sort(LibraryList.RELEASES, ListSort.NEWEST))
        check(model.viewRevision() == revision)
        model.update(LibraryEvent.Sort(LibraryList.RELEASES, ListSort.OLDEST))
        check(model.viewRevision() != revision)
    }
    check(libraryListSorts(LibraryList.ARTISTS).map(::sortText) == listOf("AToZ", "ZToA", "Newest", "Oldest"))
    for (list in listOf(LibraryList.RELEASES, LibraryList.TRACKS)) check(libraryListSorts(list).map(::sortText) == listOf("Newest", "Oldest", "AToZ", "ZToA"))
    val file = File(args[0])
    runNameCases(File(file.parentFile, "library-name-cases.json"))
    runLiveRowCases(file.parentFile)
    runBatchCases(File(file.parentFile, "library-batch-cases.json"))
    val listFixture = JSONObject(File(file.parentFile, "library-list-cases.json").readText())
    runRandomAlbumCases(listFixture.getJSONObject("random_album"))
    runQueueMoreCases(listFixture.getJSONObject("queue_more"))
    val cases = JSONObject(file.readText()).getJSONArray("cases").objects() +
        listFixture.getJSONArray("cases").objects() +
        JSONObject(File(file.parentFile, "library-read-add-cases.json").readText()).getJSONArray("cases").objects() +
        JSONObject(File(file.parentFile, "library-public-cases.json").readText()).getJSONArray("cases").objects() +
        JSONObject(File(file.parentFile, "library-podcast-cases.json").readText()).getJSONArray("cases").objects() +
        JSONObject(File(file.parentFile, "saved-show-cases.json").readText()).getJSONArray("cases").objects()
    for (c in cases) {
        LibraryModel.withBaseUrl("https://node.example").use { model ->
            var previous: LibraryView? = null
            for ((index, step) in c.getJSONArray("steps").objects().withIndex()) {
                (step.optional("remove_download") as? String)?.let(::removeDownload)
                val expected = step.optJSONObject("view") ?: JSONObject()
                val effects = JSONArray(model.update(event(step.getJSONObject("event"), file.parentFile)).map { effect ->
                    obj(effect).also {
                        if (step.optBoolean("show_state") && effect is LibraryEffect.SaveLibrary) {
                            it.put("json", showState(it.getJSONObject("json")))
                        }
                        if (!expected.has("artist_push_feeds") && effect is LibraryEffect.SaveFollows) {
                            removePushFeeds(it.getJSONObject("json"))
                        }
                    }
                })
                check(normalized(effects) == normalized(step.getJSONArray("effects"))) { "${c.getString("name")} step $index effects: $effects" }
                val v = model.view(language = "en")
                if (step.has("new_count")) check(v.lists.new.count.toLong() == step.getLong("new_count")) { c.getString("name") }
                if (!step.has("view")) continue
                step.optJSONArray("public_marks")?.let { marks ->
                    check(!v.explicitUnknown)
                    check(normalized(JSONArray(v.lists.publicRows.map { listOf(it.id, it.isExplicit) })) == normalized(marks))
                }
                if (step.optBoolean("keep_saved")) {
                    val before = checkNotNull(previous)
                    check(before.releases == v.releases && before.singleTracks == v.singleTracks && before.follows == v.follows)
                    check(before.followedFeeds == v.followedFeeds && before.lists.new == v.lists.new)
                    check(before.lists.publicRows.filter { it.isFollowed } == v.lists.publicRows.filter { it.isFollowed })
                }
                previous = v
                val actual = JSONObject().put("releases", JSONArray(v.releases.map(::obj)))
                    .put("singleTracks", JSONArray(v.singleTracks.map(::obj))).put("follows", JSONArray(v.follows.map(::obj)))
                    .put("allTracks", JSONArray(v.allTracks.map(::obj)))
                if (step.getJSONObject("view").has("followed_feeds_by_follow")) {
                    actual.put("followed_feeds_by_follow", JSONArray(v.followedFeedsByFollow.map { JSONObject().put("kind", kindText(it.kind)).put("key", it.key).put("feed_guids", JSONArray(it.feedGuids)) }))
                }
                if (expected.has("artist_push_feeds")) {
                    actual.put("artist_push_feeds", JSONArray(v.artistPushFeeds.map {
                        JSONObject().put("feed_guid", it.feedGuid).put("explicit", it.explicit ?: JSONObject.NULL)
                            .put("group", if (it.group == MediumGroup.PODCAST) "podcast" else "music")
                    }))
                }
                if (expected.has("artist_push_feeds_known")) {
                    actual.put("artist_push_feeds_known", v.artistPushFeedsKnown)
                }
                if (step.getJSONObject("view").has("followed_feeds")) {
                    actual.put("followed_feeds", JSONArray(v.followedFeeds)).put("followed_feeds_state", state(v.followedFeedsState))
                        .put("followed_feeds_read_at", v.followedFeedsReadAt ?: JSONObject.NULL).put("followed_feeds_is_due", v.followedFeedsIsDue)
                }
                if (step.getJSONObject("view").has("has_artist_facts")) {
                    actual.put("has_artist_facts", v.hasArtistFacts).put("artist_facts_read_at", v.artistFactsReadAt ?: JSONObject.NULL)
                        .put("artist_facts_state", state(v.artistFactsState)).put("has_public_data", v.hasPublicData)
                        .put("public_filter", filterState(v.publicFilter))
                }
                expected.optJSONObject("lists")?.let { actual.put("lists", obj(v.lists, it)) }
                expected.optJSONObject("podcasts")?.let { expectedPodcasts ->
                    val actualPodcasts = podcasts(model, v)
                    expectedPodcasts.optJSONObject("oldest_episode_order")?.let { shows ->
                        val selections = readListSelections("""{"Episodes":{"sort":"Oldest"}}""".toByteArray(), ListLayout.ROWS)
                        val orders = JSONObject()
                        shows.keys().forEach { guid ->
                            val arrangement = libraryEpisodesList(model.showEpisodes(guid), selections, "en")
                            orders.put(guid, JSONArray(arrangement.order.map { it.toLong() }))
                        }
                        actualPodcasts.put("oldest_episode_order", orders)
                    }
                    actual.put("podcasts", actualPodcasts)
                }
                expected.optJSONObject("lists")?.getJSONArray("artists")?.objects()?.forEach { row ->
                    if (!row.has("cover_image_urls")) row.put("cover_image_urls", JSONArray())
                }
                check(normalized(actual) == normalized(expected)) { "${c.getString("name")} step $index view: $actual" }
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
    runAdds(JSONObject(File(file.parentFile, "library-read-add-cases.json").readText()).getJSONArray("add_cases").objects())
    runNewCases(File(file.parentFile, "new-items-cases.json"))
}

private fun state(s: ListState): JSONObject = when(s) {
    ListState.Idle -> JSONObject().put("type", "idle")
    ListState.Loading -> JSONObject().put("type", "loading")
    is ListState.Paused -> JSONObject().put("type", "paused").put("until_ms", s.untilMs.toLong())
    is ListState.Failed -> JSONObject().put("type", "failed").put("text", s.text).put("failure", s.failure.name.lowercase())
}
private fun addItems(v: JSONObject): LibraryAddItems = if (v.getString("type") == "release")
    LibraryAddItems.Release(libraryRelease(v.getJSONObject("release"))) else LibraryAddItems.Tracks(v.getJSONArray("tracks").objects().map(::libraryTrack))
private fun obj(v: LibraryAddItems): JSONObject = when(v) {
    is LibraryAddItems.Release -> JSONObject().put("type", "release").put("release", obj(v.release))
    is LibraryAddItems.Tracks -> JSONObject().put("type", "tracks").put("tracks", JSONArray(v.tracks.map(::obj)))
}
private fun group(v: JSONObject) = if (v.optString("group") == "podcast") MediumGroup.PODCAST else MediumGroup.MUSIC
private fun pageOpen(script: JSONObject): FeedPageEvent =
    FeedPageEvent.Open(FeedPageKind.RELEASE, script.getString("feed_guid"), script.optional("track_guid") as? String, group(script))
private fun page(script: JSONObject): FeedPageView = FeedPage("https://node.example").use { page ->
    var effects = page.update(pageOpen(script))
    for (response in script.getJSONArray("responses").objects()) {
        val request = effects.single() as ListEffect.Send
        check(request.body == null)
        if (response.has("url")) check(request.url == response.getString("url"))
        val body = response.optJSONObject("body") ?: response
        effects = page.update(FeedPageEvent.Response(request.request, response.optInt("status", 200).toUShort(), null, body.toString().toByteArray(), 0u, 0L))
    }
    val view = page.view(language = "en")
    if (script.has("end_state")) {
        val actual = when (view.state) {
            is ListState.Loading -> "loading"
            is ListState.Paused -> "paused"
            else -> "ended"
        }
        check(actual == script.getString("end_state")) { "Add page state: $actual" }
    } else check(effects.isEmpty())
    if (script.optBoolean("replace_state_with_idle")) view.copy(state = ListState.Idle) else view
}
private fun queueItem(v: JSONObject) = FeedPageItem(v.optBoolean("is_explicit"), group(v), v.getString("feed_guid"), v.getString("track_guid"), v.getString("title"), v.optional("artist") as? String,
    v.optional("image_url") as? String, v.getString("audio_url"), readCandidates(v, v.getString("audio_url")), emptyList(), (v.optional("duration_secs") as? Number)?.toLong(),
    (v.optional("pub_date") as? Number)?.toLong())
private fun runAdds(cases: List<JSONObject>) {
    for (c in cases) {
        val scripts = c.getJSONArray("pages").objects()
        val pages = scripts.filterNot { it.optBoolean("omit_page") }.map(::page)
        val opens = scripts.map(::pageOpen)
        val fromTarget = c.optBoolean("pages_from_target")
        val v = c.getJSONObject("target")
        try {
            if (v.getString("type") == "batch") {
                val items = c.getJSONArray("queue").objects().map {
                    LibraryBatchItem(queueItem(it), it.optJSONObject("kept")?.let(::libraryTrack))
                }
                if (fromTarget) check(libraryBatchPageOpens(items) == opens) {
                    "The page opens differ for ${c.getString("name")}."
                }
                val result = libraryBatchTracks(items, pages)
                val actual = JSONObject().put("type", "batch")
                    .put("tracks", JSONArray(result.tracks.map(::obj)))
                    .put("unused", JSONArray(result.unused.map { it.trackGuid }))
                check(normalized(actual) == normalized(c.getJSONObject("expected"))) {
                    "The batch result differs for ${c.getString("name")}.\n$actual"
                }
                continue
            }
            val result = if (v.getString("type") == "queue") {
                val items = c.getJSONArray("queue").objects().map(::queueItem)
                if (fromTarget) check(libraryAddTrackPageOpens(items) == opens) { "Add opens: $c" }
                LibraryAddItems.Tracks(libraryAddTracks(items, pages))
            } else {
                val target = when(v.getString("type")) {
                    "release" -> LibraryAddTarget.Release(libraryRelease(v.getJSONObject("release")))
                    "tracks" -> LibraryAddTarget.Tracks(v.getJSONArray("tracks").objects().map(::libraryTrack))
                    "release_feed" -> LibraryAddTarget.ReleaseFeed(v.getString("feed_guid"), group(v))
                    "track" -> LibraryAddTarget.Track(v.getString("feed_guid"), v.getString("track_guid"), group(v))
                    else -> error("Unknown add target")
                }
                if (fromTarget) check(listOfNotNull(libraryAddPageOpen(target)) == opens) { "Add open: $c" }
                libraryAddItems(target, pages.firstOrNull())
            }
            check(!c.has("error"))
            check(normalized(obj(result)) == normalized(c.getJSONObject("expected"))) { "Add case: $c, result: ${obj(result)}" }
        } catch (error: LibraryAddException) {
            val name = when(error) {
                is LibraryAddException.HiddenTracks -> "hidden_tracks"
                is LibraryAddException.UnplayableRelease -> "unplayable_release"
                is LibraryAddException.UnresolvedTrack -> "unresolved_track"
                else -> throw error
            }
            check(name == c.getString("error")) { "Add error: $c" }
        }
    }
    println("Library add: ${cases.size} cases passed")
}

private fun obj(v: LibraryCuratorData): JSONObject = JSONObject().apply {
    put("roles", JSONArray(v.roles)); put("feed_guid", v.feedGuid); put("title", v.title)
    put("role", v.role ?: JSONObject.NULL)
}
private fun obj(v: LibraryFollowRow): JSONObject = JSONObject().apply {
    put("id", v.id); put("follow", obj(v.follow)); put("title", v.title); put("sort_name", v.sortName)
    put("sort_date", v.sortDate ?: JSONObject.NULL); put("curator", v.curator?.let(::obj) ?: JSONObject.NULL)
    put("note", v.note ?: JSONObject.NULL); put("artwork_url", v.artworkUrl ?: JSONObject.NULL); put("is_followed", v.isFollowed)
    put("route", JSONObject().put("kind", kindText(v.route.kind)).put("key", v.route.key).put("name", v.route.name))
}
private fun filterState(v: FilterState): JSONObject = when(v) {
    FilterState.Off -> JSONObject().put("type", "off")
    FilterState.Full -> JSONObject().put("type", "full")
    is FilterState.Partial -> JSONObject().put("type", "partial").put("missing", JSONArray(v.missing)).put("note", v.note)
    FilterState.NoRow -> JSONObject().put("type", "no_row")
    is FilterState.TooManyExclusions -> JSONObject().put("type", "too_many_exclusions").put("note", v.note)
}

private fun newRow(row: NewRow): JSONObject {
    val open = row.pageOpen as FeedPageEvent.Open
    return JSONObject().put("id", row.id).put("kind", row.kind.name.lowercase())
        .put("title", row.title).put("image_url", row.imageUrl ?: JSONObject.NULL)
        .put("lines", JSONArray(row.lines.map(::rowLineJSON)))
        .put("new_count", row.newCount.toLong()).put("found_at", row.foundAt)
        .put("is_explicit", row.isExplicit)
        .put("accessibility_label", row.accessibilityLabel)
        .put("menu", JSONArray(row.menu.map { it.action.name.lowercase() }))
        .put("page_open", JSONObject().put("kind", open.kind.name.lowercase()).put("feed_guid", open.feedGuid)
            .put("track_guid", open.trackGuid ?: JSONObject.NULL).put("group", open.group.name.lowercase()))
}

private fun checkNew(model: LibraryModel, expected: JSONObject, name: String) {
    val v = model.view(language = "en").lists.new
    val actual = JSONObject().put("count", v.count.toLong()).put("badge_label", v.badgeLabel ?: JSONObject.NULL)
        .put("new_track_guids", JSONArray(v.newTrackGuids))
        .put("sections", JSONArray(v.sections.map {
            JSONObject().put("heading", it.heading.name.lowercase()).put("heading_text", it.headingText)
                .put("rows", JSONArray(it.rows.map(::newRow)))
        }))
    check(normalized(actual) == normalized(expected)) { "$name: $actual" }
    v.newTrackGuids.forEach { check(model.isNewTrack(it)) { "$name: $it" } }
    check(!model.isNewTrack("absent-guid")) { name }
}

private fun JSONObject.strings(key: String): List<String> {
    val array = optJSONArray(key) ?: return emptyList()
    return (0 until array.length()).map(array::getString)
}

private fun runNewCases(file: File) {
    val cases = JSONObject(file.readText()).getJSONArray("cases").objects()
    for (c in cases) {
        val name = c.getString("name")
        LibraryModel.withBaseUrl("https://node.example").use { model ->
            val initial = c.optJSONObject("follows")
            var stored = initial ?: JSONObject().put("follows", JSONArray())
            var storedWithoutPush = normalized(JSONObject(stored.toString()).also(::removePushFeeds))
            val library = c.optJSONObject("library")?.toString()?.toByteArray()
            if (library != null || initial != null) {
                val loaded = model.update(LibraryEvent.Load(library, initial?.toString()?.toByteArray()))
                check(loaded.isEmpty()) { name }
            }
            val requests = mutableMapOf<String, ULong>()
            val removed = mutableMapOf<String, LibraryRelease>()
            var saves = 0
            var librarySaves = 0
            for ((index, step) in c.getJSONArray("steps").objects().withIndex()) {
                val e = when (step.getString("type")) {
                    "check_first_segment" -> {
                        val actual = model.firstSegment()?.name?.lowercase()
                        check(actual == step.optional("segment")) { "$name step $index" }
                        continue
                    }
                    "explicit_setting" -> LibraryEvent.Filter(ListFilter(step.getBoolean("show_explicit"), "",
                        FilterFields(emptyMap(), mapOf("feeds/by-name" to mapOf("feed" to listOf("not_explicit"))))))
                    "read" -> LibraryEvent.ReadFollowedFeeds(step.getLong("now_ms").toULong(),
                        step.getLong("unix_secs"), step.optBoolean("refresh"))
                    "response" -> {
                        val url = step.getString("url")
                        val request = requests.remove(url) ?: error("$name step $index has no request for $url.")
                        LibraryEvent.Response(request, step.getInt("status").toUShort(), step.optional("retry_after") as? String,
                            step.get("body").toString().toByteArray(), step.getLong("now_ms").toULong())
                    }
                    "check" -> {
                        checkNew(model, step.getJSONObject("new"), name)
                        continue
                    }
                    "check_saves" -> {
                        check(saves == step.getInt("saves")) { "$name step $index" }
                        continue
                    }
                    "remove_release" -> {
                        val guid = step.getString("feed_guid")
                        removed[guid] = model.view(language = "en").releases.first { it.feedGuid == guid }
                        LibraryEvent.RemoveRelease(guid)
                    }
                    "add_release" -> LibraryEvent.AddRelease(removed.remove(step.getString("feed_guid"))!!)
                    else -> event(step, file.parentFile)
                }
                for (effect in model.update(e)) {
                    when (effect) {
                        is LibraryEffect.Send -> check(requests.put(effect.url, effect.request) == null) { name }
                        is LibraryEffect.SaveLibrary -> librarySaves += 1
                        is LibraryEffect.SaveFollows -> {
                            val next = JSONObject(String(effect.json))
                            val nextWithoutPush = normalized(JSONObject(next.toString()).also(::removePushFeeds))
                            if (normalized(stored) == normalized(next) || storedWithoutPush != nextWithoutPush) {
                                saves += 1
                            }
                            stored = next
                            storedWithoutPush = nextWithoutPush
                        }
                        is LibraryEffect.WakeAt -> Unit
                        is LibraryEffect.Download -> error("Unexpected download")
                    }
                }
            }
            check(requests.isEmpty()) { "$name: $requests" }
            check(saves == c.getInt("saves") && librarySaves == c.optInt("library_saves")) { name }
            c.optJSONObject("expect")?.let {
                check(storedWithoutPush == normalized(it)) { "$name: $stored" }
            }
            val v = model.view(language = "en")
            check(v.lists.segments.first() == LibrarySegment.NEW) { name }
            check(v.releases.map { it.feedGuid } == c.strings("library_releases")) { name }
            check(v.allTracks.map { it.trackGuid } == c.strings("library_tracks")) { name }
            c.optJSONObject("new")?.let { checkNew(model, it, name) }
            if (c.has("followed_feeds")) check(v.followedFeeds == c.strings("followed_feeds")) { name }
        }
    }
    println("Library New: ${cases.size} cases passed")
}

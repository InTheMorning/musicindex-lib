// Runs each player case through the Kotlin binding (musicindex ADR 0117 R-CORE-5).
package musicindex.ffi.kotlin.player

import java.io.File
import musicindex.ffi.kotlin.menus.listMenuJSON
import musicindex.ffi.kotlin.library.queueToolReasonKey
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

private fun obj(vararg pairs: Pair<String, Any?>) = JSONObject().apply {
    pairs.forEach { (key, value) -> put(key, value ?: JSONObject.NULL) }
}
private fun JSONArray.objects() = (0 until length()).map { getJSONObject(it) }
private fun JSONObject.optionalString(key: String) = if (isNull(key)) null else getString(key)
private fun JSONObject.optionalLong(key: String) = if (isNull(key)) null else getLong(key)
private fun JSONObject.optionalDouble(key: String) = if (isNull(key)) null else getDouble(key)
private fun json(value: Any?): Any? = when (value) {
    is JSONObject -> value.keySet().associateWith { json(value.get(it)) }
    is JSONArray -> (0 until value.length()).map { json(value.get(it)) }
    is Collection<*> -> value.map { json(it) }
    is Number -> java.math.BigDecimal(value.toString()).stripTrailingZeros()
    JSONObject.NULL -> null
    else -> value
}
private fun check(actual: Any?, expected: Any?, label: String) {
    check(json(actual) == json(expected)) { "$label: actual $actual, expected $expected" }
}
private fun item(v: JSONObject) = QueueItem(
    v.optBoolean("isExplicit"),
    if (v.optString("group") == "podcast") MediumGroup.PODCAST else MediumGroup.MUSIC, v.getString("id"), v.getString("feedGuid"), v.getString("trackGuid"), v.getString("title"),
    v.optionalString("artist"), v.optionalString("imageURL"), v.getString("audioURL"), readCandidates(v, v.getString("audioURL")), emptyList(), v.optionalDouble("durationSeconds"),
)
private fun itemJson(v: QueueItem) = obj(
    "id" to v.id, "feedGuid" to v.feedGuid, "trackGuid" to v.trackGuid, "title" to v.title, "audioURL" to v.audioUrl, "candidates" to candidatesJson(v.candidates),
).apply {
    v.artist?.let { put("artist", it) }
    v.imageUrl?.let { put("imageURL", it) }
    v.durationSeconds?.let { put("durationSeconds", it) }
    if (v.isExplicit) put("isExplicit", true)
    if (v.group == MediumGroup.PODCAST) put("group", "podcast")
}
private fun indexed(v: JSONObject) = IndexedQueueItem(v.getInt("index").toUInt(), item(v.getJSONObject("item")))
private fun indexedJson(v: IndexedQueueItem) = obj("index" to v.index.toLong(), "item" to itemJson(v.item))
private fun action(v: String) = when (v) {
    "stop" -> QueueEndAction.STOP
    "playStation" -> QueueEndAction.PLAY_STATION
    "repeatContext" -> QueueEndAction.REPEAT_CONTEXT
    else -> error(v)
}
private fun origin(v: QueueOrigin) = when (v) { QueueOrigin.CONTEXT -> "context"; QueueOrigin.UP_NEXT -> "upNext"; QueueOrigin.HISTORY -> "history" }
private fun indices(v: JSONArray) = (0 until v.length()).map { v.getInt(it).toUInt() }
private fun queueSelectedRow(value: JSONObject): QueueSelectedRow {
    val input = value.getJSONObject("state")
    val state = when (input.getString("type")) {
        "not_in_library" -> LibraryItemState.NotInLibrary
        "in_library" -> LibraryItemState.InLibrary
        "queued" -> LibraryItemState.Queued
        "downloading" -> LibraryItemState.Downloading(input.getDouble("fraction"))
        "partly" -> LibraryItemState.Partly(input.getLong("downloaded").toUInt(), input.getLong("of").toUInt())
        "downloaded" -> LibraryItemState.Downloaded
        "failed" -> LibraryItemState.Failed
        else -> error("Unknown Library item state.")
    }
    return QueueSelectedRow(value.getString("id"), state)
}
private fun queueRowJson(row: QueueRow) = obj(
    "id" to row.id, "section" to row.section.name.lowercase(), "index" to row.index.toLong(), "item_id" to row.item.id,
).apply { row.playBlock?.let { put("play_block", it.name.lowercase()) } }
private fun queueBatchItemJson(item: QueueBatchItem) = obj(
    "action" to item.action.name.lowercase(), "label" to item.label, "active" to item.active,
)
private fun queueSelectionJson(value: QueueSelection) = obj(
    "rows" to value.rows, "count_text" to value.countText, "remove" to queueBatchItemJson(value.remove),
    "actions" to value.actions.map(::queueBatchItemJson), "actions_active" to value.actionsActive,
)
private fun readTarget(value: JSONObject): SearchListRowTarget = when (value.getString("type")) {
    "release" -> SearchListRowTarget.Release(value.getString("feed_guid"), value.getString("title"))
    "track" -> SearchListRowTarget.Track(value.getString("feed_guid"), value.getString("track_guid"), value.getString("title"))
    "playlist" -> SearchListRowTarget.Playlist(value.getString("feed_guid"), value.getString("title"))
    "curator" -> SearchListRowTarget.Curator(value.getString("feed_guid"), value.getString("name"))
    "artist_publisher" -> SearchListRowTarget.ArtistPublisher(value.getString("feed_guid"), value.getString("name"))
    "show" -> SearchListRowTarget.Show(value.getString("feed_guid"), value.getString("title"))
    "episode" -> SearchListRowTarget.Episode(value.getString("feed_guid"), value.getString("track_guid"), value.getString("title"))
    "artist_name" -> SearchListRowTarget.ArtistName(value.getString("artist_key"), value.getString("name"))
    "search" -> SearchListRowTarget.Search(value.getString("query"))
    else -> error("Unknown row target.")
}
private fun targetJson(target: SearchListRowTarget): JSONObject = when (target) {
    is SearchListRowTarget.Release -> obj("type" to "release", "feed_guid" to target.feedGuid, "title" to target.title)
    is SearchListRowTarget.Track -> obj("type" to "track", "feed_guid" to target.feedGuid, "track_guid" to target.trackGuid, "title" to target.title)
    is SearchListRowTarget.Playlist -> obj("type" to "playlist", "feed_guid" to target.feedGuid, "title" to target.title)
    is SearchListRowTarget.Curator -> obj("type" to "curator", "feed_guid" to target.feedGuid, "name" to target.name)
    is SearchListRowTarget.ArtistPublisher -> obj("type" to "artist_publisher", "feed_guid" to target.feedGuid, "name" to target.name)
    is SearchListRowTarget.Show -> obj("type" to "show", "feed_guid" to target.feedGuid, "title" to target.title)
    is SearchListRowTarget.Episode -> obj("type" to "episode", "feed_guid" to target.feedGuid, "track_guid" to target.trackGuid, "title" to target.title)
    is SearchListRowTarget.ArtistName -> obj("type" to "artist_name", "artist_key" to target.artistKey, "name" to target.name)
    is SearchListRowTarget.Search -> obj("type" to "search", "query" to target.query)
}
private fun readPage(value: JSONObject): QueuePage = when (value.getString("type")) {
    "target" -> QueuePage.Target(readTarget(value.getJSONObject("target")))
    "app" -> QueuePage.App(value.getString("value"))
    else -> error("Unknown queue page.")
}
private fun pageJson(page: QueuePage): JSONObject = when (page) {
    is QueuePage.Target -> obj("type" to "target", "target" to targetJson(page.target))
    is QueuePage.App -> obj("type" to "app", "value" to page.value)
}
private fun readStation(value: JSONObject): StationKind = when (value.getString("type")) {
    "feed" -> StationKind.Feed(MediumGroup.valueOf(value.getString("group").uppercase()), value.getString("feed_guid"))
    "typed" -> StationKind.Typed
    else -> error("Unknown station type.")
}
private fun queueEvent(v: JSONObject): QueueEvent = when (v.getString("type")) {
    "explicit_items" -> QueueEvent.ExplicitItems(v.getBoolean("show"), v.getBoolean("playing"))
    "start_context" -> {
        val items = v.getJSONArray("items").objects().map(::item)
        val index = v.getInt("index").toUInt()
        val title = v.optionalString("title")
        val clear = v.optBoolean("clear_up_next", false)
        val page = v.optJSONObject("page")?.let(::readPage)
        if (page == null) QueueEvent.StartContext(items, index, title, clear)
        else QueueEvent.StartContext(items, index, title, clear, page)
    }
    "play_next" -> {
        val items = v.getJSONArray("items").objects().map(::item)
        val state = v.optJSONObject("start_if_idle")?.let(::playbackState)
        if (state == null) QueueEvent.PlayNext(items) else QueueEvent.PlayNext(items, state)
    }
    "add_to_queue" -> {
        val items = v.getJSONArray("items").objects().map(::item)
        val state = v.optJSONObject("start_if_idle")?.let(::playbackState)
        if (state == null) QueueEvent.AddToQueue(items) else QueueEvent.AddToQueue(items, state)
    }
    "shuffle_up_next" -> QueueEvent.ShuffleUpNext(v.getLong("seed").toULong())
    "move_up_next" -> QueueEvent.MoveUpNext(indices(v.getJSONArray("from")), v.getInt("to").toUInt())
    "remove_added" -> QueueEvent.RemoveAdded(v.getJSONArray("ids").let { ids -> List(ids.length()) { ids.getString(it) } })
    "remove_up_next" -> QueueEvent.RemoveUpNext(indices(v.getJSONArray("at")))
    "clear_up_next" -> QueueEvent.ClearUpNext
    "restore_up_next" -> QueueEvent.RestoreUpNext(v.getJSONArray("items").objects().map(::indexed))
    "previous" -> QueueEvent.Previous(v.getDouble("position_seconds"))
    "next" -> QueueEvent.Next(action(v.getString("end_action")), v.getBoolean("has_station"))
    "set_resume_seconds" -> QueueEvent.SetResumeSeconds(v.getDouble("seconds"))
    "play_row" -> QueueEvent.PlayRow(QueueSection.valueOf(v.getString("section").uppercase()), v.getInt("index").toUInt())
    "batch" -> QueueEvent.Batch(
        QueueBatchAction.valueOf(v.getString("action").uppercase()),
        v.getJSONArray("rows").objects().map(::queueSelectedRow), v.getString("copy_id"),
    )
    else -> error("Unknown queue event")
}
private fun queueResult(v: QueueResult): JSONObject = when (v) {
    is QueueResult.None -> obj("type" to "none")
    is QueueResult.NotPlayable -> obj("type" to "not_playable", "reason" to v.reason.name.lowercase())
    is QueueResult.Removed -> obj("type" to "removed", "items" to v.items.map(::indexedJson))
    is QueueResult.Play -> obj("type" to "play", "item" to itemJson(v.item))
    is QueueResult.Restart -> obj("type" to "restart")
    is QueueResult.PlayStation -> obj("type" to "play_station")
    is QueueResult.Cue -> obj("type" to "cue", "item" to itemJson(v.item))
    is QueueResult.EndOfQueue -> obj("type" to "end_of_queue")
    is QueueResult.Copied -> obj("type" to "copied", "place" to v.place.name.lowercase(), "tracks" to v.tracks.toLong(), "ids" to JSONArray(v.ids))
    is QueueResult.RunBatch -> obj("type" to "run_batch", "action" to v.action.name.lowercase(), "items" to v.items.map(::itemJson))
}
private fun queueView(v: QueueView) = obj(
    "context" to v.context.map(::itemJson), "context_title" to v.contextTitle, "context_position" to v.contextPosition?.toLong(),
    "up_next" to v.upNext.map(::itemJson), "history" to v.history.map(::itemJson), "current" to v.current?.let(::itemJson),
    "current_origin" to v.currentOrigin?.let(::origin), "resume_seconds" to v.resumeSeconds,
).apply {
    v.contextPage?.let { put("context_page", pageJson(it)) }
    v.currentBlock?.let { put("current_block", it.name.lowercase()) }
}
private fun onDemandEvent(v: JSONObject): OnDemandEvent = when (v.getString("type")) {
    "start" -> OnDemandEvent.Start(v.getString("item_id"), v.getString("play_id"), v.optionalDouble("duration_seconds"), v.getDouble("position"))
    "songs" -> OnDemandEvent.Songs(v.getString("item_id"), v.getJSONArray("ranges").objects().map {
        EpisodeSongRange(it.getLong("split").toUInt(), it.getDouble("start"), it.optionalDouble("end"))
    })
    "played" -> OnDemandEvent.Played(v.getDouble("position"))
    "pause" -> OnDemandEvent.Pause
    "seek" -> OnDemandEvent.Seek(v.getDouble("position"))
    "leave" -> OnDemandEvent.Leave(v.getBoolean("ended"))
    "take_boost_moment" -> OnDemandEvent.TakeBoostMoment(v.getLong("minimum_play_seconds"))
    else -> error("Unknown audio event")
}
private fun playMomentJson(moment: PlayMoment) = obj(
    "play_id" to moment.playId, "item_id" to moment.itemId, "played_seconds" to moment.playedSeconds, "duration_seconds" to moment.durationSeconds,
)
private fun onDemandResult(v: OnDemandResult): JSONObject = when (v) {
    is OnDemandResult.BoostMoment -> obj("type" to "boost_moment")
    is OnDemandResult.Left -> obj("type" to "left", "moment" to playMomentJson(v.moment))
    is OnDemandResult.SongLeft -> obj("type" to "song_left", "split" to v.split.toLong(), "moment" to playMomentJson(v.moment))
}
private fun onDemandView(v: OnDemandView) = obj("current" to v.current?.let {
    obj("play_id" to it.playId, "item_id" to it.itemId, "played_seconds" to it.playedSeconds, "duration_seconds" to it.durationSeconds, "boosted" to it.boosted)
}).apply {
    v.currentSong?.let {
        put("current_song", obj("split" to it.split.toLong(), "play_id" to it.playId, "played_seconds" to it.playedSeconds, "duration_seconds" to it.durationSeconds))
    }
}
private fun logEntry(v: JSONObject) = LogEntry(v.getDouble("date"), v.getString("text"))
private fun logView(v: List<LogEntry>) = v.map { obj("date" to it.date, "text" to it.text) }
private fun bytes(v: JSONObject, root: String): ByteArray = when {
    v.has("file") -> File(root, v.getString("file")).readBytes()
    v.has("body_text") -> v.getString("body_text").toByteArray()
    else -> v.getJSONObject("body").toString().toByteArray()
}
private fun stringList(v: JSONArray) = (0 until v.length()).map { v.getString(it) }
private fun lastSource(v: JSONObject): LastSource = when (v.getString("type")) {
    "station" -> LastSource.Station(v.getString("id"))
    "live_item" -> LastSource.LiveItem(v.getString("id"))
    else -> LastSource.Queue
}
private fun lastSourceValue(v: LastSource) = when (v) {
    is LastSource.Queue -> obj("type" to "queue")
    is LastSource.Station -> obj("type" to "station", "id" to v.id)
    is LastSource.LiveItem -> obj("type" to "live_item", "id" to v.id)
}
private fun launchShownValue(v: LaunchShown) = when (v) {
    is LaunchShown.Station -> obj("type" to "station", "id" to v.id)
    is LaunchShown.LiveItem -> obj("type" to "live_item", "id" to v.id)
    is LaunchShown.QueueItem -> obj("type" to "queue_item")
    is LaunchShown.Nothing -> obj("type" to "nothing")
    is LaunchShown.WaitForLive -> obj("type" to "wait_for_live")
}
fun main(args: Array<String>) {
    val root = args[0]
    sourceSelectionCases(root)
    qualityCases(root)
    screenCases(root)
    limitsCases(root)
    var count = 0
    for (subject in listOf("queue", "queue-select", "end-action", "on-demand", "log", "launch-source")) {
        val cases = JSONObject(File(root, "$subject-cases.json").readText()).getJSONArray("cases").objects()
        for (case in cases) {
            count++
            val label = "$subject ${case.getString("name")}"
            if (subject == "launch-source") {
                when (case.getString("kind")) {
                    "read" -> {
                        val read = lastSourceRead(case.optionalString("stored_text")?.toByteArray())
                        check(lastSourceValue(read), case.get("last_source"), label)
                        check(lastSourceValue(lastSourceRead(lastSourceJson(read))), case.get("last_source"), "$label round trip")
                    }
                    "write" -> check(String(lastSourceJson(lastSource(case.getJSONObject("last_source")))), case.get("json_text"), label)
                    else -> {
                        val live = if (case.isNull("live_now_ids")) null else stringList(case.getJSONArray("live_now_ids"))
                        val shown = launchShown(lastSource(case.getJSONObject("stored")), stringList(case.getJSONArray("station_ids")), live, case.getBoolean("queue_has_current"))
                        check(launchShownValue(shown), case.get("shown"), label)
                    }
                }
                continue
            }
            if (subject == "end-action") {
                val setting = queueEndActionSetting(case.optionalString("stored"), case.getBoolean("then_play_station"))
                check(obj("action" to queueEndActionText(setting.action), "write" to setting.write, "remove_then_play_station" to setting.removeThenPlayStation), case.get("result"), label)
                check(queueEndActionText(setting.action), case.get("text"), label)
                check(queueEndActionLabel(setting.action, language = "en"), case.get("label"), label)
                continue
            }
            var queue = PlaybackQueue()
            val plays = OnDemandPlays()
            var log = PlaybackLog()
            for ((index, step) in case.getJSONArray("steps").objects().withIndex()) {
                val ev = step.getJSONObject("event")
                val type = ev.getString("type")
                val at = "$label step $index"
                var result: Any? = obj("type" to "none")
                if (subject == "queue" || subject == "queue-select") {
                    when (type) {
                        "read" -> queue = PlaybackQueue.read(bytes(ev, root))
                        "bad_read" -> {
                            val data = bytes(ev, root)
                            result = obj("error" to (queueReadError(data) != null))
                            check(queueView(PlaybackQueue.read(data).view()), queueView(PlaybackQueue().view()), "$at fallback")
                        }
                        "roundtrip" -> {
                            val stored = queue.toJson()
                            queue = PlaybackQueue.read(stored)
                            check(queue.toJson().contentEquals(stored), true, "$at roundtrip bytes")
                        }
                        else -> result = queueResult(queue.update(queueEvent(ev)))
                    }
                    if (step.has("view")) check(queueView(queue.view()), step.get("view"), "$at view")
                    if (step.has("list_menu")) {
                        val menu = queue.listMenu(step.optBoolean("selecting"), step.optString("language", "en"))
                        check(menu?.let(::listMenuJSON), step.get("list_menu"), "$at menu")
                    }
                    if (step.has("feed_guids")) {
                        check(queue.feedGuids(), step.get("feed_guids"), "$at feed GUIDs")
                    }
                    if (step.has("rows")) check(queue.rows().map(::queueRowJson), step.get("rows"), "$at rows")
                    step.optJSONObject("history_tool")?.let { expected ->
                        when (val history = queue.history()) {
                            is QueueHistory.Available -> {
                                check(history.rows.map { it.id }, expected.get("rows"), "$at history identities")
                                check(history.rows == queue.rows().filter { it.section == QueueSection.HISTORY }) {
                                    "$at history rows"
                                }
                            }
                            is QueueHistory.NotAvailable ->
                                check(queueToolReasonKey(history.reason), expected.getString("reason"), "$at history reason")
                        }
                    }
                    step.optJSONObject("selection")?.let { selection ->
                        val input = selection.getJSONArray("input").objects().map(::queueSelectedRow)
                        val actual = queue.selection(input, selection.getString("language"))
                        check(queueSelectionJson(actual), selection.get("expected"), "$at selection")
                    }
                    if (step.has("stored")) {
                        check(JSONObject(queue.toJson().decodeToString()), step.get("stored"), "$at stored")
                    }
                } else if (subject == "on-demand") {
                    result = if (type == "threshold") boostThresholdSeconds(ev.optionalDouble("duration_seconds"), ev.getLong("minimum_play_seconds"))
                        else plays.update(onDemandEvent(ev)).map(::onDemandResult)
                    check(onDemandView(plays.view()), step.get("view"), "$at view")
                } else {
                    when (type) {
                        "read" -> log = PlaybackLog.read(ev.getJSONArray("entries").toString().toByteArray())
                        "roundtrip" -> log = PlaybackLog.read(log.toJson())
                        "clear" -> log.update(LogEvent.Clear)
                        "add" -> log.update(LogEvent.Add(logEntry(ev.getJSONObject("entry"))))
                        else -> error(type)
                    }
                    result = null
                    check(logView(log.view()), step.get("view"), "$at view")
                    check(log.text(), step.get("text"), "$at text")
                }
                check(result, step.get("result"), "$at result")
            }
        }
    }
    val expectedCandidates = JSONArray(listOf(
        obj("kind" to "enclosure", "mimeType" to null, "sources" to JSONArray(listOf("https://example.com/audio.mp3"))),
        obj("kind" to "alternate", "mimeType" to "audio/ogg", "sources" to JSONArray(listOf("https://example.com/audio.ogg"))),
    ))
    val converted = queueItem(FeedPageItem(false, MediumGroup.MUSIC, "f", "t", "Title", "Artist", "https://example.com/art.jpg", "https://example.com/audio.mp3", readCandidates(obj("candidates" to expectedCandidates), ""), emptyList(), 123), "copy")
    check(itemJson(converted), obj("id" to "copy", "feedGuid" to "f", "trackGuid" to "t", "title" to "Title", "artist" to "Artist", "imageURL" to "https://example.com/art.jpg", "audioURL" to "https://example.com/audio.mp3", "candidates" to expectedCandidates, "durationSeconds" to 123), "queue_item")
    println("Kotlin player: $count cases passed")
}

private fun screenNumber(v: Any): Double = when(v) { "NaN" -> Double.NaN; "Infinity" -> Double.POSITIVE_INFINITY; "-Infinity" -> Double.NEGATIVE_INFINITY; else -> (v as Number).toDouble() }
private fun playbackState(v: JSONObject): PlaybackState = when(v.getString("type")) {
    "stopped" -> PlaybackState.Stopped; "connecting" -> PlaybackState.Connecting; "playing" -> PlaybackState.Playing; "paused" -> PlaybackState.Paused; "released" -> PlaybackState.Released; "interrupted" -> PlaybackState.Interrupted; "failed" -> PlaybackState.Failed(v.getString("message"))
    "failed_at_drop_limit" -> PlaybackState.FailedAtDropLimit
    "failed_at_stall_budget" -> PlaybackState.FailedAtStallBudget
    else -> error("Unknown playback state")
}
private fun transportSource(v: String) = TransportSource.valueOf(v.uppercase())
private fun seekRowJson(v: SeekRow) = obj("elapsed" to v.elapsed,"remaining" to v.remaining,"spoken_value" to v.spokenValue,"fraction" to v.fraction)
private fun screenJson(v: PlayerScreenView) = obj("status" to v.status,"control" to v.control.name.lowercase(),"is_control_enabled" to v.isControlEnabled,"is_connecting" to v.isConnecting,"seek_row" to v.seekRow?.let(::seekRowJson),"window_row" to v.windowRow?.let { r -> obj("start" to r.start,"latest_position" to r.latestPosition,"position" to r.position,"bar_position" to r.barPosition,"behind_live" to r.behindLive,"spoken_behind_live" to r.spokenBehindLive,"shows_go_live" to r.showsGoLive) })
private fun screenCases(root: String) {
    val onDemand=JSONObject(File(root,"transport-cases.json").readText()).getJSONArray("on_demand_cases").objects()
    for (c in onDemand) {
        val source=transportOnDemandSource(c.getString("feed_guid"),MediumGroup.valueOf(c.getString("group").uppercase()),c.optionalString("private_medium"),if(c.isNull("has_songs")) null else c.getBoolean("has_songs"))
        check(source.name.lowercase(),c.getString("expected"),c.getString("name"))
    }
    println("Kotlin player: ${onDemand.size} on-demand transport cases passed")
    for (subject in listOf("transport","stream-start-error","play-time","screen")) {
        val cases=JSONObject(File(root,"$subject-cases.json").readText()).getJSONArray("cases").objects()
        for (c in cases) {
            val actual=when {
                subject == "stream-start-error" -> {
                    val input = c.getJSONObject("error")
                    val error = when (input.getString("type")) {
                        "could_not_play" -> StreamStartError.CouldNotPlay
                        "no_response" -> StreamStartError.NoResponse(input.getLong("seconds").toUInt())
                        "ended" -> StreamStartError.Ended
                        else -> error("Unknown stream start error")
                    }
                    streamStartErrorMessage(error, c.getString("language"))
                }
                subject=="play-time" -> { val n=screenNumber(c.get("seconds")); obj("text" to playTimeText(n),"behind_live" to playTimeBehindLive(n, language = "en"),"spoken" to playTimeSpoken(n, language = "en")) }
                subject=="transport" -> {
                    val source=transportSource(c.getString("source")); val state=playbackState(c.getJSONObject("state"))
                    obj("lock_commands" to transportLockCommands(source).map { it.name.lowercase() },"previous_next" to transportPreviousNext(source).name.lowercase(),"seek_range" to transportSeekRange(source).name.lowercase(),"has_window" to transportHasWindow(source),"main_control" to transportMainControl(source,state).name.lowercase(),"status_text" to playbackStatusText(state, language = "en"),"can_stop" to playbackCanStop(state),"error_message" to playbackErrorMessage(state, language = "en"),"skip_backward_seconds" to skipBackwardSeconds(),"skip_forward_seconds" to skipForwardSeconds(),"restart_threshold_seconds" to restartThresholdSeconds())
                }
                c.getString("type")=="seek_row" -> seekRowJson(playerSeekRow(screenNumber(c.get("position")),screenNumber(c.get("duration_seconds")), language = "en"))
                c.getString("type")=="source_name" -> {
                    val live = c.optJSONObject("live_item")?.let { l ->
                        val group = MediumGroup.valueOf(l.optString("group", "music").uppercase())
                        LiveTabRow(false, group, "live", false, "live", LiveTabSection.LIVE_NOW,
                            l.optString("feed_guid", "feed"), l.getString("title"), l.optionalString("feed_title"),
                            null, null, null, null, emptyList(), emptyList(), emptyList(), true, true)
                    }
                    val contextTitle = c.optionalString("queue_context_title")
                    val stationName = c.optionalString("station_name")
                    val appName = c.getString("app_name")
                    val page = c.optJSONObject("queue_context_page")?.let(::readPage)
                    val station = c.optJSONObject("station")?.let(::readStation)
                    val name = if (page == null && station == null) sourceName(live, contextTitle, stationName, appName)
                        else sourceName(live, contextTitle, stationName, appName, page, station)
                    obj("title" to name.title, "subtitle" to name.subtitle).apply {
                        name.page?.let { put("page", pageJson(it)) }
                        if (name.pageAccent) put("page_accent", true)
                    }
                }
                else -> {
                    val i=c.getJSONObject("input")
                    val w=if(i.isNull("window")) null else i.getJSONObject("window").let { HlsWindow(it.getDouble("start"),it.getDouble("live_edge"),it.getDouble("target_duration"),it.getDouble("buffer_setting")) }
                    fun optionalNumber(key: String)=if(i.isNull(key)) null else screenNumber(i.get(key))
                    screenJson(playerScreen(PlayerScreenInput(playbackState(i.getJSONObject("state")),i.getBoolean("has_saved_stream"),i.getBoolean("waiting_for_network"),transportSource(i.getString("source")),w,optionalNumber("position"),optionalNumber("duration_seconds")), language = "en"))
                }
            }
            check(actual,c.get("expected"),c.getString("name"))
        }
        println("Kotlin player: ${cases.size} cases of $subject passed")
    }
    check(waitingForNetworkStatus(language = "en"),"Waiting for the network","waiting status")
    check(noStationStatus(language = "en"),"Add a station in Settings","no station status")
}

private fun limitsEvent(v: JSONObject): LimitsEvent {
    val at = v.getDouble("at")
    return when (v.getString("type")) {
        "pause" -> LimitsEvent.Pause(at)
        "play" -> LimitsEvent.Play(at)
        "stop" -> LimitsEvent.Stop(at)
        "seek" -> LimitsEvent.Seek(at)
        "source_change" -> LimitsEvent.SourceChange(at)
        "drop_start" -> LimitsEvent.DropStart(at)
        "drop_end" -> LimitsEvent.DropEnd(at)
        "second" -> LimitsEvent.Second(at, v.getBoolean("path_satisfied"))
        "time" -> LimitsEvent.Time(at)
        else -> error("Unknown limits event")
    }
}
private fun limitsActionJson(v: LimitsAction) = when (v) {
    LimitsAction.START_CHIME -> obj("type" to "start_chime")
    LimitsAction.STOP_CHIME -> obj("type" to "stop_chime")
    LimitsAction.RELEASE_AT_PAUSE_LIMIT -> obj("type" to "release_at_pause_limit")
    LimitsAction.STOP_AT_DROP_LIMIT -> obj("type" to "stop_at_drop_limit")
    LimitsAction.FAIL_AT_STALL_BUDGET -> obj("type" to "fail_at_stall_budget")
}
private fun limitsViewJson(v: LimitsView) = obj(
    "phase" to v.phase.name.lowercase(), "next_deadline" to v.nextDeadline, "deadline_action" to v.deadlineAction?.let(::limitsActionJson),
    "counted_seconds" to v.countedSeconds.toLong(), "chime_allowed" to v.chimeAllowed,
)
private fun limitsCases(root: String) {
    val cases = JSONObject(File(root, "limits-cases.json").readText()).getJSONArray("cases").objects()
    for (c in cases) {
        val limits = PlaybackLimits()
        for ((index, step) in c.getJSONArray("steps").objects().withIndex()) {
            val at = "limits ${c.getString("name")} step $index"
            check(limits.update(limitsEvent(step.getJSONObject("event"))).map(::limitsActionJson), step.get("result"), "$at result")
            check(limitsViewJson(limits.view()), step.get("view"), "$at view")
        }
    }
    println("Kotlin player: ${cases.size} cases of limits passed")
}

private fun selectionItem(value: String) = when (value) {
    "track" -> SelectionItem.TRACK
    "liveItem" -> SelectionItem.LIVE_ITEM
    "typedStation" -> SelectionItem.TYPED_STATION
    "feedStation" -> SelectionItem.FEED_STATION
    else -> error(value)
}

private fun sourceSelectionCases(root: String) {
    val document = JSONObject(File(root, "source-selection-cases.json").readText())
    for (c in document.getJSONArray("cases").objects()) {
        val label = c.getString("name")
        val types = c.optJSONArray("playable_types")?.let { values ->
            (0 until values.length()).map { values.getString(it) }
        }
        val item = selectionItem(c.getString("item"))
        val quality = c.optionalString("playlist")?.let { playlist ->
            newQuality(item, c.optionalLong("stored_bandwidth"), null)?.let { state ->
                val variants = hlsMasterVariants(playlist, c.getString("current_url"))
                c.optionalLong("selected")?.let { state.select(variants[it.toInt()]) }
                QualityMenu(state, variants)
            }
        }
        val selection = try {
            sourceSelection(
                item, readCandidates(c, ""),
                readCandidates(obj("candidates" to c.getJSONArray("versions")), ""),
                types, c.optionalString("current_url"), c.optString("language", "en"), quality,
            )
        } finally {
            quality?.state?.close()
        }
        val expected = c.getJSONArray("entries").objects()
        val entries = selection.entries.map {
            check(candidateMediaKind(it.candidate) == it.kind)
            obj("group" to it.group.name.lowercase(), "kind" to it.kind.name.lowercase(),
                "label" to it.label, "is_current" to it.isCurrent)
        }
        check(entries, expected, label)
        val qualityEntries = selection.qualityEntries.map {
            obj("label" to it.label, "is_current" to it.isCurrent, "variant" to it.variant?.url)
        }
        check(qualityEntries, c.optJSONArray("quality_entries") ?: JSONArray(), label)
        check(selection.qualityTitle, c.optString("quality_title", "Quality"), label)
        val showsControl = expected.size >= 2 || qualityEntries.isNotEmpty()
        check(selection.showsControl, showsControl, label)
        val currentLabel = expected.firstOrNull { showsControl && it.getBoolean("is_current") }?.getString("label")
        check(selection.currentLabel, currentLabel, label)
        check(selection.formatsTitle, document.getString("formats_title"), label)
        check(selection.versionsTitle, document.getString("versions_title"), label)
    }
    for (c in document.getJSONArray("starts").objects()) {
        var keptPosition: Double? = null
        for (step in c.getJSONArray("steps").objects()) {
            val group = SourceGroup.valueOf(step.getString("group").uppercase())
            val result = selectionStart(selectionItem(c.getString("item")), group,
                step.getDouble("position"), keptPosition)
            check(result.start, step.optionalDouble("expected_start"), c.getString("name"))
            check(result.keptPosition, step.optionalDouble("expected_kept"), c.getString("name"))
            keptPosition = result.keptPosition
        }
    }

    val media = document.getJSONObject("media")
    val response = media.getJSONObject("response")
    val bytes = response.toString().toByteArray()
    val read = checkNotNull(readTrackMedia(bytes))
    check(read.candidates == readCandidates(media, ""))
    check(read.versions == readCandidates(obj("candidates" to media.getJSONArray("versions")), ""))
    val selection = sourceSelection(SelectionItem.TRACK, read.candidates, read.versions, null,
        media.getString("current_url"), "en")
    check(selection.currentLabel, media.getString("current_label"), "Track play selection")
    val data = response.getJSONObject("data")
    val enclosures = data.getJSONArray("source_enclosures")
    data.put("source_enclosures", "invalid")
    val valueOnly = response.toString().toByteArray()
    check(readTrackMedia(valueOnly) == null)
    check(checkNotNull(boostReadTrackValue(bytes, "play")) == boostReadTrackValue(valueOnly, "play"))
    data.put("source_enclosures", enclosures)
    data.put("payment_routes", "invalid")
    val mediaOnly = response.toString().toByteArray()
    check(boostReadTrackValue(mediaOnly, "play") == null)
    check(readTrackMedia(mediaOnly) == read)

    val stored = document.getJSONObject("stored")
    val queueJSON = stored.getJSONObject("queue")
    val queue = PlaybackQueue.read(queueJSON.toString().toByteArray())
    check(queue.view().context.single().versions.isEmpty())
    check(JSONObject(String(queue.toJson())).getJSONArray("context"), queueJSON.getJSONArray("context"), "Stored queue item")
    val library = LibraryModel()
    val libraryJSON = stored.getJSONObject("library")
    library.update(LibraryEvent.Load(libraryJSON.toString().toByteArray(), null))
    val tracks = library.view("en").lists.tracks
    check(tracks.size == 2 && tracks.all { it.versions.isEmpty() })
    val saved = library.update(LibraryEvent.RemoveTrack(stored.getString("remove_track")))
        .filterIsInstance<LibraryEffect.SaveLibrary>().single()
    check(JSONObject(String(saved.json)).getJSONArray("singleTracks"),
        listOf(libraryJSON.getJSONArray("singleTracks").getJSONObject(0)), "Stored Library track")
}

private fun qualityCases(root: String) {
    val document = JSONObject(File(root, "quality-cases.json").readText())
    val playlists = document.getJSONObject("playlists")
    val urls = document.getJSONArray("sources")
    val sources = (0 until urls.length()).map { urls.getString(it) }
    for (c in document.getJSONArray("cases").objects()) {
        val item = selectionItem(c.getString("item"))
        val quality = newQuality(item, c.optionalLong("stored_bandwidth"), c.optionalLong("usual_maximum"))
        check((quality == null) == (item == SelectionItem.TRACK))
        if (quality == null) continue
        quality.use {
            SourceTrial(sources.flatMap { readCandidates(JSONObject(), it) }).use { trial ->
                for (step in c.getJSONArray("steps").objects()) {
                    val master = step.optionalString("master") ?: sources.first()
                    val variants = step.optionalString("playlist")?.let {
                        hlsMasterVariants(playlists.getString(it), master)
                    } ?: emptyList()
                    val actual = when (step.getString("op")) {
                        "playback" -> quality.playback(master, variants)?.let {
                            obj("url" to it.url, "variant" to it.variant.url, "maximum_bitrate" to it.maximumBitrate)
                        }
                        "select" -> {
                            quality.select(step.optionalLong("variant")?.let { variants[it.toInt()] })
                            continue
                        }
                        "failed" -> quality.failed()
                        "source_changed" -> {
                            quality.sourceChanged()
                            continue
                        }
                        "trial" -> {
                            val input = when (step.getString("input")) {
                                "start" -> SourceInput.Start
                                "try_same_source" -> SourceInput.TrySameSource
                                "audio_started" -> SourceInput.AudioStarted
                                "failed" -> SourceInput.Failed(SourceFailure.NoAudio)
                                else -> error("Unknown trial input.")
                            }
                            when (val action = trial.step(input)) {
                                is SourceAction.Try -> action.url
                                SourceAction.Keep -> null
                                is SourceAction.LoadError -> error("Unexpected trial load error.")
                            }
                        }
                        else -> error("Unknown quality input.")
                    }
                    check(actual, step.get("expected"), c.getString("name"))
                }
            }
        }
    }
}

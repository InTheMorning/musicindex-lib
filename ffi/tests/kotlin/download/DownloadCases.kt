// Runs the shared download cases (musicindex ADR 0117 R-CORE-5).
package musicindex.ffi.kotlin.download
import uniffi.musicindex_ffi.*
import org.json.JSONObject
import org.json.JSONArray
import org.json.JSONTokener
import java.io.File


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

private fun obj(vararg pairs:Pair<String,Any?>)=JSONObject().apply { pairs.forEach { (k,v)->put(k,v?:JSONObject.NULL) } }
private fun JSONObject.optional(k:String):Any?=if(!has(k)||isNull(k)) null else get(k)
private fun JSONObject.strings(k:String)=getJSONArray(k).let { a->(0 until a.length()).map { a.getString(it) } }
private fun JSONObject.objects(k:String):List<JSONObject> =(optional(k) as? JSONArray)?.let { a->(0 until a.length()).map { a.getJSONObject(it) } }?:emptyList()
private fun JSONObject.u(k:String):ULong=optional(k)?.toString()?.toULong()?:0uL
private fun json(bytes:ByteArray):Any=JSONTokener(bytes.toString(Charsets.UTF_8)).nextValue()
private fun bytes(v:Any):ByteArray=v.toString().toByteArray()
private fun equal(a:Any?,b:Any?):Boolean {
    if(a==null||a===JSONObject.NULL)return b==null||b===JSONObject.NULL
    if(a is JSONObject&&b is JSONObject)return a.keySet()==b.keySet()&&a.keySet().all { equal(a.get(it),b.get(it)) }
    if(a is JSONArray&&b is JSONArray)return a.length()==b.length()&&(0 until a.length()).all { equal(a.get(it),b.get(it)) }
    if(a is Number&&b is Number)return a.toString()==b.toString()||kotlin.math.abs(a.toDouble()-b.toDouble())<1e-12
    return a==b
}
private fun checkValue(a:Any?,b:Any?) { check(equal(a,b)) { "Actual: $a\nExpected: $b" } }
private fun ul(v:ULong?):Any?=v?.let { java.math.BigInteger(it.toString()) }
private fun group(v: JSONObject) = (v.optional("group") as? String)?.let { MediumGroup.valueOf(it.uppercase()) }
private fun job(v: JSONObject): DownloadJob {
    val url = v.getString("audioURL")
    return DownloadJob(v.optBoolean("isExplicit"), v.getString("feedGuid"), v.getString("trackGuid"),
        url, readCandidates(v, url), v.optLong("source").toUInt(), group(v))
}
private fun jobJson(v: DownloadJob) = obj(
    "feedGuid" to v.feedGuid, "trackGuid" to v.trackGuid, "audioURL" to v.audioUrl,
    "candidates" to candidatesJson(v.candidates), "source" to v.source.toLong()
).apply {
    if (v.isExplicit) put("isExplicit", true)
    v.group?.let { put("group", it.name.lowercase()) }
}
private fun jobState(v:Any?):DownloadJobState?=when(v) { "queued"->DownloadJobState.QUEUED;"running"->DownloadJobState.RUNNING;"failed"->DownloadJobState.FAILED;else->null }
private fun jobStateJson(v:DownloadJobState?):Any?=v?.name?.lowercase()
private fun fraction(v:Any?):Double?=when(v) { "nan"->Double.NaN;"infinity"->Double.POSITIVE_INFINITY;"-infinity"->Double.NEGATIVE_INFINITY;else->(v as? Number)?.toDouble() }
private fun state(v:JSONObject):LibraryItemState=when(v.getString("type")) {
    "not_in_library"->LibraryItemState.NotInLibrary;"in_library"->LibraryItemState.InLibrary;"queued"->LibraryItemState.Queued;"downloaded"->LibraryItemState.Downloaded;"failed"->LibraryItemState.Failed
    "downloading"->LibraryItemState.Downloading(fraction(v.get("fraction"))!!);"partly"->LibraryItemState.Partly(v.getInt("downloaded").toUInt(),v.getInt("of").toUInt());else->error("Unknown state")
}
private fun stateJson(v:LibraryItemState):JSONObject=when(v) {
    is LibraryItemState.NotInLibrary->obj("type" to "not_in_library");is LibraryItemState.InLibrary->obj("type" to "in_library");is LibraryItemState.Queued->obj("type" to "queued");is LibraryItemState.Downloaded->obj("type" to "downloaded");is LibraryItemState.Failed->obj("type" to "failed");is LibraryItemState.Downloading->obj("type" to "downloading","fraction" to v.fraction);is LibraryItemState.Partly->obj("type" to "partly","downloaded" to v.downloaded.toLong(),"of" to v.of.toLong())
}
private fun trackItemJson(item: TrackRowItem): JSONObject = obj(
    "action" to item.action.name.lowercase(),
    "label" to item.label,
    "destructive" to item.destructive
)
private fun checkTrackActions(c: JSONObject) {
    val input = c.getJSONObject("input")
    val actions = trackRowActions(TrackRowInput(
        playBlock = input.optString("play_block").takeIf { it.isNotEmpty() }?.let { PlayBlock.valueOf(it.uppercase()) },
        place = TrackRowPlace.valueOf(input.getString("place").uppercase()),
        state = state(input.getJSONObject("state")),
        selecting = input.getBoolean("selecting"),
        playable = input.getBoolean("playable"),
        privateFeed = input.getBoolean("private_feed"),
        hasGuids = input.optBoolean("has_guids")
    ), language = "en")
    checkValue(obj(
        "menu" to JSONArray(actions.menu.map(::trackItemJson)),
        "leading" to JSONArray(actions.leading.map(::trackItemJson)),
        "leading_full" to actions.leadingFull?.name?.lowercase(),
        "trailing" to JSONArray(actions.trailing.map(::trackItemJson)),
        "trailing_full" to actions.trailingFull?.name?.lowercase()
    ), c.get("expected"))
    for ((slide, full) in listOf(actions.leading to actions.leadingFull, actions.trailing to actions.trailingFull)) {
        check(actions.menu.containsAll(slide))
        if (full != null) check(slide.firstOrNull()?.action == full)
    }
}
private fun settings(value: JSONObject): DownloadSettings {
    fun typeSettings(key: String): DownloadTypeSettings {
        val group = value.getJSONObject(key)
        return DownloadTypeSettings(group.getBoolean("auto_download"), group.getBoolean("wifi_only"))
    }
    return DownloadSettings(typeSettings("music"), typeSettings("podcasts"))
}
private fun event(e:JSONObject):DownloadEvent {
    val now=e.u("now_ms")
    return when(e.getString("type")) {
        "explicit_items"->DownloadEvent.ExplicitItems(e.getBoolean("show"),now)
        "settings" -> DownloadEvent.Settings(settings(e.getJSONObject("settings")), now)
        "network" -> DownloadEvent.Network(DownloadNetwork.valueOf(e.getString("network").uppercase()), now)
        "app_paused" -> DownloadEvent.AppPaused(now)
        "app_resumed" -> DownloadEvent.AppResumed(now)
        "launch" -> DownloadEvent.Launch(
            e.optional("queue")?.let(::bytes), e.optional("pending_deletions")?.let(::bytes),
            e.strings("downloaded"), if (e.has("podcast_guids")) e.strings("podcast_guids") else emptyList()
        )
        "recovered"->DownloadEvent.Recovered(e.objects("tasks").map { ExistingTask(it.optional("track_guid") as? String,it.getString("task_id"),it.getBoolean("live")) },now)
        "task_started"->DownloadEvent.TaskStarted(e.getString("track_guid"),e.getString("task_id"))
        "progress"->DownloadEvent.Progress(e.getString("track_guid"),e.getString("task_id"),fraction(e.optional("fraction")))
        "completed"->{val o=e.getJSONObject("outcome");DownloadEvent.Completed(e.getString("track_guid"),e.getString("task_id"),if(o.getString("type")=="stored") DownloadOutcome.Stored else DownloadOutcome.Failed((o.optional("status") as? Number)?.toInt()?.toUShort(),o.optional("retry_after") as? String),now)}
        "enqueue"->DownloadEvent.Enqueue(
            if (e.has("tracks")) e.objects("tracks").map { downloadJob(libraryTrack(it)) } else e.objects("jobs").map(::job), now)
        "enqueue_batch"->DownloadEvent.EnqueueBatch(e.u("undo"),e.objects("jobs").map(::job),now)
        "undo_enqueue_batch"->DownloadEvent.UndoEnqueueBatch(e.u("undo"),e.strings("keep"),now)
        "stop"->DownloadEvent.Stop(e.strings("track_guids"),now)
        "mark_for_deletion"->DownloadEvent.MarkForDeletion(e.strings("track_guids"),e.getLong("now_ms").toULong())
        "keep"->DownloadEvent.Keep(e.strings("track_guids"),e.getLong("now_ms").toULong())
        "commit"->DownloadEvent.Commit(e.strings("track_guids"),now)
        "cancel_and_delete"->DownloadEvent.CancelAndDelete(e.strings("track_guids"),now)
        "wake"->DownloadEvent.Wake(now)
        else->error("Unknown event")
    }
}
private fun effectJson(e:DownloadEffect):JSONObject=when(e) {
    is DownloadEffect.StartDownload->obj("type" to "start_download","job" to jobJson(e.job), "needs_unmetered" to e.needsUnmetered)
    is DownloadEffect.ResumeTask->obj("type" to "resume_task","task_id" to e.taskId)
    is DownloadEffect.CancelTask->obj("type" to "cancel_task","task_id" to e.taskId)
    is DownloadEffect.DeleteFiles->obj("type" to "delete_files","track_guids" to JSONArray(e.trackGuids))
    is DownloadEffect.SaveQueue->obj("type" to "save_queue","json" to json(e.json))
    is DownloadEffect.SavePendingDeletions->obj("type" to "save_pending_deletions","json" to json(e.json))
    is DownloadEffect.WakeAt->obj("type" to "wake_at","at_ms" to ul(e.atMs))
}
private fun libraryTrack(v:JSONObject)=LibraryTrack(isExplicit = v.optBoolean("isExplicit"), group=group(v) ?: MediumGroup.MUSIC,feedGuid=v.getString("feedGuid"),trackGuid=v.getString("trackGuid"),title=v.getString("title"),artist=v.getString("artist"),artistInputs=null,releaseTitle=v.getString("releaseTitle"),typeWord=v.getString("typeWord"),releaseKind=null,trackCount=null,source=v.optJSONObject("source")?.toString(),medium=v.optString("medium").takeIf { v.has("medium") },podcastGuid=null,valueBlocks=null,releaseDate=null,artworkUrl=null,durationSeconds=null,audioUrl=v.getString("audioURL"),candidates=readCandidates(v,v.getString("audioURL")), versions = emptyList(),match=null,itemGuid=null,channelValueBlocks=null)
private fun libraryRelease(v: JSONObject) = LibraryRelease(
    isExplicit = v.optBoolean("isExplicit"), group = group(v) ?: MediumGroup.MUSIC,
    feedGuid = v.getString("feedGuid"), title = v.getString("title"), artist = v.getString("artist"),
    artistInputs = null, typeWord = v.getString("typeWord"), releaseKind = null, trackCount = null,
    source = v.optJSONObject("source")?.toString(), medium = v.optString("medium").takeIf { v.has("medium") },
    podcastGuid = null, valueBlocks = null, releaseDate = null,
    artworkUrl = null, tracks = v.objects("tracks").map(::libraryTrack)
)
private fun groupViewJson(view: DownloadSettingsGroupView) = obj(
    "heading" to view.heading, "auto_download_label" to view.autoDownloadLabel,
    "auto_download_help" to view.autoDownloadHelp, "auto_download" to view.autoDownload,
    "wifi_only_label" to view.wifiOnlyLabel, "wifi_only" to view.wifiOnly
)
private fun checkSettings(c: JSONObject) {
    when (c.getString("op")) {
        "view" -> {
            val values = c.optJSONObject("settings")?.let(::settings) ?: defaultDownloadSettings()
            val view = downloadSettingsView(values, c.getString("language"))
            checkValue(obj("library_value" to view.libraryValue, "music" to groupViewJson(view.music),
                "podcasts" to groupViewJson(view.podcasts)), c.get("expected"))
        }
        "auto" -> {
            val model = DownloadModel()
            for (e in c.objects("events")) check(model.update(event(e)).isEmpty())
            for (query in c.objects("queries")) {
                val items = query.getJSONObject("items")
                val add = if (items.getString("type") == "release")
                    LibraryAddItems.Release(libraryRelease(items.getJSONObject("release")))
                else LibraryAddItems.Tracks(items.objects("tracks").map(::libraryTrack))
                checkValue(JSONArray(model.autoDownloadJobs(add).map(::jobJson)), query.get("expected"))
            }
        }
        "podcast_guids" -> {
            val library = LibraryModel()
            library.update(LibraryEvent.Load(bytes(c.get("library")), null))
            checkValue(JSONArray(library.podcastTrackGuids()), c.get("expected"))
        }
        else -> error("Unknown operation.")
    }
}
private fun checkReasons(model: DownloadModel, step: JSONObject) {
    for (query in step.objects("reasons")) {
        val language = query.getString("language")
        val reason = if (query.has("track_guid")) model.waitReason(query.getString("track_guid"), language)
            else model.releaseWaitReason(query.strings("track_guids"), language)
        checkValue(reason, query.get("expected"))
        query.optional("word")?.let { word ->
            checkValue(libraryItemWordWithReason(state(query.getJSONObject("state")), reason, language), word)
        }
    }
}
fun main(args:Array<String>) {
    val root=File(args[0])
    for(subject in listOf("queue","stored","file-name","item-state","model","network","settings","playback","track-actions")) {
        val cases=JSONArray(File(root,"$subject-cases.json").readText())
        for(index in 0 until cases.length()) {
            val c=cases.getJSONObject(index)
            println("$subject: ${c.getString("name")}")
            check(c.has("owner")&&c.has("source"))
            when(subject) {
                "track-actions" -> checkTrackActions(c)
                "queue"->{var queue=DownloadQueue();for(s in c.objects("steps")) {
                    val now=s.u("now_ms")
                    when(s.getString("op")) {
                        "enqueue"->queue.enqueue(s.objects("jobs").map(::job))
                        "start"->checkValue(JSONArray(queue.start(now).map(::jobJson)),s.get("started"))
                        "finished"->queue.finished(s.getString("track_guid"))
                        "failed"->queue.failed(s.getString("track_guid"),s.optional("rate_limit_secs")?.toString()?.toULong(),now)
                        "cancel"->queue.cancel(s.strings("track_guids"))
                        "requeue"->queue.requeueRunning(s.strings("except_"))
                        "roundtrip"->{val written=queue.write();queue=DownloadQueue.read(written);checkValue(json(queue.write()),json(written))}
                        else->error("Unknown operation")
                    }
                    (s.optional("states") as? JSONObject)?.let { states->states.keySet().forEach { g->checkValue(jobStateJson(queue.state(g)),states.get(g)) } }
                    checkValue(ul(queue.nextStart(now)),s.get("next_start"))
                }}
                "stored"->{val input=(c.optional("file") as? String)?.let { File(root,it).readBytes() }?:c.getString("bytes").toByteArray()
                    if(c.getString("op").startsWith("queue")) {
                        val written = DownloadQueue.read(input).write()
                        if (c.optBoolean("exact_bytes")) check(written.contentEquals(input))
                        checkValue(json(written),c.optional("expected")?:json(input))
                    }
                    else {val got=readPendingDeletions(input);val arr=(c.optional("expected")?:json(input)) as JSONArray;val expected=(0 until arr.length()).map { arr.getString(it) }.toSet().sorted();checkValue(JSONArray(got.sorted()),JSONArray(expected));checkValue(json(writePendingDeletions(got)),JSONArray(got.sorted()))}
                }
                "file-name"->{if(c.getString("op")=="name") {checkValue(downloadFileStem(c.getString("track_guid")),c.get("stem"));checkValue(downloadFileName(c.getString("track_guid"),c.getString("audio_url")),c.get("file_name"))};checkValue(downloadTrackGuid(c.getString("file_name")),c.get("expected"))}
                "item-state"->when(c.getString("op")) {
                    "track"->checkValue(stateJson(trackItemState(c.getBoolean("in_library"),c.getBoolean("has_file"),jobState(c.optional("job")),fraction(c.optional("fraction")))),c.get("expected"))
                    "release"->checkValue(stateJson(releaseItemState(c.getBoolean("in_library"),c.objects("tracks").map(::state))),c.get("expected"))
                    "words" -> {
                        val item = state(c.getJSONObject("state"))
                        checkValue(libraryItemWord(item, language = "en"), c.get("word"))
                        checkValue(libraryItemPageWord(item, language = "en"), c.get("page_word"))
                        checkValue(libraryItemTap(item).name.lowercase(), c.get("tap"))
                        checkValue(playerItemTap(item).name.lowercase(), c.get("player_tap"))
                        checkValue(libraryItemColorRole(item).name.lowercase(), c.get("color_role"))
                    }
                    else->error("Unknown operation")
                }
                "settings" -> checkSettings(c)
                "model", "network"->{val model=DownloadModel();for(s in c.objects("steps")) {
                    checkValue(JSONArray(model.update(event(s.getJSONObject("event"))).map(::effectJson)),s.get("effects"))
                    checkReasons(model, s)
                    s.optJSONObject("release_state")?.let { expected ->
                        val tracks = c.getJSONArray("release_tracks")
                        val release = (0 until tracks.length()).map { index ->
                            val track = tracks.getJSONArray(index)
                            DownloadTrack(track.getString(0), track.getBoolean(1))
                        }
                        checkValue(stateJson(model.releaseState(false, release)), expected)
                    }
                    s.optJSONObject("batch")?.let { batch ->
                        val undo = batch.u("undo")
                        checkValue(model.batchCount(undo).toLong(),batch.get("count"))
                        checkValue(JSONArray(model.laterDownloads(undo)),batch.get("later_downloads"))
                    }
                    for(q in s.objects("queries")) {val g=q.getString("track_guid");val member=q.getBoolean("in_library");checkValue(stateJson(model.trackState(g,member)),q.get("state"));checkValue(stateJson(model.releaseState(member,listOf(DownloadTrack(g,member)))),q.get("state"));checkValue(model.canDownload(g),q.get("can_download"));checkValue(model.hasDownload(g),q.get("has_download"));checkValue(model.playsFromFile(g),q.get("plays_from_file"))}
                    for(q in s.objects("may_store"))checkValue(model.mayStore(q.getString("track_guid"),q.getString("task_id")),q.get("expected"))
                }}
                "playback"->when(c.getString("op")) {
                    "job"->checkValue(jobJson(downloadJob(libraryTrack(c.getJSONObject("track")))),c.get("expected"))
                    "setting"->{checkValue(downloadWhatYouAddKey(),c.get("key"));checkValue(downloadWhatYouAddDefault(),c.get("default"))}
                    "source"->{val v=c.getJSONObject("item");val item=QueueItem(v.optBoolean("isExplicit"), MediumGroup.MUSIC,v.getString("id"),v.getString("feedGuid"),v.getString("trackGuid"),v.getString("title"),null,null,v.getString("audioURL"),readCandidates(v,v.getString("audioURL")),emptyList(),null);val result=when(val p=playbackSource(item,c.strings("downloaded"),c.optBoolean("show_explicit"))) {is PlaybackSource.NotPlayable->obj("type" to "not_playable","reason" to p.reason.name.lowercase());is PlaybackSource.File->obj("type" to "file","track_guid" to p.trackGuid);is PlaybackSource.Stream->obj("type" to "stream","candidates" to candidatesJson(p.candidates))};checkValue(result,c.get("expected"))}
                    else->error("Unknown operation")
                }
            }
        }
        println("$subject: ${cases.length()} cases")
    }
}

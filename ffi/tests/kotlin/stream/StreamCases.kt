// Runs the shared stream cases through the Kotlin binding (musicindex ADR 0117 R-CORE-5).
package musicindex.ffi.kotlin.stream

import java.io.File
import org.json.JSONArray
import org.json.JSONObject
import uniffi.musicindex_ffi.*

private fun obj(vararg pairs: Pair<String, Any?>): JSONObject = JSONObject().apply {
    pairs.forEach { (key, value) -> put(key, value ?: JSONObject.NULL) }
}
private fun JSONArray.objects() = (0 until length()).map { getJSONObject(it) }
private fun JSONObject.text(key: String) = getString(key)
private fun JSONObject.optional(key: String): String? = if (isNull(key)) null else getString(key)
private fun JSONObject.objectOrNull(key: String): JSONObject? = if (!has(key) || isNull(key)) null else getJSONObject(key)
private fun JSONObject.number(key: String): Double = if (get(key) == "NaN") Double.NaN else getDouble(key)
private fun json(value: Any?): Any? = when (value) {
    is JSONObject -> value.keySet().associateWith { json(value.get(it)) }
    is JSONArray -> (0 until value.length()).map { json(value.get(it)) }
    is Number -> value.toDouble()
    JSONObject.NULL -> null
    else -> value
}
private fun same(actual: Any?, expected: Any?) = json(actual) == json(expected)
private fun track(value: Any?): RelayTrackDisplay? =
    decodeTrackDisplay(obj("track" to value).toString().toByteArray())
private fun readIcyTrack(value: JSONObject?): IcyTrack? = value?.let { IcyTrack(it.optional("artist"), it.text("title")) }
private fun icyTrack(value: IcyTrack?): Any = value?.let { obj("artist" to it.artist, "title" to it.title) } ?: JSONObject.NULL
private fun artwork(value: RelayArtwork?): Any = when (value) {
    null -> JSONObject.NULL
    is RelayArtwork.Url -> obj("url" to value.url)
    is RelayArtwork.Relay -> obj("relay" to obj("sha256" to value.sha256, "mime" to value.mime))
}
private fun readArtwork(value: JSONObject?): RelayArtwork? = when {
    value == null -> null
    value.has("url") -> RelayArtwork.Url(value.text("url"))
    else -> value.getJSONObject("relay").let { RelayArtwork.Relay(it.text("sha256"), it.text("mime")) }
}
private fun lines(l: TrackLines) = obj(
    "title" to l.title, "artist" to l.artist, "artwork" to artwork(l.artwork), "album" to l.album,
    "date" to l.date?.let { obj("year" to it.year.toLong(), "month" to it.month.toLong(), "day" to it.day.toLong()) },
)
private fun readLines(v: JSONObject) = TrackLines(
    title = v.text("title"), artist = v.optional("artist"), artwork = readArtwork(v.objectOrNull("artwork")),
    album = v.optional("album"),
    date = v.objectOrNull("date")?.let {
        RelayPublicationDay(it.getLong("year").toUInt(), it.getLong("month").toUInt(), it.getLong("day").toUInt())
    },
)
private fun readStation(value: JSONObject?): StationIdentity? = value?.let { StationIdentity(it.optional("title"), it.optional("image")) }
private fun readFrame(value: JSONObject?): SegmentFrame? = value?.let { SegmentFrame(it.optional("play_id")) }
private fun icyText(value: IcyText?): Any = value?.let {
    obj("text" to it.text, "title_alone" to it.titleAlone, "segment_frame" to it.segmentFrame?.let { f -> obj("play_id" to f.playId) })
} ?: JSONObject.NULL

private fun syncSteps(c: JSONObject): JSONArray {
    val tracks = c.getJSONObject("tracks")
    val decoded = tracks.keySet().sorted().map { it to track(tracks.get(it))!! }
    fun named(value: Any): RelayTrackDisplay? = if (value == JSONObject.NULL) null else track(tracks.get(value as String))
    // The result of a step names the case track. Thus each track of a case decodes to a different track.
    fun name(selected: RelayTrackDisplay): String {
        val names = decoded.filter { it.second == selected }.map { it.first }
        check(names.size <= 1) { "Two case tracks decode to one track" }
        return names.firstOrNull() ?: "unknown"
    }
    val results = JSONArray()
    IcySync().use { sync ->
        val holds = mutableListOf<HeldValueEnd>()
        for (step in c.getJSONArray("steps").objects()) {
            val result: Any? = when (step.text("type")) {
                "receive" -> sync.receive(named(step.get("track")), step.getBoolean("hold_value_end"))?.let {
                    holds += it
                    obj("held" to it.key)
                }
                "release" -> sync.releaseValueEnd(holds[step.getInt("hold")])
                "icy" -> {
                    sync.receiveIcyText(IcyText(step.text("text"), step.optional("title_alone"), readFrame(step.objectOrNull("segment_frame"))))
                    null
                }
                "clear" -> { sync.clearStates(); null }
                "reset" -> { sync.resetIcy(); null }
                "relay_track" -> sync.relayTrack()?.let(::name)
                "icy_track" -> icyTrack(sync.icyTrack())
                "has_icy" -> sync.hasIcy()
                "lines" -> sync.lines(step.text("fallback_title"))?.let(::lines)
                "value_ended" -> {
                    val name = step.text("track")
                    sync.valueEnded(if (name == "relay_track") sync.relayTrack() else named(name))
                }
                "station_lines" -> {
                    val fallbackTitle = step.text("fallback_title")
                    lines(trackLinesWithStation(sync.lines(fallbackTitle), readStation(step.objectOrNull("station")),
                        step.getBoolean("value_ended"), fallbackTitle))
                }
                else -> error("Unknown step")
            }
            results.put(result ?: JSONObject.NULL)
        }
    }
    return results
}
private fun windowCheck(window: HlsWindow, check: JSONObject): Any {
    val position = { check.number("position") }
    return when (check.text("type")) {
        "length" -> window.length()
        "effective_offset" -> window.effectiveOffset()
        "latest_position" -> window.latestPosition()
        "go_live_position" -> window.goLivePosition()
        "back_position" -> window.backPosition(position())
        "clamp" -> window.clamp(position())
        "distance_behind" -> window.distanceBehind(position())
        "shows_go_live" -> window.showsGoLive(position())
        "contains" -> window.contains(position())
        else -> error("Unknown check")
    }
}
private fun apply(file: String, section: String, c: JSONObject): Any? = when {
    section == "parse" -> icyTrack(icyTitleParse(c.text("text")))
    section == "text" -> icyTitleText(c.optional("stream_title"), c.optional("artist"), c.optional("title"))
    section == "icy_text" -> icyText(icyTitleIcyText(c.optional("stream_title"), c.optional("artist"), c.optional("title")))
    section == "segment_frames" -> segmentFrameParse(c.text("value"))?.let { obj("play_id" to it.playId) }
    section == "select" && file == "track-lines-cases.json" ->
        trackLinesSelect(track(c.get("relay")), readIcyTrack(c.objectOrNull("icy")), c.text("fallback_title"))?.let(::lines)
    section == "now_playing_artist" -> trackLinesNowPlayingArtist(readLines(c.getJSONObject("lines")), language = "en")
    section == "with_station" ->
        lines(trackLinesWithStation(c.objectOrNull("lines")?.let(::readLines), readStation(c.objectOrNull("station")),
            c.getBoolean("value_ended"), c.text("fallback_title")))
    section == "defaults" -> obj("now_playing_artist" to trackLinesDefaultNowPlayingArtist(language = "en"))
    section == "identities" -> stationIdentity(decodeLiveValue(c.text("body").toByteArray(Charsets.UTF_8))!!)?.let {
        obj("title" to it.title, "image" to it.image, "artwork" to artwork(stationIdentityArtwork(it)))
    }
    section == "syncs" -> syncSteps(c)
    section == "keys" -> track(c.get("track"))!!.let { obj("key" to icyStateKey(it), "identity" to icyStateIdentity(it)) }
    section == "normalize" -> icyNormalize(c.text("text"))
    section == "capacity" -> icySyncCapacity().toLong()
    section == "variants" -> JSONArray(hlsMasterVariants(c.text("text"), c.text("base_url")).map { obj(
        "bandwidth" to it.bandwidth, "url" to it.url, "average_bandwidth" to it.averageBandwidth,
        "height" to it.height, "codecs" to it.codecs, "separate_audio" to it.separateAudio,
    ) })
    section == "select" -> {
        val variants = c.getJSONArray("variants").objects().map { HlsVariant(it.getLong("bandwidth"), it.text("url"), null, null, null, false) }
        val maximum = if (c.isNull("maximum_bandwidth")) null else c.getLong("maximum_bandwidth")
        hlsSelectVariant(maximum, variants)?.let { selected ->
            val playback = hlsPlayback("https://media.example/master.m3u8", selected)
            check(playback.url == selected.url && playback.variant == selected && playback.maximumBitrate == null)
            selected.bandwidth
        }
    }
    section == "target_durations" -> hlsTargetDuration(c.text("text"))
    section == "windows" -> try {
        HlsWindow(c.number("start"), c.number("live_edge"), c.number("target_duration"), c.number("buffer_setting")).use { window ->
            JSONArray(c.getJSONArray("checks").objects().map { windowCheck(window, it) })
        }
    } catch (_: StreamException.InvalidWindow) { null }
    else -> error("Unknown section: $section")
}

fun main(args: Array<String>) {
    displaySessionCases(args[0])
    check(args.size == 1) { "Supply the stream case directory" }
    val files = mapOf(
        "icy-title-cases.json" to setOf("parse", "text", "icy_text", "segment_frames"),
        "track-lines-cases.json" to setOf("select", "now_playing_artist", "with_station", "defaults"),
        "station-identity-cases.json" to setOf("identities"),
        "icy-sync-cases.json" to setOf("syncs", "keys", "normalize", "capacity"),
        "hls-cases.json" to setOf("variants", "select", "target_durations", "windows"),
    )
    val differences = mutableListOf<String>()
    for ((file, required) in files.toSortedMap()) {
        val sections = JSONObject(File(args[0], file).readText())
        check(sections.keySet() == required) { "The sections differ: $file" }
        var count = 0
        for (section in sections.keySet().sorted()) {
            val cases = sections.getJSONArray(section).objects()
            check(cases.isNotEmpty()) { "The section is empty: $section" }
            for (c in cases) {
                count++
                for (key in listOf("name", "owner", "source")) check(c.text(key).isNotEmpty())
                val label = "$file: ${c.text("owner")}: ${c.text("name")}"
                val actual = apply(file, section, c) ?: JSONObject.NULL
                if (!same(actual, c.get("expected"))) differences += "$label: $actual differs from ${c.get("expected")}"
            }
        }
        println("Kotlin binding: $count cases of $file ${if (differences.isEmpty()) "pass" else "checked"}.")
    }
    if (differences.isNotEmpty()) {
        differences.forEach(::println)
        kotlin.system.exitProcess(1)
    }
}

private fun displaySessionCases(root: String) {
    val cases=JSONObject(File(root,"display-session-cases.json").readText()).getJSONArray("sessions").objects()
    for(c in cases) {
        val session=DisplaySession(c.optional("event_url")?.let { parseRelayEvent(it) })
        val tracks=c.getJSONObject("tracks")
        var closed=false
        for((index,step) in c.getJSONArray("steps").objects().withIndex()) {
            val e=step.getJSONObject("event");val kind=e.text("type")
            if(kind=="close") closed=true
            var result=DisplayResult(emptyList(),false)
            if(!closed) {
                val event=when(kind) {
                    "fire" -> DisplayEvent.Fire(e.getLong("id").toULong())
                    "alternate_stream" -> DisplayEvent.AlternateStream
                    "event_changed" -> DisplayEvent.EventChanged(e.optional("event_url")?.let { parseRelayEvent(it) })
                    "icy" -> DisplayEvent.IcyText(IcyText(e.text("text"),e.optional("title_alone"),e.optional("play_id")?.let { SegmentFrame(it) }))
                    else -> {
                        val body=e.optional("body_text") ?: obj("track" to e.optional("track")?.let { tracks.get(it) }).toString()
                        val streamed=RelayServerSentEvent("display",null,body)
                        val update=when(kind) {
                            "snapshot" -> RelayUpdate.Snapshot(body.toByteArray())
                            "event" -> RelayUpdate.Event(streamed)
                            "replay" -> RelayUpdate.Replay(streamed)
                            "status" -> RelayUpdate.Status(when(e.text("status")) {
                                "waiting" -> RelayStatus.Waiting(3u);"not_found" -> RelayStatus.Stopped(RelayStopReason.NOT_FOUND);"not_reserved" -> RelayStatus.Stopped(RelayStopReason.NOT_RESERVED);"requested" -> RelayStatus.Stopped(RelayStopReason.REQUESTED);"connecting" -> RelayStatus.Connecting;"live" -> RelayStatus.Live;else -> error("Unknown status")
                            })
                            else -> error(kind)
                        }
                        val buffered=when { !e.has("buffered_ahead_seconds") -> 2.5; e.get("buffered_ahead_seconds")=="Infinity" -> Double.POSITIVE_INFINITY; else -> e.number("buffered_ahead_seconds") }
                        DisplayEvent.Relay(update,buffered)
                    }
                }
                result=session.update(event)
            }
            val v=session.view(c.text("fallback_title"))
            val relayName=v.relayTrack?.let { selected ->
                val names=tracks.keySet().filter { track(tracks.get(it))==selected }
                check(names.size==1) { "The selected track must match one complete case track" }
                names.single()
            }
            val view=obj("shown" to v.shown?.let { obj("artist" to it.artist,"title" to it.title,"artwork_url" to it.artworkUrl) },"has_icy" to v.hasIcy,"relay_track" to relayName,"lines" to v.lines?.let(::lines),"value_ended" to v.valueEnded)
            val actual=obj("waits" to JSONArray(result.waits.map { obj("id" to it.id.toLong(),"milliseconds" to it.milliseconds.toLong()) }),"changed" to result.changed)
            val label="${c.text("name")} step $index"
            check(same(view,step.get("view"))) { "$label view: $view, expected ${step.get("view")}" }
            check(same(actual,step.get("result"))) { "$label result: $actual, expected ${step.get("result")}" }
        }
        session.close()
    }
    println("Kotlin stream: ${cases.size} display session cases passed")
}
